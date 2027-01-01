# Pads

A grid of large keys that act at once when they go down, for sounds, lights or scenes. For one such button see [Hold](Buttons.md#hold), for a choice take a [toggle group](Toggle-group-segments.md).

| Light | Dark |
| --- | --- |
| ![Eight keys in two lines, four of them with a name and a colour, one is on](pictures/pads-light.png) | ![The same in dark colours](pictures/pads-dark.png) |

```rust
use rcubes::Element;
use rcubes::pads::{empty, pad, pads};
use rcubes::theme::Rgb;

#[derive(Default)]
struct Sounds {
    /// The name of each, or none.
    names: [Option<&'static str>; 8],
    /// Which one plays as long as it is held.
    plays: Option<usize>,
}

#[derive(Debug, Clone)]
enum Message {
    Hold(usize, bool),
    Clear(usize),
}

fn view(sounds: &Sounds) -> Element<'_, Message> {
    let keys = sounds.names.iter().enumerate().map(|(nth, name)| {
        let number = (nth + 1).to_string();
        match name {
            Some(name) => pad(number, *name)
                .color(COLORS[nth % COLORS.len()])
                .on(sounds.plays == Some(nth)),
            None => empty(number, "Empty"),
        }
    });
    pads("Sounds", 4, keys)
        .on_hold(Message::Hold)
        .on_other(Message::Clear)
        .into()
}

fn update(sounds: &mut Sounds, message: Message) {
    match message {
        Message::Hold(nth, true) if sounds.names[nth].is_none() => {
            sounds.names[nth] = Some("New");
        }
        Message::Hold(nth, down) => sounds.plays = down.then_some(nth),
        Message::Clear(nth) => sounds.names[nth] = None,
    }
}

const COLORS: [Rgb; 3] = [
    Rgb([200, 90, 20]),  // fixed-colour: the user chose it for this sound
    Rgb([20, 140, 110]), // fixed-colour: the user chose it for this sound
    Rgb([120, 80, 200]), // fixed-colour: the user chose it for this sound
];
```

## Settings

| Call | What it does |
| --- | --- |
| `pads(label, columns, keys)` | The grid, `Pads`. All keys are equally large and fill the width there is. |
| `.on_hold(message)` | The place of the key in the list, and `true` when it goes down or `false` when it comes up. Without it all are disabled. |
| `.on_other(message)` | A second thing to do with a key, such as to clear it or to open a menu |
| `.long_hold()` | To hold a key for more than half a second does the second thing, too |
| `.shift_holds()` | Shift and a click hold the key, too, and do no second thing |
| `.height(points)` | How high a key is, 56 without a call and at least 36, or 28 with its number alone |
| `.look(look::Pads)` | Your own style. With `number(size)` only the number shows, large and in the middle. See [Look of your program](Look-of-your-program.md) |

A key is a `Pad`:

| Call | What it does |
| --- | --- |
| `pad(number, name)` | One with something behind it |
| `empty(number, words)` | One with nothing behind it yet. The words, such as "Empty", are for a screen reader. |
| `.color(Rgb)` | Its colour, else the accent. It is made lighter or darker where nobody could see it |
| `.on(bool)` | Whether what is behind it goes on. All of the key has its colour then. Also `false` is told to a screen reader, so call it only for keys that can be on. |
| `.tip(words)` | Words in a hint at the pointer |
| `.enabled(bool)` | Whether it can be pressed |

## Keyboard and mouse

| What | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the grid and further |
| The arrows, Home, End | go from key to key |
| Space, Enter | hold a key until they come up |
| Delete, the menu key, Shift+F10 | the second thing |
| The right button, Shift and a click | the second thing |

## Take care

- Each `true` has its `false`, also when the pointer leaves the key or the window is no longer the active one. Several fingers hold several keys.
- With `.long_hold()` the key was already down when the second thing comes. Leave it out where people hold a key for long to hear something.
- What cannot be undone should ask first: the second thing comes at once.
- Give the user a width of at least 44 points for each key. Names that have no room are cut off.
