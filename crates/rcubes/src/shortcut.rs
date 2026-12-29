//! Shortcuts: what they are, what they are called, and a field that records one.
//!
//! - [`Chord`] is a key with what is held down with it. The program stores it as a text such as
//!   `Ctrl+Shift+F` and finds its command with it.
//! - [`Chord::words`] and [`Chord::signs`] show it to a person: in the words of a language, or with
//!   the signs of a Mac.
//! - [`Shortcut`] is a field that shows a shortcut and records another one.
//! - [`Record`] does the recording alone, round anything else.
//!
//! The program knows which shortcuts are taken. It gets each chord, and either takes it and ends the
//! recording, or says in the field why not and goes on.

mod chord;
mod field;
mod record;
#[cfg(test)]
mod tests;

pub use chord::{Chord, NotAChord};
pub use field::Shortcut;
pub use record::Record;
pub(crate) use record::Recording;
