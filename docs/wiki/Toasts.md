# Toasts

A short word at the foot of the window that goes by itself, best with a way back.

| Light | Dark |
| --- | --- |
| ![A toast says that a letter was deleted and has the button "Undo" and a cross, in light colours](pictures/toasts-light.png) | ![The same toast in dark colours](pictures/toasts-dark.png) |

```rust
use std::time::Instant;

use iced::widget::{column, container, stack};
use iced::{Fill, Task};
use rcubes::Element;
use rcubes::focus::{Marked, Window};
use rcubes::input;
use rcubes::notice::{Event, Toast, Toasts};
use rcubes::theme::{Density, space};

#[derive(Debug, Clone)]
enum Message {
    Delete,
    Toast(Event),
}

struct App {
    letters: Vec<&'static str>,
    toasts: Toasts<&'static str>,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Delete => {
            if let Some(letter) = app.letters.pop() {
                let toast = Toast::new(format!("“{letter}” was deleted."))
                    .action(Marked::parse("&Undo"), letter);
                app.toasts.push(toast, Instant::now());
            }
        }
        // The letter comes back only when “Undo” was pressed.
        Message::Toast(event) => {
            let undone = app.toasts.update(event, Instant::now());
            app.letters.extend(undone);
        }
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let delete = input::button("Delete the last letter", Some(Message::Delete));
    let page = column![delete, iced::widget::text(app.letters.join(", "))];
    let page = container(page.spacing(space::SMALL)).padding(space::LARGE);
    let toast = app.toasts.view("Close", Density::Normal, Message::Toast);
    Window::new(stack![page.width(Fill).height(Fill), toast]).into()
}
```

## Settings

| Call | What it does |
| --- | --- |
| `Toasts::default()` | All that wait to be seen. The program keeps it. |
| `.push(toast, now)` | Shows a toast when those before it are gone |
| `.update(event, now)` | Follows an `Event` of the view. It returns the action when its button was pressed. |
| `.view(close, density, message)` | The layer with the first toast. `close` is the name of the cross, nobody sees it. |
| `.shown()` | The words of the toast that shows now |
| `.replace(toast, now)` | Shows a toast at once in the place of the one that shows. Those that wait go on waiting. |
| `.look(look::Toasts)` | Draws them as your program does, see below. It gives `PaintedToasts`, which has the same `.view(…)`. |
| `.clear()` | Takes all away, for example when there is no way back any more |
| `Toast::new(words)` | One toast |
| `.action(words, action)` | Its button. The action can be of any type, here it is the deleted letter. |

A toast stands for 8 seconds (`STANDS`). The time stands still while the pointer or the focus is on it. Only one shows at a time, and the next one has its full time.

## In the look of your program

```rust
/// The toasts of this program: wider, with a button that is only words.
fn own_toasts() -> look::Toasts {
    let flat = || look::Button::new(iced::widget::button::text).padding([4, 10]);
    look::Toasts::new(iced::widget::container::dark)
        .padding([6, 12])
        .spacing(12.0)
        .text(13)
        .widest(720.0)
        .button(flat().text(13))
        .close(Icon::Close, flat().icon(13, 0.0))
        .focus(look::Focus::Program)
}

/// “Undo” is always about the last letter, so its toast does not wait for the one before.
fn deleted(app: &mut App, letter: &'static str) {
    let toast = Toast::new(format!("“{letter}” was deleted."));
    let toast = toast.action(Marked::parse("Undo"), letter);
    app.toasts.replace(toast, Instant::now());
}

fn own_layer(app: &App) -> Element<'_, Message> {
    let toasts = app.toasts.look(own_toasts());
    toasts.view("Close", Density::Normal, Message::Toast)
}
```

| Call of `look::Toasts` | What it does |
| --- | --- |
| `look::Toasts::new(style)` | The ground, the edge and the corners. The style is that of a container of iced, and its text colour is that of the words. |
| `.padding(padding)`, `.spacing(dots)` | From the edge to the content, and between the words and the buttons |
| `.margin(padding)` | From a toast to the edges of the window, else 24 on all sides |
| `.widest(width)` | How wide a toast gets, else 440 |
| `.fills()` | Always as wide as that. Without it a toast is only as wide as its words and buttons need. |
| `.words(width)` | How wide the words get. Without it they take what the buttons leave. |
| `.narrow(width)` | With less room than this the button stands below the words, else 260. With 0 it never does. |
| `.text(size)`, `.font(font)` | The words |
| `.button(look::Button)` | Its button |
| `.close(sign, look::Button)` | The cross |
| `.focus(Focus)` | The ring of both buttons, or `Focus::Program` for a program that has the keyboard itself |

`look::Toasts::default()` is the usual look, to change only a part of it. A button without a look of its own stays as it is.

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | reach its buttons after those of the page |
| Space, Enter | press the button |
| Alt and the letter of its button, on a Mac Ctrl+Option | press it at once, from anywhere in the window |

A toast never takes the focus by itself. When it goes with the focus on it, the focus is back where it was.

## Take care

- The layer lies over the page with `stack!`, inside of the `Window`, see [Keyboard and focus](Keyboard-and-focus.md). The page has to fill the window, because a stack is as large as its first layer.
- Leave the layer in the view when there is nothing to show.
- [Dialogs](Dialog.md) belong above it: `over(stack![page, toast], dialog)`. While a dialog is open, neither the keyboard nor the pointer reaches the toast, and its time runs on. So its way back may be gone when the dialog closes.
- With `Focus::Program` neither Tab nor Alt with a letter gets to a toast. Give its way back a key of your own, such as Ctrl+Z.
- With `.replace(…)` the way back of the toast before is gone at once.
- What the button does must also be reached in another way, because the toast goes.
- What somebody has to know belongs into the [message bar](Message-bar.md).
