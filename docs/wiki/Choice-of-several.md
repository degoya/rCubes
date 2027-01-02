# Choice of several

Any number of many values, each with a tick in the list. For a few values take [checkboxes](Checkbox-radio-switch.md), for one of many a [choice with a search](Choice-with-search.md).

| Light | Dark |
| --- | --- |
| ![A field that says "2 of 5", and its open list with five days, of which Monday and Friday have a tick](pictures/several-light.png) | ![The same in dark colours](pictures/several-dark.png) |

```rust
use iced::Task;
use iced::widget::column;
use rcubes::Element;
use rcubes::float::Several;
use rcubes::focus::{Label, Marked};
use rcubes::theme::space;

const DAYS: [&str; 5] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];

struct App {
    chosen: Vec<&'static str>,
}

#[derive(Debug, Clone)]
enum Message {
    Day(&'static str, bool),
}

fn view(app: &App) -> Element<'_, Message> {
    let label = Marked::parse("&Days");
    let days = Several::new(label.clone(), &DAYS[..], &app.chosen, Message::Day)
        .words(format!("{} of {}", app.chosen.len(), DAYS.len()))
        .empty("Nothing found")
        .width(220);
    // It does not show its label, so that stands above.
    column![Label::new(label), days]
        .spacing(space::TINY)
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Day(day, true) => app.chosen.push(day),
        Message::Day(day, false) => app.chosen.retain(|one| *one != day),
    }
    Task::none()
}
```

A value is anything with `ToString`, `Clone`, `Eq` and `Hash`. Your program keeps which ones are chosen.

## Settings

| Call | What it does |
| --- | --- |
| `Several::new(label, options, chosen, on_toggle)` | The label is not shown, it names the control and gives it its letter. The message hears the value and whether it is chosen from now on. Without options it is disabled. |
| `.words(words)` | What the closed field says, such as "2 of 5". Without it, the names of the chosen ones, shortened where they have too little room. |
| `.placeholder(words)` | Stands there while nothing is chosen |
| `.empty(words)` | What the list says when nothing was found. Without it there is no list then. |
| `.width(Length)` | All there is without a call |
| `.density(Density)` | The height, also of the entries, see [Distances and density](Distances-and-density.md) |
| `.look(look::Combo)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |
| `.enabled(bool)` | `false` disables it |
| `.description(words)` | More than the label says, for tools that read the window. Nobody sees it. |
| `.id(id)` | Keeps it the same control when its label changes, and lets an operation find it |

## Keyboard

| Key | What happens |
| --- | --- |
| Letters | open the list with what they find |
| Down, Up, Enter, F4 | open the whole list |
| Up, Down, Page Up, Page Down in the list | go through it |
| Home, End in the list | go to the first or the last value, while nothing is typed |
| Enter in the list | switches the value on or off; the list stays open for the next one |
| Escape | closes the list |
| Tab | closes the list and goes on in the window |

## Take care

- Show the label above it, as in the example.
- Every tick counts at once. There is nothing to confirm, and Escape takes nothing back.
- Where the chosen ones should all be seen, take a [field with chips](Chips.md) with [suggestions](Suggestions.md).
