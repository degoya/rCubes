//! A day, chosen in a month or typed.
//!
//! - [`month`] shows a month to choose a day in.
//! - [`field`] is a text field for a day, with that month behind a button.
//! - [`span`] is the same for a first and a last day, and [`Month::span`] a month to choose both in.
//! - [`Dates`] reads what was typed and writes a day, in the order of a region.
//! - [`Day`] is a day of the calendar, and all that the library needs to know about dates.
//!
//! The library knows no language, no region and no clock. The program says which day is today, how
//! a day is written and with which weekday a week begins, and gives the names as [`Words`].
//!
//! Call the functions with the name of the module, `date::field(…)`, because `input` has the same
//! names.

mod day;
mod grid;
mod month;
mod span;
#[cfg(test)]
mod span_tests;
#[cfg(test)]
pub(crate) mod tests;
mod typed;

pub use day::{Day, WeekRule, Weekday};
pub(crate) use month::opens;
pub use month::{Month, Words, month};
pub use span::{SpanError, SpanField, span};
pub use typed::Dates;

use std::borrow::Cow;

use crate::focus::Marked;
use crate::input::{self, Field, Opening};

/// A [text field](crate::input::field) for a day, with a button that opens a [`month`] to choose it in.
/// F4 and Alt with an arrow open it as well. The month has the keys until it closes: with a choice,
/// Escape, Tab, or a click beside it. Then the field has the focus again.
///
/// The program keeps the text, so what is half typed stays as it is. [`Dates::read`] makes the day
/// of it, and the program gives its words to [`Field::error`] when it is none or not allowed. A
/// choice sends the text of the day like typing does. A program that has to tell the two apart gives
/// the month [`Month::on_choose`], and gets the day by that instead.
///
/// The chosen day of the month is the one in the text, else the one that the program gave to
/// [`month`], and there it begins. Without both it begins at [`Month::at`], else at today. What is not typed, such as the year, is that of the same day. Its
/// label is the name of the button and of what opens.
pub fn field<'a, Message>(
    label: impl Into<Marked>,
    text: impl Into<Cow<'a, str>>,
    dates: Dates,
    month: Month<'a, Message>,
) -> Field<'a, Message> {
    let opening = Opening::Day(Box::new((dates, month)));
    input::opening_field(label.into(), text, opening)
}
