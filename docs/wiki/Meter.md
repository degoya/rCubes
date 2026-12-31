# Meter

A meter shows how loud something is, with a bar for each channel. It is thin and has the same length and marks as a [slider](Slider.md) beside it.

| Light | Dark |
| --- | --- |
| ![A slider and two bars with marks, the second bar goes into the red part and its lamp is on](pictures/meter-light.png) | ![The same in dark colours](pictures/meter-dark.png) |

```rust
use iced::widget::row;
use rcubes::Element;
use rcubes::input;
use rcubes::meter::{Level, meter};
use rcubes::theme::space;

struct Channel {
    gain: f64,
    /// Left and right, as the sound gives them.
    levels: [Level; 2],
}

#[derive(Debug, Clone)]
enum Message {
    Gain(f64),
    LampsOut,
}

const MARKS: [(f64, &str); 5] = [
    (6.0, "+6"),
    (-48.0, "\u{2212}48"),
    (0.0, "0"),
    (-12.0, "\u{2212}12"),
    (-24.0, "\u{2212}24"),
];

fn view(channel: &Channel) -> Element<'_, Message> {
    let loudest = channel.levels[0].now.max(channel.levels[1].now);
    let gain = input::slider("Gain", channel.gain, -48.0..=6.0, "")
        .on_change(Message::Gain)
        .usual(0.0)
        .upright(200)
        .bare();
    // The same range and the same height, so the marks are for both.
    let levels = meter("Level", channel.levels)
        .words(format!("{loudest:.0} dB"))
        .marks(MARKS)
        .on_reset(Message::LampsOut)
        .upright(200);
    row![gain, levels].spacing(space::SMALL).into()
}

fn update(channel: &mut Channel, message: Message) {
    match message {
        Message::Gain(gain) => channel.gain = gain,
        Message::LampsOut => {
            for level in &mut channel.levels {
                level.over = false;
            }
        }
    }
}
```

The program says how loud it is, where the line of the last peak stands and whether the lamp is on. How fast a bar falls and how long a peak stays is its business, because the sound knows the time.

## Settings

| Call | What it does |
| --- | --- |
| `meter(label, levels)` | A `Meter` with a bar for each `Level`. Nobody sees the label, it is for a screen reader and for tests. |
| `Level { now, peak, over }` | Where the bar ends, where the line stands, whether the lamp is on. `Level::SILENT` is nothing at all. |
| `.range(low..=high)` | From -48 to 6 without a call |
| `.limits(warning, danger)` | Where the bar takes the other two colours, -12 and 0 without a call. There is a gap at both places, so nobody needs the colours. |
| `.marks(marks)` | Marks beside the bars, as at a slider |
| `.upright(height)` | The bars stand |
| `.width(Length)` | How long the bars are when they lie, all the room without a call |
| `.thick(points)` | How thick a bar is, 8 without a call |
| `.words(words)` | What a screen reader says of the levels |
| `.steps(points)` | A line of lamps so long in place of one area. Those that are not lit show faintly. |
| `.colors([Rgb; 3])` | Your own colours: below the warning, from there on, and from the danger on. Each is made lighter or darker where nobody could see it |
| `.no_lamp()` | Without the lamp at the end |
| `.on_reset(message)` | What a click sends while a lamp is on |

## Keyboard

Only a meter with `.on_reset(message)` and a lamp that is on takes the focus. Space and Enter put the lamp out.

## Take care

- It has no clock and never asks for a picture. While something sounds, give it new levels 30 to 60 times a second; when nothing does, stop.
- To stand beside a slider at the same marks, both need the same range and the same height.
- Text such as "−3.2 dB" that changes many times a second cannot be read. Show the highest one for a second.
