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
| `.look(look::MessageBar)` | Draws it as your program does, see below |
| `Notice::new(kind, kind_words, words)` | One message. `kind_words` say what its icon shows, such as "Warning". Nobody sees them. |
| `.action(words, message)` | The one button of a `Notice`: what can be done about it |
| `Bar::at_action(function)` | What opens at the button of a message, such as a [popover](Popover.md). The function gets the message and the finished button, and gives back what stands in its place. |
| `note(kind, kind_words, words)` | No part of the bar: a hint that stays at its place in the page, with an edge in the colour of its kind. `.plain()` leaves its icon away. |
| `.icon(icon)` | Another icon for a `Notice` than that of its kind. Then `kind_words` say what this one shows. |

`notice::Kind` is `Info`, `Success`, `Warning` or `Danger`, the least important first. Each has an icon of its own, so nobody needs the colour. `Kind::ALL` has all four, and `.icon()` gives the [icon](Icons.md). It is not the `Kind` of the [buttons](Buttons.md).

## In the look of your program

```rust
/// The bar of this program: low, with small buttons.
fn own_bar() -> look::MessageBar {
    let small = look::Button::new(iced::widget::button::text)
        .padding([4, 8])
        .text(12);
    look::MessageBar::new(
        |theme, _| iced::widget::container::bordered_box(theme),
        |theme, kind| match kind {
            Kind::Danger => theme.palette().danger,
            _ => theme.palette().primary,
        },
    )
    .padding([4, 12])
    .spacing(8.0, 4.0)
    .text(13)
    .icon(16)
    .button(small.clone())
    .more(small.clone())
    .close(Icon::Close, small.padding(4).icon(16, 0.0))
    .focus(look::Focus::Program)
}

fn folder_is_gone() -> Element<'static, Message> {
    let notice = Notice::new(Kind::Danger, "Folder", "The folder is not there any more.");
    Bar::new([notice.icon(Icon::Folder)])
        .close("Put away", Message::Away)
        .look(own_bar())
        .into()
}
```

| Call of `look::MessageBar` | What it does |
| --- | --- |
| `look::MessageBar::new(style, colour)` | The ground, the edge and the corners by the `Kind` of the most important message, and the colour of each icon by its own |
| `.padding(padding)`, `.spacing(parts, buttons)`, `.lines(gap)` | From the edge to the content, between the parts and between two buttons, and between two messages |
| `.words(width)` | How wide the words get. Without it they take what the buttons leave. |
| `.narrow(width)` | With less room than this the buttons stand below the words, else 520. With 0 they never do. |
| `.text(size)`, `.font(font)`, `.icon(size)` | The words and the icon before them |
| `.button(look::Button)`, `.more(look::Button)` | The button of a message, and the one that shows the others |
| `.signs(signs)` | Two other signs for that button, or `None` for its words alone |
| `.close(sign, look::Button)`, `.tip(look::Tooltip)` | The cross, and a hint with its name |
| `.focus(Focus)` | The ring of all its buttons, or `Focus::Program` for a program that has the keyboard itself |

`look::MessageBar::default()` is the usual look, to change only a part of it. A button without a look of its own stays as it is.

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
