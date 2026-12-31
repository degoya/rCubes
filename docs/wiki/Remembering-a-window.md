# Remembering a window

A window opens as large as it was closed, where it was, and maximized if it was. Your program saves one line of text. This block tells it when, and what cannot be is caught.

```rust
use iced::{Size, Subscription, Task, window};
use rcubes::geometry::{self, Action, Geometry, Keeper};

/// A window of the first start, and the smallest one that is of any use.
const FIRST: Size = Size::new(1100.0, 700.0);
const SMALLEST: Size = Size::new(640.0, 400.0);

struct App {
    keeper: Keeper,
    /// Your own way to save, such as a file of settings.
    saved: String,
}

#[derive(Debug, Clone)]
enum Message {
    Window(geometry::Event),
}

/// What was saved, or the first start when that says nothing.
fn geometry(saved: &str) -> Geometry {
    let geometry = saved.parse().unwrap_or(Geometry::new(FIRST));
    geometry.at_least(SMALLEST)
}

/// For `iced::application(..).window(..)`.
fn window_settings(saved: &str) -> window::Settings {
    window::Settings {
        min_size: Some(SMALLEST),
        ..geometry(saved).settings()
    }
}

impl App {
    fn new(saved: String) -> Self {
        let keeper = Keeper::new(geometry(&saved));
        Self { keeper, saved }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Window(event) => match self.keeper.update(event) {
                Action::None => Task::none(),
                Action::Run(task) => task.map(Message::Window),
                Action::Save(geometry) => {
                    self.saved = geometry.to_string();
                    Task::none()
                }
                // A later version may have more.
                _ => Task::none(),
            },
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        geometry::events().map(Message::Window)
    }
}
```

## Settings

| Call | What it does |
| --- | --- |
| `Geometry` | `size`, `at` (the corner at the top left, or none) and `maximized`. For a program that saves them in its own way: `Geometry::new(size)`, then set the other fields. |
| `Geometry::new(size)` | For the first start, in the middle of the screen |
| `text.parse()`, `geometry.to_string()` | As text: `1100 700`, with a place `1100 700 120 80`, and `maximized` behind it. What says no size of a window is an error. |
| `.at_least(size)` | Not smaller than this, whatever was saved |
| `.settings()` | The `window::Settings` to open it with. Call it once for each window, right before it opens. No window is smaller than 200 by 100, so that it can be found. |
| `Keeper::new(geometry)` | Follows the window that opens like this |
| `.window(id)` | Only this window. Without the call it is the first one that the keeper hears of, as in a program with one window. |
| `.update(event)` | Takes in what the window tells, and gives an `Action` |
| `.geometry()` | How the window was when it rested last |
| `geometry::events()` | The `Subscription` for all windows of the program. `Event::window()` says which one it was, for a program with a `Keeper` for each. |

| `Action` | What your program does |
| --- | --- |
| `Action::None` | Nothing |
| `Action::Run(task)` | Runs the task, and gives what comes of it to the same keeper |
| `Action::Save(geometry)` | Saves it |

## What it does

- It tells nothing while somebody drags. Once the window has rested for 0.4 seconds it asks the system, and `Save` comes only if something has changed.
- Of a maximized window it keeps the size and the place to go back to.
- A minimized window and one in full screen change nothing.
- A window that is larger than its screen is made to fit after it has opened.
- It opens where it was as long as its title can be taken hold of there, else in the middle. A title in the lowest 100 points of the screen does not count, because a bar of the system may lie there.
- iced counts the place from the corner of the main screen, the system from that of all screens. Where the two differ, the keeper moves the window back right after it has opened. So the program has to run its tasks.

## Take care

- **Several screens:** iced 0.14 tells how large the main screen is, but not where the others are, or that there are any. A window that was on another screen opens on the main one, mostly in its middle. A further window opens on the screen of the one that opened last.
- **A main screen that does not begin at the upper left**, as on X11 with another one beside it: the window may be seen for a moment at another place before it is moved. One that opens maximized is not moved, so it may go back to another place on this screen.
- **Wayland** tells no program where its window is, and takes no place. There only the size and `maximized` come back. A place from an earlier session without Wayland stays saved.
- Somebody who moves the window and closes it within the 0.4 seconds gets the place from before.
- If your program has a zoom of its own (`scale_factor`), the size is saved without it. After a change of the zoom the window opens larger or smaller by as much.
- Only tested with a system that is made up. Nobody has tried it on a real desktop yet.
