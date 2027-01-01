//! Where the keyboard is, and the ways that lead it on.
//!
//! iced gives the keyboard only to its text fields. Here every other control becomes a stop too:
//!
//! - [`Stop`] goes round a control. It draws the ring, takes the keys that Windows gives such a
//!   control, and says what it is (`access`).
//! - [`Window`] goes round the content of each window. It leads Tab, Shift+Tab and the letters.
//! - [`Area`] goes round a dialog. While it is there the focus stays inside; afterwards the focus is
//!   back where it was.
//! - [`Marked`] reads the letter out of a text such as `"&Save"`, [`Label`] draws it.
//!
//! The arrows go between the buttons of a [row](crate::layout::Buttons).
//!
//! A key that was used is captured, so `iced::event::listen` tells the program and it does not act
//! a second time. The ring lies 4 outside of the control: leave that much room in what clips.
//!
//! What lies in an overlay of iced, such as an open [popover](crate::float::Popover), is walked too,
//! after all that lies below it.

mod above;
mod area;
mod arrows;
mod caret;
mod cover;
mod guard;
mod held;
pub(crate) mod keypad;
mod label;
mod letters;
mod one;
mod stop;
#[cfg(test)]
mod tests;
mod walk;
mod wants;
mod window;

pub use area::Area;
pub(crate) use area::Edge;
pub(crate) use cover::{Cover, NoText, no_text};
pub(crate) use guard::PAUSE;
pub use label::Label;
pub(crate) use label::{mark, place};
#[cfg(test)]
pub(crate) use letters::HELD;
pub use letters::{Marked, assign};
pub(crate) use letters::{
    complete, held, is_for_letters, is_written, meant, pressed, small, writes,
};
pub(crate) use one::Ask;
pub use stop::Stop;
pub(crate) use stop::has_focus;
pub(crate) use stop::holds_focus;
pub(crate) use stop::{Focused, Live, Unfocus};
pub(crate) use walk::{HasKeys, Spot, follow, goes, lead};
pub(crate) use wants::{Held, Wants};
#[cfg(test)]
pub(crate) use window::name as name_of;
pub(crate) use window::tab;
pub use window::{Window, within};
// For a screen reader, which looks for the same things and leads to them in the same way.
#[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
pub(crate) use caret::of as caret_of;
#[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
pub(crate) use stop::presses;
#[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
pub(crate) use walk::{Slow, give, show};
#[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
pub(crate) use window::{above as over, everywhere};

/// The options before and after the chosen one, for the arrows of [`Stop::choice`]. When none is
/// chosen, the first comes next.
pub fn neighbours<'a, T: PartialEq>(
    options: &'a [T],
    chosen: Option<&T>,
) -> (Option<&'a T>, Option<&'a T>) {
    let at = chosen.and_then(|chosen| options.iter().position(|option| option == chosen));
    match at {
        Some(at) => (
            at.checked_sub(1).and_then(|before| options.get(before)),
            options.get(at + 1),
        ),
        None => (None, options.first()),
    }
}

/// The letters with which a ribbon takes Alt. A menu bar in the same window leaves it those, Alt alone and
/// F10.
#[cfg(feature = "ribbon")]
pub(crate) struct Owns(pub Vec<char>);

/// What a menu bar has to leave to a ribbon. The window says so with each key that begins with Alt.
#[derive(Debug, Clone, Default)]
pub(crate) struct Leaves(pub Option<Vec<char>>);

/// What a block that has letters after Alt has to know of the keys.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Alone {
    /// Alt went down and nothing else since. The window that takes a letter for one of its stops ends
    /// that, because the content does not hear of the letter.
    pub alt: bool,
    /// The keys belong to an [`Area`] that the block is not in. The window says so with each key that
    /// would show the letters.
    pub covered: bool,
}

/// Which control something is while the view is built anew: its id, else its label.
pub(crate) fn key(name: impl std::hash::Hash) -> u64 {
    use std::hash::{DefaultHasher, Hasher};
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    hasher.finish()
}
