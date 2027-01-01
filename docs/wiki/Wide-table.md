# Wide table

A [Table](Table.md) with many columns. The first ones stay, the others scroll to the side.

| Light | Dark |
| --- | --- |
| ![A table with the houses at the left and January to May beside them. A scroll bar below them shows that there is more, in light colours](pictures/wide-table-light.png) | ![The same table in dark colours](pictures/wide-table-dark.png) |
| ![The same table with the houses still at the left and later months beside them. A line marks where some are hidden](pictures/wide-table-moved-light.png) | ![The same in dark colours](pictures/wide-table-moved-dark.png) |

```rust
use iced::widget::text;
use rcubes::Element;
use rcubes::list::{self, Arrows, Chosen, Keys};
use rcubes::table::{self, Column, Table, Width};
use rcubes::text::shortened;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Of {
    House,
    Month(usize),
}

#[derive(Debug, Clone)]
enum Message {
    Row(list::Event<usize>),
    Column(table::Event<Of>),
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// How much water each house took in each month.
struct Water {
    houses: Vec<(&'static str, [u32; 12])>,
    chosen: Chosen<usize>,
    /// How wide the column of each month is.
    widths: [f32; 12],
}

impl Water {
    fn view(&self) -> Element<'_, Message> {
        let months = MONTHS.iter().enumerate();
        let months = months.map(|(at, month)| {
            let width = Width::fixed(self.widths[at]);
            Column::new(Of::Month(at), *month, width).right().unsorted()
        });
        let house = Column::new(Of::House, "House", Width::fixed(120.0)).unsorted().fixed_width();
        let cell = |row: usize, of: &Of| {
            let (house, water) = &self.houses[row];
            match of {
                Of::House => shortened(*house).into(),
                Of::Month(at) => text(water[*at]).into(),
            }
        };
        let keys = Keys::new(self.houses.len(), |row| row);
        let name = |row: usize| self.houses[row].0.to_owned();
        let columns = std::iter::once(house).chain(months).collect();
        Table::new("Water", keys, &self.chosen, columns, name, cell)
            // The houses stay, and the months scroll.
            .wide(1)
            .fixed_order()
            .on_event(Message::Row)
            .on_columns(Message::Column)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Row(event) => {
                let keys = Keys::new(self.houses.len(), |row| row);
                self.chosen.follow(&event, Arrows::Choose, &keys);
            }
            Message::Column(table::Event::Width(Of::Month(at), width)) => {
                self.widths[at] = width.unwrap_or(64.0);
            }
            Message::Column(_) => {}
        }
    }
}
```

`.wide(1)` keeps the first column in its place, `.wide(0)` none. Every column keeps its width: none gives way or is left out where the window is narrow, whatever `Column::leaves` says. Where there is room for all of them, nothing scrolls and there is no bar.

Everything else is as in a [Table](Table.md): sorting, dragging widths and columns, [Cells](Cells.md) to edit, [rows in each other](Tree-with-columns.md), and a hundred thousand rows.

## Scrolling to the side

| With | What happens |
| --- | --- |
| The bar below the rows | is dragged; a click beside its thumb goes on by what is in sight |
| Shift and the wheel, a wheel that tilts, a touchpad | scroll the columns. Without Shift the wheel scrolls the rows. |
| A finger that goes sideways | moves the columns. Up and down it moves the rows, never both at once. |
| Left, Right in the rows | scroll the columns, with Ctrl as far as they go, on a Mac with the command key |
| Shift+Left, Shift+Right in a table with `.tree(level)` | the same: without Shift the arrows open and close the rows there |
| A title that is dragged to the left or right end | moves the columns along |

What somebody works with comes into sight by itself: the title that the keyboard is on, the cell of the cursor, the field of an edit or of a new name, and a button in a cell that Tab leads to.

From the program it goes with an operation of iced, such as `iced::widget::operation::scroll_to` with the `.id(id)` of the table and an `x`.

## Take care

- There is no row with sums. Put it below the table yourself, but it does not scroll along.
- A column with `Width::REST` takes what is left. In a table that scrolls nothing is left, so it has its least width.
- In a window that is hardly wider than the columns that are to stay, fewer of them do. In a tree the first one gets narrower instead.
- A finger that goes sideways moves the columns, so [swipes](List.md#swiping-a-row) do nothing while there are some to move.
- All cells of the rows in sight are built, also those out of sight at the side. With hundreds of columns, keep them simple.
- A text field that you put into a cell yourself draws its marked words over the columns that stay while it is half behind them, because iced does not cut them off. The field of an [edit](Cells.md) does not.
- Fingers are only tested in simulation.
