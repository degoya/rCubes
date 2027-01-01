//! Emojis or symbols to choose from, in groups and with a search.
//!
//! The library brings no signs: the program says which there are, with their names and groups. It keeps a
//! [`Picker`] while somebody chooses, and [`Picker::update`] says what came of an [`Event`]. [`Signs`] draws
//! it, in a page or in a [`Popover`](crate::float::Popover).
//!
//! ```
//! use rcubes::Element;
//! use rcubes::signs::{Event, Picker, Sign, Signs};
//!
//! struct App {
//!     text: String,
//!     picker: Picker,
//! }
//!
//! impl App {
//!     fn new() -> Self {
//!         let arrows = vec![
//!             Sign::new("→", "Arrow to the right").keywords("east next"),
//!             Sign::new("↑", "Arrow up").keywords("north"),
//!         ];
//!         let money = vec![Sign::new("€", "Euro"), Sign::new("£", "Pound")];
//!         let groups = vec![("Arrows".to_owned(), arrows), ("Money".to_owned(), money)];
//!         Self {
//!             text: String::new(),
//!             picker: Picker::new(groups).recent("Used last", ["€"]),
//!         }
//!     }
//!
//!     fn view(&self) -> Element<'_, Event> {
//!         Signs::new("Symbols", "Clear", &self.picker, |event| event)
//!             .placeholder("Search")
//!             .empty("Nothing found")
//!             .into()
//!     }
//!
//!     fn update(&mut self, event: Event) {
//!         if let Some(sign) = self.picker.update(event) {
//!             self.text.push_str(&sign);
//!         }
//!     }
//! }
//! ```

mod block;
mod picker;
#[cfg(test)]
mod tests;

pub use block::Signs;
pub use picker::{Event, Picker, Sign};
