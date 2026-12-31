# Renaming

Another name for a row of a [List](List.md), a [Tree](Tree.md) or a [Table](Table.md), typed where the name stands.

| Light | Dark |
| --- | --- |
| ![Four files. In the row of the third one is a field with "plan.pdf", of which "plan" is marked, in light colours](pictures/renaming-light.png) | ![The same in dark colours](pictures/renaming-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/renaming-high-contrast.png) | ![The same in light high contrast](pictures/renaming-high-contrast-light.png) |

```rust
use iced::widget::{row, text};
use iced::Center;
use rcubes::Element;
use rcubes::icon::{Icon, icon};
use rcubes::list::{Arrows, Chosen, Event, Keys, List, Naming, Rename, stem};
use rcubes::theme::space;

struct File {
    id: u32,
    name: String,
}

struct App {
    files: Vec<File>,
    chosen: Chosen<u32>,
    /// The file that gets another name, and what is typed so far.
    typed: Option<(u32, String)>,
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    List(Event<u32>),
    /// F2, a button or a menu.
    Rename,
    Name(Naming),
}

impl App {
    fn keys(&self) -> Keys<'_, u32> {
        Keys::new(self.files.len(), |row| self.files[row].id)
    }

    fn view(&self) -> Element<'_, Message> {
        let line = |at: usize| {
            let name = text(&self.files[at].name);
            let line = row![icon(Icon::File, 16), name];
            line.spacing(space::SMALL).align_y(Center).into()
        };
        let name = |at: usize| self.files[at].name.clone();
        let rename = self.typed.as_ref().map(|(id, typed)| {
            // The icon and the gap behind it stay in sight.
            Rename::new(*id, "New name", typed, Message::Name)
                .after(16.0)
                .marks(stem(typed))
        });
        List::new("Files", self.keys(), &self.chosen, name, line)
            .on_event(Message::List)
            .slow_clicks()
            .rename(rename)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::List(Event::Rename(id)) => self.begin(id),
            Message::List(event) => {
                let mut chosen = self.chosen.clone();
                chosen.follow(&event, Arrows::Choose, &self.keys());
                self.chosen = chosen;
            }
            Message::Rename => {
                if let Some(id) = self.chosen.cursor() {
                    self.begin(*id);
                }
            }
            Message::Name(Naming::Typed(name)) => {
                if let Some((_, typed)) = &mut self.typed {
                    *typed = name;
                }
            }
            Message::Name(Naming::Drop) => self.typed = None,
            // Enter, and here also whoever goes elsewhere.
            Message::Name(_) => self.take(),
        }
    }

    fn begin(&mut self, id: u32) {
        let file = self.files.iter().find(|file| file.id == id);
        self.typed = file.map(|file| (id, file.name.clone()));
    }

    fn take(&mut self) {
        let Some((id, name)) = self.typed.take() else {
            return;
        };
        let file = self.files.iter_mut().find(|file| file.id == id);
        if let Some(file) = file.filter(|_| !name.is_empty()) {
            file.name = name;
        }
    }
}
```

The field is there as long as your program gives a `Rename` to the list. It gets the keyboard at once, and afterwards the list has it again and stands where it was.

## Settings

| Call | What it does |
| --- | --- |
| `List::rename(Option<Rename>)`, `Tree::rename(…)` | The field over the row. In a tree it begins behind the arrow. |
| `Table::rename(column, Option<Rename>)` | The field in this column of the row. Where the column has no room, the field takes the whole row. |
| `.slow_clicks()` | Two slow clicks on a row send `list::Event::Rename`, also for a tree and a table |
| `Rename::new(key, label, text, message)` | The row, what the field is called for a screen reader, what stands in it, and what is sent |
| `.after(width)` | So much of the row stays in sight before the field, such as an icon with its gap |
| `.width(width)` | How wide the field is at most |
| `.marks(letters)` | Only so many letters are marked at the beginning, else all. `stem(name)` counts those before the ending of a file. |
| `.error(Option<words>)` | Why the row cannot have this name. It stands below the field. Call it with `None` while all is well. |
| `.look(look::Field)` | Your own style, see [Look of your program](Look-of-your-program.md) |

| `Naming` | When it comes |
| --- | --- |
| `Naming::Typed` | The text changed |
| `Naming::Take` | Enter |
| `Naming::Drop` | Escape |
| `Naming::Left` | Tab, or a press elsewhere. Windows takes the name then. |
| `Naming::Gone` | The row was scrolled out of sight, or it is no longer there |

## Keyboard

| Key in the field | What happens |
| --- | --- |
| Letters, Left, Right, Home, End | write and go through the name, not through the list |
| Enter | takes the name |
| Escape | drops it, and closes nothing else |
| Tab | leaves the field |

A key such as F2 belongs to your program: listen for it, and rename the row of `Chosen::cursor`.

## Take care

- Each of Enter, Escape and leaving comes once. If the name cannot be taken, keep giving the `Rename`: the field has the keyboard again.
- After `Naming::Gone` you still have what was typed. Take it, drop it, or do nothing: then the field is there again when the row comes back into sight.
- Two slow clicks are two clicks on the only chosen row, more than half a second apart. Another half second passes before the event, because a double click opens the row.
- The field is as high as the row allows. In low rows give it a look with little padding.
- Whether a name is free is for your program to find out. Say it with `.error`.
