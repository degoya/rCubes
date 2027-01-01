//! Long lists. Only the rows in sight are built, so that a hundred thousand are as quick as ten.
//!
//! The program keeps the rows and what is [`Chosen`], and does the [`Event`]s that a [`List`] tells.
//! Rows are known by their keys and not by their numbers: when others come or go above, the list stays
//! where it is, and so does what is chosen.
//!
//! ```
//! use iced_widget::text;
//! use rcubes::Element;
//! use rcubes::list::{Arrows, Chosen, Event, Keys, List};
//!
//! struct Songs {
//!     names: Vec<String>,
//!     chosen: Chosen<usize>,
//! }
//!
//! impl Songs {
//!     fn keys(&self) -> Keys<'_, usize> {
//!         // A program with ids takes those: they stay when the songs are sorted.
//!         Keys::new(self.names.len(), |row| row)
//!     }
//!
//!     fn view(&self) -> Element<'_, Event<usize>> {
//!         List::new("Songs", self.keys(), &self.chosen, |row| self.names[row].clone(), |row| {
//!             text(&self.names[row]).into()
//!         })
//!         .on_event(|event| event)
//!         .into()
//!     }
//!
//!     fn update(&mut self, event: Event<usize>) {
//!         let mut chosen = std::mem::take(&mut self.chosen);
//!         chosen.follow(&event, Arrows::Choose, &self.keys());
//!         self.chosen = chosen;
//!     }
//! }
//! ```

mod across;
mod bar;
mod block;
mod cells;
mod chosen;
mod draft;
mod event;
mod goal;
mod hand;
mod keys;
mod lines;
mod place;
mod plan;
mod rename;
mod sort;
mod swipe;
#[cfg(test)]
mod tests;
mod top;
mod wheel;
mod widget;

pub(crate) use across::Across;
pub(crate) use bar::{Extent, Hit};
pub use block::List;
pub(crate) use block::{Pressed, Restyle, Tiled};
pub(crate) use cells::{CellMode, Did};
pub use chosen::{Arrows, Chosen, Keys};
pub(crate) use draft::Drafted;
pub use event::{Event, Scrolled, Sight};
pub(crate) use goal::{Aim, edge, is_paste};
pub use goal::{Goal, goal};
pub(crate) use lines::Lines;
pub use place::Place;
pub use plan::{Group, Heights, count_tall};
pub(crate) use rename::{Celled, Next, Renamed};
pub use rename::{Naming, Rename, stem};
pub use sort::Hand;
pub(crate) use sort::{Moves, Nested, REST, SLIP};
pub use swipe::{Side, Swipe};
pub use top::Room;
pub(crate) use top::{Top, Ways};
pub(crate) use wheel::{NOTCH, Wheel};
