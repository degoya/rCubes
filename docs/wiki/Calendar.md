# Calendar

Events in the hours of a day, of several days, of a week of work or a whole week, in a month, as a list, and as a plan with a row for each calendar. Your program keeps the events, reads the clock and calculates time zones. The calendar shows them and says what somebody wants to do.

| Light | Dark |
| --- | --- |
| ![A week with events beside each other, one bar over three days and a red line for now](pictures/calendar-light.png) | ![The same in dark colours](pictures/calendar-dark.png) |
| ![A month with its events as rows](pictures/calendar-month-light.png) | ![The same in dark colours](pictures/calendar-month-dark.png) |
| ![A list of days with their events](pictures/calendar-list-light.png) | ![The same in dark colours](pictures/calendar-list-dark.png) |
| ![One day from left to right, with a row for each of two calendars and for two people](pictures/calendar-plan-light.png) | ![The same in dark colours](pictures/calendar-plan-dark.png) |
| ![A week of work with low rows](pictures/calendar-compact-light.png) | ![The same in dark colours](pictures/calendar-compact-dark.png) |
| ![The week in high contrast](pictures/calendar-high-contrast-light.png) | ![The same in dark colours](pictures/calendar-high-contrast.png) |

```rust
use rcubes::Element;
use rcubes::calendar::{self, Chosen, Entry, Event, Group, Held, Moment, View, Words};
use rcubes::date::{Dates, Day, Weekday};
use rcubes::theme::Rgb;
use rcubes::time::{Time, Times};

/// The texts, in the language of the program.
struct English;

impl Words for English {
    fn day(&self, day: Day) -> String {
        format!("{:?}, {}", day.weekday(), self.date(day))
    }

    fn date(&self, day: Day) -> String {
        Dates::new("dd/MM/yyyy").write(day)
    }

    fn first_of_month(&self, day: Day) -> String {
        format!("{}/{}", day.day(), day.month())
    }

    fn weekday(&self, weekday: Weekday) -> String {
        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][weekday as usize].to_owned()
    }

    fn time(&self, time: Time) -> String {
        Times::new("HH:mm", ["", ""]).write(time)
    }

    fn all_day(&self) -> String {
        "all day".to_owned()
    }

    fn more(&self, count: usize) -> String {
        format!("{count} more")
    }

    fn untitled(&self) -> String {
        "(no title)".to_owned()
    }

    fn today(&self) -> String {
        "today".to_owned()
    }

    fn nothing(&self) -> String {
        "no events".to_owned()
    }

    fn held(&self, held: Held) -> String {
        match held {
            Held::Free => "free".to_owned(),
            Held::Tentative => "tentative".to_owned(),
            Held::Busy => String::new(),
            Held::Away => "away".to_owned(),
            Held::Elsewhere => "elsewhere".to_owned(),
        }
    }

    fn asked(&self) -> String {
        "not answered".to_owned()
    }

    fn cancelled(&self) -> String {
        "cancelled".to_owned()
    }
}

struct Plans {
    view: View,
    day: Day,
    /// From the clock of the program.
    now: Moment,
    chosen: Chosen<u32>,
    entries: Vec<Entry<u32>>,
    calendars: Vec<Group>,
    last: u32,
}

#[derive(Debug, Clone)]
enum Message {
    Calendar(Event<u32>),
}

fn view(plans: &Plans) -> Element<'_, Message> {
    calendar::calendar(
        "Plans",
        plans.view,
        plans.day,
        plans.now,
        &plans.entries,
        English,
    )
    .calendars(&plans.calendars)
    .chosen(plans.chosen.clone())
    .on_event(Message::Calendar)
    .into()
}

fn update(plans: &mut Plans, message: Message) {
    let Message::Calendar(event) = message;
    match event {
        Event::Choose(chosen) => plans.chosen = chosen,
        Event::Show { view, day } => (plans.view, plans.day) = (view, day),
        Event::Create { slot, title } => {
            plans.last += 1;
            let mut entry = Entry::new(plans.last, title, slot.from(), slot.to());
            entry.whole = slot.minutes.is_none();
            plans.entries.push(entry);
        }
        Event::Move { key, from, to, .. } => {
            for entry in plans.entries.iter_mut().filter(|entry| entry.key == key) {
                (entry.from, entry.to) = (from, to);
            }
        }
        Event::Delete(keys) => plans.entries.retain(|entry| !keys.contains(&entry.key)),
        // Open a form, a menu or a card, and take another title.
        _ => {}
    }
}
```

## The views

| View | Shows |
| --- | --- |
| `View::Days(n)` | `n` days from the given one on, one day at least |
| `View::WorkWeek` | the days of the week that are worked |
| `View::Week` | the seven days of the week |
| `View::Month` | whole weeks from the first to the last day of the month |
| `View::List` | the days of the month that have events, below each other |
| `View::Plan` | one day from left to right, with a row for each calendar, see [below](#a-plan) |

`view.span(day, first, works)` gives the first and the last day of a view. Read the events that touch one of these days. `view.step(day, forward)` is the day for an arrow in your toolbar.

## A plan

`View::Plan` shows when everybody is free. Each of `.calendars(…)` has its row, and what happens at once stands below each other in it. The hours from 7 to 19 always show, and more of them where you work longer or something takes place. A title that is too long for a short event stands beside it, where there is room.

Below them stand the people that you give with `.people(…)`, such as the guests of an event. A `Person` has a name and what takes the time, each an `Entry` with `()` as its key. Without a title it says how the time counts, such as "away". Whole days are a thin line. Set `note` where nothing is known. Nobody can choose or move anything in these rows.

```rust,ignore
let mut away = Entry::new((), "", from, to);
away.held = Held::Away;
let people = [Person::new("Ada", vec![away])];
```

A drag moves an event along the hours, and its left and right edge its begin and its end. It stays in its calendar: with Ctrl a copy goes into the row of another one. Chosen hours belong to the calendar of their row, `slot.calendar` is its number. Hours that were chosen in another view and belong to none stand in the first row.

## Events

`Entry::new(key, title, from, to)` takes hours, `Entry::days(key, title, first, last)` whole days, the last one included. A `Moment` is a `day` and a `time` on the clock that shows. What lasts 24 hours or longer is a bar over the days, and so are whole days.

| Field | What it does |
| --- | --- |
| `place` | Stands behind or below the title |
| `calendar`, `color` | The number of its calendar in `.calendars(…)`, and a colour of its own |
| `held` | A `Held`: `Free`, `Tentative`, `Busy`, `Away` or `Elsewhere`: each has another edge or ground |
| `asked`, `cancelled` | A broken border, and only an outline |
| `locked` | It cannot be moved, renamed or deleted here |
| `signs` | Icons at its right end, such as for a series |
| `description` | What a screen reader says besides, such as what the icons mean |
| `lasts` | How many minutes it really lasts, for a night in which the clocks change |

## What the program hears

| Event | When |
| --- | --- |
| `Choose(Chosen)` | Something else is chosen: `Nothing`, `Events` or a `Slot` of hours or days. Give it back with `.chosen(…)`. |
| `Show { view, day }` | Another day or view is to be shown |
| `Open(key)` | A double click on an event, or Enter |
| `Create { slot, title }` | A title was typed into chosen hours or days |
| `New { slot, title }` | A new event is to be opened in your form: a double click or Enter on a free place, or a letter in a month or a plan |
| `Rename { key, title }` | An event has another title |
| `Move { key, from, to, calendar, copy }` | It was dragged, or its begin or its end was. With `copy` a second one goes there. |
| `Delete(keys)` | Delete was pressed |
| `Locked(key)` | Somebody tried to change a locked event |
| `Rest { day, at }` | A click on "3 more": show all events of the day, in a [Popover](Popover.md) or in the view of that day |
| `Again { slot, at }` | A click into what is chosen already, for a small form beside it |
| `Menu { on, at }` | A right click, a finger that rests, or the menu key; `on` is a `Target`, the events or the `Slot` below. See [Menu](Menu.md). |

Five more come only after a call of the program: `Title`, `Field` and `Leave` with its own [keyboard](#when-your-program-has-the-keyboard), `Over` and `Away` with `.carried(…)`.

The calendar changes nothing by itself. An event that your program does not move is back at its place when the mouse is let go.

## Settings

| Call | What it does |
| --- | --- |
| `.on_event(message)` | What is sent. Without it the calendar only shows. |
| `.chosen(Chosen)` | What is chosen |
| `.calendars(&[Group])` | The calendars, each a `Group` with its name and colour |
| `.people(&[Person])` | Whose time stands below the calendars of a [plan](#a-plan) |
| `.beside(true)` | Each calendar has columns of its own, in the views with hours |
| `.first(Weekday)` | With which day a week begins, Monday without a call |
| `.weeks(Some(WeekRule))` | Shows the numbers of the weeks beside a month, see [Date](Date.md) |
| `.grid(minutes)` | How many minutes lie between two lines, from 5 to 60, else 30 |
| `.work(function)` | Gives for each `Day` a `Work`: its hours, or none for a free day, and the place of work. Else it is Monday to Friday, 8:00 to 17:00. |
| `.zones(own, zones)` | The hours of further time zones at the left. A `Zone` has a name and a function that makes a `Moment` there of one here. |
| `.listed(first, last)` | The list shows these days instead of a month, such as what a search found over years |
| `.hang(Target, element)` | Lays an element of your program over an event, hours or a day, see [below](#cards-and-menus-at-a-place) |
| `.carried(Some(minutes))` | Your program drags something from elsewhere over the days, see [below](#something-dragged-from-elsewhere) |
| `.on_scroll(message)` | Tells how far the hours or the list are scrolled, as a `Scrolled` like that of a [List](List.md) |
| `.scroll_id(Id)` | The name of what scrolls, for an operation of iced |
| `.id(Id)` | The name for `focus` of iced and for `reveal` |
| `.density(Density)` | How high the hours and rows are |
| `.look(look::Calendar)` | The colours and sizes of your program, see [Look of your program](Look-of-your-program.md) |

## Mouse and finger

A drag moves an event in steps of a quarter of an hour. The upper and the lower edge change its begin and its end. With Ctrl a copy is made, on a Mac with Option. When an event is held beside the days for a moment, the days turn. A drag over free hours or days chooses them. A second click on a chosen event writes its title.

A finger scrolls. After half a second of rest it drags, and when it did not move it asks for the menu.

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go into the calendar, from event to event, and on to the next control |
| Arrows | go through hours and days, in a list through its rows; with Shift they choose more hours or days |
| Home, End | the begin and the end of the work; among whole days those of the week; in a list the first and the last event |
| Page up, Page down, Ctrl+Left, Ctrl+Right | the days before and after |
| Alt+Home | today |
| Alt+Left, Alt+Right | move the chosen event by a day |
| Alt+Up, Alt+Down | move it by a quarter of an hour, in a month by a week |
| In a plan: Left, Right, Up, Down | go through the hours, and to the calendar above or below |
| In a plan: Alt+Left, Alt+Right | move the chosen event by a quarter of an hour |
| In a plan: Ctrl+Shift+Up, Ctrl+Shift+Down | put a copy into the calendar above or below |
| Alt+Shift with an arrow | makes it longer or shorter by as much |
| Letters | write the title of a new event in the chosen place; Enter makes it, Escape does not |
| Enter | opens what is chosen, or a new event |
| F2 | writes another title |
| Delete, Backspace | delete what is chosen |
| Ctrl+Space, Ctrl+A | keeps an event chosen while Tab goes on, chooses all |
| Menu key, Shift+F10 | the menu |
| Escape | ends a drag or a title and leaves everything as it was |

On a Mac it is Cmd instead of Ctrl, and Cmd+Shift+Space, because Cmd+Space belongs to the system.

## Cards and menus at a place

`.hang(target, element)` lays an element over a place, as large as that. The `target` is the one that `Menu` tells, or one that your program makes, so a key or a command can open something there, too. Give it an empty `Space` that fills its room, with a [Popover](Popover.md) or a [Menu](Menu.md) that is open. It goes along when the days scroll, and stays at the edge when its place goes out of sight. An event without room has the place of "3 more". What does not show at all has the upper left corner of the calendar.

## Leading to a day

`calendar::reveal(id, moment)` is a `Task`. It scrolls until the hour is at the upper edge, or in a list the day or the next one with events. A day that does not show leads nowhere, so show it first.

## Something dragged from elsewhere

With `.carried(Some(30))` the calendar sends `Over { day, minute, calendar }` while the pointer or a finger is over it, in steps of 30 minutes, and `Away` when it is over no day any more. `minute` is `None` over whole days and in a month. Your program knows what it drags and when it is let go. Show meanwhile what letting go will do, such as with an event among the others, and give the same a way with the keyboard, see [Dragging](Dragging.md).

## When your program has the keyboard

With `look::Focus::Program` in its look the calendar takes no key. Your program then moves the choice, and the calendar scrolls to what you choose. It also writes the titles: `.writing(Some(Draft))` shows a text with the caret behind it, `Draft::New` in chosen hours and `Draft::Name` in an event.

| Event | When |
| --- | --- |
| `Title(key)` | A second click on the chosen event: begin to write its title |
| `Field { double }` | A click or a double click into the title that is written. A double click into that of a new event is `New`. |
| `Leave` | A click beside it: keep the title, or do not |

## Take care

- `Words` are all texts, also those that only a screen reader says. Say in them what the edge of an event shows, such as "away".
- The hours of a day are always the 24 of the clock. In the night in which the clocks change, set `lasts`, or an event may seem to end before it begins.
- Give the calendar a height, such as with `Fill`. It scrolls by itself and goes to the begin of the work at first.
- Bars take their lines in the order of your events. Put those that begin first and last longest at the front.
- Give it the events of the shown days and not of all years: it looks at each one when the view is built.
- While somebody types a title there is no window for an input method, so signs that need one are typed in your form.
