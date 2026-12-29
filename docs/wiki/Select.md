# Select

One of several values. Shows the chosen one and opens the list.

| Light | Dark |
| --- | --- |
| ![A select with its label above and its list open below, the chosen value has a tick, in light colours](pictures/select-light.png) | ![The same list in dark colours](pictures/select-dark.png) |

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::float::Select;
use rcubes::focus::{Label, Marked};
use rcubes::theme::space;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Size {
    Small,
    Medium,
    Large,
}

impl std::fmt::Display for Size {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(match self {
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        })
    }
}

#[derive(Debug, Clone)]
enum Message {
    Size(Size),
}

fn view(size: &Option<Size>) -> Element<'_, Message> {
    let label = Marked::parse("&Size of the pictures");
    let sizes = [Size::Small, Size::Medium, Size::Large];
    let select = Select::new(label.clone(), sizes, *size, Message::Size)
        .placeholder("Choose a size")
        .width(220);
    // The select does not show its label, so it stands above.
    column![Label::new(label), select]
        .spacing(space::TINY)
        .into()
}
```

A value is anything with `ToString`, `Clone` and `PartialEq`. While nothing is chosen, the placeholder stands there:

| Light | Dark |
| --- | --- |
| ![A closed select says Choose a size, in light colours](pictures/select-placeholder-light.png) | ![The same in dark colours](pictures/select-placeholder-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `Select::new(label, options, chosen, on_select)` | The label is not shown, it names the select and gives it its letter. `on_select` makes the message from a value. Without options it is disabled. |
| `.placeholder(words)` | Stands there while nothing is chosen |
| `.look(look::Select)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |
| `.on_open(message)`, `.on_close(message)` | What is sent when the list opens and closes, for values that are looked up anew then. The select needs at least one before, else it is disabled and does not open. No `.on_close(message)` comes when it leaves the view while it is open. With a `look::Select`, a choice sends only its own message and no `.on_close(message)`. |
| `.width(Length)` | All there is without a call. A value without room is [shortened](Text.md). |
| `.density(Density)` | The height, also of the entries, see [Distances and density](Distances-and-density.md) |
| `.enabled(bool)` | `false` disables it |
| `.letter(Option<char>)` | The letter that reaches it, when the label is not a `Marked` one |
| `.description(words)` | More than the label says, for tools that read the window. Nobody sees it. |
| `.id(id)` | Keeps it the same control when its label changes, and lets an operation find it |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to it and on |
| Up, Left, Down, Right | choose the value before or behind at once, without the list |
| Enter, Space, F4, Alt+Up, Alt+Down | open the list, on the chosen value |
| Alt and its letter, on a Mac Ctrl+Option | go to it |

In the open list:

| Key | What happens |
| --- | --- |
| Up, Down, Home, End | go to another value |
| A letter | goes to the next value that begins with it |
| Enter, Space | take it |
| Escape | closes the list and leaves everything as it was |

## Take care

- Show the label above it, as in the example. In a [page of settings](Settings-page.md) that is done for you.
- The arrows send a message for each step. When a change costs much, do the work a little later.
- A list of more than twelve values scrolls with the wheel, the keys or a finger. For many there is the [choice with a search](Choice-with-search.md).
- A click beside the list closes it. Choosing the value that is chosen already sends no message.
- Whether the list is open is no state of your program, the select keeps it.
- Two or three values that fit on the page are quicker to read as [radio buttons](Checkbox-radio-switch.md).
