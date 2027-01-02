# Choice with a search

One of many values, found by typing. For a few values take a [select](Select.md).

| Light | Dark |
| --- | --- |
| ![A field with "be" typed into it. Its list shows "Berlin" and "Bern" with these letters marked, in light colours](pictures/combo-light.png) | ![The same in dark colours](pictures/combo-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/combo-high-contrast.png) | ![The same in light high contrast](pictures/combo-high-contrast-light.png) |

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::float::Combo;
use rcubes::focus::{Label, Marked};
use rcubes::theme::space;

#[derive(Debug, Clone)]
enum Message {
    City(String),
}

struct App {
    cities: Vec<String>,
    city: Option<String>,
}

fn view(app: &App) -> Element<'_, Message> {
    let label = Marked::parse("&City");
    let combo = Combo::new(label.clone(), &app.cities, app.city.clone(), Message::City)
        .placeholder("Search for a city")
        .empty("Nothing found")
        .width(220);
    // It does not show its label, so that stands above.
    column![Label::new(label), combo]
        .spacing(space::TINY)
        .into()
}
```

A value is anything with `ToString`, `Clone` and `PartialEq`. It is found when each typed word stands in it. Your program only hears of the value that was taken: what is typed and whether the list is open stays in the control.

The list can have groups, pictures and a word at the right edge. Only the pictures of the rows in sight are asked for:

| Light | Dark |
| --- | --- |
| ![The list is open. Above the values stand the groups Favourites, Sky and Water, each value has a small picture and its size at the right, in light colours](pictures/combo-groups-light.png) | ![The same in dark colours](pictures/combo-groups-dark.png) |

```rust
/// A picture, the group in which it stands, and how large it is.
type Scene = (&'static str, &'static str, &'static str);

const SCENES: [Scene; 5] = [
    ("Evening", "Favourites", "4 MB"),
    ("Morning", "Sky", "3 MB"),
    ("Evening", "Sky", "4 MB"),
    ("Lake", "Water", "2 MB"),
    ("Surf", "Water", "6 MB"),
];

#[derive(Clone)]
struct Picture(Scene);

impl PartialEq for Picture {
    /// It is the same one in both groups.
    fn eq(&self, other: &Self) -> bool {
        self.0.0 == other.0.0
    }
}

impl std::fmt::Display for Picture {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.0.0)
    }
}

fn pictures_of<'a>(chosen: &str) -> Element<'a, &'static str> {
    let all = SCENES.map(Picture).to_vec();
    let chosen = all.iter().find(|one| one.0.0 == chosen).cloned();
    Combo::new("Picture", all, chosen, |one| one.0.0)
        .groups(|one| one.0.1.to_owned())
        .details(|one| one.0.2.to_owned())
        .pictures((48.0, 27.0), |one| Some(small_picture(one.0.0)))
        .empty("Nothing found")
        .into()
}
```

It can also stand at an element that your program draws, such as a tile. The element opens the field with its list, which may be wider:

| Light | Dark |
| --- | --- |
| ![A tile with a number, a picture and a name. Below it a field for the search is open, with the list of all pictures in their groups, in light colours](pictures/combo-tile-light.png) | ![The same in dark colours](pictures/combo-tile-dark.png) |

```rust
use iced::Alignment;
use iced::widget::{container, row, text};
use rcubes::icon::{Icon, icon};

fn tile<'a>(chosen: &'static str) -> Element<'a, &'static str> {
    let all = SCENES.map(Picture).to_vec();
    let now = all.iter().find(|one| one.0.0 == chosen).cloned();
    let sign = icon(Icon::Expand, 12);
    let picture = container(small_picture(chosen)).width(48).height(27);
    let face = row![text("1"), picture, text(chosen), sign];
    let face = face.spacing(8).align_y(Alignment::Center);
    Combo::new("Pad 1", all, now, |one| one.0.0)
        .groups(|one| one.0.1.to_owned())
        .pictures((48.0, 27.0), |one| Some(small_picture(one.0.0)))
        .placeholder("Search")
        .empty("Nothing found")
        .width(240)
        .at(container(face).padding(8).style(container::bordered_box))
        .into()
}
```

An option whose group has an empty name stands without a heading. As the first one it is the place for "Empty".

## Settings

| Call | What it does |
| --- | --- |
| `Combo::new(label, options, chosen, on_select)` | The label is not shown, it names the control and gives it its letter. Lend thousands of options, as here, and they are not copied. Without options it is disabled. |
| `.placeholder(words)` | Stands there while nothing is chosen |
| `.empty(words)` | What the list says when nothing was found. Without it there is no list then. |
| `.groups(function)` | The name of the group of a value. It stands above the first one, and the typed words are looked for in it, too. Values of a group stand together in the options. |
| `.details(function)` | A short word at the right edge, which is looked for, too. It takes at most half of the row. |
| `.pictures(size, function)` | A picture before each value that has one. Keep the pictures in your program, here they are only handed over. |
| `.at(element)` | Stands at this element and not in a field. The element says itself what is chosen, and sends nothing. Give a placeholder, because the field is empty when it opens. |
| `.look(look::Combo)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |
| `.width(Length)` | All there is without a call. At an element it is the width of the field, a number that counts where it is more than that of the element. |
| `.density(Density)` | The height, also of the entries, see [Distances and density](Distances-and-density.md) |
| `.enabled(bool)` | `false` disables it |
| `.letter(Option<char>)` | The letter that reaches it, when the label is not a `Marked` one |
| `.description(words)` | More than the label says, for tools that read the window. Nobody sees it. |
| `.id(id)` | Keeps it the same control when its label changes, and lets an operation find it |

## Keyboard

| Key | What happens |
| --- | --- |
| Letters | open the list with what they find |
| Down, Up, Enter, F4 | open the whole list, on the chosen value |
| Alt and its letter, on a Mac Ctrl+Option | go to it, and open it at an element |

At an element Space opens it, too, and letters do not.

In the open list:

| Key | What happens |
| --- | --- |
| Up, Down | choose another value, also round the ends |
| Page Up, Page Down | go on by what is in sight |
| Home, End | the first or the last value, while nothing is typed |
| Enter | takes the value |
| Escape | closes the list and leaves everything as it was |
| Tab | closes the list and goes on in the window |

## Take care

- Show the label above it, as in the example.
- What is typed is a search and never a value of its own. For that take a field with [suggestions](Suggestions.md).
- When nothing is typed yet, the field shows the chosen value. It is not there to be changed letter by letter.
- It searches all options with each letter, and once more whenever your program builds a new view while the list is open, because they may be others by then. With a hundred thousand options one search takes about 5 to 11 milliseconds.
- A [page of settings](Settings-page.md) takes it with `Entry::combo`.
