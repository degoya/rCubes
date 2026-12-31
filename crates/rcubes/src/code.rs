//! Source code and other plain text to write, with the numbers of the lines and with colours.
//!
//! [`Code`] is the text with its caret and with the steps to undo. The program keeps it, and [`editor`]
//! shows it.
//!
//! It needs the feature `code`.

mod block;
#[cfg(test)]
mod tests;
mod text;
mod widget;
#[cfg(test)]
mod widget_tests;

pub use block::{Editor, editor};
pub use text::{Action, Code, Indent, Motion, Place};
