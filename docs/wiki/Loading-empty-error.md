# Loading, empty, error

What a pane shows while its content is not there: grey placeholders while it is on its way, one sentence when there is none, and the reason with a way to try again when it went wrong.

| Light | Dark |
| --- | --- |
| ![Three grey rows, each with a square and two lines of different lengths, in light colours](pictures/pane-loading-light.png) | ![The same in dark colours](pictures/pane-loading-dark.png) |
| ![The same in high contrast](pictures/pane-loading-high-contrast.png) | ![The same in high contrast on light ground](pictures/pane-loading-high-contrast-light.png) |
| ![A sign, "The mails could not be loaded.", the reason below it and the button "Try again", in light colours](pictures/pane-failed-light.png) | ![The same in dark colours](pictures/pane-failed-dark.png) |
| ![The same in high contrast](pictures/pane-failed-high-contrast.png) | ![The same in high contrast on light ground](pictures/pane-failed-high-contrast-light.png) |
| !["No mail yet." and the button "Write one", in light colours](pictures/pane-empty-light.png) | ![The same in dark colours](pictures/pane-empty-dark.png) |

Your program knows how it is with its content, and gives a `Pane` or the content:

```rust
use iced::widget::{center, column, text};
use rcubes::Element;
use rcubes::focus::Marked;
use rcubes::notice::{Pane, blank, spinner};
use rcubes::theme::space;

enum Mails {
    Loading,
    Here(Vec<String>),
    Failed(String),
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Load,
    Write,
}

fn view(mails: &Mails) -> Element<'_, Message> {
    match mails {
        Mails::Loading => Pane::loading("Loading the mails").into(),
        Mails::Failed(reason) => Pane::failed("The mails could not be loaded.")
            .reason(reason)
            .button(Marked::parse("&Try again"), Message::Load)
            .into(),
        Mails::Here(mails) if mails.is_empty() => Pane::empty("No mail yet.")
            .button(Marked::parse("&Write one"), Message::Write)
            .into(),
        Mails::Here(mails) => column(mails.iter().map(|mail| text(mail).into())).into(),
    }
}
```

The usual placeholders are rows with a picture and two lines. Put some of your own together with `blank` where the content will look different:

| Light | Dark |
| --- | --- |
| ![A large grey place with a short one below it, in light colours](pictures/pane-album-light.png) | ![The same in dark colours](pictures/pane-album-dark.png) |

```rust
/// Grey places that stand as the content will: a picture above its title.
fn album<'a>() -> Element<'a, Message> {
    let page = column![blank(160, 100), blank(120, 12)].spacing(space::SMALL);
    Pane::loading("Loading the album")
        .placeholder(page.padding(space::LARGE))
        .into()
}
```

Or show a [spinner](Ring-and-spinner.md), which needs the feature `ring`:

| Light | Dark |
| --- | --- |
| ![A ring of dots with the words "Searching the network", in light colours](pictures/pane-spinner-light.png) | ![The same in dark colours](pictures/pane-spinner-dark.png) |

```rust
/// A spinner with its words. The program knows who wants no motion.
fn search<'a>(still: bool) -> Element<'a, Message> {
    let turns = spinner("Searching the network").still(still);
    Pane::loading("Searching the network")
        .placeholder(center(turns))
        .into()
}
```

## Settings

| Call | What it does |
| --- | --- |
| `Pane::loading(words)` | Grey rows, as many as have room, six at most. The words say what is loading; they are [told](Accessibility.md) and do not show. |
| `Pane::empty(words)` | One sentence, as [`empty`](Empty-view-count-and-fold.md) |
| `Pane::failed(words)` | A sign and what went wrong |
| `.reason(words)` | Why, below the words. Not while it is loading. |
| `.button(words, message)` | The one thing to do now: "Try again", "Write one", or "Cancel" while it is loading |
| `.placeholder(element)` | What is seen while it is loading, in place of the grey rows |
| `.after(time)` | How long the pane stays empty before it says that something is loading, 0.3 seconds without a call |
| `.density(Density)` | The height of the button, see [Distances and density](Distances-and-density.md) |
| `.look(look::Pane)` | Your own words, distances and button, see [Look of your program](Look-of-your-program.md) |
| `blank(width, height)` | A grey place for something that will come |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the button |
| Space, Enter | press it |
| Alt and a letter, on a Mac Ctrl+Option | press it, when its words mark a letter: `Marked::parse("&Try again")` |

## Take care

- The placeholders stand still. Only a spinner moves, and `.still(true)` stops it for whoever wants less motion. The library does not ask the system.
- For the first 0.3 seconds the pane is empty, so nothing flashes when it goes fast. What takes a little longer than that still shows only for a moment.
- A `placeholder` is only looked at. Nothing in it is told, and the keyboard does not go into it. A button belongs into `.button(…)`.
- When there is content already and you only load it anew, let it stand, and say so beside it.
- After "Try again" the button is gone, and nothing has the keyboard until somebody presses Tab.
- The pane fills its room. Inside of a `scrollable` put it into a `container` with a height.
