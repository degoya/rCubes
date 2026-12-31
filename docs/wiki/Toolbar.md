# Toolbar

The tools of a page in a line. What has no room opens behind the last button, so nothing is lost in a narrow window.

| Light | Dark |
| --- | --- |
| ![Tools beside each other, one of them on, in light colours](pictures/toolbar-light.png) | ![The same in dark colours](pictures/toolbar-dark.png) |
| ![A narrow bar with the menu of its last button open, in light colours](pictures/toolbar-narrow-light.png) | ![The same in dark colours](pictures/toolbar-narrow-dark.png) |

```rust
use rcubes::Element;
use rcubes::float::Entry;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::toolbar::{Tool, toolbar};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    New,
    Save,
    SaveAll,
    ByName,
    ByDate,
    SmallRows,
    Help,
}

fn view(small: &bool) -> Element<'_, Message> {
    let save = input::icon_button(Icon::Save, "Save", Some(Message::Save));
    let all = Entry::new("Save all", Some(Message::SaveAll));
    let sort = input::button("Sort", None).icon(Icon::Sort);
    let orders = vec![
        Entry::new("By name", Some(Message::ByName)).into(),
        Entry::new("By date", Some(Message::ByDate)).into(),
    ];
    let help = input::icon_button(Icon::Help, "Help", Some(Message::Help));
    toolbar(
        "Tools",
        "More tools",
        [
            Tool::new(input::button("New", Some(Message::New)).icon(Icon::Add)).keys("Ctrl+N"),
            Tool::split(save, "Other ways to save", vec![all.into()]),
            Tool::line(),
            Tool::menu(sort, orders),
            Tool::new(input::button("Small rows", Some(Message::SmallRows)).on(*small)),
        ],
    )
    .apart([Tool::new(help).keys("F1")])
    .into()
}
```

A tool is a [`Button`](Buttons.md) as it stands alone. The bar gives it its height and its ring, and keeps itself which of its menus is open, so the entries are given at once.

## Settings

| Call | What it does |
| --- | --- |
| `toolbar(label, more, tools)` | Makes a `Toolbar`. Nobody sees the label, it names the bar for a screen reader. `more` names the last button. |
| `Tool::new(button)` | One `Tool`: words, an icon, or both. It may be [`on`](Toggle-group-segments.md). |
| `Tool::menu(button, entries)` | The whole button opens a [menu](Menu.md) |
| `Tool::split(button, words, entries)` | The button acts, and an arrow opens the rest, as a [split button](Split-button.md) does. The words name the arrow. |
| `Tool::line()` | Separates two groups |
| `.keys(words)` on a tool | The keys that do the same. They stand in the hint and in the menu; the program makes them work. |
| `.hint(words)` on a tool | Other words in the hint than the name and the keys |
| `.apart(tools)` | These stand at the far end and stay for longest |
| `.upright()` | From the top to the bottom |
| `.framed()` | An edge round each tool |
| `.icon_size(16 to 48)` | How large the icons are. Larger ones make the bar higher. |
| `.pictures(Pictures)` | Makes a `Pictured`, the bar with the pictures of tools that have one, `.picture(number)` on the button, also in the menus. Call it last. See [Icons](Icons.md) |
| `.density(Density)` | How high it is, see [distances](Distances-and-density.md) |
| `.look(look::Toolbar)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |
| `room_for(lengths, more, spacing, room)` | How many of the first tools show. The bar asks the same function; it is there for a program that wants to know it, too. |

## What stays when there is little room

- The tools keep their order. None goes for the sake of a shorter one behind it.
- In the menu each has its name, its keys, its tick and its submenu. A split tool becomes two entries.
- When one of them is on, the last button looks as if it was on, too.
- The keyboard goes with a tool that loses its room to the last button.

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | into the bar and out of it: all of it is one stop |
| Left, Right | to the next tool. In an upright bar it is Up and Down, and Right goes to the arrow of a split tool. |
| Home, End | to the first and to the last tool |
| Space, Enter | press it, or open its menu |

## Take care

- For a menu of the bar itself, such as "Arrange", put the bar into [`Menu::context`](Menu.md). It opens with a right click, with a resting finger and with the menu key.
- For a menu about one tool, such as "Remove", give it `Tool::context(entries)`. It opens in the same ways in place of that of the bar. Put the entries of the bar into it, too, if they are wanted there.
- An icon alone needs a name that says what it does. The bar shows it as a hint.
- Only buttons belong here. A slider or a field stands beside the bar.
