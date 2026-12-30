# Tree with columns

A [table](Table.md) whose rows stand in each other, such as folders with their size and date.

| Light | Dark |
| --- | --- |
| ![Work on a house with its days. "House" and "Roof" are open, and what is in them stands further in](pictures/nested-light.png) | ![The same in dark colours](pictures/nested-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/nested-high-contrast.png) | ![The same in light high contrast](pictures/nested-high-contrast-light.png) |

```rust
use std::collections::BTreeSet;

use iced::widget::text;
use rcubes::Element;
use rcubes::list::{Arrows, Chosen, Event, Keys};
use rcubes::table::{Column, Table, Width};
use rcubes::tree::{Level, open_rows};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Of {
    Work,
    Days,
}

/// What it is, how deep it stands, and how many days it takes.
const WORK: [(&str, usize, u32); 7] = [
    ("House", 0, 95),
    ("Ground", 1, 20),
    ("Roof", 1, 32),
    ("Beams", 2, 14),
    ("Tiles", 2, 18),
    ("Garden", 0, 12),
    ("Fence", 1, 4),
];

struct Plan {
    open: BTreeSet<usize>,
    chosen: Chosen<usize>,
}

impl Plan {
    /// The rows that are to be seen.
    fn shown(&self) -> Vec<usize> {
        open_rows(WORK.len(), |at| WORK[at].1, |at| self.open.contains(&at))
    }

    fn view(&self) -> Element<'_, Event<usize>> {
        let shown = self.shown();
        let [keys, names, cells, levels] = std::array::from_fn(|_| shown.clone());
        let has_more = |at: usize| WORK.get(at + 1).is_some_and(|next| next.1 > WORK[at].1);
        Table::new(
            "Work",
            Keys::new(shown.len(), move |row| keys[row]),
            &self.chosen,
            vec![
                Column::new(Of::Work, "Work", Width::REST),
                Column::new(Of::Days, "Days", Width::fixed(70.0)).right(),
            ],
            move |row| WORK[names[row]].0.to_owned(),
            move |row, of| {
                let (name, _, days) = WORK[cells[row]];
                match of {
                    Of::Work => text(name).into(),
                    Of::Days => text(days).into(),
                }
            },
        )
        .tree(move |row| {
            let at = levels[row];
            let open = has_more(at).then(|| self.open.contains(&at));
            let depth = WORK[at].1;
            Level { depth, open }
        })
        .on_event(|event| event)
        .into()
    }

    fn update(&mut self, event: Event<usize>) {
        let shown = self.shown();
        let keys = Keys::new(shown.len(), |row| shown[row]);
        self.chosen.follow(&event, Arrows::Choose, &keys);
        match event {
            Event::Turn { key, open: true } => {
                self.open.insert(key);
            }
            Event::Turn { key, open: false } => {
                self.open.remove(&key);
            }
            _ => {}
        }
    }
}
```

As in a [Tree](Tree.md), the program keeps what is open, and `open_rows` finds the rows that are to be seen.

## Settings

| Call | What it does |
| --- | --- |
| `Table::tree(level)` | The rows stand in each other. `level` says for each how deep it is and whether it is open. |
| `Table::sign(sign)` | Another sign than the arrow, for example while something is loading |
| `Table::shape(look::Tree)` | How far the rows are moved in, and where the signs stand |

All else is as in a [Table](Table.md): the head, the widths, columns that leave where it is narrow, a field for a new name with `rename`, and [cells](Cells.md) with `cells`.

## Keyboard

| Key | What happens |
| --- | --- |
| Right | opens the row, or goes into it when it is open |
| Left | closes the row, or goes out to the one that it is in |

All others are those of a [List](List.md). With [cells](Cells.md), where the arrows go from cell to cell:

| Key, in the first column | What happens |
| --- | --- |
| Right | opens the row, or goes to the next cell when there is nothing to open |
| Left | closes the row, or goes out to the one that it is in |

## Take care

- The arrows stand in the first column that is shown. Give the column of the names `leaves(None)` or a width of the rest, so that it always stays, and do not let it be moved from there.
- To sort, sort the rows that are in the same one, and leave each followed by what is in it.
- A press on an arrow chooses nothing. When a row is closed that the cursor is in, the cursor goes to that row.
- Very deep rows are moved in no further than half of the first column, so that their names stay to be seen.
