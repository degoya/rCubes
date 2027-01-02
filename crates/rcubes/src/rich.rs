//! Text with formats that somebody writes: letters, paragraphs, lists, tables and pictures, with
//! steps to undo. It needs the feature `rich`, and `html` to read and to write HTML.

mod addresses;
mod block;
mod content;
pub mod doc;
pub mod edit;
pub(crate) mod graphemes;
#[cfg(feature = "html")]
mod html;
mod keys;
mod plain;
mod tools;
pub(crate) mod url;
pub(crate) mod view;
mod widget;

pub(crate) use widget::Stand;

pub use block::{Editor, Event, editor};
pub use content::{Action, Image, Link, Rich};
pub use tools::{TableWords, Words, select_column, table_tools, tools};
pub use view::{Line, Vertical};

#[cfg(all(test, feature = "html"))]
mod arbitrary;
#[cfg(all(test, feature = "html"))]
mod hostile_tests;
#[cfg(all(test, feature = "html"))]
mod told_tests;
#[cfg(all(test, feature = "html"))]
mod widget_tests;

#[cfg(feature = "html")]
/// Whether `text` begins with `prefix`, whatever the case.
pub(crate) fn starts_with_ci(text: &str, prefix: &str) -> bool {
    text.len() >= prefix.len()
        && text.as_bytes()[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes())
}
