# Place for files

Somebody drags files from another program into the window. A frame shows where, and a button does the same without a mouse.

| Light | Dark |
| --- | --- |
| ![A frame with an icon, the words Drag pictures here and a button Choose files](pictures/files-light.png) | ![The same in dark colours](pictures/files-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/files-high-contrast.png) | ![The same in light high contrast](pictures/files-high-contrast-light.png) |

```rust
use std::path::{Path, PathBuf};

use iced::Task;
use rcubes::Element;
use rcubes::drop::{self, Files};

#[derive(Default)]
struct App {
    pictures: Vec<PathBuf>,
    error: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Came(Files),
    Choose,
}

fn only_pictures(file: &Path) -> Result<(), String> {
    let end = file.extension().unwrap_or_default();
    if ["png", "jpg"].iter().any(|one| end.eq_ignore_ascii_case(one)) {
        Ok(())
    } else {
        Err("Only pictures fit here".to_owned())
    }
}

fn view(app: &App) -> Element<'_, Message> {
    drop::area("Drag pictures here", "Let go to add them", Message::Came)
        .takes(only_pictures)
        .button("Choose files...", Message::Choose)
        .help("PNG and JPEG")
        .error(app.error.clone())
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        // All that were let go together.
        Message::Came(files) => {
            app.pictures.extend(files.taken);
            app.error = files.refused.first().map(|(file, reason)| {
                let name = file.file_name().unwrap_or_default();
                format!("{}: {reason}", name.to_string_lossy())
            });
        }
        // Here the program opens the window of the system for choosing files.
        Message::Choose => {}
    }
    Task::none()
}
```

While files are over the window, the frame says what happens:

| Light | Dark |
| --- | --- |
| ![The frame has a thick edge and says Let go to add them](pictures/files-over-light.png) | ![The same in dark colours](pictures/files-over-dark.png) |

If none of them fits, it says why:

| Light | Dark |
| --- | --- |
| ![The frame has a red edge, another icon and says Only pictures fit here](pictures/files-refused-light.png) | ![The same in dark colours](pictures/files-refused-dark.png) |

## A whole page

A page can take files anywhere. Nothing of that can be seen until files are over the window.

```rust
/// A page that takes files anywhere, and shows it only while some are over the window.
fn letter(words: &str) -> Element<'_, Message> {
    let page = container(text(words)).width(Fill).height(Fill);
    drop::over(page, "Let go to attach them", Message::Came).into()
}
```

| Light | Dark |
| --- | --- |
| ![A letter that is dimmed, above it a card with Let go to attach them](pictures/files-page-light.png) | ![The same in dark colours](pictures/files-page-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `drop::area(words, over, on_drop)` | A frame with these words, and others while files are over the window |
| `drop::over(content, words, on_drop)` | Takes files anywhere on this part of the window |
| `.takes(check)` | Whether a file fits, else why not. The function gets the path. |
| `.button(words, message)` | A button in the frame that does the same |
| `.help(words)`, `.error(Option<words>)` | A line below the frame |
| `.height(Length)` | How high the frame is, else as high as its content |
| `.enabled(bool)` | `false` takes nothing |
| `.look(look::Drop)` | Your own style, see [Look of your program](Look-of-your-program.md) |

Both make a `Drop`. The message gets `Files`: `taken` are those that fit, `refused` the others, each with its reason. All that were let go together come together.

## Take care

- iced says only that a file is over the window, not where. So show one place for files at a time. If there are several, the first one that is enabled gets them.
- With Wayland no window hears of files (winit 0.30). With X11, on Windows and on a Mac it does. So there is always the button, or another way.
- The library opens no file and no window for choosing one. That is for the program.
- A name says little about what is in a file. Look into it before you trust it.
