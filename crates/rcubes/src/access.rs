//! What a control is, for whoever cannot see it: its role, its label and its state.
//!
//! Every [`focus::Stop`](crate::focus::Stop) and [`focus::Area`](crate::focus::Area) reports it.
//! [`tree`] collects the reports of a window, today for tests, later for a screen reader.

use std::any::Any;

use iced_core::widget::operation::{Outcome, Scrollable};
use iced_core::widget::{Id, Operation};
use iced_core::{Rectangle, Vector};

/// What kind of control it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Role {
    /// Does something when it is pressed.
    Button,
    /// Leads somewhere and changes nothing.
    Link,
    /// Controls that belong together, with a name.
    Group,
    /// On or off, one of its own.
    Checkbox,
    /// One of several, of which one is chosen.
    Radio,
    /// On or off, at once.
    Switch,
    /// A value on a line.
    Slider,
    /// Takes text.
    Field,
    /// Shows the chosen one of a list.
    Select,
    /// The entries that a button or a right click brings.
    Menu,
    /// The titles of all menus of a window.
    MenuBar,
    /// An entry of a menu, or a title of a menu bar.
    MenuItem,
    /// The rows of a list or the entries of a select.
    List,
    /// An entry of such a list, or an item of a list in a text.
    ListItem,
    /// A named part of a window, such as a column beside its main part.
    Region,
    /// Moves the border between two parts.
    Splitter,
    /// The tabs of a row.
    Tabs,
    /// Shows one page of several.
    Tab,
    /// The steps from the root to what is open.
    Path,
    /// The steps of a task, one after the other.
    Steps,
    /// One of these steps.
    Step,
    /// A row of a list or a table.
    Row,
    /// The title of a column of a table.
    Column,
    /// Cells beside and below each other, such as the days of a month.
    Grid,
    /// One of these cells.
    GridCell,
    /// Names what follows it.
    Heading,
    /// Asks something and keeps the focus until it is answered.
    Dialog,
    /// Says something and is not there to be used: a message, a count.
    Status,
    /// How far something is.
    Progress,
    /// Words that explain what the pointer or the focus is on.
    Tooltip,
    /// A picture. The label says what is on it, if somebody wrote that down.
    Image,
    /// A paragraph of a text. Its parts follow it.
    Paragraph,
    /// Words of a paragraph in one line that all look the same.
    Text,
    /// A line between two parts of a text.
    Separator,
}

/// How words look, where that means something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
#[expect(clippy::struct_excessive_bools, reason = "independent switches")]
pub struct Looks {
    /// Bold letters.
    pub bold: bool,
    /// Slanted letters.
    pub italic: bool,
    /// A line under them.
    pub underline: bool,
    /// A line through them.
    pub strike: bool,
    /// Smaller and above the line.
    pub superscript: bool,
    /// Smaller and below the line.
    pub subscript: bool,
}

/// How it is now. `None` is for what the control cannot be.
///
/// It may grow, so a program begins with the default and sets what it knows:
///
/// ```
/// let mut state = rcubes::access::State::default();
/// state.checked = Some(true);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct State {
    /// On, or chosen.
    pub checked: Option<bool>,
    /// Neither on nor off, because only a part of what it stands for is on.
    pub mixed: bool,
    /// Whether what belongs to it is open.
    pub expanded: Option<bool>,
    /// It cannot be used now.
    pub disabled: bool,
    /// What it holds is wrong. The description says why.
    pub invalid: bool,
    /// What it holds, in words. Of a link or a picture in a text it is the address it leads to, of an
    /// item of a list its number or its dot.
    pub value: Option<String>,
    /// It takes several lines, so Enter begins a new one.
    pub multiline: bool,
    /// The keys that do the same, in words.
    pub keys: Option<String>,
    /// The keys that lead to it one after the other, in words, such as the letters of a ribbon.
    pub letters: Option<String>,
    /// Which of how many it is, counted from 1, also of those that are not built.
    pub position: Option<(usize, usize)>,
    /// How deep it is in a tree or in a list of a text, or which heading it is, counted from 1.
    pub level: Option<usize>,
    /// The rows are sorted by this column, from small to large or the other way round.
    pub ascending: Option<bool>,
    /// How many quotes it stands in, in a text.
    pub quoted: usize,
    /// How its words look, in a text.
    pub looks: Looks,
}

/// All there is to say about a control. It may grow, so a program begins with [`new`](Self::new).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Info {
    /// What it is.
    pub role: Role,
    /// Its name, in the language of the program.
    pub label: String,
    /// More words, where the name is not enough.
    pub description: Option<String>,
    /// How it is.
    pub state: State,
}

impl Info {
    /// A control with this label, and nothing else to say.
    pub fn new(role: Role, label: impl Into<String>) -> Self {
        Self {
            role,
            label: label.into(),
            description: None,
            state: State::default(),
        }
    }
}

/// A control as [`tree`] found it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Node {
    /// What it says about itself.
    pub info: Info,
    /// Its id, when it has one.
    pub id: Option<Id>,
    /// Its place in the window, also when it is scrolled out of sight.
    pub bounds: Rectangle,
    /// Whether the keys go to it.
    pub focused: bool,
    /// It is inside the control that is reported next.
    inside: bool,
}

impl Node {
    /// Whether it is a part of a text. The field around it is reported after it.
    pub(crate) fn is_inside(&self) -> bool {
        self.inside
    }
}

/// Tells an operation about a control. A widget that is no stop calls it in its `operate`.
pub fn report(
    operation: &mut dyn Operation,
    id: Option<&Id>,
    bounds: Rectangle,
    info: &Info,
    focused: bool,
) {
    let mut node = Node {
        info: info.clone(),
        id: id.cloned(),
        bounds,
        focused,
        inside: false,
    };
    operation.custom(id, bounds, &mut node);
}

/// Asks an operation whether it wants to hear what is inside a text.
#[cfg(feature = "rich")]
struct Asks(bool);

/// Whether an operation wants to hear what is inside a text. Only [`tree`] does: a long text is much
/// to tell, and most operations look for something else.
#[cfg(feature = "rich")]
pub(crate) fn hears_text(operation: &mut dyn Operation, bounds: Rectangle) -> bool {
    let mut asks = Asks(false);
    operation.custom(None, bounds, &mut asks);
    asks.0
}

/// Tells of a part of a text. A field reports itself after its content, and [`tree`] puts the parts
/// behind it.
#[cfg(feature = "rich")]
pub(crate) fn report_inside(
    operation: &mut dyn Operation,
    bounds: Rectangle,
    info: Info,
    focused: bool,
) {
    let mut node = Node {
        info,
        id: None,
        bounds,
        focused,
        inside: true,
    };
    operation.custom(None, bounds, &mut node);
}

/// Collects all controls in the order of the view. What is inside a control follows it, such as the
/// rows of a list, or the paragraphs of a text with formats and their parts.
pub fn tree() -> impl Operation<Vec<Node>> {
    Tree::default()
}

#[derive(Default)]
struct Tree {
    nodes: Vec<Node>,
    /// What is inside the control that comes next.
    parts: Vec<Node>,
    /// How far the content is scrolled. The view reports places without that.
    moved: Vector,
    /// The same for the scrollable whose content comes next.
    next: Option<Vector>,
}

impl Operation<Vec<Node>> for Tree {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation<Vec<Node>>)) {
        let moved = self.moved;
        self.moved = moved + self.next.take().unwrap_or(Vector::ZERO);
        visit(self);
        self.moved = moved;
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        _: Rectangle,
        _: Rectangle,
        moved: Vector,
        _: &mut dyn Scrollable,
    ) {
        self.next = Some(moved);
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        #[cfg(feature = "rich")]
        if let Some(asks) = state.downcast_mut::<Asks>() {
            asks.0 = true;
            return;
        }
        if let Some(node) = state.downcast_ref::<Node>() {
            let mut node = node.clone();
            node.bounds = node.bounds - self.moved;
            if node.inside {
                self.parts.push(node);
            } else {
                self.nodes.push(node);
                self.nodes.append(&mut self.parts);
            }
        }
    }

    fn finish(&self) -> Outcome<Vec<Node>> {
        Outcome::Some(self.nodes.clone())
    }
}
