# Search field

A search field takes the words that somebody looks for. It has a magnifier before them and a cross behind them.

| Light | Dark |
| --- | --- |
| ![A field with a magnifier, the letter p and a cross, and the fruits that have a p in their name below](pictures/search-field-light.png) | ![The same in dark colours](pictures/search-field-dark.png) |

```rust
use iced::Task;
use iced::widget::{column, text};
use rcubes::Element;
use rcubes::input;
use rcubes::search::Query;
use rcubes::text::muted;
use rcubes::theme::space;

const FRUIT: [&str; 5] = ["Apple", "Cherry", "Grape", "Pear", "Plum"];

#[derive(Default)]
struct Shop {
    search: String,
}

#[derive(Debug, Clone)]
enum Message {
    Search(String),
}

fn view(shop: &Shop) -> Element<'_, Message> {
    let query = Query::new(&shop.search);
    let is_found = |name: &&&str| query.as_ref().is_none_or(|query| query.finds([**name]));
    let found: Vec<_> = FRUIT.iter().filter(is_found).copied().collect();
    column![
        input::search("Search", &shop.search, "Empty the search").on_input(Message::Search),
        text(match found.is_empty() {
            true => "Nothing found.".to_owned(),
            false => found.join(", "),
        })
        .style(muted),
    ]
    .spacing(space::SMALL)
    .into()
}

fn update(shop: &mut Shop, message: Message) -> Task<Message> {
    // The cross and Escape send an empty text.
    let Message::Search(search) = message;
    shop.search = search;
    Task::none()
}
```

The program does the searching, with a `Query` it finds what the blocks of rCubes would find.

## Searching

| Call | What it does |
| --- | --- |
| `Query::new(typed)` | What somebody typed. `None` when it is empty or has only blanks: then show everything. |
| `Query::loose(typed)` | The same, but blanks and signs do not count: `candybasins` and `candy-b` find "Candy Basins" |
| `.finds(texts)` | Whether each word stands in one of the texts, such as `[title, author]`. Capital letters and the order do not matter. For one text it is `.finds([text])`. |
| `.marks(text)` | Where the words stand in a text, counted in characters |

`rcubes::text::shortened(text).found(query.as_ref())` marks the words in a text.

## Settings

| Call | What it does |
| --- | --- |
| `search(label, text, name)` | A `Field` with a magnifier. The name is that of its cross, for the keyboard and for tests. |
| `.on_input(message)` | What is sent with the whole text after each change. The cross and Escape send an empty text. Without it the field is disabled. |
| `.on_submit(message)` | What Enter sends, for a search that takes long |

Everything else is as with a [text field](Text-field.md), also `.placeholder(example)` and `.look(look::Field)`. A field with the magnifier alone is `field(label, text).icon(Icon::Search)`.

## Keyboard

| Key | What happens |
| --- | --- |
| Escape | empties the field; when it is empty, takes the focus away. In a dialog the first press empties the field, the next one closes the dialog. |
| Tab | goes to the cross and then on |
| Enter, Space on the cross | empties the field; the focus goes back into it |

## Take care

- The cross is there only while there is something to empty.
- Say it when nothing is found. An empty page looks like a fault.
- For a choice from a long list take a [choice with a search](Choice-with-search.md), for commands the [command palette](Command-palette.md).
