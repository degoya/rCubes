# Table

Rows with columns below a head. The program sorts, the table shows it.

| Light | Dark |
| --- | --- |
| ![A table of seven songs with title, artist and length. An arrow at "Title" shows that they are sorted by it, in light colours](pictures/table-light.png) | ![The same table in dark colours](pictures/table-dark.png) |

```rust
use iced::widget::text;
use rcubes::Element;
use rcubes::list::{self, Arrows, Chosen, Keys};
use rcubes::table::{Column, Event, Table, Width};
use rcubes::text::shortened;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Of {
    Title,
    Artist,
    Length,
}

#[derive(Debug, Clone)]
enum Message {
    Row(list::Event<u32>),
    Column(Event<Of>),
}

struct Song {
    id: u32,
    title: &'static str,
    artist: &'static str,
    seconds: u32,
}

struct Songs {
    songs: Vec<Song>,
    chosen: Chosen<u32>,
    sorted: (Of, bool),
    /// Each column with the width that somebody gave it, in their order.
    columns: Vec<(Of, Option<f32>)>,
}

impl Songs {
    fn view(&self) -> Element<'_, Message> {
        let columns = self.columns.iter().map(|(of, width)| match of {
            Of::Title => Column::new(*of, "Title", Width::REST),
            Of::Artist => Column::new(*of, "Artist", Width::fixed(width.unwrap_or(140.0))),
            Of::Length => {
                Column::new(*of, "Length", Width::fixed(width.unwrap_or(72.0))).right()
            }
        });
        let cell = |row: usize, of: &Of| {
            let song = &self.songs[row];
            match of {
                Of::Title => shortened(song.title).into(),
                Of::Artist => shortened(song.artist).into(),
                Of::Length => {
                    text(format!("{}:{:02}", song.seconds / 60, song.seconds % 60)).into()
                }
            }
        };
        let keys = Keys::new(self.songs.len(), |row| self.songs[row].id);
        let name = |row: usize| self.songs[row].title.to_owned();
        Table::new("Songs", keys, &self.chosen, columns.collect(), name, cell)
            .sorted(self.sorted.0, self.sorted.1)
            .on_event(Message::Row)
            .on_columns(Message::Column)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Row(event) => {
                let keys = Keys::new(self.songs.len(), |row| self.songs[row].id);
                self.chosen.follow(&event, Arrows::Choose, &keys);
            }
            Message::Column(Event::Sort(of)) => {
                // Once more turns it round.
                self.sorted = (of, self.sorted != (of, true));
                self.sort();
            }
            Message::Column(Event::Width(of, width)) => {
                for column in &mut self.columns {
                    if column.0 == of {
                        column.1 = width;
                    }
                }
            }
            Message::Column(Event::Move { id, before }) => {
                let at = |columns: &[(Of, _)], of| columns.iter().position(|one| one.0 == of);
                let Some(from) = at(&self.columns, id) else {
                    return;
                };
                let column = self.columns.remove(from);
                let to = before.and_then(|before| at(&self.columns, before));
                self.columns.insert(to.unwrap_or(self.columns.len()), column);
            }
            // `Event::Menu` is the place for a menu with a tick for each column.
            Message::Column(_) => {}
        }
    }

    fn sort(&mut self) {
        let (by, ascending) = self.sorted;
        self.songs.sort_by(|one, other| {
            let order = match by {
                Of::Title => one.title.cmp(other.title),
                Of::Artist => one.artist.cmp(other.artist),
                Of::Length => one.seconds.cmp(&other.seconds),
            };
            if ascending { order } else { order.reverse() }
        });
    }
}
```

Where the window is narrow, the columns first get narrower. Then those go that can be missed best, and the sorted one stays the longest:

| Light | Dark |
| --- | --- |
| ![The same table in a narrow window, with shortened texts and without the length, in light colours](pictures/table-narrow-light.png) | ![The same in dark colours](pictures/table-narrow-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `Table::new(label, keys, chosen, columns, name, cell)` | As a [List](List.md), with columns. `cell` builds what a row has in a column. |
| `.sorted(id, ascending)` | Shows the arrow at this column |
| `.on_event(message)` | What is sent about the rows, see [List](List.md) |
| `.on_sight(message)` | Tells which rows are built, to load what they show |
| `.on_columns(message)` | What is sent about the columns. Without it the head only shows. |
| `.empty(content)` | Builds what stands there while there are no rows |
| `.around((before, behind), row)` | Puts the cells of a row into something: a mark before them, a line of text below them. The numbers say how much of the width that takes. |
| `.widths(rule)` | Your own rule for the widths: from the room, which columns are shown, in which order and how wide |
| `.rename(column, rename)`, `.slow_clicks()` | See [Renaming](Renaming.md) |
| `.top(row, message)`, `.on_room(message)`, `.chosen_by(is_chosen)`, `.keeps_choice()`, `.tells_beside()`, `.stays()`, `.on_scroll(message)` | As with a [List](List.md) |
| `.wide(stays)` | All columns keep their width, and those behind the first ones scroll to the side, see [Wide table](Wide-table.md) |
| `.on_event_maybe(message)`, `.opens_with_keys()`, `.swipes(swipe)` | As with a [List](List.md) |
| `.fixed_order()` | The columns keep their order: a dragged title goes nowhere |
| `.tells_more()` | The head tells also when a width is let go, `Event::Held`, and of a right click beside the titles, `Event::Beside` |
| `.head(look::Head)` | Your own style for the head, see [Look of your program](Look-of-your-program.md) |
| `.groups(groups, heading)`, `.heights(heights)`, `.single()`, `.id(id)`, `.density(Density)`, `.row_style(style)`, `.sortable()`, `.gives(hand)`, `.takes(hand)`, `.drag_words(words)`, `.look(look::List)` | As with a [List](List.md) |

| `Column` | What it does |
| --- | --- |
| `Column::new(id, title, width)` | The program knows it by its id |
| `.right()` | Title and cells stand at the right, for numbers |
| `.sign(icon, size)` | An icon in place of the title, which is then its hint |
| `.unsorted()` | A click on the title does nothing |
| `.fixed_width()` | Nobody can drag its width or change it with a key. It still gives way in a narrow window. |
| `.tip(words)` | Words over the title while the pointer rests there: why the column is empty |
| `.leaves(order)` | Where it is narrow, the lowest number goes first. A fixed column has 0, `None` always stays. |

| `Width` | How wide it is |
| --- | --- |
| `Width::fixed(width)` | So wide, and it can be dragged |
| `Width::Fixed` | The same with bounds of your own |
| `Width::REST` | What the others leave, at least 80 |
| `Width::Rest` | The same with a share and a least width of your own |

| `Event` | What somebody wants |
| --- | --- |
| `Event::Sort` | Sort by this column, or the other way round when it is sorted by it |
| `Event::Width` | Another width, sent while it is dragged. `None` is the usual one, after a double click. |
| `Event::Move` | The column goes before another one, or to the end |
| `Event::Menu` | A right click on a title: open your [Menu](Menu.md) there, with a tick for each column, see [Choosing columns](Choosing-columns.md) |

## Keyboard

The head is one stop, the rows are the next one.

| Key in the head | What happens |
| --- | --- |
| Left, Right, Home, End | go to another title |
| Enter, Space | sort by it, once more the other way round |
| Shift+Left, Shift+Right | make the column narrower or wider |
| Delete | gives it its usual width |
| Ctrl+Left, Ctrl+Right | move the column, on a Mac with the command key |
| The menu key, Shift+F10 | ask for the menu of the columns |
| Escape | takes back a border that is being dragged |

In the rows the keys are those of a [List](List.md). To go from cell to cell and to edit them, see [Cells](Cells.md).

## Take care

- Sorting, widths, order and hidden columns are yours to keep. The table forgets them.
- One column should take the rest of the room, else the table does not fill its window.
- What is too long for its column is cut off. Use `text::shortened`, then it ends in "…".
- Keep the id of a row apart from its number. Else another row is chosen after sorting.
