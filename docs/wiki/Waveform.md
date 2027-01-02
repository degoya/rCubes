# Waveform

A sound as a picture. A running one shows some seconds round the moment that plays, and the sound goes by below a line that stands still. A whole one shows everything and leads to another place.

| Light | Dark |
| --- | --- |
| ![A running waveform with lines at the beats, two flags and a part that repeats, below it the whole sound](pictures/wave-light.png) | ![The same in dark colours](pictures/wave-dark.png) |

It is drawn with the canvas of iced. A program that has no waveform need not build that, so it is a feature:

```toml
rcubes = { version = "0.14", features = ["wave"] }
```

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::theme::{Rgb, space};
use rcubes::wave::{self, Beats, Hold, Mark, Part, Peaks, Pin, Span};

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

/// Loops that are stored, one of them held just now, and the place where the sound goes on after it.
fn stored(song: &Song) -> Element<'_, Message> {
    let part = |from, to, color, held| Part { from, to, color, held };
    let parts = song.marks.windows(2).enumerate().map(|(at, two)| {
        part(two[0].at, two[0].at + 2.0, two[0].color, at == 0)
    });
    let pins = song.marks.iter().map(|mark| Pin {
        at: mark.at,
        color: mark.color,
        above: false,
    });
    wave::running("Sound", &song.peaks, song.at)
        .mixed()
        .parts(parts)
        .pins(pins)
        .also_at(Some(song.at + 1.5))
        .on_hand(|_grip, hold| Message::Hold(hold))
        .into()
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

`stored` in the example shows parts, pins, a second place and one colour for each place:

| Light | Dark |
| --- | --- |
| ![A waveform in mixed colours with two bars at its upper edge, small triangles and a dashed line](pictures/wave-parts-light.png) | ![The same in dark colours](pictures/wave-parts-dark.png) |

## The sound

`Peaks::new(rate, points)` takes so many points for each second, 200 for instance. A `Point` has four numbers from 0 to 255: the peak, and how much of it is low, middle and high. The library reads no files and splits no sound, that is up to the program. `.push(points)` adds more at the end while a file is read. `.put(first, points)` puts them at any place, over those that are there, for a file that is read from the middle; what nobody has given yet is silent.

## Settings

Both make a `Wave`.

| Call | What it does |
| --- | --- |
| `running(label, &peaks, at)` | Some seconds round the second `at` |
| `whole(label, &peaks, at)` | All of it, what was played is paler |
| `.words(words)` | What a screen reader says of the place |
| `.ground(Rgb)` | The colour behind the sound, such as that of a frame around it. Everything on it is moved until it can be seen there. |
| `.height(Length)` | 96 when it runs, 32 as a whole, without a call. `Length::Fill` takes all there is. |
| `.marks(marks)` | Each `Mark` has a second, a colour and one to eight letters. A whole one shows no letters. |
| `.span(Some(Span))` | A part that repeats. One that is off shows only its two ends. |
| `.span_color(Rgb)` | Another colour for that part than the one of a warning |
| `.beats_color(Rgb)`, `.cursor_color(Rgb)` | Other colours than that of the text for the lines of the beats and for the line where it plays |
| `.parts(parts)` | Any number of `Part`s, each a thin bar with its own colour at the upper edge, such as loops that are stored. One that is `held` is twice as high. |
| `.plain()` | One colour, not three |
| `.mixed()` | One colour for each place, mixed from the three by how loud each is there |
| `.bands([Rgb; 3])` | Your own colours for low, middle and high. Each is made lighter or darker where nobody could see it |
| `.curve(function)` | How high a loudness is drawn, both from 0 to 1. With <code>&#124;loud&#124; loud * loud</code> quiet parts get lower and loud ones stay near the edge. |
| `.pin(Some((second, Rgb)))` | One place with a small triangle at the lower edge, such as the one to go back to |
| `.pins(pins)` | More such places, each a `Pin` with a second, a colour and whether it stands at the upper edge |
| `.also_at(Some(second))` | A second place, with a dashed line, such as where the sound goes on after a loop |
| `.flags_below()` | The flags of the marks stand at the lower edge |
| `.tint(Rgb)` | Another colour than the accent. It is made lighter or darker where nobody could see it |

Only for a running one:

| Call | What it does |
| --- | --- |
| `.view(seconds)` | How much is in view, 8 without a call |
| `.place(part)` | Where the line stands, from 0 at the left to 1, in the middle without a call |
| `.beats(Beats)` | Lines at the beats, `Even` or `Each` at its own time. Where they are too close, only bars show, then only some of them. |
| `.beats_from(function)` | The same when your program works them out: it gets the seconds in view and gives those that are in them |
| `.on_hold(message)` | `Hold::Start`, `Hold::By(seconds)` and `Hold::End`, as if somebody held a record |
| `.on_hand(message)` | The same with a `Grip`: whether it is the mouse or which finger, and the key of the wave. For several waves that are held at once |
| `.key(number)` | Which sound it is, when another one can come to its place. A hand that holds the old one lets go then |
| `.on_view(range, message)` | What the wheel asks for: other seconds in view |
| `.on_mark(message)` | A click on a flag, with the number of the mark |

Only for a whole one:

| Call | What it does |
| --- | --- |
| `.steps(near, far)` | How many seconds the arrows go in a whole one, and how many Page Up and Page Down, 1 and 10 without a call |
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
- A wave that leaves the view cannot say that a hand let go. If that can happen while it is held, ask `Hand::lets_go` for each event of the window.
- For people who want less motion, give it an `at` that leaps from bar to bar.
