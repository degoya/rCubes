# Sections

Headings that fold, with rows below them: the places of a side bar, or facts about something. The sections of a side bar can be put in another order.

| Light | Dark |
| --- | --- |
| ![A side bar. Under the heading Favourites stand Music and Pictures, where the user is, and under Devices a camera with its free space and a button. Servers is closed, in light colours](pictures/sections-light.png) | ![The same in dark colours](pictures/sections-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/sections-high-contrast.png) | ![The same in light high contrast](pictures/sections-high-contrast-light.png) |

```rust
use rcubes::Element;
use rcubes::icon::Icon;
use rcubes::layout::beneath;
use rcubes::list::Chosen;
use rcubes::sections::{Event, Part, Row, Section, Sections};

#[derive(Debug, Clone)]
enum Message {
    Bar(Event<&'static str, u32>),
    Eject(u32),
}

struct Place {
    id: u32,
    name: &'static str,
    free: Option<&'static str>,
}

struct Group {
    title: &'static str,
    open: bool,
    places: Vec<Place>,
}

struct Sidebar {
    groups: Vec<Group>,
    /// Where the user is.
    here: u32,
    /// Where the keyboard is.
    cursor: Chosen<Part<&'static str, u32>>,
}

impl Sidebar {
    fn row(&self, place: &Place) -> Row<u32, Message> {
        let row = Row::new(place.id, place.name)
            .icon(Icon::Folder)
            .current(place.id == self.here);
        match place.free {
            Some(free) => row
                .note(free)
                .button(Icon::Close, "Eject", Some(Message::Eject(place.id))),
            None => row,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let sections = self.groups.iter().map(|group| {
            let rows = group.places.iter().map(|place| self.row(place));
            Section::new(group.title, group.title, rows.collect()).open(group.open)
        });
        Sections::new("Places", sections, &self.cursor)
            .movable()
            .on_event(Message::Bar)
            .empty("No places yet")
            .into()
    }

    fn update(&mut self, message: Message) {
        let event = match message {
            Message::Bar(event) => event,
            Message::Eject(id) => {
                for group in &mut self.groups {
                    group.places.retain(|place| place.id != id);
                }
                return;
            }
        };
        self.cursor = Chosen::one(event.part());
        match event {
            Event::Open { key, .. } => self.here = key,
            Event::Fold { section, open } => {
                let group = self.groups.iter_mut().find(|group| group.title == section);
                if let Some(group) = group {
                    group.open = open;
                }
            }
            Event::Move { section, place } => {
                place.bring(&mut self.groups, &[section], |group| group.title);
            }
            _ => {}
        }
    }
}
```

Your program keeps the sections in their order, which are open, and where the keyboard is. Each event says what it is about: give `event.part()` to `Chosen::one`, and the keyboard goes on from there.

Give the rows of a closed section, too. A section without any is not shown, not even its heading, and is back at its place when it has some.

## Moving a section

| Light | Dark |
| --- | --- |
| ![The heading Favourites is held over the heading Devices. Both have the colour of the accent, and Devices has a ground, in light colours](pictures/sections-moving-light.png) | ![The same in dark colours](pictures/sections-moving-dark.png) |

Hold a heading for 0.4 seconds and let it go on another one. It takes the place of that one: moved down it stands behind it, moved up before it. Nothing moves before that, and nothing at all when it is let go elsewhere. Escape and leaving the window give it up.

## Facts

| Light | Dark |
| --- | --- |
| ![Below a picture stand its name, shortened in the middle, its size and its owner, in light colours](pictures/sections-facts-light.png) | ![The same in dark colours](pictures/sections-facts-dark.png) |

```rust
/// What is known about a file, below the file itself. The titles are the keys.
fn inspector<'a>(
    preview: Element<'a, Event<&'static str, String>>,
    closed: &[&str],
    cursor: &'a Chosen<Part<&'static str, String>>,
) -> Element<'a, Event<&'static str, String>> {
    let facts = [
        ("General", vec![
            Row::fact("Name", "pond in the garden in spring.png"),
            Row::fact("Size", "2.2 MiB (2,310,556 bytes)"),
        ]),
        ("Rights", vec![Row::fact("Owner", "anna")]),
    ];
    let sections = facts
        .map(|(title, rows)| Section::new(title, title, rows).open(!closed.contains(&title)));
    let facts = Sections::facts("Facts", sections, cursor).on_event(|event| event);
    beneath(preview, Some(facts.into()))
}
```

`layout::beneath` puts the facts below what they are about, with a line between them. They are as high as they need to be, but never more than a third of the room and never more than 288 dots. `layout::beneath_line` takes the colour of the line, too. Without facts give `None`: the content has all of the room then and stays scrolled where it was.

Leave out a fact that nobody knows. A section without facts goes with it.

## Settings

| Call | What it does |
| --- | --- |
| `Sections::new(label, sections, cursor)` | The label says what the places are, for whoever cannot see them. |
| `Sections::facts(label, sections, cursor)` | The same for facts, with larger headings, closer rows, and as high as its parts |
| `.on_event(message)` | What somebody did, see below. Without it nothing folds. |
| `.movable()` | The sections can be put in another order. A click on a heading then counts when the button comes up, else when it goes down. |
| `.empty("No places yet")` | What stands there while no section has a row |
| `.id(id)`, `.width(length)`, `.height(length)`, `.density(Density)` | As for a [List](List.md) |
| `.look(look::Sections)` | Drawn as your program does, see [Look of your program](Look-of-your-program.md) |
| `Section::new(key, title, rows)` | A heading and its rows |
| `.open(bool)` | It can be folded, and this is how it is now. Without it the heading is fixed. |

| Call on a `Row` | What it does |
| --- | --- |
| `Row::new(key, name)` | A place. The same key may be in several sections. |
| `Row::fact(label, value)` | A fact. A long value is shortened in its middle, and the pointer shows all of it. The label is the key, so no two facts in a section may have the same label. |
| `.icon(icon)`, `.note("12 GB free")`, `.hint(words)` | A picture before the name, quiet words at the right, and more while the pointer is on it |
| `.cut(Cut::Middle)` | Where a long name is shortened, else at its end. The pointer shows all of it. |
| `.button(icon, name, message)` | A small button at the end. Give `None` while its work is going on. It is painted as disabled then; a `look::Button` that gives the same for every status leaves it as it was. |
| `.current(bool)` | The user is there now. Several rows may be. |
| `.inner()`, `.label()` | It stands further to the right; it only names what follows it |

| Event | When |
| --- | --- |
| `Event::Open` | A row was pressed |
| `Event::Fold` | A section is to be opened or closed |
| `Event::Move` | A section goes to another place. `place.bring(…)` does it. |
| `Event::Go` | The keyboard leads to a `Part`: a heading or a row |
| `Event::Menu` | A right click or the menu key. Open a [menu](Menu.md) at `at`. |

## Keyboard

| Key | What happens |
| --- | --- |
| Up, Down, Home, End, Page up, Page down, letters | lead to a heading or a row |
| Enter, Space | open the row, or fold the section |
| Right, Left | open and close a section. Left leads from a row to its heading. |
| Alt with Up, Down, Home, End | moves the section whose heading has the cursor, on `.movable()` |
| Tab | goes on to the button of the row with the cursor |

## Take care

- Take a stored order as a wish: put sections that it does not know behind the others, and pass over names that are gone.
- If a command of your program closes a section, put the cursor on its heading: `Chosen::one(Part::Heading(section))`. The row it was on may be gone.
- A click gives the keyboard to the sections. If it should stay where it was, use `look::List::focus` with `Focus::Program` in the look, and offer commands for folding and moving.
- One part that folds, with any content below it, is `collapsible` on the page [Empty view, count and fold](Empty-view-count-and-fold.md).
