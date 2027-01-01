//! What is inside a text with formats, in the words of `accesskit`: its paragraphs, lists, tables and quotes, and the
//! letters in runs that each look the same. A reader goes through the runs from the field, so it hears a word as bold
//! where the caret stands, and it can walk from paragraph to paragraph.

use std::collections::HashMap;
use std::sync::Arc;

use accesskit::{
    Action, Color, Node, NodeId, Role as Is, TextDecoration, TextDecorationStyle, TextPosition,
    TextSelection, VerticalOffset,
};
use unicode_segmentation::UnicodeSegmentation;

use super::collect::{Found, Parts};
use super::tree::{RUN, rect, role, spelt};
use crate::access::{Letters, Looks, Role};
use crate::focus::key;

/// The nodes of a text.
#[derive(Debug)]
pub struct Text {
    field: NodeId,
    pub parts: Arc<Parts>,
    pub nodes: Vec<(NodeId, Node)>,
    /// What stands in the field itself.
    pub children: Vec<NodeId>,
    /// What is chosen, or where the caret is.
    pub selection: Option<TextSelection>,
}

/// The same is the one that was kept.
impl PartialEq for Text {
    fn eq(&self, other: &Self) -> bool {
        self.is_of(other.field, &other.parts)
    }
}

impl Text {
    pub fn is_of(&self, field: NodeId, parts: &Arc<Parts>) -> bool {
        self.field == field && Arc::ptr_eq(&self.parts, parts)
    }

    pub fn new(field: NodeId, parts: &Arc<Parts>) -> Self {
        let found = &parts.found;
        let mut making = Making {
            last: found.iter().rposition(|one| one.letters.is_some()),
            ..Making::default()
        };
        let ids = ids(found, field);
        for at in 0..found.len() {
            making.part(found, &ids, at, field);
        }
        for (id, node) in &mut making.nodes {
            if let Some(own) = making.inside.remove(id) {
                node.set_children(own);
            }
        }
        let focus = making.caret;
        Self {
            field,
            parts: parts.clone(),
            nodes: making.nodes,
            children: making.inside.remove(&field).unwrap_or_default(),
            selection: focus.map(|focus| TextSelection {
                anchor: making.anchor.unwrap_or(focus),
                focus,
            }),
        }
    }
}

/// A name for each part by what it stands in, what it is and which one of those. The words of a paragraph change with
/// each letter that somebody writes, so they are not in it.
pub fn ids(found: &[Found], field: NodeId) -> Vec<NodeId> {
    let mut times: HashMap<(NodeId, Role), u32> = HashMap::new();
    let mut ids = Vec::with_capacity(found.len());
    for one in found {
        let parent = one.parent.map_or(field, |at| ids[at]);
        let time = times.entry((parent, one.info.role)).or_default();
        ids.push(NodeId(key((parent.0, one.info.role, "part", *time)).max(1)));
        *time += 1;
    }
    ids
}

#[derive(Default)]
struct Making {
    nodes: Vec<(NodeId, Node)>,
    inside: HashMap<NodeId, Vec<NodeId>>,
    /// The number of the last part with letters.
    last: Option<usize>,
    quotes: Vec<NodeId>,
    /// The last run, where it is in the nodes, and the line that goes on.
    line: Option<(usize, usize)>,
    anchor: Option<TextPosition>,
    caret: Option<TextPosition>,
}

impl Making {
    /// Adds the part with the number `at`.
    fn part(&mut self, found: &[Found], ids: &[NodeId], at: usize, field: NodeId) {
        let (one, id) = (&found[at], ids[at]);
        let around = one.parent.map(|at| &found[at]);
        let mut parent = one.parent.map_or(field, |at| ids[at]);
        if let Some(letters) = &one.letters {
            let ends = Some(at) != self.last && letters.ends;
            let runs = self.runs(letters, (id, rect(one.place)), ends);
            self.inside.entry(parent).or_default().extend(runs);
            return;
        }
        if one.parent.is_none() {
            parent = self.quote(one.info.state.quoted, field, id);
        }
        let mut node = part(one, around);
        let mark = one.info.state.value.as_deref();
        if let (Role::ListItem, Some(mark)) = (one.info.role, mark) {
            let own = NodeId(key((id.0, "mark")).max(1));
            let mut told = Node::new(Is::ListMarker);
            told.set_label(mark);
            self.nodes.push((own, told));
            self.inside.entry(id).or_default().push(own);
        }
        table(&mut node, found, at);
        self.inside.entry(parent).or_default().push(id);
        self.nodes.push((id, node));
    }

    /// The innermost of so many quotes, which hold all paragraphs that stand in them one after the other.
    fn quote(&mut self, deep: usize, field: NodeId, first: NodeId) -> NodeId {
        self.quotes.truncate(deep);
        while self.quotes.len() < deep {
            let parent = self.quotes.last().copied().unwrap_or(field);
            let own = NodeId(key((first.0, "quote", self.quotes.len())).max(1));
            self.nodes.push((own, Node::new(Is::Blockquote)));
            self.inside.entry(parent).or_default().push(own);
            self.quotes.push(own);
        }
        self.quotes.last().copied().unwrap_or(field)
    }

    /// The letters of a part, in one run or, when they are many, in several.
    fn runs(
        &mut self,
        told: &Letters,
        (id, place): (NodeId, accesskit::Rect),
        ends: bool,
    ) -> Vec<NodeId> {
        let mut letters: Vec<&str> = told.words.graphemes(true).collect();
        if letters.iter().any(|letter| letter.len() > RUN) {
            letters = told.words.split_inclusive(|_: char| true).collect();
        }
        if ends && letters.last() != Some(&"\n") {
            letters.push("\n");
        }
        let chunks: Vec<&[&str]> = if letters.is_empty() {
            vec![&[]]
        } else {
            letters.chunks(RUN).collect()
        };
        let name = |at: usize| match at {
            0 => id,
            at => NodeId(key((id.0, "run", at)).max(1)),
        };
        for (at, chunk) in chunks.iter().enumerate() {
            let mut node = spelt(chunk);
            node.set_bounds(place);
            look(&mut node, told.looks);
            if let Some((before, line)) = self.line
                && line == told.line
            {
                node.set_previous_on_line(self.nodes[before].0);
                self.nodes[before].1.set_next_on_line(name(at));
            }
            self.line = Some((self.nodes.len(), told.line));
            self.nodes.push((name(at), node));
        }
        if told.ends {
            self.line = None;
        }
        let place = |bytes: usize| {
            let at = told.words[..bytes].graphemes(true).count();
            let run = (at / RUN).min(chunks.len() - 1);
            TextPosition {
                node: name(run),
                character_index: at - run * RUN,
            }
        };
        self.anchor = self.anchor.or(told.anchor.map(place));
        self.caret = self.caret.or(told.caret.map(place));
        (0..chunks.len()).map(name).collect()
    }
}

fn part(one: &Found, around: Option<&Found>) -> Node {
    let (info, state) = (&one.info, &one.info.state);
    let mut node = Node::new(match info.role {
        // Not one whose cells can be chosen.
        Role::Grid => Is::Table,
        Role::GridCell => Is::Cell,
        _ => role(one, around),
    });
    node.set_bounds(rect(one.place));
    if !info.label.is_empty() {
        node.set_label(info.label.as_str());
    }
    // What the program says of a link.
    if let Some(words) = &info.description {
        node.set_description(words.as_str());
    }
    if let (Role::Link, Some(address)) = (info.role, &state.value) {
        node.set_url(address.as_str());
    }
    if let Some(level) = state.level {
        node.set_level(level.saturating_sub(1));
    }
    node.add_action(Action::ScrollIntoView);
    node
}

/// Which row and column it is, and of how many.
fn table(node: &mut Node, found: &[Found], at: usize) {
    let one = &found[at];
    let state = &one.info.state;
    let row = |of: &Found| of.info.state.position;
    match (one.info.role, state.position) {
        (Role::Row, Some((nth, _))) => {
            node.set_row_index(nth.saturating_sub(1));
            // Windows gets only the words.
            node.set_row_index_text(nth.to_string());
        }
        (Role::GridCell, Some((nth, _))) => {
            node.set_column_index(nth.saturating_sub(1));
            node.set_column_index_text(nth.to_string());
            if let Some((at, _)) = one.parent.and_then(|at| row(&found[at])) {
                node.set_row_index(at.saturating_sub(1));
                node.set_row_index_text(at.to_string());
            }
        }
        // Its first row stands behind it, and behind that the first cell.
        (Role::Grid, _) => {
            if let Some((_, rows)) = found.get(at + 1).and_then(row) {
                node.set_row_count(rows);
            }
            if let Some((_, columns)) = found.get(at + 2).and_then(row) {
                node.set_column_count(columns);
            }
        }
        _ => {}
    }
}

fn look(node: &mut Node, looks: Looks) {
    // The colour of the line is not known, only that there is one.
    let line = TextDecoration {
        style: TextDecorationStyle::Solid,
        color: Color {
            red: 0,
            green: 0,
            blue: 0,
            alpha: 255,
        },
    };
    if looks.bold {
        node.set_font_weight(700.0);
    }
    if looks.italic {
        node.set_italic();
    }
    if looks.underline {
        node.set_underline(line);
    }
    if looks.strike {
        node.set_strikethrough(line);
    }
    if looks.superscript {
        node.set_vertical_offset(VerticalOffset::Superscript);
    } else if looks.subscript {
        node.set_vertical_offset(VerticalOffset::Subscript);
    }
}
