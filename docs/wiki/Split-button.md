# Split button

One part does the usual thing at once. The arrow behind it opens what else there is.

| Light | Dark |
| --- | --- |
| ![A button in two parts with its menu open, in light colours](pictures/split-button-light.png) | ![The same in dark colours](pictures/split-button-dark.png) |

```rust
use rcubes::Element;
use rcubes::float::{Entry, Item, Menu};
use rcubes::icon::Icon;
use rcubes::input::{self, Kind};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Send,
    SendLater,
    Draft,
    Open,
    Close,
}

fn ways() -> Vec<Item<Message>> {
    vec![
        Entry::new("Send &later", Some(Message::SendLater)).into(),
        Entry::new("Keep as a &draft", Some(Message::Draft)).into(),
    ]
}

fn view(is_open: &bool) -> Element<'_, Message> {
    let send = input::button("Send", Some(Message::Send))
        .kind(Kind::Main)
        .icon(Icon::Send);
    // The words name the arrow and its menu.
    let words = "Other ways to send";
    let send = input::split_button(send, words, Some(Message::Open)).open(*is_open);
    Menu::new(send, words, is_open.then(ways), Message::Close).into()
}
```

The program keeps whether the menu is open, as with every [menu](Menu.md). In place of the menu a [popover](Popover.md) may stand round it.

## Settings

| Call | What it does |
| --- | --- |
| `split_button(button, words, message)` | Makes a `SplitButton` from a [`Button`](Buttons.md). The words name the arrow, in its hint and for a screen reader. The message opens; `None` disables the arrow alone. |
| `.open(bool)` | Whether it is open now |
| `.look(look::SplitButton)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |

Icon, `.kind(Kind)`, `.density(Density)`, `.width(Length)` and `.on(bool)` are those of the button. The width is that of both parts. A button with an icon alone gets its name as a hint, too.

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the one part and to the other |
| Space, Enter | press the part with the focus: do it, or open |
| Alt+Down, Alt+Up, F4 | open from each of the two parts |

## Take care

- The first part does what most people want. What it does also belongs into the menu when its words do not say it.
- Where no choice is the usual one, take a button with a [menu](Menu.md) instead.
- In a [ribbon](Ribbon.md) a command has its own way to be split.
