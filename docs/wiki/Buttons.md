# Buttons

A button does something at once. Its kind says how important that is.

| Light | Dark |
| --- | --- |
| ![Five buttons in light colours, the first one has the focus](pictures/buttons-light.png) | ![The same buttons in dark colours](pictures/buttons-dark.png) |

```rust
use iced::widget::row;
use rcubes::Element;
use rcubes::icon::Icon;
use rcubes::input::{self, Kind};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Save,
    Copy,
    Help,
    Delete,
    Refresh,
}

fn view(changed: &bool) -> Element<'_, Message> {
    row![
        // Without a message it is disabled.
        input::button("Save", changed.then_some(Message::Save))
            .kind(Kind::Main)
            .icon(Icon::Save),
        input::button("Copy", Some(Message::Copy)),
        input::button("Explain", Some(Message::Help)).kind(Kind::Quiet),
        input::button("Delete", Some(Message::Delete)).kind(Kind::Danger),
        input::icon_button(Icon::Refresh, "Refresh", Some(Message::Refresh)),
    ]
    .spacing(space::SMALL)
    .into()
}
```

Disabled, a button has no fill, pale words and a dotted edge, so it can be told without colours:

| Light | Dark |
| --- | --- |
| ![The first button is disabled, in light colours](pictures/buttons-disabled-light.png) | ![The first button is disabled, in dark colours](pictures/buttons-disabled-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `button(words, message)` | A button with words. `None` as the message disables it. |
| `icon_button(icon, name, message)` | Square and quiet, only an icon. The name is for the keyboard and for tests, nobody sees it. |
| `color_button(…)` | Shows a colour before its words, see [Colour picker](Colour-picker.md). |
| `.kind(Kind)` | `Main`, `Secondary` (without a call), `Quiet` or `Danger` |
| `.icon(Icon)` | An icon before the words, see [Icons](Icons.md) |
| `.density(Density)` | The height, see [Distances and density](Distances-and-density.md) |
| `.look(look::Button)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |
| `.width(Length)` | As wide as its words without a call |
| `.stop()` | The `Stop` round the `Button`, to give it an `id` or a description |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous button; disabled ones are passed over |
| Space, Enter | press it |
| Alt and a letter, on a Mac Ctrl+Option | press it, when the words mark a letter: `Marked::parse("&Save")`, see [Keyboard and focus](Keyboard-and-focus.md) |

## Take care

- At most one `Kind::Main` in a group.
- The words of a `Kind::Danger` name the deed: "Delete 3 files", not "OK". Red alone says nothing.
- An `icon_button` needs a [tooltip](Tooltip.md) with its name.
- When the words of a button change, it counts as another button and loses the focus. One that stays the same, such as "Play" and "Pause", needs an `id` on its `.stop()`.
