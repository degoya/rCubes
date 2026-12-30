//! What a thing is like: names at the left, values at the right, in groups that fold.
//!
//! A value is a text, a number, a tick, one of several or a colour. The program keeps the properties, and one
//! [`State`] for the cursor and what is being typed. That turns each [`Event`] into a [`Change`] for the
//! program, or into nothing.
//!
//! ```
//! use rcubes::Element;
//! use rcubes::properties::{Change, Event, Group, Properties, Property, State, Value, Words};
//!
//! struct Shape {
//!     name: String,
//!     is_filled: bool,
//!     state: State<&'static str>,
//!     words: Words,
//! }
//!
//! impl Shape {
//!     fn view(&self) -> Element<'_, Event<&'static str>> {
//!         let name = Property::new("name", "Name", Value::Text(self.name.clone()));
//!         let filled = Property::new("filled", "Filled", Value::Tick(self.is_filled))
//!             .changed(!self.is_filled)
//!             .help("Without it only the edge is drawn.");
//!         let groups = [Group::new("look", "Look", [name, filled])];
//!         Properties::new("Shape", self.words.clone(), groups, &self.state, |event| event).into()
//!     }
//!
//!     fn update(&mut self, event: Event<&'static str>) {
//!         match self.state.update(event) {
//!             Some(Change::Set(values)) => {
//!                 for (key, value) in values {
//!                     match (key, value) {
//!                         ("name", Value::Text(name)) => self.name = name,
//!                         ("filled", Value::Tick(is_filled)) => self.is_filled = is_filled,
//!                         _ => {}
//!                     }
//!                 }
//!             }
//!             Some(Change::Reset("filled")) => self.is_filled = true,
//!             _ => {}
//!         }
//!     }
//! }
//! ```

mod block;
mod state;
#[cfg(test)]
mod tests;
mod value;

pub use block::{Group, Properties, Property, Words};
pub use state::{Change, Event, State};
pub use value::Value;
