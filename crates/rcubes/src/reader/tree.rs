//! Puts what was collected into the words of `accesskit`.

use std::collections::{HashMap, HashSet};
#[cfg(feature = "rich")]
use std::sync::Arc;

use accesskit::{
    Action, Affine, Invalid, Live, Node, NodeId, Rect, Role as Is, SortDirection, TextPosition,
    TextSelection, Toggled, TreeId, TreeInfo, TreeUpdate,
};
use iced_core::Rectangle;
use unicode_segmentation::UnicodeSegmentation;

use super::collect::Found;
#[cfg(feature = "rich")]
use super::collect::Parts;
#[cfg(feature = "rich")]
use super::text::Text;
use crate::access::{Info, Role};
use crate::focus::key;

/// The window itself.
const WINDOW: NodeId = NodeId(0);
/// A field with more bytes than that is told without its letters.
const LONGEST: usize = 20_000;

/// A tree and which node stands for which control.
#[derive(Debug, Default, PartialEq)]
pub struct Built {
    nodes: Vec<(NodeId, Node)>,
    focus: Option<NodeId>,
    /// What stands in the texts. One that stays is the same as before.
    #[cfg(feature = "rich")]
    texts: Vec<Arc<Text>>,
}

impl Built {
    /// The tree of these controls. The caret is that of the field with the focus.
    pub fn new(
        found: &[Found],
        title: &str,
        scale: f32,
        caret: Option<(usize, usize)>,
        #[cfg_attr(not(feature = "rich"), expect(unused, reason = "it has no texts"))]
        before: &Self,
    ) -> (Self, Vec<NodeId>) {
        let ids = ids(found);
        let mut nodes = Vec::with_capacity(found.len() + 1);
        let mut inside: HashMap<NodeId, Vec<NodeId>> = HashMap::new();
        let mut sizes: HashMap<NodeId, usize> = HashMap::new();
        let mut focus = None;
        #[cfg(feature = "rich")]
        let mut texts: Vec<Arc<Text>> = Vec::new();
        for (at, one) in found.iter().enumerate() {
            let id = ids[at];
            let parent = one.parent.map_or(WINDOW, |at| ids[at]);
            let around = one.parent.map(|at| &found[at]);
            let mut node = node(one, around);
            if one.focused {
                focus = Some(id);
            }
            inside.entry(parent).or_default().push(id);
            let info = &one.info;
            if let (Some((_, all)), Some(_), false) =
                (info.state.position, one.parent, is_options(info))
            {
                sizes.insert(parent, all);
            }
            if let (Role::Field, Some(value), false) =
                (info.role, &info.state.value, one.has_parts())
            {
                let caret = caret.filter(|_| one.focused && !info.state.multiline);
                letters(id, &mut node, value, caret, &mut nodes);
            }
            #[cfg(feature = "rich")]
            if let Some(parts) = &one.parts {
                let mut before = before.texts.iter();
                let kept = before.find(|text| text.is_of(id, parts)).cloned();
                let text = kept.unwrap_or_else(|| Arc::new(Text::new(id, parts)));
                node.set_children(text.children.clone());
                if let Some(selection) = text.selection.filter(|_| one.focused) {
                    node.set_text_selection(selection);
                }
                texts.push(text);
            }
            if let (true, Some(why)) = (info.state.invalid, &info.description) {
                // Said when it comes, because the eye sees it come, too.
                let own = NodeId(key((id.0, "why")).max(1));
                let mut said = Node::new(Is::Status);
                said.set_label(why.as_str());
                said.set_live(Live::Polite);
                nodes.push((own, said));
                inside.entry(parent).or_default().push(own);
            }
            nodes.push((id, node));
        }
        // The dialog itself has the keys when nothing in it has them.
        let focus = focus.or_else(|| {
            let dialog = found.iter().position(|one| one.modal);
            dialog.map(|at| ids[at])
        });
        let mut window = Node::new(Is::Window);
        window.set_label(title);
        window.set_transform(Affine::scale(f64::from(scale)));
        nodes.push((WINDOW, window));
        for (id, node) in &mut nodes {
            if let Some(all) = sizes.get(id) {
                node.set_size_of_set(*all);
            }
            if let Some(own) = inside.remove(id) {
                let mut all = node.children().to_vec();
                all.extend(own);
                node.set_children(all);
            }
        }
        (
            Self {
                nodes,
                focus: Some(focus.unwrap_or(WINDOW)),
                #[cfg(feature = "rich")]
                texts,
            },
            ids,
        )
    }

    /// The texts, for the next picture.
    #[cfg(feature = "rich")]
    pub fn texts(&self) -> Vec<Arc<Parts>> {
        self.texts.iter().map(|text| text.parts.clone()).collect()
    }

    /// All of it, because the system may have forgotten what it had.
    pub fn update(&self) -> TreeUpdate {
        let nodes = self.nodes.clone();
        #[cfg(feature = "rich")]
        let nodes = {
            let texts = self
                .texts
                .iter()
                .flat_map(|text| text.nodes.iter().cloned());
            nodes.into_iter().chain(texts).collect()
        };
        TreeUpdate {
            nodes,
            tree: Some(TreeInfo {
                toolkit_name: Some("rCubes".into()),
                toolkit_version: Some(env!("CARGO_PKG_VERSION").into()),
                ..TreeInfo::new(WINDOW)
            }),
            tree_id: TreeId::ROOT,
            focus: self.focus.unwrap_or(WINDOW),
        }
    }
}

/// A name for each that stays while the view is built anew and rows come and go: what it belongs to, what it is, and
/// its id or else its label. Of several that are the same in that, the order decides.
pub fn ids(found: &[Found]) -> Vec<NodeId> {
    let mut ids: Vec<NodeId> = Vec::with_capacity(found.len());
    let mut used = HashSet::from([WINDOW]);
    let mut times: HashMap<u64, u32> = HashMap::new();
    for one in found {
        let parent = one.parent.map_or(0, |at| ids[at].0);
        let base = match (&one.id, one.info.role) {
            (Some(id), role) => key((parent, role, id)),
            // Another message at the same place is news, and not another control.
            (None, role @ Role::Status) => key((parent, role)),
            (None, role) => key((parent, role, &one.info.label)),
        };
        let time = times.entry(base).or_default();
        let id = loop {
            let id = NodeId(key((base, *time)));
            *time += 1;
            if used.insert(id) {
                break id;
            }
        };
        ids.push(id);
    }
    ids
}

pub fn role(one: &Found, around: Option<&Found>) -> Is {
    let state = &one.info.state;
    let around = around.map(|around| around.info.role);
    match one.info.role {
        Role::Button => Is::Button,
        Role::Link => Is::Link,
        Role::Group => Is::Group,
        Role::Checkbox => Is::CheckBox,
        // Several as one stop say which one is chosen.
        Role::Radio if state.checked.is_none() => Is::RadioGroup,
        Role::Radio => Is::RadioButton,
        Role::Switch => Is::Switch,
        Role::Slider => Is::Slider,
        // A reader does not speak what is typed there.
        Role::Field if state.password => Is::PasswordInput,
        Role::Field if state.multiline => Is::MultilineTextInput,
        Role::Field => Is::TextInput,
        Role::Select => Is::ComboBox,
        Role::Menu => Is::Menu,
        Role::MenuBar => Is::MenuBar,
        Role::MenuItem if state.checked.is_some() => Is::MenuItemCheckBox,
        Role::MenuItem => Is::MenuItem,
        Role::List => Is::ListBox,
        Role::ListItem if state.checked.is_some() => Is::ListBoxOption,
        Role::ListItem => Is::ListItem,
        Role::Region => Is::Region,
        Role::Splitter => Is::Splitter,
        Role::Tabs => Is::TabList,
        Role::Tab => Is::Tab,
        Role::Path => Is::Navigation,
        Role::Steps => Is::List,
        Role::Step => Is::ListItem,
        Role::Row if around == Some(Role::Grid) => Is::Row,
        Role::Row if state.level.is_some() => Is::TreeItem,
        Role::Row => Is::ListBoxOption,
        Role::Column => Is::ColumnHeader,
        Role::Grid => Is::Grid,
        Role::GridCell => Is::GridCell,
        Role::Heading => Is::Heading,
        Role::Dialog => Is::Dialog,
        Role::Status => Is::Status,
        Role::Progress => Is::ProgressIndicator,
        Role::Tooltip => Is::Tooltip,
        Role::Image => Is::Image,
        Role::Paragraph => Is::Paragraph,
        Role::Text => Is::TextRun,
        Role::Separator => Is::Splitter,
    }
}

/// Whether it is a group of options. Which one of them is chosen is said by the options.
fn is_options(info: &Info) -> bool {
    info.role == Role::Radio && info.state.checked.is_none()
}

/// Whether a click does something there.
pub fn takes_click(info: &Info) -> bool {
    if info.role == Role::Radio {
        // In the middle of a group lies any one of its options.
        return info.state.checked.is_some();
    }
    matches!(
        info.role,
        Role::Button
            | Role::Link
            | Role::Checkbox
            | Role::Switch
            | Role::Select
            | Role::MenuItem
            | Role::ListItem
            | Role::Tab
            | Role::Row
            | Role::Column
            | Role::GridCell
    )
}

fn node(one: &Found, around: Option<&Found>) -> Node {
    let (info, state) = (&one.info, &one.info.state);
    let mut node = Node::new(role(one, around));
    node.set_bounds(rect(one.place));
    match (&info.description, info.role) {
        // Only the label is said when it comes.
        (Some(why), Role::Status) => node.set_label(format!("{}\n{why}", info.label)),
        (Some(why), _) => node.set_description(why.as_str()),
        (None, _) => {}
    }
    if !info.label.is_empty() && node.label().is_none() {
        node.set_label(info.label.as_str());
    }
    // The words of a text are in its parts, and nobody wants to hear them twice.
    if let Some(value) = state.value.as_ref().filter(|_| !one.has_parts()) {
        node.set_value(value.as_str());
    }
    if let Some(amount) = state.amount {
        node.set_numeric_value(amount.now);
        node.set_min_numeric_value(amount.low);
        node.set_max_numeric_value(amount.high);
        node.set_numeric_value_step(amount.step);
    }
    match (state.checked, info.role) {
        (Some(on), Role::Tab | Role::Row | Role::ListItem | Role::GridCell | Role::Step) => {
            node.set_selected(on);
        }
        _ if state.mixed => node.set_toggled(Toggled::Mixed),
        (Some(on), _) => node.set_toggled(Toggled::from(on)),
        (None, _) => {}
    }
    if let Some(open) = state.expanded {
        node.set_expanded(open);
    }
    if state.invalid {
        node.set_invalid(Invalid::True);
    }
    if let Some(keys) = &state.keys {
        node.set_keyboard_shortcut(keys.as_str());
    }
    if let Some(letters) = &state.letters {
        node.set_access_key(letters.as_str());
    }
    if let Some((at, all)) = state.position.filter(|_| !is_options(info)) {
        // It counts from 0 there, as the level does. How many there are says what they belong to.
        node.set_position_in_set(at.saturating_sub(1).min(all));
    }
    if let Some(level) = state.level {
        node.set_level(level.saturating_sub(1));
    }
    if let Some(ascending) = state.ascending {
        node.set_sort_direction(if ascending {
            SortDirection::Ascending
        } else {
            SortDirection::Descending
        });
    }
    if one.modal {
        node.set_modal();
    }
    if info.role == Role::Status {
        node.set_live(Live::Polite);
    }
    if state.disabled {
        node.set_disabled();
        return node;
    }
    node.add_action(Action::ScrollIntoView);
    if one.stop.is_some() {
        node.add_action(Action::Focus);
    }
    if takes_click(info) {
        node.add_action(Action::Click);
        if let Some(open) = state.expanded {
            node.add_action(if open {
                Action::Collapse
            } else {
                Action::Expand
            });
        }
    }
    match info.role {
        Role::Field if one.stop.is_some() => {
            // All of a text at once would take its formats away.
            if !one.has_parts() {
                node.add_action(Action::SetValue);
            }
            node.add_action(Action::ReplaceSelectedText);
        }
        Role::Slider if one.stop.is_some() => {
            node.add_action(Action::Increment);
            node.add_action(Action::Decrement);
            if state.amount.is_some() {
                node.add_action(Action::SetValue);
            }
        }
        _ => {}
    }
    node
}

/// The letters of a field in runs, so that a reader can go through them. A run ends with its line, or after as many
/// letters as a byte counts.
fn letters(
    field: NodeId,
    node: &mut Node,
    value: &str,
    caret: Option<(usize, usize)>,
    nodes: &mut Vec<(NodeId, Node)>,
) {
    let letters: Vec<&str> = value.graphemes(true).collect();
    // One of more than 255 bytes is no letter that anybody writes.
    if value.len() > LONGEST || letters.iter().any(|letter| letter.len() > RUN) {
        return;
    }
    let mut runs = Vec::new();
    for line in letters.split_inclusive(|letter| letter.ends_with('\n')) {
        let parts = line.chunks(RUN).count();
        runs.extend(line.chunks(RUN).enumerate().map(|(at, part)| Run {
            part,
            goes_on: at + 1 < parts,
        }));
    }
    if letters.last().is_none_or(|letter| letter.ends_with('\n')) {
        runs.push(Run {
            part: &[],
            goes_on: false,
        });
    }
    let name = |at: usize| NodeId(key((field.0, "run", at)).max(1));
    for (at, run) in runs.iter().enumerate() {
        let mut told = spelt(run.part);
        if run.goes_on {
            told.set_next_on_line(name(at + 1));
        }
        if at > 0 && runs[at - 1].goes_on {
            told.set_previous_on_line(name(at - 1));
        }
        nodes.push((name(at), told));
    }
    if let Some((start, end)) = caret {
        let place = |at: usize| {
            let mut left = at.min(letters.len());
            let mut run = 0;
            // The end of a run is the beginning of the next one on its line.
            while runs[run].goes_on && left >= runs[run].part.len() {
                left -= runs[run].part.len();
                run += 1;
            }
            TextPosition {
                node: name(run),
                character_index: left.min(runs[run].part.len()),
            }
        };
        node.set_text_selection(TextSelection {
            anchor: place(start),
            focus: place(end),
        });
    }
    node.set_children((0..runs.len()).map(name).collect::<Vec<_>>());
}

/// A run with these letters.
pub fn spelt(part: &[&str]) -> Node {
    let mut told = Node::new(Is::TextRun);
    told.set_value(part.concat());
    let lengths = part.iter().map(|letter| byte(letter.len()));
    told.set_character_lengths(lengths.collect::<Vec<_>>());
    told.set_word_starts(words(part));
    told
}

/// The most letters of a run.
pub const RUN: usize = 255;

struct Run<'a> {
    part: &'a [&'a str],
    /// The next one stands on the same line.
    goes_on: bool,
}

/// What is known to be small enough.
fn byte(number: usize) -> u8 {
    u8::try_from(number).unwrap_or(u8::MAX)
}

/// Which letters begin a word.
fn words(line: &[&str]) -> Vec<u8> {
    let is_word = |at: usize| !line[at].chars().all(char::is_whitespace);
    let starts = (0..line.len()).filter(|at| is_word(*at) && (*at == 0 || !is_word(at - 1)));
    starts.map(byte).collect()
}

pub fn rect(place: Rectangle) -> Rect {
    let [x, y, width, height] = [place.x, place.y, place.width, place.height].map(f64::from);
    Rect {
        x0: x,
        y0: y,
        x1: x + width,
        y1: y + height,
    }
}
