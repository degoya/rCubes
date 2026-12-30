# Slider

A slider sets a value of which the size counts more than the digits, such as a volume.

| Light | Dark |
| --- | --- |
| ![A slider named Volume at 40 %, with the focus](pictures/slider-light.png) | ![The same in dark colours](pictures/slider-dark.png) |

```rust
use rcubes::Element;
use rcubes::input;

struct Sound {
    volume: f64,
    saved: f64,
    muted: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Volume(f64),
    Done,
}

fn view(sound: &Sound) -> Element<'_, Message> {
    let words = format!("{}\u{a0}%", sound.volume);
    let volume = input::slider("Volume", sound.volume, 0.0..=100.0, words)
        .step(5.0)
        .fine(1.0)
        .usual(80.0)
        .on_end(Message::Done);
    if sound.muted {
        // Without on_change it is disabled.
        volume.into()
    } else {
        volume.on_change(Message::Volume).into()
    }
}

fn update(sound: &mut Sound, message: Message) {
    match message {
        // Also in the middle of a drag.
        Message::Volume(volume) => sound.volume = volume,
        // Once after it: here a program writes its settings.
        Message::Done => sound.saved = sound.volume,
    }
}
```

Without `.on_change(message)` it is disabled. The knob is empty and dotted then:

| Light | Dark |
| --- | --- |
| ![The line is grey and the knob only a ring of dots](pictures/slider-disabled-light.png) | ![The same in dark colours](pictures/slider-disabled-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `slider(label, value, range, words)` | A `Slider` under its label. The words say the value and stand at the right. |
| `.step(size)` | How far one step goes, 1 without a call |
| `.fine(size)` | How far one step goes while Shift is held, as far as without Shift when there is no call |
| `.usual(value)` | What a double click and Delete bring back |
| `.on_change(message)` | What is sent with each new value, also in the middle of a drag |
| `.on_end(message)` | What is sent once after a change: when the hand lets go, or half a second after the last key or turn of the wheel. Good for saving, and for one step to undo. |
| `.id(Id)` | The name for `focus` of iced |
| `.density(Density)` | How high the part is that can be clicked, see [Distances and density](Distances-and-density.md) |
| `.width(Length)` | Without a call it takes all the room there is |
| `.look(look::Slider)` | Your own style, also upright. Only the line then, without label and words, see [Look of your program](Look-of-your-program.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous control; a disabled slider is passed over |
| Right or Up, Left or Down | one step more, one step less; with Shift a fine one |
| Page up, Page down | about a tenth of the way |
| Home, End | the lowest and the highest value |
| Delete | the usual value, if there is one |
| Alt and a letter, on a Mac Ctrl+Option | leads to it, when the label marks a letter: `Marked::parse("&Volume")`, see [Keyboard and focus](Keyboard-and-focus.md) |

With the mouse, a click on the line leads there, and the wheel goes in steps while the pointer is over the slider. A drag with Shift is ten times slower.

## Take care

- `.on_end(message)` does not come when the slider leaves the view before. Save there, too.
- A click or a drag does not give it the focus, it even takes the focus from what had it. The keys work after Tab or its letter.
- The program makes the words, also the sign for the parts of a number in its language.
- When the label changes, it counts as another slider and loses the focus. Then it needs an `.id(Id)`.
- The wheel over a slider changes its value and does not scroll the page. On a long page somebody may do that by accident.
- Upright it is only with a `look::Slider`. With two knobs it is a [Range](Range.md). There are no marks on the line. For an exact value take a [number field](Number-field.md).
