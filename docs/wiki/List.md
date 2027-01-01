# List

Rows of any content, of which several can be chosen. It builds only the rows in sight, so a hundred thousand are as quick as ten.

| Light | Dark |
| --- | --- |
| ![A list of nine mails. Two are chosen, a frame shows where the keyboard is, in light colours](pictures/list-light.png) | ![The same list in dark colours](pictures/list-dark.png) |

```rust
use std::collections::{BTreeSet, HashMap};

use iced::widget::text;
use rcubes::Element;
use rcubes::icon::Icon;
use rcubes::list::{Arrows, Chosen, Event, Group, Keys, List, Side, Swipe};
use rcubes::theme::row_height;

struct Mail {
    id: u64,
    subject: &'static str,
}

struct Inbox {
    mails: Vec<Mail>,
    chosen: Chosen<u64>,
}

impl Inbox {
    /// A mail keeps its id when others come, so it stays chosen.
    fn keys(&self) -> Keys<'_, u64> {
        Keys::new(self.mails.len(), |row| self.mails[row].id)
    }

    fn view(&self) -> Element<'_, Event<u64>> {
        let subject = |row: usize| self.mails[row].subject;
        let row = move |row| text(subject(row)).into();
        let name = move |row| subject(row).to_owned();
        List::new("Inbox", self.keys(), &self.chosen, name, row)
            .on_event(|event| event)
            .into()
    }

    fn update(&mut self, event: &Event<u64>) {
        let mut chosen = self.chosen.clone();
        chosen.follow(event, Arrows::Choose, &self.keys());
        self.chosen = chosen;
        if let Event::Open(id) = event {
            println!("Mail {id} opens");
        }
    }
}
```

Your program keeps the rows and what is chosen. Each row has a key, such as an id. When rows come, go or change places, the list stays where it is and the same rows stay chosen.

When chosen rows are deleted, tell it first, so that the keyboard goes on with the next one:

```rust
/// The chosen mails go, and the next one has the cursor.
fn delete(inbox: &mut Inbox) {
    let gone: BTreeSet<u64> = inbox.chosen.among(&inbox.keys()).into_iter().collect();
    let mut chosen = inbox.chosen.clone();
    chosen.without(&gone, &inbox.keys());
    inbox.chosen = chosen;
    inbox.mails.retain(|mail| !gone.contains(&mail.id));
}
```

## Groups

| Light | Dark |
| --- | --- |
| ![The mails below the headings "Today" and "Earlier", in light colours](pictures/list-groups-light.png) | ![The same in dark colours](pictures/list-groups-dark.png) |

```rust
/// The first `today` mails below a heading of their own.
fn grouped(inbox: &Inbox, today: usize) -> Element<'_, Event<u64>> {
    let subject = |row: usize| inbox.mails[row].subject;
    let groups = vec![
        Group { start: 0, len: today },
        Group { start: today, len: inbox.mails.len() - today },
    ];
    let name = move |row| subject(row).to_owned();
    let row = move |row| text(subject(row)).into();
    List::new("Inbox", inbox.keys(), &inbox.chosen, name, row)
        .groups(groups, |at| text(["Today", "Earlier"][at]).size(12).into())
        .on_event(|event| event)
        .into()
}
```

A click on a heading sends `Event::Fold` with its number. A group with `len: 0` is folded; the rows that it hides are then not among the keys. Put a button into the heading, or the keyboard cannot fold it.

## Swiping a row

| Light | Dark |
| --- | --- |
| ![A mail under a finger: from its right edge a red strip with a bin and the word "Delete" has grown over it, in light colours](pictures/list-swiped-light.png) | ![The same in dark colours](pictures/list-swiped-dark.png) |

```rust
/// To the left a mail goes away, to the right it is kept, with a finger or with the entries of a menu.
fn swiped(inbox: &Inbox) -> Element<'_, Event<u64>> {
    let subject = |row: usize| inbox.mails[row].subject;
    let name = move |row| subject(row).to_owned();
    let row = move |row| text(subject(row)).into();
    List::new("Inbox", inbox.keys(), &inbox.chosen, name, row)
        .swipes(|_, side| match side {
            Side::Left => Some(Swipe::new(Icon::Delete, "Delete").danger()),
            Side::Right => Some(Swipe::new(Icon::Confirm, "Keep")),
        })
        .on_event(|event| event)
        .into()
}
```

A strip grows from the edge of the row while a finger goes to a side. It takes on its colour once lifting the finger does something, and only then `Event::Swiped { key, side }` comes. Back again, up or down on the way, with a second finger or when the row goes meanwhile, nothing happens. For a side that gives `None` nothing is shown. `Swipe::color` gives it a colour of its own, `look::List::swipe` a look of its own.

**Offer the same without a finger.** Nobody can swipe with the keyboard, a mouse or a screen reader, and the list does not tell them about it. Put the same entries into the [menu](Menu.md) of the row, which `Event::Menu` asks for after a right click, the menu key and Shift+F10, or give each a key.

## A hundred thousand rows

The list builds only what is in sight. But when rows come or go above, it has to find its first row and its cursor again, and it looks through the keys for that. So does `Chosen::among`. When your program has a map from the key to the row, give it to the keys:

```rust
/// The program knows where each mail is, so the list does not have to look through all of them.
fn found<'a>(inbox: &'a Inbox, places: &'a HashMap<u64, usize>) -> Keys<'a, u64> {
    inbox.keys().found_by(|id| places.get(id).copied())
}
```

A wrong answer does no harm: the list asks for the key of that row and takes the row as gone when it is another one. Ctrl+A, `Chosen::without` and the letters that lead to a row still go over the rows, once for each key press.

## Room between the rows

| As usual | With 12 more |
| --- | --- |
| ![Rows of 24 for a text of 13](pictures/list-usual-light.png) | ![The same rows, each 12 higher, with the text in the middle](pictures/list-roomy-light.png) |
| ![The usual rows in dark colours](pictures/list-usual-dark.png) | ![The higher rows in dark colours](pictures/list-roomy-dark.png) |

```rust
/// The user chooses how much higher than usual the rows are, from 0 to 12.
fn roomy(inbox: &Inbox, more: u8) -> Element<'_, Event<u64>> {
    let subject = |row: usize| inbox.mails[row].subject;
    let name = move |row| subject(row).to_owned();
    let row = move |row| text(subject(row)).size(13).into();
    List::new("Inbox", inbox.keys(), &inbox.chosen, name, row)
        .heights(row_height(13.0) + f32::from(more.min(12)))
        .on_event(|event| event)
        .into()
}
```

There is no gap between two rows: each one becomes higher, so a click always hits one. How far a page and the wheel go, the bar and where a menu opens follow by themselves. A heading and the head of a [Table](Table.md) keep their height. Let the user choose the number with a [number field](Number-field.md), and give it to all your lists.

`row_height` gives the usual height for the size of a text, see [Distances and density](Distances-and-density.md).

## The first row belongs to the program

A program with tabs may want to keep for each where its list stands, or to load something for the rows in sight. It keeps the number of the first row, gives it with `.top(row, message)` and hears which one it is to be after the wheel, the scroll bar or a finger. The list then goes by whole rows and stands where the next view says. The [brief list](Brief-list.md) has an example.

- A row that is cut off stays in sight below. At the end the last row is whole.
- The list does not go where the cursor goes. `Room::top_to_show(row, top, len)` says what to give then, and `Room` comes with `.on_room(message)`.
- When there are too few rows below the first one, the list says which one it is instead.
- The wheel with Ctrl is left to the program, such as to make the rows larger.
- With tiles it is always the first of a line, in a brief list the first of a column.

With `look::List::focus(Focus::Program)` the keys belong to the program, too.

A double click with Ctrl or Shift opens a row with `look::List::opens_held`: `Event::Click`, which says what is held, comes right before `Event::Open`. With `.opens_with_keys()` it is told at once what is held, also with Enter: `Event::OpenWith { key, ctrl, shift }` comes in place of `Event::Open` then.

## Settings

| Call | What it does |
| --- | --- |
| `List::new(label, keys, chosen, name, row)` | The label names the list, nobody sees it. `name` gives the words of a row for the letters and for a screen reader, `row` builds it. |
| `.on_event(message)` | What is sent. Without it the list only shows and scrolls. |
| `.on_event_maybe(message)` | The same with a closure that gives an `Option`: an event without a message does nothing |
| `.opens_with_keys()` | A double click and Enter with Ctrl or Shift open a row, too, and say so: `Event::OpenWith` |
| `.swipes(swipe)` | Rows are swiped with a finger, see [above](#swiping-a-row) |
| `.on_scroll(message)` | Tells how far it is scrolled, how high the part in sight is and how high all of it: `Scrolled` |
| `.on_sight(message)` | Tells which rows are built, to load what they show. `Sight` has their numbers. |
| `.groups(groups, heading)` | Headings above parts of the rows |
| `.heights(heights)` | One height for all rows, such as `32.0`, or `Heights::some_higher` for two heights, `Heights::some_higher_shared` when an `Arc` holds them |
| `.empty(content)` | What stands there while there are no rows |
| `.foot(content)` | What stands below the rows and scrolls with them, as high as it is: a field for a new row, or a hint. Without rows it stands at the top, and `.empty` is not shown. |
| `.single()` | Only one row can be chosen |
| `.stays()` | The list does not scroll along when the cursor goes out of sight |
| `.keeps_in_sight()` | A cursor that is in sight stays so when the list gets another height |
| `.top(row, message)` | The program keeps the row that stands first, see [below](#the-first-row-belongs-to-the-program) |
| `.on_room(message)` | Tells how many whole rows there is room for, and how wide and high they are: `Room` |
| `.chosen_by(is_chosen)` | Whether the row of a number is chosen, asked only for rows in sight, for a program that keeps the marks in its own way. `Chosen` still has the cursor. |
| `.keeps_choice()` | A right click chooses nothing first, it sends only `Event::Menu` |
| `.tells_beside()` | A click where no row is sends `Event::Beside` |
| `.id(id)` | Another list at this place begins at its top |
| `.width(length)`, `.height(length)` | Without them it fills its room |
| `.density(Density)` | The height of the rows, see [Distances and density](Distances-and-density.md) |
| `.row_style(style)` | Changes the style of single rows, by their numbers: a flagged one on red |
| `.row_edge(edge)` | How far a click stays away from the edges of single rows, by their numbers, in place of `look::List::edge` |
| `.sortable()`, `.gives(hand)`, `.takes(hand)`, `.drag_words(words)` | See [Moving rows](Moving-rows.md) |
| `.tells_let_go()` | See [Moving rows](Moving-rows.md) |
| `.rename(rename)`, `.slow_clicks()` | See [Renaming](Renaming.md) |
| `.look(look::List)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |

| `Event` | When it comes |
| --- | --- |
| `Event::Click` | A row was clicked or tapped, with or without Ctrl and Shift |
| `Event::Go` | A key leads to a row |
| `Event::Toggle` | Ctrl+Space |
| `Event::All` | Ctrl+A |
| `Event::Open` | A double click or Enter. With `look::List::opens_held` also a double click while Ctrl or Shift is held |
| `Event::OpenWith` | The same with Ctrl or Shift, only with `.opens_with_keys()` |
| `Event::Swiped` | A finger swiped the row far enough and was lifted |
| `Event::Menu` | A right click or the menu key. The row is chosen by then. |
| `Event::Rename` | Two slow clicks, see [Renaming](Renaming.md) |
| `Event::Fold` | A click on a heading |
| `Event::Turn`, `Event::Nest` | Only in a [Tree](Tree.md) |
| `Event::Move`, `Event::Take`, `Event::Put`, `Event::LetGo` | See [Moving rows](Moving-rows.md) |

`Chosen::follow` does what Windows does with the first four. `Arrows::Keep` leaves the marks alone when an arrow goes on, as in programs with two panels. `Keys` are the rows in their order, `Chosen::among` gives the chosen ones in that order. `count_tall` counts the higher rows for `Heights::some_higher`; keep its result until the rows change.

## Keyboard

| Key | What happens |
| --- | --- |
| Tab | goes to the list, then to the controls in the row of the cursor |
| Up, Down, Page up, Page down, Home, End | go to another row and choose it |
| the same with Shift | choose all rows from where you began |
| the same with Ctrl | go there and leave what is chosen as it is |
| Ctrl+Space | chooses the row, or no longer |
| Ctrl+A | chooses all rows |
| Letters | go to the next row that begins with them |
| Enter | opens the row |
| The menu key, Shift+F10 | ask for the menu of the chosen rows |

On a Mac it is the command key in place of Ctrl.

## Take care

- The list scrolls by itself. Do not put it into a scrollable.
- Rows have one or two heights that are known before. Rows as high as their text are not possible yet.
- A row that a filter hides stays chosen. `Chosen::len` counts it, `Chosen::among` leaves it out. Say how many are chosen before you delete them.
- Pressing one of several chosen rows chooses it alone only when the button is let go. With `look::List::on_release` every click counts only then.
- `Keys::find` and `Chosen::follow` look through the rows, unless the keys have [`found_by`](#a-hundred-thousand-rows). Call them when something happens, not in your `view`.
- Fingers are only tested in simulation. A finger scrolls and taps, and takes the scroll bar like the mouse; there is no menu under a resting finger yet.
