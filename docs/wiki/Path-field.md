# Path field

A field for a path to a file or a folder, with a button to look for it.

| Light | Dark |
| --- | --- |
| ![A field with /media/pictures/2027 and the button Browse, which has the focus](pictures/path-field-light.png) | ![The same in dark colours](pictures/path-field-dark.png) |
| ![The field has a red edge, below it stands that there is no such folder](pictures/path-field-wrong-light.png) | ![The same in dark colours](pictures/path-field-wrong-dark.png) |

```rust
use std::path::Path;

use rcubes::Element;
use rcubes::input;
use rcubes::pick;

struct Export {
    folder: String,
    /// The window of the system is open.
    asks: bool,
    /// Whether the folder is there. The program looks once after a change, not in the view.
    exists: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Folder(String),
    Browse,
    /// The window of the system has closed.
    Chosen(Option<String>),
}

fn view(export: &Export) -> Element<'_, Message> {
    // While the window is open there is no second one.
    let browse = (!export.asks).then_some(Message::Browse);
    pick::path(
        "Folder",
        &export.folder,
        input::button("Browse …", browse),
    )
    .error((!export.exists).then_some("There is no such folder."))
    .help("The pictures go there.")
    .on_input(Message::Folder)
    .into()
}

fn update(export: &mut Export, message: Message) {
    match message {
        Message::Folder(folder) => export.folder = folder,
        // Here a program opens the window of the system, in a task that ends with `Chosen`.
        Message::Browse => export.asks = true,
        Message::Chosen(folder) => {
            export.asks = false;
            // Without a folder somebody has changed his mind, and everything stays.
            if let Some(folder) = folder {
                export.folder = folder;
            }
        }
    }
    export.exists = Path::new(&export.folder).is_dir();
}
```

The window to choose a file is the one of the system, and it comes from your program: the library opens none and never looks at the disk. With the crate `rfd` the message of the button becomes this task:

```rust,ignore
Message::Browse => {
    let ask = rfd::AsyncFileDialog::new().set_directory(&export.folder).pick_folder();
    return Task::perform(ask, |chosen| {
        Message::Chosen(chosen.map(|folder| folder.path().display().to_string()))
    });
}
```

## Settings

| Call | What it does |
| --- | --- |
| `pick::path(label, text, Button)` | A [text field](Text-field.md) with all of its settings, and the button beside it. The button is any of [Buttons](Buttons.md), with its icon, letter and look. |
| `.on_input(message)` | What is sent with the text after each change. Without it nobody can type, but the button still works. |
| `.error(words)` | Why the path is not good. The field has a red edge then. |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go from the field to the button and back |
| Enter, Space, on the button | the same as a click |
| Enter, in the field | what you gave to `.on_submit(message)` |

## Take care

- Look at the disk in `update` or in a task and not in `view`, which runs very often. A drive of the network may take seconds.
- When somebody closes the window without a choice, change nothing.
- A name that is no Unicode is lost in a text. Keep the path that the system gave beside it, until somebody types.
- The steps of a path as buttons are the [path bar](Path-bar.md).
