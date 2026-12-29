# Path bar

Where somebody is: the folders from the root to the open one, each a button, and a field to type a path.

| Light | Dark |
| --- | --- |
| ![The steps sftp://box/, data, anna, pictures and garden with an angle between them. The last one has the ring of the keyboard, and below them stands how much is in the folder, in light colours](pictures/path-bar-light.png) | ![The same in dark colours](pictures/path-bar-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/path-bar-high-contrast.png) | ![The same in light high contrast](pictures/path-bar-high-contrast-light.png) |

```rust
use iced::Task;
use iced::widget::operation::focus;
use rcubes::Element;
use rcubes::input::field;
use rcubes::path::{PathBar, remote};

#[derive(Debug, Clone)]
enum Message {
    Go(String),
    Edit,
    Type(String),
    Enter,
    Cancel,
}

struct Folder {
    /// The open folder on the server.
    path: String,
    /// What is being typed.
    typed: Option<String>,
}

impl Folder {
    fn view(&self) -> Element<'_, Message> {
        let typing = self.typed.as_deref().map(|typed| {
            field("Path", typed)
                .id("path")
                .on_input(Message::Type)
                .on_submit(Message::Enter)
                .on_cancel(Message::Cancel)
        });
        PathBar::new("Folder", remote("sftp://box", &self.path), Message::Go)
            .on_edit("Type a path", Message::Edit)
            .typing(typing)
            .below(["1,204 items, 310 GB free", "1,204 items"])
            .id("folder")
            .into()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(path) => self.path = path,
            Message::Edit => {
                self.typed = Some(self.path.clone());
                return focus("path");
            }
            Message::Type(typed) => self.typed = Some(typed),
            Message::Enter => {
                self.path = self.typed.take().unwrap_or_default();
                return focus("folder");
            }
            Message::Cancel => {
                self.typed = None;
                return focus("folder");
            }
        }
        Task::none()
    }
}
```

A step has a name and a key of your program, so it can be anything that lies in something else: a folder, a chapter, a group of settings. The first one is the root, and the last one is open.

When the steps have too little room, those at the start go, as few as possible. `…` stands for them and leads to the last one that is hidden, so one can walk up with it. The open one always stays; without room it loses letters in its middle, and a hint says all of it. The line below shows its shorter text when the long one has no room.

| Light | Dark |
| --- | --- |
| ![Too little room: … stands for the first folders and has the ring of the keyboard, in light colours](pictures/path-bar-narrow-light.png) | ![The same in dark colours](pictures/path-bar-narrow-dark.png) |

A click behind the last step asks your program for a field, and `.typing(…)` puts it in the place of the steps:

| Light | Dark |
| --- | --- |
| ![A field with the path to type in, the line below it stays, in light colours](pictures/path-bar-typing-light.png) | ![The same in dark colours](pictures/path-bar-typing-dark.png) |

The field is as high as the steps, so nothing moves. Its label is only told. A field with a look of its own keeps that, and may show its label:

```rust
/// A field with its label before it, 8 away, and a font of its own.
fn labelled() -> look::Field {
    look::Field::new(text_input::default)
        .place(look::Place::Beside(Length::Shrink, 8.0))
        .padding([1, 4])
        .text(13)
        .font(Font::MONOSPACE)
        .label(13)
}
```

Give it with `.typing(Some(field.look(labelled())))`. Its height is then that of its text and its padding.

## Steps of a path

These functions only read text. They look at no disk and work without a window.

| Call | What it gives |
| --- | --- |
| `local(path)` | The steps of a path of this machine, with a `PathBuf` as key. The root is `/`, `C:\` or `\\server\share\`. A path of Windows is read as such only on Windows. |
| `remote(place, path)` | The steps of a path with `/` on every system, such as one on a server. The root shows `place` and a `/`. The keys are the paths without `place`. |
| `archive(file, name, inside)` | The folders to an archive, the archive with the `name` you give it, and the folders in it. The key is a `Place`: a `Folder` outside or a path `Inside`. |
| `Step::new(name, key)` | A step of your own |

## Settings

| Call | What it does |
| --- | --- |
| `PathBar::new(label, steps, on_go)` | The label says what the steps are for. Nobody sees it. `on_go` gets the key of the step to open. |
| `.on_edit(words, message)` | Lets somebody type a path. The words are for a screen reader. Show the field then and give it the focus. |
| `.typing(field)` | The [field](Text-field.md) while somebody types, else `None`. Its label is not shown unless it has a look of its own. |
| `.below(texts)` | A line below the steps. The first text that has room is shown, so give the longest first. |
| `.side(element)` | Something of your own at the right, such as a count or a filter, 12 away. `look::PathBar::gap` sets another distance. |
| `.active(bool)` | For a window with several sides: the active one has names in the accent and a mark at its left |
| `.id(id)` | Lets your program bring the focus here |
| `.density(Density)` | The height, see [Distances and density](Distances-and-density.md) |
| `.look(look::PathBar)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |

## Keyboard

All steps together are one stop. It begins on what is open.

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the steps and on |
| Left, Right | go to the step before or behind; behind the last one is the room for typing |
| Home, End | go to the first or the last of them |
| Enter, Space | open the step, or let you type |
| Escape | gives up a click that is still held |

## Take care

- Give the focus to the field when it comes, and back to the bar when it goes, as in the example.
- Say with the [error](Text-field.md) of the field when there is no such folder.
- While a folder is still being read, say so in the line below, so that nobody takes the number for the last one.
- The last step sends its key, too. Read the folder anew then.
- Put a comma between two numbers as your language does. The library adds no words.
