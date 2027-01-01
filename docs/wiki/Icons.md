# Icons

Pictures for what programs do again and again. Each one is named by its meaning, not by what it shows.

| Light | Dark |
| --- | --- |
| ![A folder, a file, a lock and a button, each with its words, in light colours](pictures/icons-light.png) | ![The same icons in dark colours](pictures/icons-dark.png) |

```rust
use iced::widget::{column, image, row, text};
use iced::{Center, Font};
use rcubes::Element;
use rcubes::icon::{Glyph, Icon, Pictures, icon, labelled};
use rcubes::image::Handle;
use rcubes::input;
use rcubes::text::{Cut, shortened};
use rcubes::theme::space;
use rcubes::toolbar::{Tool, toolbar};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Open,
}

fn view(file: &str) -> Element<'_, Message> {
    column![
        // Before a text, in the same size.
        labelled(Icon::Folder, 16, "Documents"),
        labelled(Icon::File, 16, shortened(file).cut(Cut::Middle)),
        // Alone, only where words stand near it.
        row![icon(Icon::Lock, 24), text("Only you can change this folder.")]
            .spacing(space::SMALL)
            .align_y(Center),
        input::button("Open", Some(Message::Open)).icon(Icon::Open),
    ]
    .spacing(space::MEDIUM)
    .into()
}
```

The icons are a font, `FONT` of `rcubes::icon`. Give it to your program once, or an empty box or nothing stands where an icon belongs, also inside of the blocks:

```rust
        .font(rcubes::icon::FONT)
```

## All of them

![All icons with their names, in light colours](pictures/icons-all-light.png)

![All icons with their names, in dark colours](pictures/icons-all-dark.png)

| | Names |
| --- | --- |
| A | `Icon::Add`, `Icon::Assistant`, `Icon::Attach` |
| B | `Icon::Back` |
| C | `Icon::Calendar`, `Icon::Close`, `Icon::Collapse`, `Icon::Confirm`, `Icon::Copy`, `Icon::Cut` |
| D | `Icon::Delete`, `Icon::Download` |
| E | `Icon::Edit`, `Icon::Error`, `Icon::Expand`, `Icon::Export` |
| F | `Icon::File`, `Icon::Filter`, `Icon::Fit`, `Icon::Folder`, `Icon::FolderAdd`, `Icon::Forward` |
| H | `Icon::Help`, `Icon::Hide`, `Icon::History` |
| I | `Icon::Import`, `Icon::Info` |
| K | `Icon::Key`, `Icon::Keyboard` |
| L | `Icon::Language`, `Icon::Less`, `Icon::Link`, `Icon::Lock` |
| M | `Icon::Menu`, `Icon::More`, `Icon::MoveDown`, `Icon::MoveUp` |
| N | `Icon::Notification` |
| O | `Icon::Open`, `Icon::OpenExternal` |
| P | `Icon::Paste`, `Icon::Pause`, `Icon::Picture`, `Icon::Play`, `Icon::Plugin`, `Icon::Print` |
| Q | `Icon::Quit` |
| R | `Icon::Redo`, `Icon::Refresh`, `Icon::Rename`, `Icon::Reset` |
| S | `Icon::Save`, `Icon::Search`, `Icon::Send`, `Icon::Settings`, `Icon::Share`, `Icon::Show`, `Icon::Sort`, `Icon::Star`, `Icon::StarFull`, `Icon::StarHalf`, `Icon::Stop`, `Icon::Success`, `Icon::Sync` |
| T | `Icon::Theme`, `Icon::Turn` |
| U | `Icon::Undo`, `Icon::Unfold`, `Icon::Unlock`, `Icon::Upload`, `Icon::User` |
| W | `Icon::Warning` |

`COUNT` says how many there are.

## Settings

| Call | What it does |
| --- | --- |
| `icon(icon, size)` | The icon alone, as a text of iced. It has the colour of the text around it, `.style(…)` gives it another one. |
| `labelled(icon, size, words)` | The icon before its words, a text or a [shortened](Text.md) one |
| `Icon::Save.glyph()` | The letter of the font |
| `.icon(Icon)` | On a [button](Buttons.md) or an entry of a [menu](Menu.md) |

## Icons of your own

Your program can bring a font of its own, given with a second `.font(…)`. An icon of it is a `Glyph`, the letter and its font:

```rust
/// An icon of the program's own font, which has the name of its family.
const OWN: Glyph = Glyph {
    code: '\u{e000}',
    font: Font::with_name("My Icons"),
};

fn own_icon<'a>() -> Element<'a, Message> {
    labelled(OWN, 16, "Mix").into()
}
```

`icon`, `labelled` and `.icon(…)` take such a `Glyph` like an `Icon`.

## Pictures instead of icons

A picture that is no letter of a font, such as the icon of another program, has a number at its button or entry. `Pictures` makes it from the number and the size:

```rust
/// The icons of other programs, which this one has loaded, in a bar and in the menu of what has no room.
fn programs(icons: &[Handle]) -> Element<'_, Message> {
    let pictures = Pictures::new(|number, size| {
        let icon = usize::try_from(number).ok().and_then(|at| icons.get(at));
        let icon = icon.map(|icon| image(icon.clone()).width(size).height(size));
        iced::widget::container(icon).into()
    });
    let program = |(number, name)| {
        let button = input::icon_button(Icon::Open, name, Some(Message::Open));
        Tool::new(button.picture(number))
    };
    let all = (0..).zip(["Painter", "Player", "Mail"]).map(program);
    toolbar("Programs", "More programs", all)
        .icon_size(32)
        .pictures(pictures)
        .into()
}
```

| Light | Dark |
| --- | --- |
| ![Three buttons in a bar, each with a coloured picture of its own](pictures/icons-pictures-light.png) | ![The same in dark colours](pictures/icons-pictures-dark.png) |

`Toolbar::pictures` shows them in the bar and in its menus, `Menu::pictures` in a menu, and `Button::pictured` makes one button with its picture. Where none of them is called, the icon of the button shows. Load the images before: what is not loaded yet is missing for a moment.

## Keyboard

An icon takes no focus. One that can be clicked is an `icon_button`, see [Buttons](Buttons.md).

## Take care

- An icon alone says little. Put words beside it, or a [tooltip](Tooltip.md) round its button.
- Use each icon only for its meaning: `Icon::Delete` for what is lost, `Icon::Close` for what goes away.
- The name of the font is "App Icons". Give a font of your own another name.
- The pictures are a selection of Fluent UI System Icons by Microsoft, under the MIT licence. Its text is [icons.LICENSE.txt](https://github.com/degoya/rCubes/blob/main/crates/rcubes/resources/icons.LICENSE.txt), pass it on with your program.
