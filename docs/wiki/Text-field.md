# Text field

A text field takes one line of text. Its label stands above it and stays while somebody types.

| Light | Dark |
| --- | --- |
| ![A field for a name with the focus, a cross to empty it and an explanation below, and an empty field for mail with a pale example](pictures/text-field-light.png) | ![The same in dark colours](pictures/text-field-dark.png) |

```rust
use iced::Task;
use iced::widget::{column, container};
use iced::widget::operation::focus;
use rcubes::Element;
use rcubes::focus::Window;
use rcubes::input::{self, EditMenu, EditWords};
use rcubes::theme::space;

#[derive(Default)]
struct Letter {
    name: String,
    mail: String,
    wrong: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Name(String),
    Clear,
    Mail(String),
    Done,
}

fn view(letter: &Letter) -> Element<'_, Message> {
    let wrong = letter.wrong.then_some("An @ is missing.");
    column![
        input::field("Name", &letter.name)
            .id("name")
            .help("It stands above the letter.")
            .clear("Empty the name", Message::Clear)
            .on_input(Message::Name),
        input::field("Mail", &letter.mail)
            .placeholder("mia@example.org")
            .error(wrong)
            .on_input(Message::Mail)
            .on_submit(Message::Done),
    ]
    .spacing(space::LARGE)
    .into()
}
```

The program keeps the text and gives it in again:

```rust
fn update(letter: &mut Letter, message: Message) -> Task<Message> {
    match message {
        Message::Name(name) => letter.name = name,
        Message::Clear => {
            letter.name.clear();
            // The button is gone, so the field gets the focus back.
            return focus("name");
        }
        Message::Mail(mail) => (letter.mail, letter.wrong) = (mail, false),
        Message::Done => letter.wrong = !letter.mail.contains('@'),
    }
    Task::none()
}
```

What is wrong stands right below the field and goes with the next letter:

| Light | Dark |
| --- | --- |
| ![The field for mail has a red edge and says with an icon: An @ is missing.](pictures/text-field-error-light.png) | ![The same in dark colours](pictures/text-field-error-dark.png) |

A password with its button, a unit, and a field that is disabled:

| Light | Dark |
| --- | --- |
| ![Dots instead of a password and an eye behind them, a narrow field with cm behind it, and a disabled field with a dotted edge](pictures/text-field-more-light.png) | ![The same in dark colours](pictures/text-field-more-dark.png) |

## Undo and the menu

Ctrl+Z takes back what was written, in each field and without a call. The right mouse button opens a menu as soon as the program gives the words for it. It gives them once, for all fields of the window:

```rust
/// The words in the language of the program. One menu serves all fields.
fn edit_menu() -> EditMenu {
    EditMenu::new(EditWords {
        name: "Edit".to_owned(),
        undo: "&Undo".to_owned(),
        redo: "&Redo".to_owned(),
        cut: "Cu&t".to_owned(),
        copy: "&Copy".to_owned(),
        paste: "&Paste".to_owned(),
        delete: "&Delete".to_owned(),
        select_all: "Select &all".to_owned(),
    })
    // With signs on a Mac. The function gives the names of the keys in another language.
    .keys(|chord| chord.shown(|_key| None))
}

fn window(letter: &Letter) -> Element<'_, Message> {
    let page = container(view(letter)).padding(16);
    // What a program has round its content anyway.
    Window::new(page).field_menu(&edit_menu()).into()
}
```

| Light | Dark |
| --- | --- |
| ![A name is marked, and below it stands an open menu: undo, redo, cut, copy, paste, delete and select all, with their keys. Redo is pale.](pictures/text-field-menu-light.png) | ![The same in dark colours](pictures/text-field-menu-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/text-field-menu-high-contrast.png) | ![The same in light high contrast](pictures/text-field-menu-high-contrast-light.png) |

- A word with the blanks behind it is one step. A pause of two seconds, a paste and a cut begin a new one.
- The program gets the text as after a key, with `.on_input(message)`. What it makes of a key belongs to the step, such as capital letters.
- **Another text has no steps.** When the program fills the field, or empties it to take what was written, nothing before that comes back. The program has to answer a key at once: a text that comes later counts as another one.
- A field remembers up to 1,000 steps and 4 MB, as long as it is in the view.
- The menu disables what is not possible just now. In a password that is copy and cut, as long as the text is hidden. While `.reveal(name)` shows it, both work, with the keys, too.

## Settings

| Call | What it does |
| --- | --- |
| `field(label, text)` | A `Field` under its label. The text is lent, or a `String` that your view makes just now. |
| `.on_input(message)` | What is sent with the whole text after each change. Without it the field is disabled. |
| `.on_submit(message)` | What Enter sends |
| `.on_paste(message)` | What pasting sends, with the keys or from the menu, in place of `.on_input(message)`. It also gets the whole text. |
| `.on_leave(message)` | What Enter, Tab, a click elsewhere and a letter with Alt that leads elsewhere send, for a field that is there only while somebody types. The two keys do nothing else then. |
| `.on_cancel(message)` | What Escape sends, in place of `.on_leave(message)` |
| `.placeholder(example)` | An example while the field is empty |
| `.help(words)` | An explanation below the field |
| `.error(words)` | What is wrong, or `None`. It colours the edge and stands below the field, before the explanation. |
| `.unit(words)` | Stands behind the field |
| `.clear(name, message)` | A cross in the field while there is something in it. The program empties the text and gives the focus back. |
| `.secret()` | Dots instead of the text |
| `.untold()` | A screen reader does not get the text, though it can be seen: for a password that your program shows itself |
| `.reveal(name)` | The same with a button in the field that shows the text, for example `.reveal("Show the password")` |
| `.icon(Icon)` | A sign before the text. For a search take a [search field](Search-field.md). |
| `.undo(false)` | Turns undo off for this field. `.field_undo(false)` of the `focus::Window` does it for all of them. |
| `.menu(&EditMenu)` | A menu for this field alone. `.field_menu(&EditMenu)` of the `focus::Window` gives one to all of them. |
| `EditMenu::new(EditWords)` | The menu with its words. A letter may be marked, `"&Copy"`. |
| `EditMenu::keys(words)` | Shows the keys behind the entries |
| `EditMenu::look(look::Menu)` | Your own style for the menu |
| `.id(Id)` | The name for `focus` of iced |
| `.density(Density)` | The height, see [Distances and density](Distances-and-density.md) |
| `.look(look::Field)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |
| `.width(Length)` | The width with the unit. Without a call it takes all the room there is. |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous one; the cross and the eye are a stop of their own after the field |
| Enter | sends what `.on_submit(message)` says |
| Ctrl+A, Ctrl+C, Ctrl+X, Ctrl+V, on a Mac Cmd | select everything, copy, cut, paste; a secret text is neither copied nor cut |
| Ctrl+Z, on a Mac Cmd | takes the last step back |
| Ctrl+Y, Ctrl+Shift+Z, on a Mac Cmd | does it again |
| Menu key, Shift+F10 | open the menu, if there is one |
| Escape | takes the focus away; in a dialog or a popover it closes that instead |
| Alt and a letter, on a Mac Ctrl+Option | leads to the field, when the label marks a letter: `Marked::parse("&Name")`, see [Keyboard and focus](Keyboard-and-focus.md) |

## Take care

- A field that stays on its page does not tell whether somebody has left it: with `.on_leave(message)`, Tab stays in the field until the program takes it away. Check the text with each letter, with Enter, or when the page is saved.
- Say in `.error(words)` how to put it right. Do not call half a text wrong while somebody still types.
- What somebody must know belongs into `.help(words)`. A placeholder goes with the first letter.
- `.clear(name, message)` does not empty anything itself. Without the `focus` in the example the focus is lost, because the cross is gone.
- The name of the cross is for the keyboard and for tests, nobody sees it.
- With `.reveal(name)` the text is hidden again when somebody leaves the field and its button, with Escape, and when another window comes to the front. The program does not hear of it. A shown text stays out of `access`, too, and the keyboard of a tablet does not learn it.
- A field with the focus keeps Ctrl+Z also when there is nothing left to take back. So a shortcut of your program for its own undo works when no field has the focus, or with `.undo(false)`. See [Undo](Undo.md).
- Undo and the menu of the window are also in a [choice with search](Choice-with-search.md), behind [chips](Chips.md), in the number field of a [knob](Knob.md) and in the fields of a [ribbon](Ribbon.md). A panel of the ribbon that is `.led()` does not show while the menu is open.
- For several lines take a [text area](Text-area.md).
