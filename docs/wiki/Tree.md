# Tree

Rows that stand in each other, such as folders, to open and to close.

| Light | Dark |
| --- | --- |
| ![Folders in a tree. Inbox is open, and the folder Receipts in it is chosen, in light colours](pictures/tree-light.png) | ![The same in dark colours](pictures/tree-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/tree-high-contrast.png) | ![The same in light high contrast](pictures/tree-high-contrast-light.png) |

```rust
use std::collections::BTreeSet;

use iced::widget::text;
use rcubes::Element;
use rcubes::list::{Arrows, Chosen, Event, Keys};
use rcubes::tree::{Level, Tree, open_rows};

struct Folder {
    name: &'static str,
    /// In how many others it is.
    depth: usize,
}

struct Folders {
    /// Each is followed by what is in it. Their numbers are the keys.
    all: Vec<Folder>,
    open: BTreeSet<usize>,
    chosen: Chosen<usize>,
}

impl Folders {
    /// The folders that are to be seen.
    fn shown(&self) -> Vec<usize> {
        let depth = |folder: usize| self.all[folder].depth;
        open_rows(self.all.len(), depth, |folder| self.open.contains(&folder))
    }

    fn level(&self, folder: usize) -> Level {
        let depth = self.all[folder].depth;
        let next = self.all.get(folder + 1);
        let has_more = next.is_some_and(|next| next.depth > depth);
        Level {
            depth,
            open: has_more.then(|| self.open.contains(&folder)),
        }
    }

    fn view(&self) -> Element<'_, Event<usize>> {
        let shown = self.shown();
        let folder = move |row: usize| shown[row];
        let keys = Keys::new(self.shown().len(), folder.clone());
        let (level, name) = (folder.clone(), folder.clone());
        Tree::new(
            "Folders",
            keys,
            &self.chosen,
            move |row| self.level(level(row)),
            move |row| self.all[name(row)].name.to_owned(),
            move |row| text(self.all[folder(row)].name).into(),
        )
        .on_event(|event| event)
        .into()
    }

    fn update(&mut self, event: &Event<usize>) {
        let shown = self.shown();
        let keys = Keys::from(&shown[..]);
        self.chosen.follow(event, Arrows::Choose, &keys);
        match event {
            Event::Turn { key, open: true } => _ = self.open.insert(*key),
            Event::Turn { key, open: false } => _ = self.open.remove(key),
            _ => {}
        }
    }
}
```

Your program keeps which folders are open and gives only the rows that are to be seen. `open_rows` finds them: it takes all rows in their order, each followed by what is in it, and leaves out those in a closed one. A program that has such a list already gives that.

When a folder is deleted, take it and all that is in it out of what is chosen first, with `Chosen::without` as on the page [List](List.md). The next row that stays has the cursor then.

## Settings

| Call | What it does |
| --- | --- |
| `Tree::new(label, keys, chosen, level, name, row)` | As a [List](List.md). `level` says for each row in how many others it is, and whether it is open. `None` is a row with nothing in it. |
| `.on_event(message)` | The events of a list, and `Event::Turn` when a row is to be opened or closed |
| `.sign(sign)` | Another sign than the arrow: that a folder is loading, or could not be read |
| `.shape(look::Tree)` | How far the rows are moved in, see [Look of your program](Look-of-your-program.md) |
| `.rename(rename)`, `.slow_clicks()` | See [Renaming](Renaming.md) |
| `.on_sight(message)` | Tells which rows are built |
| `.empty(content)`, `.single()`, `.id(id)`, `.width(length)`, `.height(length)`, `.density(Density)`, `.row_style(style)`, `.look(look::List)` | As for a [List](List.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Right | opens the row. In an open one it goes to the first row in it. |
| Left | closes the row. From a closed one it goes to the row that it is in. |

All other keys are those of a [List](List.md).

## Take care

- A press on the arrow opens or closes the row and does not choose it.
- When a row is closed and the cursor is in it, the cursor goes to that row: there is an `Event::Go` before the `Event::Turn`.
- To load a folder when it is opened, do it at `Event::Turn` and show your own sign as long as it takes.
- The rows of a tree cannot be moved yet.
