# Disc

A large disc to take hold of and turn, such as a record or the wheel of a machine. For a value between two ends take a [knob](Knob.md).

| Light | Dark |
| --- | --- |
| ![A disc with a pointer, notches on its rim, a mark and a number in the middle](pictures/disc-light.png) | ![The same in dark colours](pictures/disc-dark.png) |

It is drawn with the canvas of iced. A program that has no disc need not build that, so it is a feature:

```toml
rcubes = { version = "0.10", features = ["disc"] }
```

```rust
use iced::widget::text;
use rcubes::Element;
use rcubes::disc::{Turn, disc};

struct Record {
    /// In degrees. While it plays, the program makes it more for each picture.
    angle: f64,
    held: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Turn(Turn),
}

fn view(record: &Record) -> Element<'_, Message> {
    disc("Record", record.angle)
        .words(format!("{:.0} degrees", record.angle.rem_euclid(360.0)))
        .mark(Some(60.0))
        .middle(text("33"))
        .on_turn(Message::Turn)
        .into()
}

fn update(record: &mut Record, message: Message) {
    let Message::Turn(turn) = message;
    match turn {
        // It does not turn on its own as long as it is held.
        Turn::Start { .. } => record.held = true,
        Turn::End { .. } => record.held = false,
        Turn::By { degrees, .. } | Turn::Step(degrees) => record.angle += degrees,
    }
}
```

## Zones

The face and the rim are two `Zone`s, and the program can do something else for each of them. `Turn::Start` says where the hand took hold, and that stays the same until `Turn::End`. The held zone shows it.

| Light | Dark |
| --- | --- |
| ![The face has another colour while it is held](pictures/disc-held-light.png) | ![The same in dark colours](pictures/disc-held-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `disc(label, angle)` | A `Disc` that stands at so many degrees to the right from the top. Any number of whole turns is fine. |
| `.on_turn(message)` | `Turn::Start`, `Turn::By`, `Turn::End` and `Turn::Step`. Without it, the disc is disabled. |
| `.on_hand(message)` | The same for all that a hand does, with a `Grip`: whether it is the mouse or which finger, and the key of the disc. `.on_turn(message)` hears only the steps then |
| `.key(number)` | Which disc it is, when another one can come to its place. A hand that holds the old one lets go then |
| `.no_rim()` | Leaves the rim out, where both parts would do the same |
| `.words(words)` | What a screen reader says of the place |
| `.size(points)` | How wide it is, 200 without a call |
| `.step(degrees)` | A step of the wheel and the arrows, 5 without a call. Without `.on_turn` the arrows are left to your program. |
| `.mark(Some(degrees))` | A mark on the rim that stands still. Add the angle for one that turns along. |
| `.tint(Rgb)` | Another colour for the pointer. It is made lighter or darker where nobody could see it |
| `.look(look::Disc)` | Your own style, also with grooves and a light on it, see [Look of your program](Look-of-your-program.md) |
| `.middle(view)` | Something in the middle that does not turn |

## Keyboard and wheel

| What | What happens |
| --- | --- |
| Tab, Shift+Tab | go to it and further |
| Right or Up, Left or Down | a step to the right, to the left |
| The wheel over the rim | steps, too. Over the face it moves the page. |

## Take care

- It has no clock and does not turn on its own. Give it another angle for each picture, for instance with `iced::window::frames`.
- `Turn::Start`, `By` and `End` say when they happened, so the program can work out how fast the hand was.
- Steps come without a start and an end.
- A disc that leaves the view cannot say that a hand let go. If that can happen while it is held, ask `Hand::lets_go` for each event of the window.
