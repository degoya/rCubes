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

## Upright, with a middle and marks

`.upright(height)` lets the line stand. `.zero(value)` fills it from there, `.marks(marks)` puts words beside it. Both also work on a line that lies.

| Light | Dark |
| --- | --- |
| ![Two upright sliders with a middle, one above it and one below](pictures/slider-upright-light.png) | ![The same in dark colours](pictures/slider-upright-dark.png) |

```rust
/// Upright, with a middle and marks.
fn balance<'a>(gain: f64) -> Element<'a, Message> {
    let marks = [
        (12.0, "+12"),
        (-12.0, "\u{2212}12"),
        (0.0, "0"),
        (6.0, ""),
        (-6.0, ""),
    ];
    input::slider("Gain", gain, -12.0..=12.0, format!("{gain:+.1}\u{a0}dB"))
        .step(0.1)
        .usual(0.0)
        .zero(0.0)
        .marks(marks)
        .upright(180)
        .thick(44.0)
        .on_change(Message::Volume)
        .into()
}
```

## Settings

| Call | What it does |
| --- | --- |
| `slider(label, value, range, words)` | A `Slider` under its label. The words say the value and stand at the right. |
| `.step(size)` | How far one step goes, 1 without a call |
| `.fine(size)` | How far one step goes while Shift is held, as far as without Shift when there is no call |
| `.usual(value)` | What a double click and Delete bring back |
| `.page(size)` | How far Page up and Page down go, a tenth of the way without a call |
| `.upright(height)` | The line stands, the low end below. The label is above it, the words are below |
| `.reversed()` | The low end is at the right, or upright above. Arrows and wheel move the knob to where they point |
| `.zero(value)` | The line is filled from here, not from the low end. A drag stops here for a moment, with Shift it does not |
| `.marks(marks)` | Marks beside the line, each with its value and words. Without words a mark is short. Where two have no room, the first one keeps its words |
| `.thick(points)` | How far the part across the line goes that can be clicked. Take 44 for fingers |
| `.tint(Rgb)` | Another colour for the knob and the filled line. It is made lighter or darker where nobody could see it |
| `.bare()` | Without label and words. A screen reader still says them |
| `.on_change(message)` | What is sent with each new value, also in the middle of a drag |
| `.on_end(message)` | What is sent once after a change: when the hand lets go, or half a second after the last key or turn of the wheel. Good for saving, and for one step to undo. |
| `.id(Id)` | The name for `focus` of iced |
| `.density(Density)` | How high the part is that can be clicked, see [Distances and density](Distances-and-density.md) |
| `.width(Length)` | Without a call it takes all the room there is |
| `.look(look::Slider)` | Your own style, also upright. Only the line then, without label, words and marks, see [Look of your program](Look-of-your-program.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous control; a disabled slider is passed over |
| Right or Up, Left or Down | one step more, one step less; with Shift a fine one |
| Page up, Page down | about a tenth of the way, or what `.page(size)` says |
| Home, End | the lowest and the highest value |
| Delete | the usual value, if there is one |
| Alt and a letter, on a Mac Ctrl+Option | leads to it, when the label marks a letter: `Marked::parse("&Volume")`, see [Keyboard and focus](Keyboard-and-focus.md) |

With the mouse, a click on the line leads there, and the wheel goes in steps while the pointer is over the slider. A drag with Shift is ten times slower.

## Take care

- `.on_end(message)` does not come when the slider leaves the view before. Save there, too.
- A click or a drag does not give it the focus, it even takes the focus from what had it. The keys work after Tab or its letter.
- The program makes the words, also the sign for the parts of a number in its language.
- When the label changes, it counts as another slider and loses the focus. Then it needs an `.id(Id)`.
- A value may come from outside at any time, also many times a second. The slider then sends nothing.
- The wheel over a slider changes its value and does not scroll the page. On a long page somebody may do that by accident.
- With two knobs it is a [Range](Range.md). For an exact value take a [number field](Number-field.md).
