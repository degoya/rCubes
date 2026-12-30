//! A span of days, typed in two fields or chosen in a month.

use std::rc::Rc;

use iced_core::text::Renderer;
use iced_core::widget::Id;
use iced_core::{Font, Length, Point, Size};
use iced_widget::Column;

use super::month::Spanning;
use super::{Dates, Day, Month, field};
use crate::Element;
use crate::focus::Marked;
use crate::input::problem;
use crate::layout::{Lay, Placed};
use crate::look;
use crate::text::{Cut, Size as Step, muted, shortened};
use crate::theme::{Density, space};

/// So wide a field is at least, before the second one goes below the first.
const LEAST: f32 = 132.0;

/// Why two texts are no span of days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanError {
    /// The first text is no day.
    First,
    /// The second text is no day.
    Last,
    /// The last day is before the first one.
    Backwards,
}

impl Dates {
    /// The first and the last day that were typed, each read as [`read`](Self::read) does. An empty
    /// text is an open end.
    pub fn span(&self, texts: [&str; 2], near: Day) -> Result<[Option<Day>; 2], SpanError> {
        span_of(texts, |text| self.read(text, near))
    }
}

fn span_of(
    [first, last]: [&str; 2],
    read: impl Fn(&str) -> Option<Day>,
) -> Result<[Option<Day>; 2], SpanError> {
    let read = |text: &str, error| match text.trim() {
        "" => Ok(None),
        text => read(text).map(Some).ok_or(error),
    };
    let days = [read(first, SpanError::First)?, read(last, SpanError::Last)?];
    match days {
        [Some(first), Some(last)] if last < first => Err(SpanError::Backwards),
        days => Ok(days),
    }
}

/// Two fields for a span of days, made by [`span`].
pub struct SpanField<'a, Message> {
    names: [Marked; 2],
    texts: [&'a str; 2],
    dates: Dates,
    month: Box<dyn Fn() -> Month<'a, Message> + 'a>,
    on_input: Option<Rc<dyn Fn([String; 2]) -> Message + 'a>>,
    placeholders: [&'a str; 2],
    help: Option<String>,
    error: Option<String>,
    ids: Option<[Id; 2]>,
    density: Density,
    width: Length,
    look: Option<look::Field>,
}

/// Two [fields](super::field) beside each other, for the first and the last day of a span. Both days
/// are in it, and one text may stay empty for an open end. In a narrow place the second one is below
/// the first. It is disabled until [`SpanField::on_input`] gives it a message.
///
/// The button of the first field opens a month in which both days are chosen, in any order. That of
/// the second one keeps the first day, if there is one, and only the last is chosen.
///
/// The program keeps both texts, and [`Dates::span`] makes the days of them. `month` makes the month
/// for either field, with its limits and its closed days. What it chooses comes with `on_input` as
/// well, so it needs no message.
pub fn span<'a, Message>(
    names: [impl Into<Marked>; 2],
    texts: [&'a str; 2],
    dates: Dates,
    month: impl Fn() -> Month<'a, Message> + 'a,
) -> SpanField<'a, Message> {
    SpanField {
        names: names.map(Into::into),
        texts,
        dates,
        month: Box::new(month),
        on_input: None,
        placeholders: [""; 2],
        help: None,
        error: None,
        ids: None,
        density: Density::default(),
        width: Length::Fill,
        look: None,
    }
}

impl<'a, Message> SpanField<'a, Message> {
    /// What is sent with both texts after each change, and after a choice in the month.
    #[must_use]
    pub fn on_input(mut self, on_input: impl Fn([String; 2]) -> Message + 'a) -> Self {
        self.on_input = Some(Rc::new(on_input));
        self
    }

    /// Examples while the fields are empty.
    #[must_use]
    pub fn placeholders(mut self, examples: [&'a str; 2]) -> Self {
        self.placeholders = examples;
        self
    }

    /// An explanation below both fields.
    #[must_use]
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// What is wrong, below both fields. The field whose text is no day gets the edge of an error,
    /// and when both are days, both of them.
    #[must_use]
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// The names of both fields for iced's `focus`, and for operations that look for them.
    #[must_use]
    pub fn ids(mut self, ids: [impl Into<Id>; 2]) -> Self {
        self.ids = Some(ids.map(Into::into));
        self
    }

    /// How high the fields are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// How wide both are together, else as wide as their room.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Draws the fields as the program does, instead of their [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Field) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<SpanField<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(span: SpanField<'a, Message>) -> Self {
        let SpanField {
            names,
            texts,
            dates,
            month,
            on_input,
            placeholders,
            help,
            error,
            ids,
            density,
            width,
            look,
        } = span;
        let months = [month(), month()];
        let read = |text: &str| match &months[0].reads {
            Some(reads) => reads(text),
            None => dates.read(text, months[0].near()),
        };
        let days = texts.map(read);
        let unread = [0, 1].map(|at| days[at].is_none() && !texts[at].trim().is_empty());
        let mut ids = ids.map(|ids| ids.map(Some)).unwrap_or_default();
        let mut parts = Vec::with_capacity(2);
        for (at, (name, month)) in names.into_iter().zip(months).enumerate() {
            let send = on_input.clone();
            let written = dates.clone();
            let month = month.spanning(Spanning {
                chosen: days,
                begun: days[0].filter(|_| at == 1),
                send: Box::new(move |days| match &send {
                    Some(send) => send(days.map(|day| written.write(day))),
                    None => unreachable!("a disabled field opens nothing"),
                }),
            });
            let wrong = unread[at] || !unread[1 - at];
            let mut one = field(name, texts[at], dates.clone(), month)
                .placeholder(placeholders[at])
                .density(density)
                .wrong(error.clone().filter(|_| wrong));
            if let Some(on_input) = on_input.clone() {
                one = one.on_input(move |text| {
                    let mut both = texts.map(str::to_owned);
                    both[at] = text;
                    on_input(both)
                });
            }
            if let Some(id) = ids[at].take() {
                one = one.id(id);
            }
            if let Some(look) = &look {
                one = one.look(look.clone());
            }
            parts.push(one.into());
        }
        let fields = Element::new(Placed {
            width: Length::Fill,
            parts,
            place: Box::new(place),
            keys: vec![0, 1],
            row: false,
        });
        let help = help.map(|help| {
            let words = shortened(help).size(Step::Note).style(muted);
            words.cut(Cut::Lines(u16::MAX))
        });
        Column::new()
            .push(fields)
            .push(error.map(problem))
            .push(help)
            .spacing(space::TINY)
            .width(width)
            .into()
    }
}

/// Beside each other, or below where that is too narrow.
fn place(lay: Lay<'_>, room: Size) -> (Size, Vec<Point>) {
    let half = ((room.width - space::SMALL) / 2.0).floor();
    let beside = half >= LEAST;
    let width = if beside { half } else { room.width };
    let limits = iced_core::layout::Limits::new(Size::ZERO, Size::new(width, room.height));
    let [first, last] = [0, 1].map(|at| lay(at, limits));
    if beside {
        let height = first.height.max(last.height);
        let second = Point::new(half + space::SMALL, 0.0);
        (Size::new(room.width, height), vec![Point::ORIGIN, second])
    } else {
        let second = Point::new(0.0, first.height + space::SMALL);
        let height = second.y + last.height;
        (Size::new(room.width, height), vec![Point::ORIGIN, second])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_days_are_in_and_one_is_enough() {
        let today = Day::new(2026, 12, 23).expect("a day");
        let day = |month, day| Day::new(2026, month, day);
        let dates = Dates::new("dd.MM.yyyy");
        for (texts, wanted) in [
            (["14.12.2026", "14.12."], Ok([day(12, 14), day(12, 14)])),
            (["2026-12-14", "15.12."], Ok([day(12, 14), day(12, 15)])),
            (["14.12.2026", " "], Ok([day(12, 14), None])),
            (["", "13.12.2026"], Ok([None, day(12, 13)])),
            (["", ""], Ok([None, None])),
            (["31.12.2026", "01.12.2026"], Err(SpanError::Backwards)),
            (["30.02.2026", ""], Err(SpanError::First)),
            (["14.12.2026", "soon"], Err(SpanError::Last)),
        ] {
            assert_eq!(dates.span(texts, today), wanted, "{texts:?}");
        }
    }
}
