//! The themes of a program: a list of them, and an editor for those of its own.
//!
//! The program keeps the themes as [`Known`], saves them, and reads and writes the files. It says in a [`Kit`]
//! which colours it has. The block keeps what is open in a [`State`], and [`State::update`] says what the
//! program has to do. While somebody edits, [`State::preview`] has the theme as it is at that moment, and a
//! program that draws itself with it shows each change at once.

mod block;
mod state;
#[cfg(test)]
mod tests;

pub use block::{Themes, Words};
pub use state::{Event, Group, Kit, Known, Outcome, State};
