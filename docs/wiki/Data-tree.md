# Data tree

Objects, lists and values in each other, such as an answer in JSON or a file of settings: to look at, to search, to copy and to change.

| Light | Dark |
| --- | --- |
| ![A search field with "pea". Below it a tree with names and values, in which "Peas" is marked, and below that its path](pictures/data-light.png) | ![The same in dark colours](pictures/data-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/data-high-contrast.png) | ![The same in light high contrast](pictures/data-high-contrast-light.png) |

```rust
use iced::widget::{column, text};
use rcubes::Element;
use rcubes::data::{Data, DataTree, Event, Explorer, Words, Wrong};
use rcubes::input;
use rcubes::text::muted;
use rcubes::theme::space;

struct Answer {
    data: Data,
    explorer: Explorer,
    search: String,
    words: Words,
}

#[derive(Debug, Clone)]
enum Message {
    Tree(Event),
    Search(String),
}

impl Answer {
    fn read(json: &str) -> Result<Self, Wrong> {
        let data = Data::read(json)?;
        Ok(Self {
            explorer: Explorer::new(&data),
            data,
            search: String::new(),
            words: Words {
                label: "Answer".to_owned(),
                root: "All".to_owned(),
                name: "Name".to_owned(),
                value: "Value".to_owned(),
                entries: "{} entries".to_owned(),
                entry: "1 entry".to_owned(),
                typed: "New text".to_owned(),
                taken: "There is one with this name".to_owned(),
                unfit: "A number, true, false or null, please".to_owned(),
                sign: r"Write \\ for \".to_owned(),
            },
        })
    }

    fn view(&self) -> Element<'_, Message> {
        let tree = DataTree::new(&self.data, &self.explorer, &self.words, Message::Tree);
        let path = self.explorer.cursor().and_then(|id| self.data.path(id));
        column![
            input::search("Search", &self.search, "Empty the search").on_input(Message::Search),
            tree.editable(),
            text(path.unwrap_or_default()).style(muted),
        ]
        .spacing(space::SMALL)
        .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Tree(event) => {
                for change in self.explorer.follow(event, &self.data) {
                    self.data.apply(change);
                }
            }
            Message::Search(search) => {
                self.explorer.search(&search);
                self.explorer.next(&self.data, false);
                self.search = search;
            }
        }
    }
}
```

The program keeps the `Data` and the `Explorer`, which knows what is open, chosen, searched and typed. `Explorer::follow` says what is to be changed, and the program does it, asks first or keeps it for an undo.

## The data

| Call | What it does |
| --- | --- |
| `Data::read(text)` | Reads JSON. `Wrong` says the line and the column where it is none. |
| `Builder` | Puts data together from what the program has: `object`, `list`, `name`, `value`, `end` and `finish` |
| `data.json(id, lines)` | An entry with all that is in it as JSON, on one line or on many |
| `data.path(id)` | Where an entry is, such as `$.beds[1].plant` |
| `data.root()`, `.entries(id)`, `.parent(id)`, `.name(id)`, `.value(id)` | Lead through the data |
| `data.add(to, name, value)` | Puts something at the end of an object or a list, and gives its id |
| `data.apply(change)` | Gives an entry another name or value, or removes it: `Change::Name`, `Change::Put`, `Change::Remove` |

Numbers stay as they were written, so `1.50` and numbers with fifty digits lose nothing. The entries keep their order. Data may be as deep as they like.

From `serde_json` go through its `Value` with a `Builder`. It rounds numbers and sorts names unless you switch on its features `arbitrary_precision` and `preserve_order`.

## What is seen

| Call | What it does |
| --- | --- |
| `Explorer::new(&data)` | Only the outermost entry is open |
| `explorer.search(words)` | Marks what is found in names and values |
| `explorer.next(&data, back)` | Goes to the next one that was found, and opens what it is in |
| `explorer.hits(&data)` | All that was found |
| `explorer.go_to(&data, id)` | Goes to an entry and opens what it is in |
| `explorer.turn(id, open)`, `.turn_all(&data, open)` | Open and close |
| `event.menu()` | Somebody wants the menu of an entry. The program shows it, such as to add something. |
| `event.long_text(&data)` | Somebody wants to change a text that is too long for its row. Show it in a [text area](Text-area.md). |

## The block

| Call | What it does |
| --- | --- |
| `DataTree::new(&data, &explorer, &words, on_event)` | The tree. All its `Words` are yours. |
| `.editable()` | Without it, it only shows and copies |
| `.height(…)`, `.density(…)`, `.look(…)`, `.id(…)` | As in a [Table](Table.md) |

## Keyboard

The keys are those of [Cells](Cells.md) and of a [tree with columns](Tree-with-columns.md). Of its own are:

| Key | What happens |
| --- | --- |
| Enter, F2 | edits a name or a value, turns `true` and `false`, opens and closes an object or a list |
| Delete | removes the chosen entries with all that is in them |
| Ctrl+C, on a Mac Cmd+C | copies a value. Of an object or a list it copies all as JSON. |
| Ctrl+V, on a Mac Cmd+V | JSON takes the place of the value, also a whole object. In a text it stays a text. |

## Take care

- While a text is edited, a line break stands there as `\n` and a `\` as `\\`, as in JSON.
- A text stays a text, whatever is typed. To make it a number, let the program give the entry another value.
- Of a very long text the first 1000 characters are shown. It is copied and searched whole.
