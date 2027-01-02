# Page of settings

The program gives a list of entries with their values. The page draws them, leads the keyboard and searches.

| Light | Dark |
| --- | --- |
| ![A field to search, the group "General" with a list and a switch, the group "Letters" with a field and a button, in light colours](pictures/settings-page-light.png) | ![The same page in dark colours](pictures/settings-page-dark.png) |

```rust
use iced::widget::{container, scrollable};
use rcubes::Element;
use rcubes::float::Select;
use rcubes::input::{self, field, switch};
use rcubes::layout::{Entry, Group, Settings};
use rcubes::theme::space;

#[derive(Debug, Clone)]
enum Message {
    Search(String),
    Look(&'static str),
    Sound(bool),
    Name(String),
    Reset,
}

struct App {
    typed: String,
    look: &'static str,
    sound: bool,
    name: String,
}

fn view(app: &App) -> Element<'_, Message> {
    let look = Select::new("Colours", ["Light", "Dark"], Some(app.look), Message::Look);
    let sound = switch("Sounds", app.sound, Some(Message::Sound(!app.sound)));
    let name = field("Your name", &app.name).on_input(Message::Name);
    let general = [
        Entry::select(look).keywords("theme night"),
        Entry::tick(sound).about("When a letter comes in."),
    ];
    let letters = [
        Entry::field(name).about("Stands below each letter."),
        Entry::button("All settings", input::button("Reset", Some(Message::Reset))),
    ];
    let page = Settings::new([
        Group::new("General", general),
        Group::new("Letters", letters).about("What others see."),
    ])
    .search(
        field("Search", &app.typed).on_input(Message::Search),
        "No setting has these words.",
    )
    .letters();
    // It is as high as its entries, so it needs something that scrolls.
    scrollable(container(page).padding(space::MEDIUM)).into()
}
```

While something stands in the search, only the entries are there in which each word is found. In their names and explanations it is marked. "letter" also finds what stands in a group of that name:

| Light | Dark |
| --- | --- |
| ![The search for "letter" leaves three entries, the found words are marked, in light colours](pictures/settings-page-search-light.png) | ![The same search in dark colours](pictures/settings-page-search-dark.png) |

With `.letters()` each entry has a letter. It is underlined while Alt is held:

| Light | Dark |
| --- | --- |
| ![In each name one letter is underlined, in light colours](pictures/settings-page-letters-light.png) | ![In each name one letter is underlined, in dark colours](pictures/settings-page-letters-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `Settings::new(groups)` | The page with its groups in their order |
| `.search(field, nothing)` | A [field](Text-field.md) above the entries. The words `nothing` show when no entry was found. |
| `.letters()` | Gives each entry without a letter one that no other entry has |
| `.lines()`, `.cards(least)` | Each entry in one line, and each group as a card, see [Settings in cards](Settings-in-cards.md) |
| `.density(Density)` | The height of all controls but those in an `Entry::content`, see [Distances and density](Distances-and-density.md) |
| `Group::new(name, entries)` | Entries that belong together. An empty name is not shown. |
| `.about(words)` | An explanation in small words, for a `Group` or an `Entry` |
| `.keywords(words)` | More words that find an `Entry`, nobody sees them |

| Entry | What it is |
| --- | --- |
| `Entry::tick(tick)` | A [switch or a checkbox](Checkbox-radio-switch.md) |
| `Entry::select(select)` | A [list of values](Select.md) |
| `Entry::combo(combo)` | A [choice with a search](Choice-with-search.md) |
| `Entry::field(field)` | A [text field](Text-field.md) or a [number field](Number-field.md) |
| `Entry::button(name, button)` | A [button](Buttons.md) with a name above it |
| `Entry::content(name, content)` | Anything else below its name, for example radio buttons |

The search looks through the names, the explanations, the values of a list, the words of a button, the keywords and the name and explanation of the group. It does not matter whether letters are large or small.

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous entry, and what gets the focus scrolls into sight |
| Alt and a letter, on a Mac Ctrl+Option | go to an entry with a field or a list, turn a switch, press a button |
| All others | as on the pages of the controls |

## Take care

- Fields and lists are at most 360 wide.
- The page is as high as its entries. Put it into a `scrollable`, with some room around it, or the ring of the focus is cut off. The content of a [dialog](Dialog.md) scrolls by itself.
- The search never looks through what somebody typed into a setting.
- `Entry::content` gets no letter, its controls have to bring their own. The search does not look into it either, so give it `.keywords(…)`.
- `.letters()` knows only the page. Where the rest of the window has letters too, choose all of them with `assign`, see [Keyboard and focus](Keyboard-and-focus.md).
- The page keeps no values. Each change is a message, and the program saves it.
