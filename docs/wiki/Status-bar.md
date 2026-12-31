# Status bar and state

How things stand: in one line at the bottom of a window, or as one state anywhere.

| Light | Dark |
| --- | --- |
| ![Words at the left, a button at the right, in light colours](pictures/status-bar-light.png) | ![The same in dark colours](pictures/status-bar-dark.png) |
| ![In a narrow window the button stands below, in light colours](pictures/status-bar-narrow-light.png) | ![The same in dark colours](pictures/status-bar-narrow-dark.png) |
| ![Two states with icons and with dots, in light colours](pictures/state-light.png) | ![The same in dark colours](pictures/state-dark.png) |

```rust
use rcubes::Element;
use rcubes::input::{self, Kind};
use rcubes::notice;
use rcubes::status::{Sign, state, status_bar};
use rcubes::theme::Density;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    ShowTasks,
}

fn stands(connected: bool) -> Sign {
    if connected {
        state(notice::Kind::Success, "Connected, 1204 files in 31 folders")
    } else {
        state(notice::Kind::Danger, "Not connected")
    }
}

fn view(connected: &bool) -> Element<'_, Message> {
    let tasks = input::button("2 tasks", Some(Message::ShowTasks))
        .kind(Kind::Quiet)
        .density(Density::Compact);
    status_bar("Status", stands(*connected)).part(tasks).into()
}

/// One state, alone, with a dot in place of the icon.
fn alone(connected: bool) -> Element<'static, Message> {
    stands(connected).dot().into()
}
```

The words take what the other parts leave. They are shortened there and stand whole in a hint. When next to nothing is left for them, they get a line of their own and the parts go below it. A bar with `.one_line()` never does that.

## Settings

| Call | What it does |
| --- | --- |
| `state(kind, words)` | A `Sign`: the icon of a [`Kind`](Message-bar.md) and its words. It is a block of its own, too. |
| `.dot()` | A dot in place of the icon |
| `status_bar(label, sign)` | Makes a `StatusBar`. In place of a sign it takes words alone. Nobody sees the label. |
| `.part(block)` | At the right, never shortened: a button, a small group, a number. Call it once for each. |
| `.before(block)` | At the left, before the words |
| `.beside(block)` | Right behind the words |
| `.middle(block)` | In the middle, never shortened. The words end before it. With little room it moves aside, then goes below with the others. |
| `.one_line()` | Never gets a second line. The words are shortened however little is left for them, down to their sign and the ellipsis. Where even that has no room, the last of the other parts are left out. |
| `.look(look::StatusBar)`, `.look(look::Sign)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | into the bar and out of it: all of it is one stop |
| Left, Right, Home, End | go through the parts that can be pressed |
| Space, Enter | press one |

## Take care

- The words say all of it: "Not connected", never "Connection" with a red dot. Many people cannot tell the dots apart.
- What needs an answer belongs into a [message bar](Message-bar.md), because nobody looks at the bottom of a window by themselves.
- The parts are buttons with `Density::Compact`. A slider or a field keeps the arrows for itself.
