# Theme editor

Somebody makes themes of their own, sees each change at once and shares them as files with other programs.

| Light | Dark |
| --- | --- |
| ![A list of three themes, each with its colours, its name and whether it is light or dark, below it six buttons](pictures/theme-list-light.png) | ![The same in dark colours](pictures/theme-list-dark.png) |
| ![The editor: the name, the accent and the colours in cards, and a note that the text is hard to read on the ground](pictures/theme-editor-light.png) | ![The same in dark colours](pictures/theme-editor-dark.png) |
| ![The colour picker stands below the colour of the text](pictures/theme-picker-light.png) | ![The same in dark colours](pictures/theme-picker-dark.png) |

It is an extra, because it brings a package to read the files, `serde_json`:

```toml
[dependencies]
rcubes = { version = "0.13", features = ["themes"] }
```

Your program says in a `Kit` which colours it has, and what each is when a theme does not set it:

```rust
use rcubes::Element;
use rcubes::theme::{Colors, Missing, Rgb, Role, Saved, Slot};
use rcubes::themes::{Event, Group, Kit, Known, Outcome, State, Themes, Words};

/// Every colour of the program, and what it is when a theme does not set it.
const SLOTS: &[Slot] = &[
    Slot {
        token: "window",
        missing: Missing::Role(Role::Background),
        on: &[],
    },
    Slot {
        token: "text",
        missing: Missing::Role(Role::Text),
        on: &["window"],
    },
    Slot {
        token: "wave.low",
        missing: Missing::Accent,
        on: &["window"],
    },
];

struct App {
    kit: Kit,
    themes: Vec<Known>,
    state: State,
    /// How many themes were made, for the next key. It never goes back, so no theme gets the key of another one.
    made: u32,
    words: Words,
}

fn kit() -> Kit {
    let group = |name: &str, colors: &[(&'static str, &str)]| Group {
        name: name.to_owned(),
        colors: colors
            .iter()
            .map(|(token, words)| (*token, (*words).to_owned()))
            .collect(),
    };
    Kit {
        slots: SLOTS,
        groups: vec![
            group("Window", &[("window", "Ground"), ("text", "Text")]),
            group("Waveform", &[("wave.low", "Low tones")]),
        ],
        tile: &["window", "text", "wave.low"],
        accent: Colors::LIGHT.get(Role::Accent),
    }
}
```

It keeps the themes and a `State`. Nothing is written by the library: an `Outcome` says what your program has to do.

```rust
fn block(app: &App) -> Themes<'_, Event> {
    let words = app.words.clone();
    Themes::new("Themes", words, &app.kit, &app.themes, &app.state, |event| {
        event
    })
}

fn view(app: &App) -> Element<'_, Event> {
    let page = scrollable(container(block(app)).padding(space::MEDIUM));
    over(page, block(app).dialog())
}

fn update(app: &mut App, event: Event) {
    let mut todo = app.state.update(&app.themes, event);
    if todo == Some(Outcome::Import) {
        todo = import(app, &chosen_file());
    }
    match todo {
        Some(Outcome::Save { key, theme }) => save(app, key, theme),
        Some(Outcome::Delete(key)) => app.themes.retain(|known| known.key != key),
        Some(Outcome::Export(theme)) => match theme.write() {
            Ok(file) => write(&file),
            Err(fault) => app.state.refuse(fault.to_string()),
        },
        _ => {}
    }
}

fn import(app: &mut App, file: &[u8]) -> Option<Outcome> {
    let knows = |token: &str| SLOTS.iter().any(|slot| slot.token == token);
    match Saved::read(file, knows) {
        Ok(theme) => app.state.import(&app.themes, theme),
        Err(fault) => {
            app.state.refuse(fault.to_string());
            None
        }
    }
}

fn save(app: &mut App, key: Option<String>, theme: Saved) {
    let key = key.unwrap_or_else(|| {
        app.made += 1;
        format!("own-{}", app.made)
    });
    app.state.choose(key.clone());
    if let Some(known) = app.themes.iter_mut().find(|known| known.key == key) {
        known.theme = theme;
        return;
    }
    app.themes.push(Known {
        key,
        theme,
        own: true,
        used: false,
    });
}

/// The colour of the low tones, also while somebody tries another one.
fn low(app: &App, theme: &Saved) -> Option<Rgb> {
    let theme = app.state.preview().unwrap_or(theme);
    theme.fill(app.kit.slots, app.kit.accent).get("wave.low")
}
```

## Settings

| Call | What it does |
| --- | --- |
| `Themes::new(label, words, &kit, &themes, &state, event)` | The list, or the editor while a theme is edited. It is as high as its content, so it stands in a `scrollable`. More than ten themes scroll by themselves. |
| `.dialog()` | The question that is open, for `layout::over` |
| `.sample(content)` | Something more in the editor, such as a few lines of code in the colours of the theme |
| `.density(density)` | How high the rows and the controls are |
| `State::preview()` | The theme that is being edited, as it is now |
| `State::import(&themes, theme)` | Takes a theme from a file, and asks when its name is taken |
| `State::refuse(words)` | Shows what was wrong with a file |
| `State::choose(key)`, `State::chosen()` | Which theme is chosen in the list |

A `Known` theme that is not `own` can only be duplicated. One that is `used` cannot be deleted, and no dark file replaces a light one. A new theme is light or dark as the one that is chosen, and stays so.

Give in the list with the new theme before the next event comes, or two themes get the same name.

## What a missing colour is

| Rule | What it is |
| --- | --- |
| `Missing::Role(role)` | The colour of the library for this [role](Colours-and-themes.md), light or dark |
| `Missing::Fixed { light, dark }` | One colour for light themes and one for dark ones |
| `Missing::Like(token)` | The same as another colour, which stands before it |
| `Missing::Accent` | The accent |

With `on` a missing colour is moved until it can be read on these grounds, with a contrast of 4.5 to 1. The grounds stand before it in the list of slots. Where a theme has grounds that contradict each other, such as a black window with a white choice, no colour reaches that on both, and it is the best there is. What a theme sets itself stays as it is, and the editor warns. `Filled::weak` has the same as a list of `Faint`.

## The file

`Saved::read` and `Saved::write` have the file, a JSON text of at most 64 KiB (`MOST_BYTES`). A name has at most 64 characters (`MOST_NAME`).

```json
{
  "format": "rcommander-theme",
  "version": 1,
  "name": "Evening",
  "dark": true,
  "accent": "system",
  "tokens": {
    "wave.low": "#ffb454",
    "window": "#1b1d21"
  }
}
```

The accent is `system` or a colour. Colours of one program have its area before the name, such as `wave.low`. A colour that your program does not know stays in the theme and is written again.

A file that is no theme is refused as a whole, with a `Fault`: too large, no theme, an unknown part, another version, or a colour that is not `#rrggbb`.

## Keys

| Key | What it does |
| --- | --- |
| Up, Down | go through the themes |
| Enter | edits an own theme |
| Escape | closes the picker or the question |
