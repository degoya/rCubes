# Undo

Takes back what your program did, step by step, with a name for each step. It is only logic and draws nothing: a [command](Commands.md) brings it into menus, tools and keys.

| Light | Dark |
| --- | --- |
| ![An open menu with Undo delete, Redo delete, Delete and Save, with their keys, above a short list, in light colours](pictures/undo-light.png) | ![The same in dark colours](pictures/undo-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/undo-high-contrast.png) | ![The same in light high contrast](pictures/undo-high-contrast-light.png) |

```rust
use iced::Fill;
use iced::widget::{Column, column, text};
use rcubes::Element;
use rcubes::command::{Command, Shortcuts};
use rcubes::focus::Window;
use rcubes::icon::Icon;
use rcubes::input::field;
use rcubes::menu_bar::{MenuBar, State, Title};
use rcubes::shortcut::Chord;
use rcubes::theme::space;
use rcubes::toolbar::toolbar;
use rcubes::undo::History;

#[derive(Debug, Clone)]
enum Message {
    Delete,
    Typed(String),
    Undo,
    Redo,
    Save,
    Menus(State),
}

/// What was changed, with what is needed for the way back.
enum Step {
    Deleted(usize, String),
    /// The other name: before undo the old one, after it the new one.
    Renamed(usize, String),
}

struct App {
    rows: Vec<String>,
    history: History<Step>,
    menus: State,
}

/// With signs on a Mac, in words elsewhere.
fn shown(chord: &Chord) -> String {
    chord.shown(|_key| None)
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            // Two can come at once, before the view has disabled the command. One row stays.
            Message::Delete if self.rows.len() > 1 => {
                if let Some(row) = self.rows.pop() {
                    let step = Step::Deleted(self.rows.len(), row);
                    self.history.add("delete", step);
                }
            }
            Message::Delete => {}
            // The field changes the first row. All letters are one step.
            Message::Typed(name) => {
                let before = std::mem::replace(&mut self.rows[0], name);
                let step = Step::Renamed(0, before);
                self.history.join("rename", step, |last, step| match last {
                    // The first of them knows the old name, so the new one goes.
                    Step::Renamed(0, _) => Ok(()),
                    _ => Err(step),
                });
            }
            Message::Undo => match self.history.undo() {
                Some(Step::Deleted(at, row)) => self.rows.insert(*at, row.clone()),
                Some(Step::Renamed(at, name)) => std::mem::swap(&mut self.rows[*at], name),
                None => {}
            },
            Message::Redo => match self.history.redo() {
                Some(Step::Deleted(at, _)) => drop(self.rows.remove(*at)),
                Some(Step::Renamed(at, name)) => std::mem::swap(&mut self.rows[*at], name),
                None => {}
            },
            // Here the program writes its file.
            Message::Save => self.history.mark_saved(),
            Message::Menus(state) => self.menus = state,
        }
    }

    fn commands(&self, shown: fn(&Chord) -> String) -> [Command<Message>; 4] {
        let keys = |keys: &str| keys.parse().ok();
        let history = &self.history;
        [
            Command::new("&Undo", history.can_undo().then_some(Message::Undo))
                .says(history.undo_label("Undo", |name| format!("Undo {name}")))
                .icon(Icon::Undo)
                .shortcut(keys("Ctrl+Z"), shown)
                .repeats(),
            Command::new("&Redo", history.can_redo().then_some(Message::Redo))
                .says(history.redo_label("Redo", |name| format!("Redo {name}")))
                .icon(Icon::Redo)
                .shortcut(keys("Ctrl+Y"), shown)
                .also(keys("Ctrl+Shift+Z"))
                .repeats(),
            // One row stays, for the field.
            Command::new("&Delete", (self.rows.len() > 1).then_some(Message::Delete))
                .icon(Icon::Delete)
                .shortcut(keys("Delete"), shown),
            Command::new("&Save", history.is_changed().then_some(Message::Save))
                .icon(Icon::Save)
                .shortcut(keys("Ctrl+S"), shown),
        ]
    }

    /// The program gives the `shown` above. A test gives one that is the same on every system.
    fn view(&self, shown: fn(&Chord) -> String) -> Element<'_, Message> {
        let all = self.commands(shown);
        let entries = all.iter().map(|command| command.entry().into()).collect();
        let edit = vec![Title::new("&Edit", entries)];
        let rows = self.rows.iter().map(|row| text(row).into());
        let page = column![
            MenuBar::new("Menus", edit, self.menus, Message::Menus),
            toolbar("Tools", "More tools", all.iter().map(Command::tool)),
            field("First row", &self.rows[0])
                .id("first-row")
                .on_input(Message::Typed),
            Column::with_children(rows).spacing(space::TINY),
        ];
        let page = page.spacing(space::MEDIUM).width(Fill).height(Fill);
        Shortcuts::new(Window::new(page), &all).into()
    }
}
```

## A step

`History` keeps the steps, and your program makes them and takes them back, because only it knows how. So a step is what suits your data:

- **What was changed**, as in the example. That is small, and it is the only way for something outside of the window, such as a file with another name or a letter in another folder.
- **The data as they were before**, for data that are small. Undo lends you the step, so change the two for each other with `std::mem::swap`, and the step is right for redo.

| Call | What it does |
| --- | --- |
| `History::new()` | Nothing was done yet, and what is there counts as saved |
| `.add(name, step)` | Something was done. What was undone before is gone then. |
| `.join(name, step, merge)` | The same for something that may belong to the last step, such as the next letter. `merge` puts it in there, or gives it back with `Err`, and it becomes a step of its own. |
| `.close()` | Nothing more goes into the last step, such as when a slider is let go |
| `.undo()`, `.redo()` | The step that your program takes back or does again now |
| `.can_undo()`, `.can_redo()` | Whether there is one |
| `.undo_label(plain, with)`, `.redo_label(plain, with)` | "Undo delete" in your language, or `plain` without a step |
| `.undo_names()`, `.redo_names()` | The names of all steps, the next one first, such as for a list to choose from |
| `.next_undo()`, `.next_redo()` | The next step, only to look at. For a program that names its steps anew when somebody chooses another language. |
| `.clear()` | Forgets all steps, such as after something that cannot be taken back |

## Saved or not

| Call | What it does |
| --- | --- |
| `.mark_saved()` | The data are saved as they are now |
| `.point()`, `.saved(point)` | For a program that saves while somebody goes on working: take the `Point` when you begin, and give it back when the file is written |
| `.is_changed()` | Whether the data are others than the saved ones |

Undo and redo lead back to what was saved, and then nothing is changed. When the saved data cannot be reached any more, because somebody took another way after an undo or because the step was too old, it stays changed until the next time it is saved. Nothing more is joined to a step that was saved.

## How much is kept

1,000 steps, unless you say otherwise. The oldest go first, and the newest one always stays.

| Call | What it does |
| --- | --- |
| `.steps(most)` | So many steps |
| `.bytes(most, size)` | So many bytes in all steps and their names. `size` says how many a step has, with the texts in it. |

## Beside the undo of a field

A [text field](Text-field.md) takes back its own letters. The two get along like this:

- While a field has the focus, Ctrl+Z and Ctrl+Y belong to it, also when it has nothing left. Else the last press of many would undo something quite different.
- The program hears of it as of any typing. With `.join` all of it is one step, as in the example: "Undo rename".
- The menu and the tool ask the program, also while a field has the focus. When the program puts another text into the field, the field forgets its own steps.
- With `.field_undo(false)` on the [`focus::Window`](Keyboard-and-focus.md) the fields leave the keys to the program, for one whose own steps are as small as words.

The [text editor](Text-editor.md), the [code editor](Code-editor.md) and the [picture with notes](Picture-with-notes.md) have steps of their own, too.

## Take care

- Give your text fields an `.id`. A field without one is known only by its place among the controls. When undo disables a tool above it, that place changes, and after a menu the field does not get the keyboard back.
- Take a step back at once, in the same `update`. If that fails, such as for a file that somebody else has removed, call `.redo()` and do nothing: then the step stands where it was.
- Add the step after the change, and only if something has changed.
- A name is a part of a sentence, "Undo **delete**". So the function that you give to `.undo_label` puts it at its place, which is another one in another language.
- A step that is put together out of several is one step of your own, such as `Step::All(Vec<Step>)`. Take its parts back from the last to the first.
