# Keyboard and focus

In iced only text fields take keys, and only after a click or when the program gives them the focus. With `Window` round the content, every block here can be reached and used without a mouse.

| Light | Dark |
| --- | --- |
| ![A field, a switch with the ring of the focus and a button, their letters are underlined, in light colours](pictures/keyboard-light.png) | ![The same in dark colours](pictures/keyboard-dark.png) |

The picture shows the window while Alt is held.

```rust
use iced::Center;
use iced::widget::{column, row, toggler};
use rcubes::Element;
use rcubes::access::Role;
use rcubes::focus::{Label, Stop, assign};
use rcubes::input::{self, Kind, field};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Name(String),
    News(bool),
    Save,
}

fn view(news: &bool) -> Element<'_, Message> {
    // Each text gets a letter of its own, in any language. "&Save" asks for the s.
    let words = assign(&["Name", "News", "&Save"]);
    // A control of iced alone is out of reach. The stop gives it the ring, the keys and a name.
    let news = Stop::toggle(
        row![
            // no-keyboard: the stop goes round it and its words
            toggler(*news).on_toggle(Message::News),
            Label::new(words[1].clone()),
        ]
        .spacing(space::SMALL)
        .align_y(Center),
        words[1].text.clone(),
        Some(Message::News(!news)),
    )
    .role(Role::Switch)
    .checked(*news)
    .letter(words[1].letter);
    column![
        field(words[0].clone(), "Mia Example").on_input(Message::Name),
        news,
        input::button(words[2].clone(), Some(Message::Save)).kind(Kind::Main),
    ]
    .spacing(space::MEDIUM)
    .into()
}
```

`Window` goes round this view, as in [Getting started](Getting-started.md).

## Keys

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous control, and round at the end |
| Alt and a letter, on a Mac Ctrl+Option | press a button or a switch, or lead to a field. When two controls have the same letter, it goes from one to the other. |
| Space, Enter | press a button; Space switches |
| Arrows | choose, move a slider, or go between the buttons of a [row of buttons](Row-of-buttons.md) |
| Alt alone, F10 | lead to the [menu bar](Menu-bar.md) or to the [ribbon](Ribbon.md), if the window has one |
| Escape | closes what is open |

Each page of a block names its own keys. The ring shows for the keyboard. A click takes the focus away, and Tab goes on from there. A text field has a thicker edge instead of the ring, also after a click.

## Settings

| Name | What it does |
| --- | --- |
| `Window::new(content)` | Goes round everything in a window. Each window has its own. |
| `.leads(false)` | The program leads the keyboard itself: the window uses no Tab, Escape or Alt and moves no focus. What it shows while something is [dragged](Dragging.md) and the menu of the fields go on. |
| `.field_menu(&EditMenu)`, `.field_undo(false)` | A menu for the right mouse button in all text fields, and no undo in them, see [Undo and the menu](Text-field.md#undo-and-the-menu) |
| `Marked::parse("&Save")` | Reads the letter out of a text. `&&` is a plain `&`. A plain text has no letter. |
| `assign(&[…])` | Gives each text a letter that is still free, for texts in any language. When none is free, the text stays without one. |
| `Label::new(marked)` | Draws a text whose letter is underlined while Alt is held. It stays on one line without `.wrap()`; `.size(size)` sets its size. |
| `Stop::button(…)`, `Stop::toggle(…)`, `Stop::choice(…)`, `Stop::field(…)` | Make a control of iced or of your own reachable. `neighbours` finds the options before and after the chosen one for `Stop::choice`. |
| `Area::new(content, title)` | Keeps the focus inside, for a dialog of your own. [Dialog](Dialog.md) has it already. |
| `within(window, operation)` | Gives the focus in one of several windows. That window needs `.id(window)` on its `Window`. |

Settings of a `Stop`:

| Call | What it does |
| --- | --- |
| `.id(id)` | Names the control, whatever its label says |
| `.letter(Option<char>)` | The letter that reaches it |
| `.enabled(bool)` | A disabled one is passed over |
| `.safe()` | The answer that loses nothing: an `Area` opens with the focus on it |
| `.role(Role)`, `.checked(bool)`, `.mixed()`, `.expanded(bool)`, `.invalid(bool)`, `.value(words)`, `.description(words)` | What it says about itself, see [Accessibility](Accessibility.md) |

## Take care

- A control is known by its `id`, and without one by its label. When that changes, it counts as another control and loses the focus. It also loses the focus when it is disabled. So nobody presses "Delete" with the second Space that was meant for "Save".
- A key that a block used is captured. Listen with `iced::event::listen`, which tells you only of keys that nobody used.
- Keep the shape of a view the same. A wrapper that is there only sometimes costs scrolling, caret and focus.
