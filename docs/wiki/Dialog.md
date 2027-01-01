# Dialog and question

A dialog lies over the page and waits for an answer. A `question` has only words, a `dialog` any content.

| Light | Dark |
| --- | --- |
| ![A question lies over the dimmed page. The focus is on "Cancel", the button "Delete the folder" is red, in light colours](pictures/dialog-light.png) | ![The same question in dark colours](pictures/dialog-dark.png) |

```rust
use iced::Fill;
use iced::widget::{column, container};
use rcubes::Element;
use rcubes::focus::Window;
use rcubes::input::{self, field};
use rcubes::layout::{Buttons, Dialog, dialog, over, question};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Ask(Open),
    Name(String),
    Close,
    Delete,
    Rename,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Open {
    Delete,
    Rename,
}

struct App {
    open: Option<Open>,
    name: String,
}

fn view(app: &App) -> Element<'_, Message> {
    let page = column![
        input::button("Rename the folder", Some(Message::Ask(Open::Rename))),
        input::button("Delete the folder", Some(Message::Ask(Open::Delete))),
    ];
    let page = container(page.spacing(space::SMALL)).padding(space::LARGE);
    let dialog = app.open.map(|open| match open {
        Open::Delete => delete(),
        Open::Rename => rename(&app.name),
    });
    // Always `over`, also without a dialog.
    Window::new(over(page.width(Fill).height(Fill), dialog)).into()
}

fn delete<'a>() -> Dialog<'a, Message> {
    let buttons = Buttons::new()
        .danger("Delete the folder", Some(Message::Delete))
        .cancel("Cancel", Message::Close);
    question("Delete “Letters”?", "Its 12 files cannot be brought back.")
        .buttons(buttons)
        .close("Close", Message::Close)
}
```

A dialog with a field in it. The focus begins in the field:

| Light | Dark |
| --- | --- |
| ![A dialog with a field for a new name and the buttons "Rename" and "Cancel", in light colours](pictures/dialog-content-light.png) | ![The same dialog in dark colours](pictures/dialog-content-dark.png) |

```rust
fn rename(name: &str) -> Dialog<'_, Message> {
    let named = (!name.is_empty()).then_some(Message::Rename);
    let mut input = field("New name", name).on_input(Message::Name);
    if named.is_some() {
        input = input.on_submit(Message::Rename);
    }
    let buttons = Buttons::new()
        .accept("Rename", named)
        .cancel("Cancel", Message::Close);
    dialog("Rename the folder", input)
        .buttons(buttons)
        .close("Close", Message::Close)
}

fn update(app: &mut App, message: Message) {
    match message {
        Message::Ask(open) => app.open = Some(open),
        Message::Name(name) => app.name = name,
        // Here the program would also do it.
        Message::Close | Message::Delete | Message::Rename => app.open = None,
    }
}
```

## Settings

| Call | What it does |
| --- | --- |
| `question(title, words)` | A `Dialog` that only says something |
| `dialog(title, content)` | A `Dialog` with any content, for example a [page of settings](Settings-page.md) |
| `over(page, dialogs)` | The page with the dialogs that are open, the last one on top |
| `.buttons(Buttons)` | Its [row of buttons](Row-of-buttons.md) |
| `.close(name, message)` | The cross in the corner, and what Escape sends. Nobody sees the name. |
| `.width(f32)` | How wide it gets at most, 480 without a call |
| `.fixed()` | The content does not scroll, for one that does it itself, such as a table |
| `.fills()` | As large as the window lets it, and the content is fixed |
| `.fills_height()` | As high as the window lets it and no wider than `.width(…)`, for a long list. The content is fixed. |
| `.head(view)` | Something of your own in the place of the title, which still names the dialog |
| `.look(look::Dialog)` | Your own card, distances and buttons, and who has the keys, see [Look of your program](Look-of-your-program.md) |
| `.density(Density)` | The height of its buttons. One that was given to the `Buttons` before does not count. |
| `.unasked()` | For a question that comes by surprise: it takes no key but Escape until the keys have rested for 0.4 seconds, or until a click |
| `.id(id)` | Names it whatever its title says |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | stay in the dialog; the cross comes last |
| Left, Right, Up, Down | go from button to button, see [Row of buttons](Row-of-buttons.md) |
| Space, Enter | press the button with the focus |
| A letter | presses the button that marks it, also without Alt while the focus is on a button |
| Escape | sends the message of `.close(…)`, else that of Cancel, else nothing |
| Up, Down, Page Up, Page Down | scroll the content when nothing in the dialog uses the key |

The focus begins on the first control of the content, else on the first button. With `Buttons::danger` it begins on the safe answer. Afterwards it is back where it was.

No other key goes on to the page or to the program while a dialog is open. Where the program has to have all of them, there is `look::Dialog::focus` with `Focus::Program`: then the dialog only draws, and Tab, Enter, Escape and the letters are up to you.

## Take care

- Always call `over`, also without a dialog. Then the page keeps its scrolling, its caret and its focus. It goes inside of the `Window`, see [Keyboard and focus](Keyboard-and-focus.md).
- For 0.4 seconds after it opens a dialog takes no click, because it may be the second one of a double click. It reads the real clock, so a [test](Testing.md) has to wait that long before it clicks. Keys need no waiting, except with `.unasked()`: there a test waits before its first key, too.
- A click beside the dialog does nothing.
- Enter in a field does not press the main button. Give the field the message with `.on_submit(…)`, as above.
- The title names the dialog. One with another title is a new dialog and begins anew. When a title changes while it is open, give it an `.id(…)`. It has at most three lines, the rest is cut.
- Without `.close(…)` and without Cancel, Escape does nothing.
- In a low window the content scrolls, while the title and the buttons stay. In a very low one little of the content is left to see.
- While a dialog is open, nobody reaches a [toast](Toasts.md) below it.
