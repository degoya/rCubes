//! Something to pick that the program or the system has: a font, a path.
//!
//! - [`font`] is a choice of fonts with a search, each written in itself, with a sample and a size.
//! - [`path`] is a text field for a path, with a button to look for it.
//!
//! The library reads no disk and opens no window of the system. The program says which fonts there
//! are and whether a path is good, and it answers the button.
//!
//! Call the functions with the name of the module, `pick::font(…)`. A colour is picked with
//! [`input::color_picker`](crate::input::color_picker()), a day with [`date`](crate::date).

mod font;
mod path;

pub use font::{Face, FontPicker, font};
pub use path::path;
