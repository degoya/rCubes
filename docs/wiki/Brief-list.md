# Brief list

Short rows that go down and on in the next column, for as many names as possible at once.

| Light | Dark |
| --- | --- |
| ![Names of files in three columns, the second one chosen, with a scroll bar at the right, in light colours](pictures/brief-light.png) | ![The same in dark colours](pictures/brief-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/brief-high-contrast.png) | ![The same in light high contrast](pictures/brief-high-contrast-light.png) |

```rust
use iced::Element;
use rcubes::brief::Brief;
use rcubes::list::{Arrows, Chosen, Event, Keys, Room};
use rcubes::text::shortened;

struct Files {
    names: Vec<String>,
    chosen: Chosen<usize>,
    top: usize,
    room: Option<Room>,
}

#[derive(Debug, Clone)]
enum Message {
    File(Event<usize>),
    Top(usize),
    Room(Room),
}

impl Files {
    fn keys(&self) -> Keys<'_, usize> {
        Keys::new(self.names.len(), |row| row)
    }

    fn view(&self) -> Element<'_, Message> {
        let name = |row: usize| self.names[row].clone();
        let row = |row: usize, _width: f32| shortened(&*self.names[row]).into();
        Brief::new("Files", self.keys(), &self.chosen, name, row)
            .columns(150.0, 4.0)
            .top(self.top, Message::Top)
            .on_room(Message::Room)
            .on_event(Message::File)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::File(event) => {
                let mut chosen = self.chosen.clone();
                chosen.follow(&event, Arrows::Choose, &self.keys());
                self.chosen = chosen;
                // The cursor stays in sight.
                if let (Some(room), Some(row)) = (self.room, self.chosen.cursor()) {
                    self.top = room.top_to_show(*row, self.top, self.names.len());
                }
            }
            Message::Top(row) => self.top = row,
            Message::Room(room) => self.room = Some(room),
        }
    }
}
```

Here the program keeps which row stands first, so it can keep that for each tab. Without `.top` the list does that itself.

## Settings

| Call | What it does |
| --- | --- |
| `Brief::new(label, keys, chosen, name, row)` | As a [List](List.md). `row` gets the number of the row and its width. |
| `.columns(least, gap)` | How wide a column is at least, and the gap between two. As many as fit share the whole width. Else 200 and 4. |
| `.top(row, message)` | The program keeps the row that stands first, see [List](List.md#the-first-row-belongs-to-the-program) |
| `.on_room(message)` | Tells how many rows stand in a column, how many columns there are and how wide they are |
| `.on_event(message)`, `.on_sight(message)` | As for a [List](List.md) |
| `.chosen_by(is_chosen)`, `.keeps_choice()`, `.tells_beside()` | As for a [List](List.md) |
| `.empty(content)` | What stands there while there are no rows, a function |
| `.single()`, `.id(id)`, `.look(look::List)`, `.row_style(style)` | As for a [List](List.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Up, Down | one row back or on, also from one column to the next |
| Left, Right | the same row in the column beside. Into a shorter last column Right leads to its last row. |
| Page Up, Page Down | a column less one row back or on |

All other keys are those of a [List](List.md).

## Take care

- It scrolls by itself and fills the room it gets. Do not put it into a scrollable.
- It goes on by whole columns: a notch of the wheel is one column. The scroll bar stands at the right, as in a list.
- Neither a row nor a column is cut off. What is left of the height stays empty.
- It has no groups, and its rows cannot be dragged by the list.
