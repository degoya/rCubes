# Designs

25 known colour schemes to choose from: Solarized, Nord, Gruvbox, Dracula, Catppuccin, Tokyo Night, Everforest, Rosé Pine, Kanagawa, Ayu and Slate, each light and dark, and Midnight, OLED black and Sand. In all of them every text can be read.

![A card for each design in its own colours, with a text, a chosen row, the accent and the three messages](pictures/designs.png)

A design has an `id` to save, a `name` to show and the ten [colours](Colours-and-themes.md) of a theme. This is a [select](Select.md) for them:

![A select with Nord, dark chosen and its list open, in the colours of Nord](pictures/designs-list.png)

```rust
use std::fmt;

use iced::Theme;
use iced::widget::{column, row};
use rcubes::Element;
use rcubes::float::Select;
use rcubes::focus::{Label, Marked};
use rcubes::input::{self, Kind, switch};
use rcubes::text::{muted, note};
use rcubes::theme::{Colors, Design, space};

struct App {
    /// What the program saves.
    design: String,
}

#[derive(Debug, Clone)]
enum Message {
    Design(Entry),
    Nothing,
}

/// One row of the list. Light and dark are words of your program, in its language.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Entry(&'static Design);

impl fmt::Display for Entry {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = if self.0.dark { "dark" } else { "light" };
        write!(out, "{}, {kind}", self.0.name)
    }
}

/// For `.theme(…)` of the application.
fn theme(app: &App) -> Theme {
    // Another version may have saved one that this one does not know.
    let colors = Design::find(&app.design).map_or(Colors::LIGHT, |design| design.colors);
    colors.theme(app.design.clone())
}

fn view(app: &App) -> Element<'_, Message> {
    let label = Marked::parse("&Design");
    let entries: Vec<_> = Design::ALL.iter().map(Entry).collect();
    let chosen = Design::find(&app.design).map(Entry);
    column![
        column![
            Label::new(label.clone()),
            Select::new(label, entries, chosen, Message::Design),
        ]
        .spacing(space::TINY),
        note("Every block takes its colours from it.", 16).style(muted),
        switch("Show the preview", true, Some(Message::Nothing)),
        row![
            input::button("Open", Some(Message::Nothing)).kind(Kind::Main),
            input::button("Copy", Some(Message::Nothing)),
        ]
        .spacing(space::SMALL),
    ]
    .spacing(space::MEDIUM)
    .into()
}

fn update(app: &mut App, message: Message) {
    if let Message::Design(Entry(design)) = message {
        design.id.clone_into(&mut app.design);
    }
}
```

## Settings

| Call | What it does |
| --- | --- |
| `Design::ALL` | All designs, in the order to show them in |
| `Design::find(id)` | The one that was saved, or none when this version does not know it |
| `id` | To save, such as `nord-dark`. It never changes. |
| `name` | To show, such as `Nord`. The light and the dark one have the same, so say which is which. |
| `dark` | Light text on dark ground |
| `colors` | The [`Colors`](Colours-and-themes.md): `.theme(name)` makes the theme for iced |

## Take care

- Light, dark and the two looks of high contrast are not in this list. They are in `Colors::ALL`. Offer them first.
- Always offer a look of high contrast, too. The designs have a contrast of 4.5 for text and not more.
- The accent of a design is for grounds. For words in this colour take `.accent_text()` of its colours: it is moved until it can be read.
- The colours of ten families come from other projects under the MIT licence. Their texts are in [NOTICE](https://github.com/degoya/rcubes/blob/main/NOTICE). Show them where your program shows its licences.
- The same colours for a page in the web are in [designs.json](https://github.com/degoya/rcubes/blob/main/crates/rcubes/resources/designs.json).
