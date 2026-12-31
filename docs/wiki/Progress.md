# Progress

Says how far something is, and offers one button, such as "Cancel".

| Light | Dark |
| --- | --- |
| ![A bar that is filled to a third, with its name above, the time that is left below and the button "Cancel", in light colours](pictures/progress-light.png) | ![The same bar in dark colours](pictures/progress-dark.png) |

```rust
use rcubes::Element;
use rcubes::focus::Marked;
use rcubes::notice::{Amount, Progress};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Cancel,
    Close,
}

enum Copy {
    Counting,
    Running(u8),
    Ended,
}

fn view(copy: &Copy) -> Element<'_, Message> {
    let cancel = (Marked::parse("&Cancel"), Message::Cancel);
    let close = (Marked::parse("&Close"), Message::Close);
    let (amount, words, (name, message)) = match copy {
        Copy::Counting => (Amount::Unknown, "Counting the files".into(), cancel),
        Copy::Running(files) => (
            Amount::Part(f32::from(*files) / 120.0),
            format!("{files} of 120 files, 2 minutes left"),
            cancel,
        ),
        Copy::Ended => (Amount::Done, "All 120 files are copied".into(), close),
    };
    Progress::new("Copying pictures", amount)
        .words(words)
        .button(name, message)
        .into()
}
```

When nobody knows how long it takes, a part of the bar runs to and fro:

| Light | Dark |
| --- | --- |
| ![A short part in the middle of the bar, in light colours](pictures/progress-unknown-light.png) | ![A short part in the middle of the bar, in dark colours](pictures/progress-unknown-dark.png) |

For people who want no motion, `.still(true)` puts a row of dots there:

| Light | Dark |
| --- | --- |
| ![A row of dots in the bar, in light colours](pictures/progress-still-light.png) | ![A row of dots in the bar, in dark colours](pictures/progress-still-dark.png) |

Done, the bar is full and has a tick. It stays until the program takes it away:

| Light | Dark |
| --- | --- |
| ![A full bar with a tick and the button "Close", in light colours](pictures/progress-done-light.png) | ![A full bar with a tick, in dark colours](pictures/progress-done-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `Progress::new(name, amount)` | The name says what is being done |
| `.words(words)` | What more there is to say, in small letters below the bar |
| `.button(words, message)` | Its one button, "Cancel" while it runs and "Close" at the end |
| `.still(on)` | No motion: with `Amount::Unknown` a row of dots stands there. For people who want that, see [Settings of the system](System-settings.md). |
| `.density(Density)` | The height of the button, see [Distances and density](Distances-and-density.md) |
| `.look(look::Progress)` | Only the bar, in your own style. The name and the words are not shown then, only [told](Accessibility.md), and the button is left out, see [Look of your program](Look-of-your-program.md) |

| `Amount` | What it shows |
| --- | --- |
| `Amount::Part(f32)` | From 0 to 1. What lies outside counts as 0 or 1. |
| `Amount::Unknown` | It runs, and nobody knows for how long |
| `Amount::Done` | All of it, with a tick |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to its button; the bar itself takes no focus |
| Space, Enter | press it |
| Alt and a letter, on a Mac Ctrl+Option | press it, when its words mark a letter: `Marked::parse("&Cancel")` |

## Take care

- Say the number in `.words(…)`. The bar does not write it, and who cannot see the bar has only these words.
- `Amount::Part(1.0)` is a full bar without a tick. Only `Amount::Done` says that it is over.
- Unless it is still, `Amount::Unknown` draws the window anew about 30 times a second while it is in sight. The others draw nothing while nothing changes.
- The name and the words stay on one line each. What does not fit ends in "…".
