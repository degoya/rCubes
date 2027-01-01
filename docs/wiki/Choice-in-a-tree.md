# Choice in a tree

A field that chooses a folder or a subcategory, one or several. It opens a tree with a search.

| Light | Dark |
| --- | --- |
| ![A field shows House / Kitchen / Pantry. Below it a search and a tree of folders are open, the pantry in it is marked, in light colours](pictures/branch-light.png) | ![The same in dark colours](pictures/branch-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/branch-high-contrast.png) | ![The same in light high contrast](pictures/branch-high-contrast-light.png) |

```rust
use iced::Task;
use iced::widget::column;
use rcubes::Element;
use rcubes::branch::{Branch, BranchField, Branches, Event, Outcome};
use rcubes::theme::space;

struct App {
    folder: Branches<u32>,
    subjects: Branches<u32>,
}

#[derive(Debug, Clone)]
enum Message {
    Folder(Event<u32>),
    Subjects(Event<u32>),
    /// What is in a folder is there.
    Loaded(u32, Vec<Branch<u32>>),
}

/// The folders in the order of the tree, each with how deep it stands.
fn folders() -> Branches<u32> {
    Branches::new([
        Branch::new(1, "House", 0),
        Branch::new(2, "Kitchen", 1),
        Branch::new(3, "Pantry", 2).keywords("food"),
        Branch::new(4, "Cellar", 1),
        Branch::new(5, "Garden", 0),
        Branch::new(6, "Shed", 1),
        // What is in it is asked for when somebody opens it.
        Branch::new(7, "Archive", 0).later(),
    ])
}

fn subjects() -> Branches<u32> {
    Branches::new([
        // Only what is in it can be chosen.
        Branch::new(1, "Nature", 0).only_opens(),
        Branch::new(2, "Birds", 1),
        Branch::new(3, "Trees", 1),
        Branch::new(4, "Technology", 0).only_opens(),
        Branch::new(5, "Bridges", 1),
    ])
    .several()
}

fn view(app: &App) -> Element<'_, Message> {
    let clear = "Clear the search";
    let folder = BranchField::new("Folder", clear, &app.folder, Message::Folder)
        .placeholder("No folder")
        .search("Search")
        .empty("Nothing found")
        .loading("loading");
    let subjects = BranchField::new("Subjects", clear, &app.subjects, Message::Subjects)
        .placeholder("No subject")
        .search("Search")
        .empty("Nothing found");
    column![folder, subjects].spacing(space::SMALL).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Folder(event) => {
            if let Some(Outcome::Wants(folder)) = app.folder.update(event) {
                return Task::perform(load(), move |found| Message::Loaded(folder, found));
            }
        }
        Message::Loaded(folder, found) => app.folder.fill(&folder, found),
        Message::Subjects(event) => {
            app.subjects.update(event);
        }
    }
    Task::none()
}

/// Your program reads them from where they are.
async fn load() -> Vec<Branch<u32>> {
    vec![Branch::new(8, "Last year", 0), Branch::new(9, "Before", 0)]
}
```

The closed field shows the way to the chosen one. Where that is too long, its beginning goes, because the end says which one it is.

`Branches` is the tree with what is chosen, open and typed in it. Your program keeps it and gives it each `Event`. `update` gives an `Outcome` when the program has to know something. `.picked()` says at any time what is chosen.

## Search

| Light | Dark |
| --- | --- |
| ![The words house cel are typed. The cellar was found and shows below the house, which is pale, in light colours](pictures/branch-search-light.png) | ![The same in dark colours](pictures/branch-search-dark.png) |

What is found shows with all that it stands in. Those that only lead there are pale and can be chosen, too. Each word that was typed has to stand in the name or the keywords, or in those of one above, in any order. One of the words has to stand in its own: `house cel` finds the cellar of the house, and `house` finds the house and not all that is in it.

While something is typed nothing opens or closes. Whoever empties the search sees where the found one stands.

## Several

| Light | Dark |
| --- | --- |
| ![A field shows Birds, Bridges. Below it both are marked in a tree of subjects, in light colours](pictures/branch-several-light.png) | ![The same in dark colours](pictures/branch-several-dark.png) |

With `.several()` a click or Enter switches one on or off, and the field stays open. Each stands for itself: a folder that is switched on does not switch on what is in it.

## What is in one comes later

Give `.later()` to a branch whose content is not loaded. When somebody opens it, `update` gives `Outcome::Wants(key)` once. Answer with `.fill(&key, branches)`, or with `.fail(&key)` when it did not work: then it closes, and opening it asks again. The search looks only through what is there. To find more, look at `.typed()` after each event, search yourself and give all with `.set(branches)`.

A chosen one that is not loaded has no name yet. Say it with `.words(words)`.

## The tree

| Call | What it does |
| --- | --- |
| `Branch::new(key, name, depth)` | A branch, with in how many others it stands. It comes behind the one that it stands in. |
| `.keywords(words)` | Words that find it and do not show |
| `.later()` | Something is in it that is not loaded |
| `.only_opens()` | It cannot be chosen. A click or Enter opens and closes it. |
| `Branches::new(branches)` | The tree |
| `.chosen(keys)`, `.choose(keys)` | These are chosen. Nothing is said about it. |
| `.several()` | Any number can be chosen |
| `.set(branches)`, `.fill(&key, branches)`, `.fail(&key)` | Another tree, what is in a branch, and that it could not be loaded |
| `.picked()`, `.way(&key)`, `.typed()`, `.on()`, `.is_open()` | How it stands: the chosen keys, the names from the outermost branch to one, the search, the row with the keyboard, and whether the field is open |

## Settings

| Call | What it does |
| --- | --- |
| `BranchField::new(label, clear, branches, on_event)` | The label is for whoever cannot see it, and `clear` is the name of the cross in the search |
| `.placeholder(words)` | What the closed field says while nothing is chosen |
| `.words(words)` | What it says in the place of the names, such as `3 of 12` |
| `.between(words)` | What stands between the names of the way, ` / ` without a call |
| `.search(words)`, `.empty(words)` | What can be typed, and what stands there when nothing was found |
| `.loading(words)` | Stands behind the name of a branch while it loads |
| `.width(width)`, `.density(Density)`, `.enabled(false)`, `.description(words)`, `.id(id)` | As in a [Choice with a search](Choice-with-search.md) |
| `.look(look::Branches)` | Your own style, see [Look of your program](Look-of-your-program.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Enter, Space, F4, Alt + Down | open the field, and the search has the keyboard |
| Letters | belong to the search, and the first one that is found gets the keyboard |
| Up, Down, Page Up, Page Down | go through the rows |
| Right | opens a row, and then goes into it |
| Left | closes a row, and then goes out of it |
| Home, End | the first and the last row |
| Enter | takes the row, or switches it on or off |
| Escape | empties the search, and then closes the field |

While something is typed, Left, Right, Home and End belong to the text.

## Take care

- Nobody can choose nothing. If that is to be possible, give a branch for it, such as "No folder" with a key of its own.
- What opens is as wide as the field and at least 240 wide, and the tree is at most 280 high, less in a low window. Both can be set in the look.
- Only the rows in sight are laid out. The search looks through all branches with each letter.
- With several, the field names them in the order of the tree. Those that are not loaded are not among them.
- For a tree that is always there, take a [Tree](Tree.md).
