//! What somebody does on the page.

use std::sync::Arc;

use crate::list;

use super::state::Row;

/// Something was done in an [`Arranger`](super::Arranger). It goes into [`State::update`](super::State::update).
#[derive(Debug, Clone)]
pub struct Event(pub(super) Act);

/// Which of the three lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Which {
    Rows,
    /// The commands of the chosen group.
    Commands,
    Quick,
}

/// The names of the commands that can be added now. The arrangement does not know those that are off.
pub(super) type Usable = Arc<[String]>;

#[derive(Debug, Clone)]
pub(super) enum Act {
    Row(list::Event<Row>),
    /// Alt and a key move the chosen row up, or down, one place or as far as it goes.
    Shift {
        up: bool,
        to_edge: bool,
    },
    Command(Which, list::Event<String>),
    Show(bool),
    /// One place up, or down.
    Step(Which, bool),
    NewTab,
    NewGroup,
    /// With the name that the program has for it, if it is one of the program.
    Rename(String),
    Typed(String),
    Save(Usable),
    /// The name or the question goes away.
    Cancel,
    AskRemove,
    AskReset,
    /// What was asked is done.
    Yes,
    /// A command to add is chosen.
    Pick(Which, String),
    Add(Which, Usable),
    Take(Which, Usable),
    QuickShown(bool),
    QuickBelow(bool),
}
