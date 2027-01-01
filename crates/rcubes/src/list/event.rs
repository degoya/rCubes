//! What happens in a list.

use std::ops::Range;

use iced_core::Point;

use super::{Arrows, Chosen, Hand, Keys, Place, Side};
use crate::tree::Spot;

/// What somebody did in a list. [`Chosen::follow`] does what Windows does with the first four; a
/// program with ways of its own looks at them itself.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Event<Key> {
    /// A click on a row, or a finger that tapped it.
    Click {
        /// The row.
        key: Key,
        /// Ctrl is held, or the command key of a Mac.
        ctrl: bool,
        /// Shift is held.
        shift: bool,
    },
    /// The keyboard leads to a row.
    Go {
        /// The row.
        key: Key,
        /// Only the cursor goes there.
        ctrl: bool,
        /// The rows from the anchor to it are to be chosen.
        shift: bool,
    },
    /// The row of the cursor is to be chosen, or no longer.
    Toggle(Key),
    /// All rows are to be chosen.
    All,
    /// A double click on a row, or Enter.
    Open(Key),
    /// The same while Ctrl or Shift is held, and only for a list that
    /// [asks for it](super::List::opens_with_keys). Else [`Open`](Self::Open) comes.
    OpenWith {
        /// The row.
        key: Key,
        /// Ctrl is held, or the command key of a Mac.
        ctrl: bool,
        /// Shift is held.
        shift: bool,
    },
    /// A finger swiped a row far enough to a side and was lifted, see
    /// [`List::swipes`](super::List::swipes).
    Swiped {
        /// The row.
        key: Key,
        /// Where the finger went.
        side: Side,
    },
    /// A right click on a row or the menu key. The row is chosen by then.
    Menu {
        /// The row.
        key: Key,
        /// Where the menu belongs, in the window.
        at: Point,
    },
    /// Two slow clicks on a row: it is to get another name, see
    /// [`List::slow_clicks`](super::List::slow_clicks).
    Rename(Key),
    /// The row of a [tree](crate::tree) is to be opened, or closed.
    Turn {
        /// The row.
        key: Key,
        /// Whether what is in it is to be shown.
        open: bool,
    },
    /// The heading of the group of this number was clicked, to fold it or to open it.
    Fold(usize),
    /// Rows go to another place in this list, see [`List::sortable`](super::List::sortable).
    /// [`Place::bring`] does it. Never sent when nothing would change.
    Move {
        /// The rows in their order.
        keys: Vec<Key>,
        /// Where they go.
        place: Place<Key>,
    },
    /// Rows of a [tree](crate::tree) go to another place in it, see
    /// [`Tree::sortable`](crate::tree::Tree::sortable). [`Spot::bring`] does it. Never sent when nothing
    /// would change.
    Nest {
        /// The rows in their order. What is in them goes along and is not named.
        keys: Vec<Key>,
        /// Where they go.
        spot: Spot<Key>,
    },
    /// Rows are in the hand now, see [`List::gives`](super::List::gives).
    Take {
        /// The rows in their order.
        keys: Vec<Key>,
        /// What the lists get to know of them.
        hand: Hand,
    },
    /// What is in the hand comes to this place, see [`List::takes`](super::List::takes).
    Put(Place<Key>),
    /// A click where no row is, see [`List::tells_beside`](super::List::tells_beside).
    Beside {
        /// Where it was, in the window.
        at: Point,
        /// It was a right click.
        right: bool,
    },
    /// What was in the hand goes nowhere. Each list that hears of it says so, it may come twice.
    LetGo,
}

/// Where a list is scrolled to, in dots.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Scrolled {
    /// How far. An operation of iced that scrolls takes the same.
    pub offset: f32,
    /// How high the part in sight is.
    pub height: f32,
    /// How high all of it is.
    pub total: f32,
}

/// What a list has built: the rows in sight and a few above and below them.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Sight {
    /// The rows, by their numbers.
    pub rows: Range<usize>,
    /// How many [tiles](crate::tiles) stand beside each other, 1 in a list.
    pub columns: usize,
}

impl<Key: Ord + Clone> Chosen<Key> {
    /// Does what an event of the list asks for, where it is about the choice.
    pub fn follow(&mut self, event: &Event<Key>, arrows: Arrows, keys: &Keys<'_, Key>) {
        match event.clone() {
            Event::Click { key, ctrl, shift } => self.click(key, (ctrl, shift), keys),
            Event::Go { key, shift, ctrl } if shift => self.extend_to(key, ctrl, keys),
            Event::Go {
                key, ctrl: true, ..
            } => self.look_at(key),
            Event::Go { key, .. } => self.go_to(key, arrows),
            Event::Toggle(key) => self.toggle(key),
            Event::All => self.all(keys),
            Event::Open(_)
            | Event::OpenWith { .. }
            | Event::Swiped { .. }
            | Event::Menu { .. }
            | Event::Rename(_)
            | Event::Turn { .. }
            | Event::Fold(_)
            | Event::Move { .. }
            | Event::Nest { .. }
            | Event::Take { .. }
            | Event::Put(_)
            | Event::Beside { .. }
            | Event::LetGo => {}
        }
    }
}
