//! Names and values that somebody adds to: the heads of a request, variables, what a program has stored.
//!
//! Below the last pair is an empty row, and what is typed there becomes a new one. Pairs are switched off
//! with a tick, moved and removed, and several come from the clipboard at once. The program keeps the pairs,
//! and one [`State`] for the cursor and what is being typed. That turns each [`Event`] into a [`Change`] for
//! the program, or into nothing.
//!
//! What a name may be the program says: [`State::refuse`] puts a text back into its field and says why, and
//! [`Pair::wrong`] marks one that is there.

mod block;
mod keys;
mod state;
#[cfg(test)]
mod tests;

pub use block::{Pair, Pairs, Words};
pub use state::{Change, Event, New, Of, State};
