# Waveform

A sound as a picture. A running one shows some seconds round the moment that plays, and the sound goes by below a line that stands still. A whole one shows everything and leads to another place.

| Light | Dark |
| --- | --- |
| ![A running waveform with lines at the beats, two flags and a part that repeats, below it the whole sound](pictures/wave-light.png) | ![The same in dark colours](pictures/wave-dark.png) |

It is drawn with the canvas of iced. A program that has no waveform need not build that, so it is a feature:

```toml
rcubes = { version = "0.6", features = ["wave"] }
```

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::theme::{Rgb, space};
use rcubes::wave::{self, Beats, Hold, Mark, Peaks, Span};

struct Song {
    peaks: Peaks,
    /// The second that plays. The sound says it for each picture.
    at: f64,
    view: f64,
    held: bool,
    marks: Vec<Mark>,
}

#[derive(Debug, Clone)]
enum Message {
    Hold(Hold),
    View(f64),
    GoTo(f64),
    Jump(usize),
}

fn view(song: &Song) -> Element<'_, Message> {
    let beats = Beats::Even {
        first: 0.0,
        long: 0.5,
        bar: 4,
    };
    let round = Span {
        from: 32.0,
        to: 34.0,
        on: true,
    };
    let near = wave::running("Sound", &song.peaks, song.at)
        .view(song.view)
        .beats(beats)
        .marks(song.marks.clone())
        .span(Some(round))
        .on_hold(Message::Hold)
        .on_view(2.0..=32.0, Message::View)
        .on_mark(Message::Jump);
    let all = wave::whole("Place in the song", &song.peaks, song.at)
        .words(format!("Second {:.0}", song.at))
        .marks(song.marks.clone())
        .on_seek(Message::GoTo);
    column![near, all].spacing(space::SMALL).into()
}

fn update(song: &mut Song, message: Message) {
    match message {
        // The sound stops as long as it is held.
        Message::Hold(Hold::Start) => song.held = true,
        Message::Hold(Hold::By(seconds)) => song.at += seconds,
        Message::Hold(Hold::End) => song.held = false,
        Message::View(seconds) => song.view = seconds,
        Message::GoTo(second) => song.at = second,
        Message::Jump(mark) => song.at = song.marks[mark].at,
    }
}
```

## The sound

`Peaks::new(rate, points)` takes so many points for each second, 200 for instance. A `Point` has four numbers from 0 to 255: the peak, and how much of it is low, middle and high. The library reads no files and splits no sound, that is up to the program. `.push(points)` adds more at the end while a file is read.

## Settings

Both make a `Wave`.

| Call | What it does |
| --- | --- |
| `running(label, &peaks, at)` | Some seconds round the second `at` |
| `whole(label, &peaks, at)` | All of it, what was played is paler |
| `.words(words)` | What a screen reader says of the place |
| `.height(Length)` | 96 when it runs, 32 as a whole, without a call. `Length::Fill` takes all there is. |
| `.marks(marks)` | Each `Mark` has a second, a colour and one to eight letters. A whole one shows no letters. |
| `.span(Some(Span))` | A part that repeats. One that is off shows only its two ends. |
| `.plain()` | One colour, not three |
| `.bands([Rgb; 3])` | Your own colours for low, middle and high. Each is made lighter or darker where nobody could see it |
| `.curve(function)` | How high a loudness is drawn, both from 0 to 1. With <code>&#124;loud&#124; loud * loud</code> quiet parts get lower and loud ones stay near the edge. |
| `.pin(Some((second, Rgb)))` | One place with a small triangle at the lower edge, such as the one to go back to |
| `.flags_below()` | The flags of the marks stand at the lower edge |
| `.tint(Rgb)` | Another colour than the accent. It is made lighter or darker where nobody could see it |

Only for a running one:

| Call | What it does |
| --- | --- |
| `.view(seconds)` | How much is in view, 8 without a call |
| `.place(part)` | Where the line stands, from 0 at the left to 1, in the middle without a call |
| `.beats(Beats)` | Lines at the beats, `Even` or `Each` at its own time. Where they are too close, only bars show, then only some of them. |
| `.on_hold(message)` | `Hold::Start`, `Hold::By(seconds)` and `Hold::End`, as if somebody held a record |
| `.on_view(range, message)` | What the wheel asks for: other seconds in view |
| `.on_mark(message)` | A click on a flag, with the number of the mark |

Only for a whole one:

| Call | What it does |
| --- | --- |
| `.on_seek(message)` | The second to go to. Without it, it is disabled. |

## Keyboard

A running one has no keys. A whole one has:

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to it and further |
| Right or Up, Left or Down | one second on, one back |
| Page up, Page down | ten seconds |
| Home, End | the beginning and the end |

## Take care

- It has no clock. Give it another `at` for each picture while the sound plays, and ask for the pictures in the program, for instance with `iced::window::frames`. At rest it paints nothing.
- What is painted stays and is only moved. With a graphics card four of them run at once with hardly any work. Without one iced paints everything anew by the processor, and that does not reach 60 pictures a second.
- What a hand does with a running one needs another way for people who use no mouse: a whole one below it, buttons or shortcuts.
- For people who want less motion, give it an `at` that leaps from bar to bar.
