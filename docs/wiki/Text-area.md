# Text area

A text area takes several lines of text. It grows with them, and scrolls when there are more.

| Light | Dark |
| --- | --- |
| ![A field with the focus, three lines of a note in it and an explanation below](pictures/text-area-light.png) | ![The same in dark colours](pictures/text-area-dark.png) |

```rust
use iced::Task;
use iced::widget::{column, text};
use rcubes::Element;
use rcubes::input;
use rcubes::input::text_editor::{Action, Content};
use rcubes::theme::space;

#[derive(Default)]
struct Order {
    note: Content,
    sent: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Note(Action),
    Send,
}

fn view(order: &Order) -> Element<'_, Message> {
    column![
        input::text_area("Note", &order.note)
            .placeholder("What should we know?")
            .help("Ctrl+Enter sends it.")
            .on_action(Message::Note)
            .on_submit(Message::Send),
        order.sent.as_ref().map(|_| text("Sent.")),
    ]
    .spacing(space::LARGE)
    .into()
}
```

The program keeps the `Content`, and does with it what each `Action` says:

```rust
fn update(order: &mut Order, message: Message) -> Task<Message> {
    match message {
        // `action.is_edit()` says whether it changes the text, or only the caret.
        Message::Note(action) => order.note.perform(action),
        Message::Send => order.sent = Some(order.note.text()),
    }
    Task::none()
}
```

A field where something is wrong, one of a fixed height with more lines than it shows, and one that is disabled:

| Light | Dark |
| --- | --- |
| ![A field with a coloured edge and the reason below, a field with a scroll bar, and a field with a dotted edge](pictures/text-area-more-light.png) | ![The same in dark colours](pictures/text-area-more-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `text_area(label, content)` | A `TextArea` under its label. `input::text_editor` has the `Content` and the `Action`. |
| `.on_action(message)` | What is sent when somebody writes, marks something or moves the caret. Without it the field is disabled. |
| `.on_submit(message)` | What Ctrl+Enter sends, on a Mac Cmd+Enter |
| `.enter_submits()` | Enter does that, too, and Shift+Enter begins a new line |
| `.placeholder(example)` | An example while the field is empty |
| `.help(words)` | An explanation below the field |
| `.error(words)` | What is wrong, or `None`. It colours the edge and stands below the field, before the explanation. |
| `.lines(3..=8)` | How many lines it shows at least and at most. In between it grows. `5..=5` is a fixed height. |
| `.height(Length)` | The height in place of the lines. With `Fill` it takes all the room there is. |
| `.width(Length)` | The width. Without a call it takes all the room there is. |
| `.undo(false)` | Turns undo off for this field |
| `.menu(&EditMenu)` | A menu for the right mouse button, for this field alone. The `focus::Window` gives one to all fields, see [Undo and the menu](Text-field.md#undo-and-the-menu). |
| `.id(Id)` | The name for `focus` of iced |
| `.look(look::Field)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | leave the field; no tab is written |
| Enter | begins a new line |
| Ctrl+Enter, on a Mac Cmd | sends what `.on_submit(message)` says |
| Page up, Page down | go as many lines as are in sight, less one |
| Shift with an arrow, Page up, Home or End | marks |
| Ctrl+Backspace, Ctrl+Delete, on a Mac Option | delete a word |
| Ctrl+Home, Ctrl+End, on a Mac Option | go to the beginning and to the end of the text |
| Ctrl+A, Ctrl+C, Ctrl+X, Ctrl+V, on a Mac Cmd | select everything, copy, cut, paste |
| Ctrl+Z, on a Mac Cmd | takes the last step back |
| Ctrl+Y, Ctrl+Shift+Z, on a Mac Cmd | does it again |
| Menu key, Shift+F10 | open the menu at the caret, if there is one |
| Escape | takes the focus away; in a dialog or a popover it closes that instead |
| Alt and a letter, on a Mac Ctrl+Option | leads to the field, when the label marks a letter: `Marked::parse("&Note")`, see [Keyboard and focus](Keyboard-and-focus.md) |

## Mouse and finger

- The wheel scrolls the text. Where there is nothing more to scroll, the page around the field goes on.
- A finger scrolls, and a tap puts the caret there. Two taps mark a word.

## Take care

- **For undo the program gets actions as from any other key**: a click to the place, and what to put there. So it does each `Action` with the `Content` that it shows, as in the example, and needs nothing more.
- A `Content` with another text has no steps to take back. A program that cleans up the text after each action makes a part of the step of it.
- Send with Ctrl+Enter only what a button beside the field sends, too. Nobody sees the key, so name it in `.help(words)`.
- Make a new `Content` only when another text comes, for example another letter. One that is made with each view loses the caret.
- `access` gets the first 10,000 bytes of the text, and `…` when there is more.
- The text has one font and one colour. Bold words and pictures are not possible.
- For one line take a [text field](Text-field.md).
