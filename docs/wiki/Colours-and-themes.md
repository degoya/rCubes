# Colours and themes

A theme is ten colours, one for each role. The library has four of them, 28 [designs](Designs.md) such as Nord or Gruvbox, and you can make your own.

| Light | Dark |
| --- | --- |
| ![A field, a switch and three buttons in light colours](pictures/colours-light.png) | ![The same in dark colours](pictures/colours-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in yellow and white on black](pictures/colours-high-contrast.png) | ![The same in dark blue and black on white](pictures/colours-high-contrast-light.png) |

This is the window of the example below, in ten colours of its own:

![The same in shades of green](pictures/colours-forest.png)

```rust
use iced::Theme;
use iced::widget::{column, row, text};
use rcubes::Element;
use rcubes::input::{self, Kind, field, switch};
use rcubes::text::{muted, note};
use rcubes::theme::{Colors, space};

/// Ten colours of your own, in the order of `Role::ALL`.
const FOREST: Colors = Colors::new([
    0xf4_f7f2, 0xe4_ebe0, 0x1a_2419, 0x4c_5a49, 0xc5_d0c0, 0x2e_6b34, 0xcf_e6cb, 0x1d_6b33,
    0x74_5000, 0xa8_2a20,
]);

/// For `.theme(…)` of the application.
fn theme(dark: &bool) -> Theme {
    if *dark {
        Colors::DARK.theme("Dark")
    } else {
        FOREST.theme("Forest")
    }
}

fn view(dark: &bool) -> Element<'_, bool> {
    column![
        text("The same blocks in other colours"),
        // A role of the theme for a text of your own.
        note("Every colour comes from the theme.", 16).style(muted),
        field("Name", "Mia Example").on_input(|_| false),
        switch("Dark", *dark, Some(!dark)),
        row![
            input::button("Save", Some(*dark)).kind(Kind::Main),
            input::button("Copy", Some(*dark)),
            input::button("Delete", Some(*dark)).kind(Kind::Danger),
        ]
        .spacing(space::SMALL),
    ]
    .spacing(space::MEDIUM)
    .into()
}
```

## The roles

| `Role` | What it is for |
| --- | --- |
| `Background` | the window itself |
| `Surface` | cards, fields and second buttons |
| `Text` | what is written on the grounds |
| `TextMuted` | explanations, and examples in empty fields |
| `Border` | lines that only separate |
| `Accent` | the main button, and what is switched on |
| `Selection` | the ground of what is marked |
| `Success`, `Warning`, `Danger` | it worked, it needs a look, it failed or deletes something |

What a control does under the pointer, the text on the accent and the edge of a field are calculated.

## Settings

| Call | What it does |
| --- | --- |
| `Colors::LIGHT`, `Colors::DARK`, `Colors::HIGH_CONTRAST`, `Colors::HIGH_CONTRAST_LIGHT` | The four of the library, all in `Colors::ALL` |
| `Colors::new([u32; 10])` | Your own, in the order of `Role::ALL` |
| `.theme(name)` | The theme of iced for these colours |
| `Colors::of(&theme)` | The roles of a theme, for widgets of your own |
| `.get(Role)`, `.set(Role, Rgb)` | One colour. `Role` is the one of `rcubes::theme`. `Rgb` reads and writes `#rrggbb`. |
| `.with_accent(accent)` | The same colours with another accent, such as one that somebody chooses. It is moved until it can be seen, and what is marked gets its shade. |
| `.weak()` | Every text that is hard to read, as a list of `Weak`: the role, its ground, the contrast and a better colour |
| `.accent_text()`, `.field_border()` | The accent as the colour of a text, and the edge of a field, both moved until they can be seen |
| `Rgb::contrast(other)` | How well one colour stands out from another, from 1 to 21. `TEXT` (4.5) is what a text needs, `EDGE` (3) the edge of a control. |

## Take care

- Test your own colours: `weak()` has to be empty. A theme that a user makes can be checked in the same way before it is saved.
- The library does not follow the system by itself. The program chooses the theme. It may ask iced for light or dark, and the library for high contrast and the accent, see [Settings of the system](System-settings.md).
- With a theme that `Colors` did not make, the blocks take the nearest colours that iced has. Nobody checks their contrast.
