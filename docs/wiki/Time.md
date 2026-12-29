# Time

A field to type a time of day, with a list of times behind its button. The library brings no texts, no clock and no crate for times: your program says how a time is written, and makes a `Time` of its own type and back.

| Light | Dark |
| --- | --- |
| ![A field with 09:15, beside it one with 9 and an error below it](pictures/time-light.png) | ![The same in dark colours](pictures/time-dark.png) |
| ![The second field with its list open below it, from 20:15 to 23:45, 21:45 has a tick](pictures/time-open-light.png) | ![The same in dark colours](pictures/time-open-dark.png) |

```rust
use iced::widget::row;
use rcubes::Element;
use rcubes::theme::space;
use rcubes::time::{self, Time, Times};

struct Meeting {
    /// What stands in the fields, also half typed.
    start: String,
    end: String,
}

#[derive(Debug, Clone)]
enum Message {
    Start(String),
    End(String),
}

/// As the language of the program writes a time.
fn times() -> Times {
    Times::new("HH:mm", ["AM", "PM"])
}

fn view(meeting: &Meeting) -> Element<'_, Message> {
    let read = |text| times().read(text);
    let (start, end) = (read(&meeting.start), read(&meeting.end));
    let wrong = |time: Option<Time>| time.is_none().then_some("Please a time such as 9:30.");
    let early = (end < start).then_some("Not before the start.");
    let first = time::field("Start", &meeting.start, times(), time::offers())
        .error(wrong(start))
        .width(140)
        .on_input(Message::Start);
    // The end is offered from the start on.
    let offers = time::offers().least(start.unwrap_or(Time::MIN));
    let last = time::field("End", &meeting.end, times(), offers)
        .error(wrong(end).or(early))
        .width(140)
        .on_input(Message::End);
    row![first, last].spacing(space::LARGE).into()
}

fn update(meeting: &mut Meeting, message: Message) {
    match message {
        Message::Start(text) => meeting.start = text,
        Message::End(text) => meeting.end = text,
    }
}
```

The program keeps the text of the field, so what is half typed stays as it is. `times.read(…)` makes the time of it. `time.hour()` and `time.minute()` are the numbers for your own type, and `Time::new(hour, minute)` is the way back.

## What can be typed

`Times::new(pattern, words)` takes the pattern of the region, such as `HH:mm`, `H.mm` or `h:mm tt`, as Windows and many libraries have it, and the words for before and after noon, `["AM", "PM"]` in the language of your program. So the same call does for 24 and for 12 hours. These letters stand for something:

| In the pattern | Writes |
| --- | --- |
| `H`, `HH` | the hour from 0 to 23, with `HH` always two digits |
| `h`, `hh` | the hour from 1 to 12, in the same way |
| `m`, `mm` | the minute; with `m` alone the field writes `HH:mm` |
| `t`, `tt`, `a` | one of the two words |
| `s`, `ss` | nothing, seconds go with the mark before them |
| Text in `'…'` and signs that are no Latin letters | themselves, such as in `H時mm分` |

Other Latin letters are left out. In a pattern that it could not read back, such as `h:mm` alone, it writes `21:30`. Whatever the pattern, it reads:

| Typed | Read as |
| --- | --- |
| `9`, `9:00`, `9 Uhr`, `9h00` | 9:00 |
| `930`, `09.30`, `9 30` | 9:30 |
| `1415` | 14:15 |
| `9 pm`, `9:30 PM`, `9p` | 21:00, 21:30, 21:00, also when your words are others |
| `12 am`, `12 pm` | midnight, noon |
| `25`, `24:00`, `9:7`, `13 pm`, `noon` | nothing, `read` gives `None` |
| `9:30 ч.` | 9:30: a word in another script is passed over. When your own two words are in one, such as `午前` and `午後`, any other is no time. |

## Settings

| Call | What it does |
| --- | --- |
| `time::field(label, text, Times, Offers)` | A field as in [Text field](Text-field.md), with all of its settings, such as `.error(…)` and `.on_input(message)`. A choice in the list sends the text of the time with `.on_input`, too. |
| `time::offers()` | The `Offers`: every half hour of the day |
| `.step(minutes)` | From one time in the list to the next |
| `.least(time)`, `.most(time)` | The first and the last time of the list. The steps begin at the first one, so after 9:15 comes 9:45. |
| `.at(time)` | Where the list begins while the field has no time, else at 8:00. A list in order has the nearest time in sight. |
| `.on_choose(message)` | Tells a chosen time from a typed one: the choice comes only here as a `Time`, and your program writes the text with `times.write(time)` |
| `.look(look::Offers)` | The colours, sizes and habits of your program, see [Look of your program](Look-of-your-program.md) |

The whole day begins with the time in the field and goes round at midnight, so what is near stands at the top. With `.least` or `.most` the list stands in order, and what is nearest to the typed time is in sight. With a `.look(…)` of your program it begins at the first time, unless you give `.at(…)`. The time in the field has a tick when it is one of the list.

A `Time` can also calculate: `plus_minutes` goes round at midnight, and `is_between` says whether it lies between two others.

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous control; the button is none |
| F4, or Alt with an arrow up or down, in the field | open the list, and close it |
| Arrows up and down, in the open list | go to the next and the previous time, round the end |
| Home, Page up | go to the first time |
| End, Page down | go to the last time |
| A digit | goes to the next time that begins with it, `9` also to 09:00 |
| Enter, Space | take the time |
| Escape | closes the list, the field stays as it was |
| Tab, in the open list | closes it and goes on |

While the list is open it has all keys. The field keeps its frame meanwhile when it had the focus, and then has the focus again. A click beside it closes it, too, and does nothing else. A finger scrolls the list and takes a time when it is lifted without having moved.

## Take care

- The wheel over the field changes nothing and scrolls the page, as with a [number](Number-field.md). Over the open list it scrolls the list.
- `.least` and `.most` count for the list. A time that is typed goes to your program as it is: compare it and say what is wrong with `.error(…)`.
- A time knows no day. When the `.least` is after the `.most`, such as 22:00 and 6:00, the list goes over midnight, and `time.is_between(first, last)` does the same. Whether an end before its start is a mistake or the next day is for your program to say.
- There is no 24:00: the end of a day is 0:00 of the next.
- When the time in the field was typed short, such as `9`, a click on its entry or Space writes it in full. Enter on it leaves the text as it is.
