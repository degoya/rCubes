//! Two versions of a text line by line, and what is different.
//!
//! [`Compared`] finds out which lines belong together. It takes a while for long texts, so a program
//! makes it once, away from the view, and keeps it. [`compare`] shows it as a list: only the rows in
//! sight are built, so a hundred thousand lines cost no more than a page.
//!
//! It needs the feature `compare`.

mod block;
mod model;
#[cfg(test)]
mod tests;

pub use block::{Compare, Words, compare};
pub use model::{Compared, Ending, Form, Ignore, Kind, Row, Side};
