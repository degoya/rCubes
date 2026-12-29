//! Sections with headings that fold: the places of a side bar, or facts about something.
//!
//! The program keeps the sections in their order, which are open, and where the keyboard is. It does the
//! [`Event`]s that [`Sections`] tell. A section without rows is not shown, and is back at its place when it
//! has some.
//!
//! ```
//! use rcubes::Element;
//! use rcubes::list::Chosen;
//! use rcubes::sections::{Event, Part, Row, Section, Sections};
//!
//! struct Bar {
//!     /// Title, and whether it is open. The titles are the keys here.
//!     sections: Vec<(&'static str, bool)>,
//!     cursor: Chosen<Part<&'static str, u32>>,
//! }
//!
//! impl Bar {
//!     fn view(&self) -> Element<'_, Event<&'static str, u32>> {
//!         let sections = self.sections.iter().map(|(title, open)| {
//!             let rows = vec![Row::new(1, "Music"), Row::new(2, "Pictures").current(true)];
//!             Section::new(*title, *title, rows).open(*open)
//!         });
//!         Sections::new("Places", sections, &self.cursor)
//!             .movable()
//!             .on_event(|event| event)
//!             .into()
//!     }
//!
//!     fn update(&mut self, event: Event<&'static str, u32>) {
//!         self.cursor = Chosen::one(event.part());
//!         match event {
//!             Event::Fold { section, open } => {
//!                 for one in &mut self.sections {
//!                     if one.0 == section {
//!                         one.1 = open;
//!                     }
//!                 }
//!             }
//!             Event::Move { section, place } => {
//!                 place.bring(&mut self.sections, &[section], |one| one.0);
//!             }
//!             _ => {}
//!         }
//!     }
//! }
//! ```

mod block;
mod event;
mod row;
#[cfg(test)]
mod tests;

pub use block::{Section, Sections};
pub use event::{Event, Part};
pub use row::Row;
