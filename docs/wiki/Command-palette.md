# Command palette

A field over the window that finds one of many things by typing: every command of a program, or the folder that something goes to.

| Light | Dark |
| --- | --- |
| ![A palette over the dimmed window. "sa" is typed, "Save" and "Save all" are found with these letters marked, and "Save" is chosen, in light colours](pictures/palette-light.png) | ![The same in dark colours](pictures/palette-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/palette-high-contrast.png) | ![The same in light high contrast](pictures/palette-high-contrast-light.png) |

```rust
use iced::Fill;
use iced::widget::{column, container};
use rcubes::Element;
use rcubes::focus::Window;
use rcubes::input;
use rcubes::layout::over;
use rcubes::palette::{Entry, Event, Finder, Outcome, Palette};
use rcubes::theme::space;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Command {
    Open,
    Save,
    SaveAll,
    Undo,
    Zoom,
}

#[derive(Debug, Clone)]
enum Message {
    Open,
    Palette(Event),
}

#[derive(Default)]
struct App {
    /// There only while the palette is open.
    palette: Option<Finder<Command>>,
    /// What was used, the last one first.
    last: Vec<Command>,
}

impl App {
    fn commands(&self) -> Finder<Command> {
        let entry = |name, command| Entry::new(name, Some(command));
        let entries = vec![
            entry("Open", Command::Open).group("File").keys("Ctrl+O"),
            entry("Save", Command::Save).group("File").keys("Ctrl+S"),
            entry("Save all", Command::SaveAll).group("File"),
            entry("Undo", Command::Undo).group("Edit").keys("Ctrl+Z"),
            // Nothing to bring back now, so it is disabled.
            Entry::new("Redo", None).group("Edit").keys("Ctrl+Y"),
            entry("Zoom in", Command::Zoom)
                .group("View")
                .keywords("larger magnify"),
        ];
        Finder::new(entries).recent(&self.last)
    }

    fn view(&self) -> Element<'_, Message> {
        let page = column![input::button("All commands", Some(Message::Open))];
        let page = container(page).padding(space::LARGE);
        let palette = self.palette.as_ref().map(|finder| {
            Palette::new("Commands", finder, Message::Palette)
                .placeholder("Search for a command")
                .empty("Nothing found")
                .parts("Used last", "All commands")
                .more(|left| format!("{left} more"))
        });
        // Always `over`, also without a palette.
        Window::new(over(page.width(Fill).height(Fill), palette)).into()
    }

    fn update(&mut self, message: Message) {
        let event = match message {
            Message::Open => {
                self.palette = Some(self.commands());
                return;
            }
            Message::Palette(event) => event,
        };
        let Some(finder) = &mut self.palette else {
            return;
        };
        match finder.update(event) {
            Outcome::Stay => {}
            Outcome::Close => self.palette = None,
            Outcome::Run(command) => {
                self.palette = None;
                self.last.retain(|other| *other != command);
                self.last.insert(0, command);
                // Here the program would also do it.
            }
        }
    }
}
```

Your program keeps a `Finder` while the palette is open. It has the entries, what was typed and which one is chosen. Give it each `Event`, and it says what came of it: `Outcome::Stay`, `Outcome::Close`, or `Outcome::Run` with the action of the entry.

What was used last can stand first, below a heading of its own, as long as nothing is typed. The entry with the dotted edge cannot be used now:

| Light | Dark |
| --- | --- |
| ![The palette with "Zoom in" below "Used last" and the other commands below "All commands", in light colours](pictures/palette-last-light.png) | ![The same in dark colours](pictures/palette-last-dark.png) |

## Entries

| Call | What it does |
| --- | --- |
| `Entry::new(name, action)` | `None` in place of an action makes a disabled entry |
| `.group(words)` | Where it belongs, such as its menu |
| `.keys(words)` | The keys that do the same, as you write them |
| `.note(words)` | A word on how it is now, such as "current". It is not searched. |
| `.keywords(words)` | Words that find it and do not show, such as another name |

An entry is found when each typed word stands in its name, group, keys or keywords. Capitals do not matter. What was found keeps its order.

## The finder

| Call | What it does |
| --- | --- |
| `Finder::new(entries)` | The first entry is chosen |
| `.recent(actions)` | Puts these first, in this order |
| `.asking(start)` | Chooses nothing by itself but `start`, where a wrong choice does harm. Enter then says what `choose_first` has. |
| `.page(entries)` | How many stand below each other at most, else 12 |
| `.behind(entries)` | Puts more behind what was found: what your program looks up itself after each `Event::Typed` |
| `.typed()`, `.found()`, `.chosen()`, `.is_touched()` | How it stands |

## Settings

| Call | What it does |
| --- | --- |
| `Palette::new(label, finder, on_event)` | The label is for whoever cannot see it |
| `.title(words)` | A question above the field |
| `.placeholder(words)` | What can be typed |
| `.empty(words)` | Stands there when nothing was found |
| `.parts(last, others)` | The headings above those used last and above the others |
| `.more(words)` | Says how many follow below |
| `.choose_first(words)` | What Enter says while nothing is chosen, for a finder that is `asking` |
| `.panel()` | Only the content, for a [popover](Popover.md) at the button that asked |
| `.density(Density)`, `.id(id)` | The height of field and entries, and the name of the field |
| `.look(look::Palette)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Letters, Left, Right, Home, End | belong to the field |
| Up, Down | choose another entry |
| Page Up, Page Down | go on by what is in sight |
| Enter | takes the chosen entry |
| Escape | closes the palette, and the focus goes back to where it was |

## Take care

- Show it with `over`, as in the example, and always call `over`, also without a palette.
- Which keys open it is up to your program. Ctrl+Shift+P is usual.
- The wheel and a finger move the entries. A click beside the palette closes it.
- In a low window it shows fewer entries and none cut in half.
- The second click of a double click that opened it takes no entry.
- It looks through all entries with each letter. That is quick enough for a hundred thousand.
