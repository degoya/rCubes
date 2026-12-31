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

## Moving rows, and a new one

| Light | Dark |
| --- | --- |
| ![A file is dragged onto the folder Boat, which has an edge. The file is pale, and its name stands at the pointer, in light colours](pictures/tree-moving-light.png) | ![The same in dark colours](pictures/tree-moving-dark.png) |

| Light | Dark |
| --- | --- |
| ![A new folder in the folder Projects. In its field stands "Boat", and below it that there is one of this name, in light colours](pictures/tree-new-light.png) | ![The same in dark colours](pictures/tree-new-dark.png) |

```rust
use std::rc::Rc;

use rcubes::list::{Naming, Rename};
use rcubes::tree::{Draft, Spot};

/// Folders with files in them, that are moved and added.
struct Files {
    /// Each is followed by what is in it.
    all: Vec<Entry>,
    open: BTreeSet<u32>,
    chosen: Chosen<u32>,
    /// The folder that gets a new one, and its name so far.
    new: Option<(u32, String)>,
}

struct Entry {
    id: u32,
    name: String,
    depth: usize,
    is_folder: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Tree(Event<u32>),
    /// A button or a menu.
    NewFolder,
    Name(Naming),
}

impl Files {
    fn shown(&self) -> Vec<&Entry> {
        let is_open = |row: usize| self.open.contains(&self.all[row].id);
        let rows = open_rows(self.all.len(), |row| self.all[row].depth, is_open);
        rows.into_iter().map(|row| &self.all[row]).collect()
    }

    fn view(&self) -> Element<'_, Message> {
        let shown: Rc<[&Entry]> = self.shown().into();
        let entry = move |row: usize| shown[row];
        let keys = Keys::new(self.shown().len(), {
            let entry = entry.clone();
            move |row| entry(row).id
        });
        let (level, name) = (entry.clone(), entry.clone());
        let level = move |row| Level {
            depth: level(row).depth,
            open: level(row).is_folder.then(|| self.open.contains(&level(row).id)),
        };
        let may = |_: &[u32], spot: &Spot<u32>| {
            let into = spot.parent.and_then(|id| self.all.iter().find(|one| one.id == id));
            into.is_none_or(|into| into.is_folder)
        };
        let name = move |row| name(row).name.clone();
        let row = move |row| text(&entry(row).name).into();
        Tree::new("Files", keys, &self.chosen, level, name, row)
            .on_event(Message::Tree)
            .sortable(may)
            .draft(self.draft())
            .into()
    }

    /// The new folder is the first one in its parent.
    fn draft(&self) -> Option<Draft<'_, Message>> {
        let (parent, name) = self.new.as_ref()?;
        let shown = self.shown();
        let at = shown.iter().position(|entry| entry.id == *parent)?;
        let is_taken = self.all.iter().any(|entry| entry.name == *name);
        let field = Rename::new((), "Name of the new folder", name, Message::Name)
            .error(is_taken.then_some("There is one of this name."));
        Some(Draft::new(at + 1, shown[at].depth + 1, field))
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Tree(event) => {
                let ids: Vec<u32> = self.shown().iter().map(|entry| entry.id).collect();
                self.chosen.follow(&event, Arrows::Choose, &Keys::from(&ids[..]));
                match event {
                    Event::Turn { key, open: true } => _ = self.open.insert(key),
                    Event::Turn { key, open: false } => _ = self.open.remove(&key),
                    Event::Nest { keys, spot } => {
                        let all = &mut self.all;
                        spot.bring(all, &keys, |entry| entry.id, |entry| &mut entry.depth);
                    }
                    _ => {}
                }
            }
            Message::NewFolder => {
                let chosen = self.chosen.cursor();
                let mut folders = self.all.iter().filter(|entry| entry.is_folder);
                if let Some(folder) = folders.find(|entry| Some(&entry.id) == chosen) {
                    self.open.insert(folder.id);
                    self.new = Some((folder.id, String::new()));
                }
            }
            Message::Name(Naming::Typed(name)) => {
                if let Some((_, typed)) = &mut self.new {
                    *typed = name;
                }
            }
            Message::Name(Naming::Take) => self.add(),
            Message::Name(_) => self.new = None,
        }
    }

    fn add(&mut self) {
        let Some((parent, name)) = self.new.take() else {
            return;
        };
        let is_taken = self.all.iter().any(|entry| entry.name == name);
        if is_taken || name.is_empty() {
            // The field stays.
            self.new = Some((parent, name));
            return;
        }
        let id = self.all.iter().map(|entry| entry.id).max().unwrap_or(0) + 1;
        if let Some(at) = self.all.iter().position(|entry| entry.id == parent) {
            let depth = self.all[at].depth + 1;
            let folder = Entry { id, name, depth, is_folder: true };
            self.all.insert(at + 1, folder);
            self.chosen = Chosen::one(id);
        }
    }
}
```

The tree never changes your rows. `Event::Nest` says which ones go where, and `Spot::bring` does it, for rows that stand one after the other with their depth. In a program that keeps them another way, take the rows out, then put them into `spot.parent` before `spot.before`, or at the end when that is `None`. Neither is ever one of the rows that go.

`sortable` asks your program whether rows may go to a spot. A spot that may not be is passed over and shows nothing. Say no for a parent that can hold nothing: only your program knows a file from an empty folder.

| Where the pointer is | Where the rows go |
| --- | --- |
| In the middle of a row that takes them | into it, behind all that is in it. It has an edge. |
| At the upper edge of a row | before it |
| At its lower edge | behind it, or before the first one in it when it is open |
| At the lower edge of the last row of a folder | The further left the pointer, the further out: behind this row, behind its folder, and so on. The line begins at that level. |
| On the row itself, moved to the left | out of its folder |
| Below the last row | to the end of the outermost level |

A row that takes nothing has only an upper and a lower half. A closed row opens when the hand rests on its middle: that is an `Event::Turn`, as from its arrow.

A `Draft` is a row that does not exist yet, with a field as for [Renaming](Renaming.md). It is there as long as your program gives it. It has no key, so nothing chooses or moves it, and the numbers of your rows stay as they are.

## Settings

| Call | What it does |
| --- | --- |
| `Tree::new(label, keys, chosen, level, name, row)` | As a [List](List.md). `level` says for each row in how many others it is, and whether it is open. `None` is a row with nothing in it. |
| `.on_event(message)` | The events of a list, and `Event::Turn` when a row is to be opened or closed |
| `.sign(sign)` | Another sign than the arrow: that a folder is loading, or could not be read |
| `.shape(look::Tree)` | How far the rows are moved in, see [Look of your program](Look-of-your-program.md) |
| `.rename(rename)`, `.slow_clicks()` | See [Renaming](Renaming.md) |
| `.sortable(may)` | The rows can go to another place. `may` gets their keys and a `Spot` and says whether that may be. |
| `.drag_words(words)` | Your own words at the pointer, from the rows and the spot. Without it they are the name of the row, and how many more there are. |
| `.draft(Option<Draft>)` | A row that does not exist yet |
| `Draft::new(at, depth, Rename::new((), …))` | Before which of the rows that are shown it stands, how deep it is, and its field. `.content(content)` is what stands in the row before the field, such as an icon, with `Rename::after`. |
| `.stays()` | It does not follow the cursor out of sight |
| `.keeps_choice()`, `.tells_beside()` | As for a [List](List.md) |
| `.on_scroll(message)` | Tells how far it is scrolled |
| `.on_sight(message)` | Tells which rows are built |
| `.heights(heights)`, `.row_edge(edge)` | How high the rows are, and how far a click stays away from the edges of single ones |
| `.empty(content)`, `.single()`, `.id(id)`, `.width(length)`, `.height(length)`, `.density(Density)`, `.row_style(style)`, `.look(look::List)` | As for a [List](List.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Right | opens the row. In an open one it goes to the first row in it. |
| Left | closes the row. From a closed one it goes to the row that it is in. |
| Alt+Up, Alt+Down | With `sortable`: the chosen rows go one place up or down among those in the same row |
| Alt+Home, Alt+End | to the beginning, to the end of them |
| Alt+Right | into the nearest row beside them that takes them, first above, then below. It is opened. |
| Alt+Left | out, right behind the row that they are in |
| Escape | puts back what the mouse or a finger drags |

All other keys are those of a [List](List.md).

## Take care

- A press on the arrow opens or closes the row and does not choose it.
- When a row is closed and the cursor is in it, the cursor goes to that row: there is an `Event::Go` before the `Event::Turn`.
- To load a folder when it is opened, do it at `Event::Turn` and show your own sign as long as it takes.
- All chosen rows go together, each with what is in it. One in another chosen one is not named in `Event::Nest`.
- The half in the middle of a row means into it, if something can go there, and the quarters above and below mean before and behind it. `look::Drag::into_row` takes another part, such as a third.
- An edge shows the row that something would go into. With `look::Drag::no_edge` the style of the row does it: `RowStatus::goal` is set. `look::Drag::no_words` leaves out the words at the pointer.
- Below the last row there has to be room to let something go. `look::List::around` gives some that scrolls along, `look::Drag::below` counts some outside of the tree.
- A finger has to rest on a row for half a second to take it. One that moves at once scrolls. Fingers are only tested in simulation.
- A row that goes into a closed one is out of sight then. Open that one when you hear of it, if you want to show it.
- Rows go to another place in the same tree only, not into another list.
