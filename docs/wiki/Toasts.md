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
| `.clear()` | Takes all away, for example when there is no way back any more |
| `Toast::new(words)` | One toast |
| `.action(words, action)` | Its button. The action can be of any type, here it is the deleted letter. |

A toast stands for 8 seconds (`STANDS`). The time stands still while the pointer or the focus is on it. Only one shows at a time, and the next one has its full time.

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
- What the button does must also be reached in another way, because the toast goes.
- What somebody has to know belongs into the [message bar](Message-bar.md).
