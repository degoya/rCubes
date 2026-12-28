# Message bar

Says what stays until somebody acts, such as a full disk. It shows the most important message and how many more there are.

| Light | Dark |
| --- | --- |
| ![A bar with a warning, its icon and the buttons "and 2 more" and "Clean up", in light colours](pictures/message-bar-light.png) | ![The same bar in dark colours](pictures/message-bar-dark.png) |

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::focus::Marked;
use rcubes::notice::{Bar, Kind, Notice};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    CleanUp,
    More,
    Away,
}

#[derive(Default)]
struct App {
    open: bool,
    away: bool,
}

fn view(app: &App) -> Element<'_, Message> {
    let notices = [
        Notice::new(Kind::Info, "Information", "A new version is there."),
        Notice::new(Kind::Success, "Done", "All letters were sent."),
        Notice::new(Kind::Warning, "Warning", "The disk is almost full.")
            .action(Marked::parse("&Clean up"), Message::CleanUp),
    ];
    let bar = Bar::new(notices.into_iter().filter(|_| !app.away))
        .more(|count| format!("and {count} more"), app.open, Message::More)
        .close("Put away", Message::Away);
    column![bar, "Here is the page."]
        .spacing(space::MEDIUM)
        .into()
}

fn update(app: &mut App, message: Message) {
    match message {
        Message::CleanUp => println!("Something is cleaned up."),
        Message::More => app.open = !app.open,
        Message::Away => app.away = true,
    }
}
```

Open, the others stand below, the most important first:

| Light | Dark |
| --- | --- |
| ![The bar shows a warning, a success and an information, in light colours](pictures/message-bar-open-light.png) | ![The same three messages in dark colours](pictures/message-bar-open-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `Bar::new(notices)` | The bar with its messages in any order. Of one kind the first one counts more. |
| `.more(words, open, message)` | The button that opens the others. `words` get the number of the others. The program keeps whether they are open. |
| `.close(name, message)` | The cross that puts the whole bar away. Nobody sees its name. |
| `.density(Density)` | The height of the buttons, see [Distances and density](Distances-and-density.md) |
| `Notice::new(kind, kind_words, words)` | One message. `kind_words` say what its icon shows, such as "Warning". Nobody sees them. |
| `.action(words, message)` | The one button of a `Notice`: what can be done about it |

`notice::Kind` is `Info`, `Success`, `Warning` or `Danger`, the least important first. Each has an icon of its own, so nobody needs the colour. `Kind::ALL` has all four, and `.icon()` gives the [icon](Icons.md). It is not the `Kind` of the [buttons](Buttons.md).

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous button of the bar |
| Space, Enter | press it |
| Alt and a letter, on a Mac Ctrl+Option | press the button of a message, when its words mark a letter: `Marked::parse("&Clean up")` |

## Take care

- Always leave the `Bar` in the view. Without a message it has no height, and the page below keeps its state.
- Without `.more(…)` only the first message shows, and nothing says that there are others.
- The cross belongs to the bar, not to one message.
- In a narrow bar, as in the pictures, the buttons stand below the words. In a wide one they stand beside them.
- What may go unseen, such as "Deleted" with a way back, belongs into the [toasts](Toasts.md).
