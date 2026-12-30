# Choice with a search

One of many values, found by typing. For a few values take a [select](Select.md).

| Light | Dark |
| --- | --- |
| ![A field with "be" typed into it. Its list shows "Berlin" and "Bern" with these letters marked, in light colours](pictures/combo-light.png) | ![The same in dark colours](pictures/combo-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/combo-high-contrast.png) | ![The same in light high contrast](pictures/combo-high-contrast-light.png) |

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::float::Combo;
use rcubes::focus::{Label, Marked};
use rcubes::theme::space;

#[derive(Debug, Clone)]
enum Message {
    City(String),
}

struct App {
    cities: Vec<String>,
    city: Option<String>,
}

fn view(app: &App) -> Element<'_, Message> {
    let label = Marked::parse("&City");
    let combo = Combo::new(label.clone(), &app.cities, app.city.clone(), Message::City)
        .placeholder("Search for a city")
        .empty("Nothing found")
        .width(220);
    // It does not show its label, so that stands above.
    column![Label::new(label), combo]
        .spacing(space::TINY)
        .into()
}
```

A value is anything with `ToString`, `Clone` and `PartialEq`. It is found when each typed word stands in it. Your program only hears of the value that was taken: what is typed and whether the list is open stays in the control.

## Settings

| Call | What it does |
| --- | --- |
| `Combo::new(label, options, chosen, on_select)` | The label is not shown, it names the control and gives it its letter. Lend thousands of options, as here, and they are not copied. Without options it is disabled. |
| `.placeholder(words)` | Stands there while nothing is chosen |
| `.empty(words)` | What the list says when nothing was found. Without it there is no list then. |
| `.look(look::Combo)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |
| `.width(Length)` | All there is without a call |
| `.density(Density)` | The height, also of the entries, see [Distances and density](Distances-and-density.md) |
| `.enabled(bool)` | `false` disables it |
| `.letter(Option<char>)` | The letter that reaches it, when the label is not a `Marked` one |
| `.description(words)` | More than the label says, for tools that read the window. Nobody sees it. |
| `.id(id)` | Keeps it the same control when its label changes, and lets an operation find it |

## Keyboard

| Key | What happens |
| --- | --- |
| Letters | open the list with what they find |
| Down, Up, Enter, F4 | open the whole list, on the chosen value |
| Alt and its letter, on a Mac Ctrl+Option | go to it |

In the open list:

| Key | What happens |
| --- | --- |
| Up, Down | choose another value, also round the ends |
| Page Up, Page Down | go on by what is in sight |
| Enter | takes the value |
| Escape | closes the list and leaves everything as it was |
| Tab | closes the list and goes on in the window |

## Take care

- Show the label above it, as in the example.
- What is typed is a search and never a value of its own. For that take a field with [suggestions](Suggestions.md).
- When nothing is typed yet, the field shows the chosen value. It is not there to be changed letter by letter.
- It searches all options with each letter, and once more whenever your program builds a new view while the list is open, because they may be others by then. With a hundred thousand options one search takes about 5 to 11 milliseconds.
- A [page of settings](Settings-page.md) does not take it yet.
