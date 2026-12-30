# Ring and spinner

A small ring beside words: it fills with what is done, or turns while something runs. Where there is room for a line of its own and a button, take [Progress](Progress.md).

| Light | Dark |
| --- | --- |
| ![A ring that is filled to 40 % and an arc that turns, each before its words](pictures/spinner-light.png) | ![The same in dark colours](pictures/spinner-dark.png) |

It is drawn with the canvas of iced. A program without it need not build that, so it is a feature:

```toml
rcubes = { version = "0.5", features = ["ring"] }
```

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::notice::{Amount, ring, spinner};
use rcubes::theme::space;

struct Work {
    /// Nobody knows how long it takes.
    loading: bool,
    /// How many of a hundred pictures are saved.
    saved: u8,
    /// Somebody wants no motion.
    still: bool,
}

fn view(work: &Work) -> Element<'_, ()> {
    let amount = match work.saved {
        100 => Amount::Done,
        saved => Amount::Part(f32::from(saved) / 100.0),
    };
    let saving = ring("Saving the pictures", amount).words(format!("{} %", work.saved));
    let loading = work
        .loading
        .then(|| spinner("Looking for pictures").still(work.still));
    column![saving].push(loading).spacing(space::MEDIUM).into()
}
```

For people who want no motion there is a ring of dots that stands still:

| Light | Dark |
| --- | --- |
| ![Eight dots that get smaller, in place of the arc](pictures/spinner-still-light.png) | ![The same in dark colours](pictures/spinner-still-dark.png) |

Done, it is full and has a tick:

| Light | Dark |
| --- | --- |
| ![A full ring with a tick](pictures/ring-done-light.png) | ![The same in dark colours](pictures/ring-done-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `ring(name, amount)` | A `Ring`. The name says what is being done, and the `Amount` is that of [Progress](Progress.md). |
| `spinner(words)` | The same with `Amount::Unknown` |
| `.words(words)` | What more there is to say, such as "40 %", behind the name |
| `.alone()` | Only the ring. The name and the words are still [told](Accessibility.md). |
| `.still(on)` | No motion. The program knows who wants that; the library does not read the settings of the system. |
| `.size(points)` | How wide the ring is, 14 without a call |
| `.look(look::Spinner)` | Only the ring, in your own colours, see [Look of your program](Look-of-your-program.md) |

It takes no focus.

## Take care

- Say in the words what runs. A ring alone tells nobody what it is for.
- A spinner draws the window anew about 30 times a second while it is in sight. Take it out of the view when the work is done. The others draw nothing while nothing changes.
- `Amount::Part(1.0)` is a full ring without a tick. Only `Amount::Done` says that it is over.
