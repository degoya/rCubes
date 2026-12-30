# Tooltip

Words that explain a control. They show when the pointer or the focus has rested on it for half a second.

| Light | Dark |
| --- | --- |
| ![A button with an icon has the focus, its explanation stands below it, in light colours](pictures/tooltip-light.png) | ![The same button and explanation in dark colours](pictures/tooltip-dark.png) |

```rust
use iced::widget::{container, row};
use rcubes::Element;
use rcubes::float::Tooltip;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::text::{Cut, shortened};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Save,
}

fn view(file: &str) -> Element<'_, Message> {
    let save = input::icon_button(Icon::Save, "Save", Some(Message::Save));
    let name = container(shortened(file).cut(Cut::Middle)).max_width(170);
    row![
        Tooltip::new(save, "Save. The old file stays as a copy for thirty days."),
        // Says nothing as long as the whole name has room.
        Tooltip::whole(name),
    ]
    .spacing(space::SMALL)
    .align_y(iced::Center)
    .into()
}
```

Round a [shortened text](Text.md), `Tooltip::whole` shows all of it, and nothing when it has room:

| Light | Dark |
| --- | --- |
| ![The whole name of a file stands below the shortened one, in light colours](pictures/tooltip-whole-light.png) | ![The same names in dark colours](pictures/tooltip-whole-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `Tooltip::new(control, words)` | Explains the control. When a text in it is shortened, the whole text stands before the words. |
| `Tooltip::whole(content)` | Shows only what is shortened in the content |
| `.look(look::Tooltip)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |
| `.drawn_keys()` | A shortcut between two backticks in the words is [drawn as keys](Drawn-keys.md) |
| `.above()` | Stands above the control, below it without a call. Where it has no room it takes the other side, if there is more. |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the control; its words show half a second later |
| Any key | takes the words away until the focus or the pointer comes anew |

## Take care

- A click takes the words away, too. Clicks go through them to what lies below.
- The keyboard shows it only round something that takes the focus. The name in the example is a plain text, so only the pointer shows all of it.
- A disabled control is passed over by the keyboard. The pointer still shows its words, so they can say why it is disabled.
- Put nothing there that somebody has to know: it is only for those who wait. A finger never shows it.
- An operation of your own, such as one of a test, finds what is explained by the name `EXPLAINED` and the words that show by the name `TOOLTIP`.
- It holds only text, in the size of a note and at most 340 wide. Longer text takes more lines. For anything else take a [popover](Popover.md).
