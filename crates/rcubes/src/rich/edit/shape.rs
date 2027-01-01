//! Formats, lists, quotes and links of the editor: each one operation over the
//! selection, and what a toolbar shows as pressed.

use std::{ops::Range, sync::Arc};

use super::{Editor, Group, Letters, Pos, Set, graphemes};
use crate::rich::doc::mentions::is_mention;
use crate::rich::doc::{
    Align, Block, Color, DEFAULT_SIZE, Face, Format, Kind, List, MAX_LEVEL, MAX_QUOTE, SIZES,
    Script, Style,
};

/// A format that is on or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Switch {
    /// Bold letters.
    Bold,
    /// Slanted letters.
    Italic,
    /// A line under the letters.
    Underline,
    /// A line through the letters.
    Strike,
    /// Above the line; it takes the text out of below it.
    Super,
    /// Below the line; it takes the text out of above it.
    Sub,
}

impl Switch {
    fn of(self, format: &Format) -> bool {
        match self {
            Self::Bold => format.bold,
            Self::Italic => format.italic,
            Self::Underline => format.underline,
            Self::Strike => format.strike,
            Self::Super => format.script == Some(Script::Super),
            Self::Sub => format.script == Some(Script::Sub),
        }
    }

    fn set(self, format: &mut Format, on: bool) {
        match self {
            Self::Bold => format.bold = on,
            Self::Italic => format.italic = on,
            Self::Underline => format.underline = on,
            Self::Strike => format.strike = on,
            Self::Super => format.script = on.then_some(Script::Super),
            Self::Sub => format.script = on.then_some(Script::Sub),
        }
    }
}

/// A change of the chosen text's look, or of the blocks it is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// On, or off when all of it is on.
    Switch(Switch),
    /// Every format but the links.
    Clear,
    /// The next larger size.
    Grow,
    /// The next smaller size.
    Shrink,
    /// A list of this kind, or none when all of it is one.
    List(List),
    /// The quote on, or off when all of it is quoted.
    Quote,
    /// A list item one level deeper, another block into a quote.
    Indent,
    /// One step less deep.
    Outdent,
    /// Where the lines stand.
    Align(Align),
    /// This font; `None`: the text's own.
    Face(Option<Face>),
    /// This size; `None`: the text's own.
    Size(Option<u16>),
    /// This colour of the letters; `None`: the text's own.
    Color(Option<Color>),
    /// This colour behind the letters; `None`: none.
    Highlight(Option<Color>),
    /// Several of them at once.
    Letters(Letters),
    /// What the chosen paragraphs look like as a whole.
    Para(Set),
}

/// The sizes to choose from, as printed in points and in pixels; Grow and Shrink step through
/// them. Outlook's 8 to 48 points.
pub const POINTS: [(&str, u16); 14] = [
    ("8", 11),
    ("9", 12),
    ("10", 13),
    ("10.5", 14),
    ("11", 15),
    ("12", 16),
    ("14", 19),
    ("16", 21),
    ("18", 24),
    ("20", 27),
    ("22", 29),
    ("26", 35),
    ("36", 48),
    ("48", 64),
];

fn stepped(size: Option<u16>, up: bool) -> Option<u16> {
    let now = size.unwrap_or(DEFAULT_SIZE);
    let mut steps = POINTS.into_iter().map(|(_, size)| size);
    let next = if up {
        steps.find(|step| *step > now)
    } else {
        steps.rev().find(|step| *step < now)
    };
    let next = next.unwrap_or(now);
    debug_assert!(SIZES.contains(&next));
    (next != DEFAULT_SIZE).then_some(next)
}

impl Editor {
    /// `change` over the selection.
    pub fn change(&mut self, change: Change) {
        match change {
            Change::Switch(switch) => {
                let on = !self.is_on(switch);
                self.format(&move |format| switch.set(format, on));
            }
            Change::Clear => self.clear(),
            Change::Para(set) => self.set_para(set),
            Change::Grow => self.format(&|format| format.size = stepped(format.size, true)),
            Change::Shrink => self.format(&|format| format.size = stepped(format.size, false)),
            Change::List(list) => {
                let on = !self.is_list(list);
                let base = self.base.clone();
                self.reshape(&move |block| {
                    // An item is no heading.
                    if on && block.cell().is_none() {
                        block.restyle(Style::Normal, &base);
                    }
                    let level = match block.shape.kind {
                        Kind::Item { level, .. } => level,
                        Kind::Paragraph => 0,
                        Kind::Cell(_) | Kind::Rule => return,
                    };
                    block.shape.kind = if on {
                        Kind::Item { list, level }
                    } else {
                        Kind::Paragraph
                    };
                });
            }
            Change::Quote => {
                let on = !self.is_quote();
                self.reshape(&move |block| {
                    let quote = block.shape.quote;
                    block.shape.quote = if on {
                        quote.max(1)
                    } else {
                        quote.saturating_sub(1)
                    };
                });
            }
            Change::Indent => self.reshape(&|block| match &mut block.shape.kind {
                Kind::Item { level, .. } => *level = (*level + 1).min(MAX_LEVEL),
                Kind::Paragraph | Kind::Cell(_) | Kind::Rule => {
                    block.shape.quote = (block.shape.quote + 1).min(MAX_QUOTE);
                }
            }),
            Change::Outdent => self.reshape(&|block| match &mut block.shape.kind {
                Kind::Item { level: 0, .. } => block.shape.kind = Kind::Paragraph,
                Kind::Item { level, .. } => *level -= 1,
                Kind::Paragraph | Kind::Cell(_) | Kind::Rule => {
                    block.shape.quote = block.shape.quote.saturating_sub(1);
                }
            }),
            Change::Size(size) => self.format(&move |format| format.size = size),
            Change::Face(face) => self.format(&move |format| format.face = face),
            Change::Color(color) => self.format(&move |format| format.color = color),
            Change::Highlight(mark) => self.format(&move |format| format.highlight = mark),
            Change::Letters(letters) => self.format(&move |format| letters.set(format)),
            Change::Align(align) => {
                self.change_parts(&|block, _| {
                    if !block.is_covered() && !block.is_rule() {
                        block.shape.align = align;
                    }
                });
            }
        }
    }

    /// Changes the format of the chosen text; with nothing chosen, of what is typed next.
    pub(super) fn format(&mut self, change: &dyn Fn(&mut Format)) {
        if self.selection.is_empty() {
            let mut format = self.typing_format();
            change(&mut format);
            self.pending = Some(format);
            self.history.close();
            return;
        }
        self.change_parts(&|block, range| block.format(range, change));
    }

    /// Changes the chosen part of each block as one operation; the blocks between that are not
    /// chosen stay as they are.
    pub(super) fn change_parts(&mut self, change: &dyn Fn(&mut Block, &Range<usize>)) {
        let parts = self.parts();
        let (Some((first, _)), Some((last, _))) = (parts.first(), parts.last()) else {
            return;
        };
        let first = *first;
        let mut blocks: Vec<Block> = self.doc.blocks[first..=*last].to_vec();
        for (at, range) in &parts {
            change(&mut blocks[at - first], range);
        }
        self.store(first, blocks);
    }

    /// The blocks the selection touches, each with its chosen bytes; of chosen columns the
    /// chosen cells.
    pub(super) fn parts(&self) -> Vec<(usize, Range<usize>)> {
        if let Some(cells) = self.chosen_cells() {
            let whole = cells.into_iter().map(|at| (at, 0..self.block(at).len()));
            return whole.collect();
        }
        let (start, end) = self.selection.ends();
        (start.block..=end.block)
            .map(|at| {
                let from = if at == start.block { start.offset } else { 0 };
                let to = if at == end.block {
                    end.offset
                } else {
                    self.block(at).len()
                };
                (at, from..to)
            })
            .collect()
    }

    /// Changes every block the selection touches, of a table all: it is quoted as a whole.
    fn reshape(&mut self, change: &dyn Fn(&mut Block)) {
        let (start, end) = self.selection.ends();
        let table = |at: usize| self.doc.table_at(at).map(|table| table.blocks());
        let from = table(start.block).map_or(start.block, |blocks| blocks.start);
        let to = table(end.block).map_or(end.block + 1, |blocks| blocks.end);
        let mut blocks: Vec<Block> = self.doc.blocks[from..to].to_vec();
        blocks.iter_mut().for_each(change);
        self.store(from, blocks);
    }

    /// The changed blocks from `at` on as one operation; nothing when they are as they were.
    pub(super) fn store(&mut self, at: usize, blocks: Vec<Block>) {
        let range = at..at + blocks.len();
        if self.doc.blocks[range.clone()] != blocks[..] {
            self.replace(range, blocks, Group::Single, self.selection);
        }
    }

    /// Whether all of the chosen text - or what is typed next - has `switch` on.
    #[must_use]
    pub fn is_on(&self, switch: Switch) -> bool {
        if self.selection.is_empty() {
            return switch.of(&self.typing_format());
        }
        let mut any = false;
        for (at, range) in self.parts() {
            for (run, format) in self.block(at).runs() {
                if run.start < range.end && run.end > range.start {
                    if !switch.of(format) {
                        return false;
                    }
                    any = true;
                }
            }
        }
        any
    }

    /// What `of` says of all of the chosen text - or of what is typed next; `None` where it says
    /// two things, as the font of text in two fonts.
    #[must_use]
    pub fn shared<T: PartialEq>(&self, of: impl Fn(&Format) -> T) -> Option<T> {
        let mut found = None;
        if !self.selection.is_empty() {
            for (at, range) in self.parts() {
                for (run, format) in self.block(at).runs() {
                    let outside = run.start >= range.end || run.end <= range.start;
                    if outside || format.picture.is_some() {
                        continue;
                    }
                    let here = of(format);
                    if found.as_ref().is_some_and(|found| *found != here) {
                        return None;
                    }
                    found = Some(here);
                }
            }
        }
        Some(found.unwrap_or_else(|| of(&self.typing_format())))
    }

    fn all(&self, is: impl Fn(&Block) -> bool) -> bool {
        let parts = self.parts();
        // Beside others a horizontal line has no say: a list or an alignment is nothing for it.
        let others = parts.iter().any(|(at, _)| !self.block(*at).is_rule());
        let mut blocks = parts.iter().map(|(at, _)| self.block(*at));
        blocks.all(|block| block.is_covered() || (others && block.is_rule()) || is(block))
    }

    /// Whether every chosen block is an item of such a list.
    #[must_use]
    pub fn is_list(&self, wanted: List) -> bool {
        self.all(|block| matches!(block.shape.kind, Kind::Item { list, .. } if list == wanted))
    }

    /// Whether every chosen block is an item of a list: Tab then indents.
    #[must_use]
    pub fn in_list(&self) -> bool {
        self.all(|block| matches!(block.shape.kind, Kind::Item { .. }))
    }

    /// Whether all that is chosen is quoted.
    #[must_use]
    pub fn is_quote(&self) -> bool {
        self.all(|block| block.shape.quote > 0)
    }

    /// Whether all that is chosen stands at `align`.
    #[must_use]
    pub fn is_aligned(&self, align: Align) -> bool {
        self.all(|block| block.shape.align == align)
    }

    /// The link the caret or the whole selection is in: its range and its target.
    #[must_use]
    pub fn link_here(&self) -> Option<(Pos, Pos, Arc<str>)> {
        let (start, end) = self.selection.ends();
        if start.block != end.block || self.selection.columns.is_some() {
            return None;
        }
        let mut found: Option<(usize, usize, Arc<str>)> = None;
        for (run, format) in self.block(start.block).runs() {
            let link = format.link.as_ref().filter(|_| !is_mention(format));
            let Some(link) = link else { continue };
            match &mut found {
                Some((_, to, last)) if *to == run.start && last == link => *to = run.end,
                Some((from, to, _)) if *from <= start.offset && *to >= end.offset => break,
                _ => found = Some((run.start, run.end, link.clone())),
            }
        }
        let (from, to, link) = found?;
        (from <= start.offset && to >= end.offset)
            .then(|| (Pos::new(start.block, from), Pos::new(start.block, to), link))
    }

    /// Puts a link with `text` to `target` in the place of the link here, else of the
    /// selection. The text keeps its formats when it stays the same. `false`: it may not
    /// be a link, or no room.
    pub fn set_link(&mut self, text: &str, target: &str) -> bool {
        let Some(link) = crate::rich::url::link(target) else {
            return false;
        };
        let link: Arc<str> = link.into();
        self.choose_link();
        let text = crate::rich::doc::clean(text).replace('\n', " ");
        let text = if text.trim().is_empty() {
            &*link
        } else {
            &text
        };
        if !self.selection.is_empty() && self.link_text() == text {
            self.format(&|format| format.link = Some(link.clone()));
            return true;
        }
        let format = Format {
            link: Some(link.clone()),
            ..self.typing_format()
        };
        let mut piece = Block::default();
        piece.push(text, &format);
        self.put(&[piece], Group::Single)
    }

    /// The words of the link here, else the chosen ones, in one line: what its dialog starts
    /// with.
    #[must_use]
    pub fn link_text(&self) -> String {
        let blocks: Vec<Block> = match self.link_here() {
            Some((start, end, _)) => self.between(start, end),
            None => {
                let parts = self.parts().into_iter();
                parts.map(|(at, part)| self.block(at).slice(part)).collect()
            }
        };
        let texts: Vec<String> = blocks.iter().map(|b| b.text().replace('\n', " ")).collect();
        texts.join(" ")
    }

    /// Takes the link here away; its text stays.
    pub fn remove_link(&mut self) {
        self.choose_link();
        self.format(&|format| {
            if !is_mention(format) {
                format.link = None;
            }
        });
    }

    /// Chooses the whole link the caret is in.
    fn choose_link(&mut self) {
        if let Some((from, to, _)) = self.link_here() {
            self.select(from, to);
        }
    }

    /// The word Ctrl+K takes when nothing is chosen, as Outlook does.
    pub fn select_for_link(&mut self) {
        if self.link_here().is_some() || !self.selection.is_empty() {
            return;
        }
        let caret = self.selection.caret;
        let text = self.block(caret.block).text();
        let word = graphemes::word_at(text, caret.offset);
        if word.start < caret.offset && caret.offset < word.end {
            self.select_word(caret);
        }
    }
}
