# Settings of the system

Less motion, high contrast and the accent colour that somebody has set in the system. Your program asks for them, and hands them on to its colours and its blocks.

| Light | Dark |
| --- | --- |
| ![A switch, a row of dots, a ring of dots and a button, in light colours with an orange accent](pictures/system-accent-light.png) | ![The same in dark colours with an orange accent](pictures/system-accent-dark.png) |
| ![The same in high contrast on white](pictures/system-contrast-light.png) | ![The same in high contrast on black](pictures/system-contrast-dark.png) |

It needs one package more, [mundy](https://crates.io/crates/mundy), which brings others with it. So it is a feature. Without it nothing of that is built:

```toml
rcubes = { version = "0.13", features = ["ring", "system"] }
```

```rust
use iced::widget::{column, row};
use iced::{Subscription, Theme};
use rcubes::Element;
use rcubes::focus::Marked;
use rcubes::input::{self, Kind, switch};
use rcubes::notice::{Amount, Progress, spinner};
use rcubes::system::{self, Asks, Settings};
use rcubes::theme::{Colors, space};

struct App {
    /// What the program asks the system for. Each can be switched off, and the program saves that.
    asks: Asks,
    /// What the system has said.
    settings: Settings,
}

#[derive(Debug, Clone)]
enum Message {
    System(Settings),
    Accent(bool),
    Cancel,
}

impl App {
    /// The first picture has the right colours already.
    fn new() -> Self {
        let asks = Asks::ALL;
        Self {
            asks,
            settings: system::now(asks),
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::System(settings) => self.settings = settings,
            // The subscription begins anew and tells what is set.
            Message::Accent(accent) => self.asks.accent = accent,
            Message::Cancel => {}
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        system::changes(self.asks).map(Message::System)
    }

    /// For `.theme(…)` of the application, with the colours that somebody has chosen in the program.
    fn theme(&self) -> Theme {
        self.settings.colors(Colors::LIGHT).theme("Light")
    }

    fn view(&self) -> Element<'_, Message> {
        let still = self.settings.less_motion;
        let cancel = input::button("Cancel", Some(Message::Cancel)).kind(Kind::Main);
        column![
            switch(
                Marked::parse("Use the &accent colour of the system"),
                self.asks.accent,
                Some(Message::Accent(!self.asks.accent)),
            ),
            Progress::<Message>::new("Counting the pictures", Amount::Unknown).still(still),
            row![spinner("Looking for more").still(still), cancel]
                .spacing(space::LARGE)
                .align_y(iced::Center),
        ]
        .spacing(space::MEDIUM)
        .into()
    }
}
```

## What the program gets

| Call | What it does |
| --- | --- |
| `system::now(asks)` | What is set now, for the first picture. On Linux it waits up to 200 ms for the portal of the desktop. Windows and a Mac are asked directly, and it waits until they have answered. |
| `system::changes(asks)` | A `Subscription`: what is set, at the start and after every change |
| `Asks` | What you want to know: `motion`, `contrast`, `accent`. What you do not ask for stays as if nobody had set it. `Asks::ALL` is all of it, and with `Asks::NONE` nothing listens. Begin with one of them and set the fields. |
| `Settings::less_motion` | Somebody wants as little motion as can be |
| `Settings::high_contrast` | Somebody needs high contrast |
| `Settings::accent` | The colour that somebody has chosen for all programs, as an `Rgb`, or none |

For a test, begin with `Settings::default()`, where nothing is set, and set the fields.

## Handing it on

| Call | What it does |
| --- | --- |
| `Settings::colors(chosen)` | Your [colours](Colours-and-themes.md) as the system asks for them. With high contrast it is that look of the library, on light or dark ground as yours. Otherwise your colours get the accent. |
| `Colors::with_accent(accent)` | Your colours with another accent. It is moved until it stands out from the grounds, and what is marked gets its shade and stays as light as it was. No text gets hard to read. It needs no feature, so it is also good for a colour that somebody chooses in your program. |
| `.still(settings.less_motion)` | A [spinner](Ring-and-spinner.md) and a [bar of progress](Progress.md) stand still |

## What moves

| Block | What stops it |
| --- | --- |
| [Spinner](Ring-and-spinner.md), [progress](Progress.md) of unknown length | `.still(true)` |
| [Waveform](Waveform.md), [disc](Disc.md), [meter](Meter.md) | Your program moves them with every new value. Give the waveform an `at` that leaps, and turn no disc. |
| The caret in a field | Nothing. It blinks as in all programs with iced. |
| All others | They move nothing by themselves. Scrolling, opening and folding happen at once, and what goes on while somebody drags beyond an edge follows the hand. |

## What each system tells

| System | Less motion | High contrast | Accent |
| --- | --- | --- | --- |
| Windows | the animation effects are off | a contrast theme | the colour of the settings |
| macOS | "Reduce motion" | "Increase contrast" | the colour of the settings |
| Linux | the desktop says it to the portal; where it does not, only the switch for animations of GNOME is read | the desktop says it to the portal | the desktop says it to the portal; on an older Ubuntu it is read from the name of the theme |

On Linux the values come over D-Bus from the portal of the desktop (`org.freedesktop.portal.Settings`). A desktop without it, or one that says nothing there, gives the default: nothing is set.

## Take care

- Let people switch each of it off in your program, and save that. Somebody may like the colour of the system and not want it here.
- Call `system::now` in the main thread, such as in the function that makes the state of your program. On a Mac it panics elsewhere.
- Nobody has tried it on a real desktop yet. The tests make up what the system says.
- Light or dark is not in it: iced tells that itself, with `iced::system::theme_changes()`. On Linux iced uses the same package for that with its feature `linux-theme-detection`. Both together are one package and two connections to D-Bus, and they do not disturb each other.
- On Windows a contrast theme has colours of its own. Your program gets to know that there is one, not its colours.
- A row of dots and a ring of dots say that something runs. Say in the words what it is.
