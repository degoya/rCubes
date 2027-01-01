//! Rules that somebody puts together: conditions joined by "and" or "or", also in groups.
//!
//! The program gives the [`Field`]s with their comparisons and the kind of value that each takes. It keeps
//! the conditions as plain data, a [`Group`], and one [`State`] for what is chosen and typed. It saves and
//! judges them itself; [`Group::holds`] puts the answers for the single conditions together.
//!
//! What is still missing in a condition is said when somebody leaves it, or with [`State::check`], and not
//! before, as in a [form](crate::form).
//!
//! ```
//! use rcubes::Element;
//! use rcubes::input::{Numbers, Separators};
//! use rcubes::rules::{Compare, Event, Field, Group, Kind, Rule, Rules, State, Value, Words};
//!
//! struct Search {
//!     fields: Vec<Field>,
//!     rules: Group,
//!     state: State,
//!     words: Words,
//! }
//!
//! fn fields() -> Vec<Field> {
//!     let years = Numbers::new(Separators::ENGLISH).between(1900.0..=2100.0);
//!     vec![
//!         Field::new("artist", "Artist", Kind::Text, [
//!             Compare::new("is", "is"),
//!             Compare::new("missing", "is missing").without_value(),
//!         ]),
//!         Field::new("year", "Year", Kind::Number(years), [Compare::new("after", "is after")]),
//!     ]
//! }
//!
//! impl Search {
//!     fn view(&self) -> Element<'_, Event> {
//!         let words = self.words.clone();
//!         Rules::new("Search", words, &self.fields, &self.rules, &self.state, |event| event).into()
//!     }
//!
//!     fn update(&mut self, event: Event) {
//!         self.state.update(&mut self.rules, event);
//!     }
//! }
//!
//! fn fits(rules: &Group, artist: &str, year: f64) -> bool {
//!     rules.holds(|rule| match (rule.field.as_str(), rule.compare.as_str(), &rule.value) {
//!         ("artist", "is", Value::Text(name)) => name == artist,
//!         ("artist", "missing", _) => artist.is_empty(),
//!         ("year", "after", Value::Number(after)) => year > *after,
//!         _ => false,
//!     })
//! }
//!
//! let old = Rule::new("artist", "missing", Value::Nothing);
//! let new = Rule::new("year", "after", Value::Number(2000.0));
//! let rules = Group::any([old.into(), new.into()]);
//! assert!(fits(&rules, "", 1999.0) && fits(&rules, "Ada", 2001.0) && !fits(&rules, "Ada", 1999.0));
//! ```

mod block;
mod data;
mod fields;
mod state;
#[cfg(test)]
mod tests;
mod touched;

pub use block::{Rules, Words};
pub use data::{Group, Key, Node, Rule, Value};
pub use fields::{Compare, Field, Kind};
pub use state::{Event, State};
