//! Rows that stand in each other, such as folders, to open and to close.
//!
//! The program keeps what is open and gives the rows that are to be seen, each with its [`Level`];
//! [`open_rows`] finds them. All else is as in a [`List`]: only the rows in sight are built, and what is
//! chosen stays when rows come and go. Rows can be moved into each other, and a row that does not exist
//! yet can get its name in the tree.

mod draft;
mod spot;

use std::rc::Rc;

use iced_core::alignment::Vertical;
use iced_core::widget::Id;
use iced_core::{Font, Length, Padding, Theme, text};
use iced_widget::{Row, container, space};

use crate::Element;
use crate::icon::{Icon, icon};
use crate::list::{
    Chosen, Event, Heights, Keys, List, Nested, Rename, Scrolled, Side, Sight, Swipe,
};
use crate::look::{self, RowStatus, RowStyle};
use crate::theme::{Colors, Density, Role};

pub use draft::Draft;
pub use spot::Spot;
pub(crate) use spot::{Aim, Mark, Stand, Step, end_of};

/// Where a row of a tree stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Level {
    /// In how many others it is.
    pub depth: usize,
    /// Whether what is in it is shown. `None` when nothing is in it.
    pub open: Option<bool>,
}

/// The numbers of the rows that are to be seen, of `count` rows in their order, each followed by what
/// is in it: those in a closed one are left out.
pub fn open_rows(
    count: usize,
    depth: impl Fn(usize) -> usize,
    is_open: impl Fn(usize) -> bool,
) -> Vec<usize> {
    let mut closed = None;
    let is_seen = |row: &usize| {
        let depth = depth(*row);
        if closed.is_some_and(|closed| depth > closed) {
            return false;
        }
        closed = (!is_open(*row)).then_some(depth);
        true
    };
    (0..count).filter(is_seen).collect()
}

type Build<'a, Message, R> = Box<dyn Fn(usize) -> Element<'a, Message, R> + 'a>;

/// Rows with a sign that opens and closes them. See the [module](self).
///
/// Right opens the row of the cursor and then goes into it, Left closes it and then goes out of it. The
/// program does it when it hears of [`Event::Turn`]. When a row is closed that the cursor is in, the
/// cursor goes to that row first.
pub struct Tree<'a, Key, Message, Renderer = iced_widget::Renderer> {
    pub(crate) list: List<'a, Key, Message, Renderer>,
    level: Rc<dyn Fn(usize) -> Level + 'a>,
    sign: Option<Build<'a, Message, Renderer>>,
    shape: look::Tree,
    draft: Option<Draft<'a, Message, Renderer>>,
}

impl<'a, Key, Message, Renderer> Tree<'a, Key, Message, Renderer> {
    /// As [`List::new`], with the level of each row.
    pub fn new(
        label: impl Into<String>,
        keys: Keys<'a, Key>,
        chosen: &'a Chosen<Key>,
        level: impl Fn(usize) -> Level + 'a,
        name: impl Fn(usize) -> String + 'a,
        row: impl Fn(usize) -> Element<'a, Message, Renderer> + 'a,
    ) -> Self {
        Self {
            list: List::new(label, keys, chosen, name, row),
            level: Rc::new(level),
            sign: None,
            shape: look::Tree::default(),
            draft: None,
        }
    }

    fn with(
        mut self,
        change: impl FnOnce(List<'a, Key, Message, Renderer>) -> List<'a, Key, Message, Renderer>,
    ) -> Self {
        self.list = change(self.list);
        self
    }

    /// What is sent when somebody does something. Without it the tree only shows and scrolls.
    #[must_use]
    pub fn on_event(self, on_event: impl Fn(Event<Key>) -> Message + 'a) -> Self {
        self.with(|list| list.on_event(on_event))
    }

    /// As [`List::on_event_maybe`]: an event may also give no message.
    #[must_use]
    pub fn on_event_maybe(self, on_event: impl Fn(Event<Key>) -> Option<Message> + 'a) -> Self {
        self.with(|list| list.on_event_maybe(on_event))
    }

    /// As [`List::opens_with_keys`].
    #[must_use]
    pub fn opens_with_keys(self) -> Self {
        self.with(List::opens_with_keys)
    }

    /// As [`List::swipes`].
    #[must_use]
    pub fn swipes(self, swipe: impl Fn(usize, Side) -> Option<Swipe> + 'a) -> Self {
        self.with(|list| list.swipes(swipe))
    }

    /// As [`List::on_sight`].
    #[must_use]
    pub fn on_sight(self, on_sight: impl Fn(Sight) -> Message + 'a) -> Self {
        self.with(|list| list.on_sight(on_sight))
    }

    /// As [`List::on_scroll`].
    #[must_use]
    pub fn on_scroll(self, on_scroll: impl Fn(Scrolled) -> Message + 'a) -> Self {
        self.with(|list| list.on_scroll(on_scroll))
    }

    /// The tree stays where it is when the cursor goes out of sight, as [`List::stays`].
    #[must_use]
    pub fn stays(self) -> Self {
        self.with(List::stays)
    }

    /// As [`List::keeps_choice`]: a right click chooses nothing.
    #[must_use]
    pub fn keeps_choice(self) -> Self {
        self.with(List::keeps_choice)
    }

    /// As [`List::tells_beside`].
    #[must_use]
    pub fn tells_beside(self) -> Self {
        self.with(List::tells_beside)
    }

    /// The rows can be dragged to another place, with the pointer or with a finger that stays on one
    /// first: into another row, and before or behind it. All chosen ones go together, each with what is in
    /// it. Below the last row they go to the end of the outermost level. Alt with an arrow moves them, too.
    ///
    /// `may` says whether these rows may go to this [`Spot`]. It is asked for every picture while something
    /// is dragged, so it should not look through everything. Say no to a parent that can hold nothing, or
    /// any row could go into any other one. A row is never offered itself or what is in it.
    ///
    /// The program moves them when it hears of [`Event::Nest`], for example with [`Spot::bring`]. A closed
    /// row on which the hand rests is asked to open with [`Event::Turn`].
    #[must_use]
    pub fn sortable(mut self, may: impl Fn(&[Key], &Spot<Key>) -> bool + 'a) -> Self {
        let moves = &mut self.list.moves;
        moves.sorts = true;
        let words = moves.nested.take().and_then(|nested| nested.words);
        let may = Rc::new(may);
        moves.nested = Some(Nested { may, words });
        self
    }

    /// The words at the pointer while rows are dragged, from the rows and the spot where they would go: that
    /// this one goes into that one. Without it they are the name of the row, and how many more there are.
    /// Call it after [`sortable`](Self::sortable), it does nothing without that.
    #[must_use]
    pub fn drag_words(mut self, words: impl Fn(&[Key], &Spot<Key>) -> String + 'a) -> Self {
        if let Some(nested) = &mut self.list.moves.nested {
            nested.words = Some(Rc::new(words));
        }
        self
    }

    /// A row that does not exist yet, with a field for its name, as long as the program gives it.
    #[must_use]
    pub fn draft(mut self, draft: Option<Draft<'a, Message, Renderer>>) -> Self {
        self.draft = draft;
        self
    }

    /// How high the rows are, else as the density or the look has them. As [`List::heights`].
    #[must_use]
    pub fn heights(self, heights: impl Into<Heights<'a>>) -> Self {
        self.with(|list| list.heights(heights))
    }

    /// How far a click stays away from the edges of single rows, as [`List::row_edge`]. The sign that opens
    /// and closes a row still takes one there.
    #[must_use]
    pub fn row_edge(self, edge: impl Fn(usize) -> Padding + 'a) -> Self {
        self.with(|list| list.row_edge(edge))
    }

    /// What stands there while there are no rows.
    #[must_use]
    pub fn empty(self, content: impl Into<Element<'a, Message, Renderer>>) -> Self {
        self.with(|list| list.empty(content))
    }

    /// Another sign before a row than an arrow: that it is loading, or could not be read. A press on it
    /// still opens or closes the row, if its [`Level::open`] says that something is in it.
    #[must_use]
    pub fn sign(mut self, sign: impl Fn(usize) -> Element<'a, Message, Renderer> + 'a) -> Self {
        self.sign = Some(Box::new(sign));
        self
    }

    /// A field where the name of one row stands, as [`List::rename`]. It begins behind the arrow.
    #[must_use]
    pub fn rename(self, rename: Option<Rename<'a, Key, Message>>) -> Self
    where
        Message: Clone + 'a,
        Renderer: text::Renderer<Font = Font> + 'a,
    {
        self.with(|list| list.rename(rename))
    }

    /// Two slow clicks send [`Event::Rename`], as [`List::slow_clicks`].
    #[must_use]
    pub fn slow_clicks(self) -> Self {
        self.with(List::slow_clicks)
    }

    /// Only one row can be chosen.
    #[must_use]
    pub fn single(self) -> Self {
        self.with(List::single)
    }

    /// As [`List::shows`].
    #[must_use]
    pub(crate) fn shows(self, number: Option<u64>) -> Self {
        self.with(|list| list.shows(number))
    }

    /// As [`List::id`].
    #[must_use]
    pub fn id(self, id: impl Into<Id>) -> Self {
        self.with(|list| list.id(id))
    }

    /// How wide it is, else all there is.
    #[must_use]
    pub fn width(self, width: impl Into<Length>) -> Self {
        self.with(|list| list.width(width))
    }

    /// How high it is, as [`List::height`].
    #[must_use]
    pub fn height(self, height: impl Into<Length>) -> Self {
        self.with(|list| list.height(height))
    }

    /// How high the rows are.
    #[must_use]
    pub fn density(self, density: Density) -> Self {
        self.with(|list| list.density(density))
    }

    /// The rows look and behave as the program says.
    #[must_use]
    pub fn look(self, look: look::List) -> Self {
        self.with(|list| list.look(look))
    }

    /// Where the signs and the content stand.
    #[must_use]
    pub fn shape(mut self, shape: look::Tree) -> Self {
        self.shape = shape;
        self
    }

    /// As [`List::row_style`].
    #[must_use]
    pub fn row_style(self, style: impl Fn(usize, RowStatus, RowStyle) -> RowStyle + 'a) -> Self {
        self.with(|list| list.row_style(style))
    }
}

/// The arrow of a row with something in it.
fn arrow<'a, Message: 'a, R>(open: Option<bool>) -> Element<'a, Message, R>
where
    R: text::Renderer<Font = Font> + 'a,
{
    let Some(open) = open else {
        return space().into();
    };
    let sign = icon(if open { Icon::Expand } else { Icon::Unfold }, 12);
    let muted = |theme: &Theme| Some(Colors::of(theme).get(Role::TextMuted).into());
    sign.style(move |theme| iced_widget::text::Style {
        color: muted(theme),
    })
    .into()
}

/// The content of a row behind its sign.
pub(crate) fn behind<'a, Message: 'a, R>(
    shape: look::Tree,
    level: Level,
    sign: Option<Element<'a, Message, R>>,
    content: Element<'a, Message, R>,
) -> Row<'a, Message, Theme, R>
where
    R: text::Renderer<Font = Font> + 'a,
{
    let sign = sign.unwrap_or_else(|| arrow(level.open));
    let parts: [Element<'a, Message, R>; 4] = [
        space().width(shape.places(level.depth).0).into(),
        container(sign).center_x(shape.sign).into(),
        space().width(shape.gap).into(),
        content,
    ];
    Row::with_children(parts)
        .width(Length::Fill)
        .align_y(Vertical::Center)
}

impl<'a, Key, Message, R> From<Tree<'a, Key, Message, R>> for Element<'a, Message, R>
where
    Key: Ord + Clone + 'static,
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(tree: Tree<'a, Key, Message, R>) -> Self {
        let Tree {
            mut list,
            level,
            sign,
            shape,
            draft,
        } = tree;
        list.tree = Some((shape, Rc::clone(&level)));
        let row = std::mem::replace(&mut list.row, Box::new(|_| space().into()));
        list.row = Box::new(move |at| {
            let sign = sign.as_ref().map(|sign| sign(at));
            behind(shape, level(at), sign, row(at)).into()
        });
        if let Some(draft) = draft {
            let (at, draft) = draft.drafted(shape);
            list = list.insert(at, draft);
        }
        list.into()
    }
}

#[cfg(test)]
mod tests;
