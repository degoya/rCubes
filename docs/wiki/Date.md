# Date

A field to type a day, with a month behind its button, and the month alone. The library brings no texts, no clock and no crate for dates: your program gives the names, says which day is today, and makes a `Day` of its own date type and back.

| Light | Dark |
| --- | --- |
| ![A field with 24/03/2027, beside it March 2027 with a filled 18 and a ring round the 19](pictures/date-light.png) | ![The same in dark colours](pictures/date-dark.png) |
| ![The field with its month open below it, the 24 is chosen](pictures/date-open-light.png) | ![The same in dark colours](pictures/date-open-dark.png) |

```rust
use iced::widget::row;
use rcubes::Element;
use rcubes::date::{self, Dates, Day, WeekRule, Weekday, Words};
use rcubes::theme::space;

/// The names, in the language of the program.
struct English;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

impl Words for English {
    fn month(&self, day: Day) -> String {
        format!("{} {}", MONTHS[day.month() as usize - 1], day.year())
    }

    fn day(&self, day: Day) -> String {
        let month = MONTHS[day.month() as usize - 1];
        format!("{:?}, {} {month} {}", day.weekday(), day.day(), day.year())
    }

    fn weekday(&self, weekday: Weekday) -> String {
        ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"][weekday as usize].to_owned()
    }

    fn previous(&self) -> String {
        "Previous month".to_owned()
    }

    fn next(&self) -> String {
        "Next month".to_owned()
    }

    fn today(&self) -> String {
        "today".to_owned()
    }
}

struct Trip {
    /// What stands in the field, also half typed.
    start: String,
    visit: Option<Day>,
    /// From the clock of the program.
    today: Day,
}

#[derive(Debug, Clone)]
enum Message {
    Start(String),
    Visit(Day),
}

fn view(trip: &Trip) -> Element<'_, Message> {
    let dates = Dates::new("dd/MM/yyyy");
    let start = dates.read(&trip.start, trip.today);
    let wrong = match start {
        None => Some("Please a day such as 24/03/2027."),
        Some(day) if day < trip.today => Some("Not before today."),
        Some(_) => None,
    };
    let month = date::month("Start", None, trip.today, English).least(trip.today);
    let field = date::field("Start", &trip.start, dates, month)
        .error(wrong)
        .width(180)
        .on_input(Message::Start);
    // The same month without a field.
    let visit = date::month("Visit", trip.visit, trip.today, English)
        .weeks(WeekRule::FourDays)
        .closed(|day| day.weekday() == Weekday::Sunday)
        .on_choose(Message::Visit);
    row![field, visit].spacing(space::HUGE).into()
}

fn update(trip: &mut Trip, message: Message) {
    match message {
        Message::Start(text) => trip.start = text,
        Message::Visit(day) => trip.visit = Some(day),
    }
}
```

The program keeps the text of the field, so what is half typed stays as it is. `dates.read(…)` makes the day of it. `day.year()`, `day.month()` and `day.day()` are the numbers for your own date type, and `Day::new(year, month, day)` is the way back.

## What can be typed

`Dates::new(pattern)` takes the pattern of the region, such as `dd.MM.yyyy`, `M/d/yy` or `yyyy-MM-dd`, as Windows and many libraries have it. The field always writes numbers and the whole year. In a pattern that it could not read back, such as `yyyyMMdd` or `yyyy年M月d日`, it writes `2027-03-09`. It reads more than it writes, here on 1 December 2026 with `dd.MM.yyyy`:

| Typed | Read as |
| --- | --- |
| `9.3.27`, `09.03.2027`, `9 3 2027` | 9 March 2027: two digits of a year are always 20xx |
| `2027-03-09` | 9 March 2027, in every region |
| `24.12.` | 24 December of this year |
| `5` | the 5th of this month |
| `03/09/2027` | 9 March 2027: a slash that is not in the pattern of the region stands for month, day, year |
| `31.2.2027`, `soon` | nothing, `read` gives `None` |

"This" year and month are those of the day that you give to `read`. The field itself takes those of today for the month that it opens, or of the day in `.at(day)`. Give the same day to `read`.

## Settings

| Call | What it does |
| --- | --- |
| `date::field(label, text, Dates, Month)` | A field as in [Text field](Text-field.md), with all of its settings, such as `.error(…)` and `.on_input(message)`. A choice in the month sends the text of the day with `.on_input`, too. |
| `date::month(label, chosen, today, words)` | The `Month`, to stand alone or for the field. In a field the day in the text is the chosen one, and yours only when the text has none. |
| `.on_choose(message)` | What is sent with the `Day` that somebody took. Without it the month is disabled. A field needs none: its choice goes to `.on_input` as text. Give it one to tell a chosen day from a typed one. Then the choice comes only here, and your program writes the text with `dates.write(day)`. |
| `.on_show(message)` | What is sent when the keys or the arrows go to another day, to look something up for the month that shows |
| `.at(day)` | Where it begins, if neither at the chosen day nor at today. When it is another one than before, the month goes there. In a field the day in the text goes first. |
| `.reads(function)` | For a field: makes a `Day` of the text instead of `Dates::read`, for a text with a time behind the day, or a birthday that may have no year |
| `.first(Weekday)` | With which day a week begins, Monday without a call |
| `.weeks(WeekRule)` | Shows the numbers of the weeks. `FourDays` is ISO 8601 and usual in Europe, `FirstDay` in the United States; with `FullWeek` the first week is the first whole one. |
| `.least(day)`, `.most(day)` | The first and the last day that can be chosen |
| `.closed(function)` | Says of a `Day` whether it cannot be chosen |
| `.id(Id)` | The name for `focus` of iced |
| `.density(Density)` | How high the rows are |
| `.look(look::Month)` | The colours, sizes and habits of your program, see [Look of your program](Look-of-your-program.md) |

`Words` are the names: `month`, `day`, `weekday`, `previous`, `next` and `today`. `day` is the whole day in words, for those who cannot see it.

A `Day` can also calculate: `plus_days`, `plus_months`, `first_of_month`, `last_of_month`, `weekday` and `week`. A month later than 31 January is the last day of February.

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous control; the month is one of them, its days are none |
| Arrows | one day, or one week |
| Page up, Page down | one month; with Shift one year |
| Home, End | the first and the last day of the month |
| Enter, Space | take the day; a key that is held takes none |
| F4, or Alt with an arrow up or down, in the field | open the month, and close it |
| Escape, in an open month | closes it, the field stays as it was |
| Tab, in an open month | closes it and goes on |

While the month of a field is open it has all keys. The field keeps its frame meanwhile when it had the focus, and then has the focus again. A click beside it closes it, too, and does nothing else. The key that closed it does nothing more until it is let go. A finger takes a day when it is lifted, and scrolls when it moves.

## Take care

- `.least`, `.most` and `.closed` count for the month. A day that is typed goes to your program as it is: compare it and say what is wrong with `.error(…)`.
- The month that shows and the day with the ring are kept in the block. Without `.on_show(message)` the program does not hear of them.
- The month always has six weeks, so it stays as high as it is. In a low window the one below a field can be scrolled. When you put a month into a [Popover](Popover.md) yourself, put it into a `scrollable`. The day with the ring scrolls into sight when a [`focus::Window`](Keyboard-and-focus.md) lies round your page.
- A finger on a month may also scroll what lies around it. When you lay a month over something else yourself, put it into `opaque` of iced, or the finger reaches what is below. A field and a popover do that for you.
- `closed` is asked for each day that shows, each time it is drawn. Look the days up before.
- Days are those of the calendar of today, from the year 1 to 9999. For a time of day there is a [field of its own](Time.md); a first and a last day are a [span](Span-of-days.md).
