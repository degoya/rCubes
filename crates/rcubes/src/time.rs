//! A time of day, typed or chosen from a list.
//!
//! - [`field`] is a text field for a time, with a list of times behind a button.
//! - [`Offers`] says which times stand in that list, made by [`offers`].
//! - [`Times`] reads what was typed and writes a time, with 24 or 12 hours.
//! - [`Time`] is a time of day, from midnight to one minute before the next.
//!
//! The library knows no language, no region and no clock. The program says how a time is written.
//!
//! Call the functions with the name of the module, `time::field(…)`, because `input` has the same
//! names.

mod offers;
#[cfg(test)]
mod tests;
mod typed;

pub(crate) use offers::opens;
pub use offers::{Offers, offers};
pub use typed::Times;

use std::borrow::Cow;

use crate::focus::Marked;
use crate::input::{self, Field, Opening};

/// The minutes of a day.
const DAY: u32 = 24 * 60;

/// A time of day in minutes, from 0:00 to 23:59. It knows no day and no time zone. A program makes
/// one of its own type and back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time(u32);

impl Time {
    /// Midnight, at the begin of the day.
    pub const MIN: Self = Self(0);
    /// 23:59.
    pub const MAX: Self = Self(DAY - 1);

    /// `None` when there is no such time, such as 24:00.
    pub const fn new(hour: u32, minute: u32) -> Option<Self> {
        if hour < 24 && minute < 60 {
            Some(Self(hour * 60 + minute))
        } else {
            None
        }
    }

    /// The hour, 0 to 23.
    pub fn hour(self) -> u32 {
        self.0 / 60
    }

    /// The minute of the hour, 0 to 59.
    pub fn minute(self) -> u32 {
        self.0 % 60
    }

    /// The time so many minutes later, or earlier below 0. It goes round at midnight: an hour after
    /// 23:30 it is 0:30.
    #[must_use]
    pub fn plus_minutes(self, minutes: i32) -> Self {
        #[expect(clippy::cast_possible_wrap, reason = "a day has few minutes")]
        let day = DAY as i32;
        let by = minutes.rem_euclid(day).unsigned_abs();
        Self((self.0 + by) % DAY)
    }

    /// Whether it lies between two others, or is one of them. When `last` is before `first`, that is
    /// the time from `first` over midnight to `last`.
    pub fn is_between(self, first: Self, last: Self) -> bool {
        self.after(first) <= last.after(first)
    }

    /// How many minutes it is from another time to this one, over midnight when this is before it.
    fn after(self, first: Self) -> u32 {
        (self.0 + DAY - first.0) % DAY
    }
}

/// A [text field](crate::input::field) for a time, with a button that opens a list of times. F4 and
/// Alt with an arrow open it as well. The list has the keys until it closes: with a choice, Escape,
/// Tab, or a click beside it. Then the field has the focus again.
///
/// The program keeps the text, so what is half typed stays as it is. [`Times::read`] makes the time
/// of it, and the program gives its words to [`Field::error`] when it is none or not allowed. A
/// choice sends the text of the time like typing does. A program that has to tell the two apart
/// gives the list [`Offers::on_choose`], and gets the time by that instead.
///
/// The wheel changes nothing over the field, it scrolls the page, and over the list the list. Its
/// label is the name of the button and of the list.
pub fn field<'a, Message>(
    label: impl Into<Marked>,
    text: impl Into<Cow<'a, str>>,
    times: Times,
    offers: Offers<'a, Message>,
) -> Field<'a, Message> {
    let opening = Opening::Time(Box::new((times, offers)));
    input::opening_field(label.into(), text, opening)
}
