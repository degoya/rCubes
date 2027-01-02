# Picture

A picture to look at. It fits into its room, or somebody enlarges it and moves it about.

| Light | Dark |
| --- | --- |
| ![A picture of hills, below it minus, 68 %, plus and a button for fitting that is on](pictures/picture-light.png) | ![The same in dark colours](pictures/picture-dark.png) |

iced needs its own pictures for it, and a program without any need not build them. So it is a feature:

```toml
rcubes = { version = "0.13", features = ["image"] }
```

```rust
use iced::Task;
use iced::widget::column;
use rcubes::Element;
use rcubes::image::{Handle, View, viewer};
use rcubes::input::zoom;

struct App {
    /// The program has opened the file and made this of it.
    photo: Handle,
    view: View,
}

#[derive(Debug, Clone)]
enum Message {
    Seen(View),
}

fn view(app: &App) -> Element<'_, Message> {
    let seen = app.view;
    let ways = [
        seen.can_farther().then(|| Message::Seen(seen.farther())),
        seen.can_nearer().then(|| Message::Seen(seen.nearer())),
    ];
    let percent = format!("{} %", seen.percent());
    let zoom = zoom(percent, ["Smaller", "Larger"], ways).fit(
        "Fit",
        seen.fit,
        Some(Message::Seen(seen.fitted())),
    );
    let photo = viewer("Hills in the evening", app.photo.clone(), seen, Message::Seen);
    column![photo, zoom].spacing(8).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    let Message::Seen(view) = message;
    app.view = view;
    Task::none()
}
```

Below the picture stands a [zoom](Zoom.md). Both change the same `View`, which the program keeps.

| Light | Dark |
| --- | --- |
| ![The same picture enlarged, with two scroll bars and a ring, because the keyboard is on it](pictures/picture-larger-light.png) | ![The same in dark colours](pictures/picture-larger-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `viewer(label, picture, view, on_change)` | A `Viewer` that fills its room. The label says what is on the picture, for whoever cannot see it. |
| `.words(words)` | How large it is, for whoever cannot see it. Else the percent. |
| `.filter(FilterMethod)` | Enlarges it softly, or with `FilterMethod::Nearest` so that every dot can be seen |
| `.id(id)` | Lets an operation find it |
| `.look(look::Viewer)` | Your own style, see [Look of your program](Look-of-your-program.md) |

## The view

`View::default()` fits and is not turned. One that fits is never larger than the picture is.

| Call | What it does |
| --- | --- |
| `.nearer()`, `.farther()` | A quarter larger or smaller than it is seen now, from 5 to 1600 percent. On the way it stands once at exactly 100. |
| `.can_nearer()`, `.can_farther()` | Whether there is still a way |
| `.fitted()` | Fits, or goes to 100 percent if it did already |
| `.at(scale)` | Exactly this large, 1.0 for 100 percent |
| `.turned(right)` | Turned by a quarter, to the right or to the left |
| `.percent()` | How large it is, also while it fits |

## Mouse and fingers

| What | What happens |
| --- | --- |
| Ctrl with the wheel | enlarges it. What is below the pointer stays there. On a Mac it is Command. |
| Wheel | moves it |
| Drag | moves it, with the mouse or a finger |
| Two fingers | enlarge and move it |

## Keyboard

The keys work only while the keyboard is on the picture.

| Key | What happens |
| --- | --- |
| Plus, Minus | larger and smaller |
| F | fits, and back to 100 percent |
| Arrows, Page up, Page down | move it. While all of it can be seen they go to the program, for example for the next picture. |

## Take care

- The program opens the file, and decides how large a picture it takes. The `Handle` is that of iced: `Handle::from_rgba` takes the dots. `Handle::from_path` and `Handle::from_bytes` need a decoder, which the feature `image` of iced brings with it.
- Moving pictures do not move here.
- Two fingers on a touchpad send no such event with iced 0.14. There it is Ctrl with the wheel.
