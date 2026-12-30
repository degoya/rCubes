# Span of days

A first and a last day: two fields to type them, each with a month behind its button in which both are chosen, or such a month alone. Both days belong to the span.

| Light | Dark |
| --- | --- |
| ![Two fields with 15/03/2027 and 24/03/2027, below them a month in which both days are filled and those between them have a ground of their own. Beside it another month with a span](pictures/span-light.png) | ![The same in dark colours](pictures/span-dark.png) |

| High contrast, light | High contrast, dark |
| --- | --- |
| ![The same with light high contrast](pictures/span-high-contrast-light.png) | ![The same with dark high contrast](pictures/span-high-contrast.png) |

```rust
use iced::widget::row;
use rcubes::Element;
use rcubes::date::{self, Dates, Day, SpanError, Weekday};
use rcubes::theme::space;

struct Trip {
    /// What stands in both fields, also half typed.
    days: [String; 2],
    stay: [Option<Day>; 2],
    /// From the clock of the program.
    today: Day,
}

#[derive(Debug, Clone)]
enum Message {
    Days([String; 2]),
    Stay([Day; 2]),
}

fn view(trip: &Trip) -> Element<'_, Message> {
    let dates = Dates::new("dd/MM/yyyy");
    let days = trip.days.each_ref().map(String::as_str);
    let wrong = match dates.span(days, trip.today) {
        Err(SpanError::Backwards) => Some("It ends before it begins."),
        Err(_) => Some("Please a day such as 24/03/2027."),
        // An end that is not typed is open.
        Ok([None, _] | [_, None]) => Some("Please both days."),
        Ok(_) => None,
    };
    // Each field has a month of its own.
    let month = || date::month("Trip", None, trip.today, English).least(trip.today);
    let fields = date::span(["From", "To"], days, dates, month)
        .error(wrong)
        .width(300)
        .on_input(Message::Days);
    // The same month without fields.
    let stay = date::month("Stay", None, trip.today, English)
        .closed(|day| day.weekday() == Weekday::Sunday)
        .span(trip.stay, Message::Stay);
    row![fields, stay].spacing(space::HUGE).into()
}

fn update(trip: &mut Trip, message: Message) {
    match message {
        Message::Days(days) => trip.days = days,
        Message::Stay(days) => trip.stay = days.map(Some),
    }
}
```

`English` are the names of months and weekdays, as on the page [Date](Date.md). What can be typed stands there, too. `Dates::span(texts, today)` reads both texts. An empty one is an open end and `None`, and a `SpanError` says what is wrong: the `First` or the `Last` text is no day, or the days are `Backwards`.

## How it is chosen

- The month of the first field takes two days, in any order. It closes after the second one.
- The month of the second field keeps the first day and takes only the last one. With a day before the first one, that one becomes the first.
- After the first of two days, the pointer and the keys show how far the span would go.
- With the mouse a drag from one day to another does the same as two clicks.
- Nothing is sent before both days are there. Escape changes nothing.

## Settings

| Call | What it does |
| --- | --- |
| `date::span(names, texts, Dates, month)` | A `SpanField`: two fields beside each other, in a narrow place below each other. `month` is a function, because each field has a month of its own. Its limits and its closed days count for both. |
| `.on_input(message)` | What is sent with both texts, after typing and after a choice. Without it the fields are disabled. |
| `.error(words)`, `.help(words)` | Below both fields. The field that is wrong has a red edge: the one that is no day, else both. |
| `.placeholders(examples)` | Examples while the fields are empty |
| `.ids(ids)` | The names of both fields for `focus` of iced |
| `.density(Density)`, `.width(Length)` | As with a [text field](Text-field.md) |
| `.look(look::Field)` | The fields in the style of your program. The month has its own `look::Month`, with `between` for the days of the span. |
| `date::month(…).span(days, message)` | A month alone that takes a span. `days` are the first and the last one, with `None` for an open end. |

## Keyboard

In the fields and in the month the keys are those of a [date](Date.md). Enter or Space takes the first day, and once more the last one. In a month alone, Escape lets go of a day that was taken alone.

## Take care

- A closed day can be no end of a span, but it may lie between them. When it must not, compare the days and say so with `.error(…)`.
- What is typed goes to your program as it is, also beyond the limits of the month.
- For a span with times of day, put two [fields for a time](Time.md) beside it.
