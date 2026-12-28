# Popover

Any content that opens at a control, above everything else. For a few options that are not worth a [dialog](Dialog.md).

| Light | Dark |
| --- | --- |
| ![A button with an open panel below it, in the panel a ticked checkbox and a switch, in light colours](pictures/popover-light.png) | ![The same panel in dark colours](pictures/popover-dark.png) |

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::float::Popover;
use rcubes::input;
use rcubes::theme::space;

#[derive(Default)]
struct App {
    open: bool,
    hidden: bool,
    preview: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Open,
    Close,
    Hidden(bool),
    Preview(bool),
}

fn update(app: &mut App, message: Message) {
    match message {
        Message::Open => app.open = true,
        Message::Close => app.open = false,
        Message::Hidden(on) => app.hidden = on,
        Message::Preview(on) => app.preview = on,
    }
}

fn view(app: &App) -> Element<'_, Message> {
    let options = input::button("Options", Some(Message::Open));
    let panel = app.open.then(|| {
        let (hidden, preview) = (!app.hidden, !app.preview);
        column![
            input::checkbox("Hidden files", app.hidden, Some(Message::Hidden(hidden))),
            input::switch("Preview", app.preview, Some(Message::Preview(preview))),
        ]
        .spacing(space::SMALL)
        .into()
    });
    let options = options.stop().expanded(app.open);
    Popover::new(options, "Options of the list", panel, Message::Close).into()
}
```

It opens below its control, or above it where it has no room and there is more. It always stays inside the window.

## Settings

| Call | What it does |
| --- | --- |
| `Popover::new(control, label, panel, on_close)` | `panel` is what is open now, `None` closes it. The label names the panel, nobody sees it. `on_close` comes with Escape and with a click beside it. |

There is nothing else to set. The panel is as wide as its content, so give the content a width where it has none of its own. See [Colours and themes](Colours-and-themes.md) for its colours.

## Keyboard

| Key | What happens |
| --- | --- |
| Enter, Space on the control | open it; the focus goes inside |
| Tab, Shift+Tab | go round inside of it |
| Alt and a letter, on a Mac Ctrl+Option | press the button or switch inside that has this letter, or lead to the field. While a button or a switch has the focus, the letter alone is enough. |
| Escape | closes it; the focus goes back to the control. A [list](Select.md) that is open inside closes first. |

## Take care

- The program keeps whether it is open. What the content does, such as a button "Apply", closes it only when your `update` does so.
- A click beside it closes it and does nothing else, also on its own button.
- The window needs a `focus::Window` round its content, or the focus does not go inside. See [Keyboard and focus](Keyboard-and-focus.md).
- Content that can be higher than the window goes into a `scrollable`, or its end is cut off.
- `.stop().expanded(open)` on the button says whether the panel is open. It changes nothing that is seen.
