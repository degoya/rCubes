//! What happens in sections.

use iced_core::Point;

use crate::list::Place;

/// A heading or a row, by the keys of the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Part<Section, Key> {
    /// The heading of a section.
    Heading(Section),
    /// A row in a section. The same key may be in several sections.
    Row(Section, Key),
}

/// What somebody did in [`Sections`](super::Sections).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Event<Section, Key> {
    /// The keyboard leads to a heading or a row.
    Go(Part<Section, Key>),
    /// A row was pressed, with the pointer or with Enter or Space.
    Open {
        /// The section that it is in.
        section: Section,
        /// The row.
        key: Key,
    },
    /// A section is to be opened or closed.
    Fold {
        /// The section.
        section: Section,
        /// Whether its rows are to be shown.
        open: bool,
    },
    /// A section goes to another place, see [`Sections::movable`](super::Sections::movable).
    /// [`Place::bring`] does it.
    Move {
        /// The section.
        section: Section,
        /// Before or behind which other one.
        place: Place<Section>,
    },
    /// A right click on a heading or a row, or the menu key. Nothing else happens.
    Menu {
        /// What the menu is about.
        part: Part<Section, Key>,
        /// Where it belongs, in the window.
        at: Point,
    },
}

impl<Section: Clone, Key: Clone> Event<Section, Key> {
    /// What it is about. The keyboard goes on from there: make it the cursor with
    /// [`Chosen::one`](crate::list::Chosen::one).
    pub fn part(&self) -> Part<Section, Key> {
        match self {
            Self::Go(part) | Self::Menu { part, .. } => part.clone(),
            Self::Open { section, key } => Part::Row(section.clone(), key.clone()),
            Self::Fold { section, .. } | Self::Move { section, .. } => {
                Part::Heading(section.clone())
            }
        }
    }
}
