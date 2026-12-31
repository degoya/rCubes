# Menu

Things to do, at a button, with a right click or under a finger that rests.

| Light | Dark |
| --- | --- |
| ![An open menu with icons, keys, a disabled entry and a ticked one, beside it an open submenu, in light colours](pictures/menu-light.png) | ![The same menus in dark colours](pictures/menu-dark.png) |

```rust
use rcubes::Element;
use rcubes::float::{Entry, Item, Menu};
use rcubes::icon::Icon;
use rcubes::input;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Open,
    Close,
    Copy,
    Move(&'static str),
    Hidden(bool),
    CloseTab(&'static str),
}

fn items(hidden: bool) -> Vec<Item<Message>> {
    let copy = Entry::new("&Copy", Some(Message::Copy));
    let to = |folder| Entry::new(folder, Some(Message::Move(folder))).into();
    vec![
        copy.icon(Icon::Copy).shortcut("Ctrl+C").into(),
        // Without a message it is disabled.
        Entry::new("&Paste", None).icon(Icon::Paste).into(),
        Entry::submenu("&Move to", vec![to("Archive"), to("Pictures")]).into(),
        Item::Line,
        Item::Heading("View".to_owned()),
        Entry::new("&Hidden files", Some(Message::Hidden(!hidden)))
            .checked(hidden)
            .into(),
    ]
}

/// A button that opens the menu.
fn edit(open: bool, hidden: bool) -> Element<'static, Message> {
    let edit = input::button("Edit", Some(Message::Open)).stop().expanded(open);
    Menu::new(edit, "Edit", open.then(|| items(hidden)), Message::Close).into()
}
```

`Menu::context` belongs to a thing and opens where the pointer or the finger is:

```rust
/// The same menu at the pointer, for a row of a list.
fn row_of_a_list(open: bool, hidden: bool) -> Element<'static, Message> {
    let items = open.then(|| items(hidden));
    let row = input::button("Minutes.docx", Some(Message::Copy));
    Menu::context(row, "Edit", items, Message::Open, Message::Close).into()
}
```

| Light | Dark |
| --- | --- |
| ![The menu stands at the pointer over a row, in light colours](pictures/menu-context-light.png) | ![The same in dark colours](pictures/menu-context-dark.png) |

Opened with the pointer it marks no entry and underlines no letter until a key is pressed. The letters work all the same.

An entry can have paler words behind its label, stand further in, and have keys of its own:

```rust
/// All tabs of a program. Delete closes the one that the keyboard is on.
fn all_tabs(open: bool, tabs: &[(&'static str, &'static str, usize)]) -> Element<'static, Message> {
    let entry = |&(name, folder, steps): &(&'static str, &'static str, usize)| {
        let entry = Entry::new(name, Some(Message::Move(name)));
        let entry = entry.detail(folder).inward(steps);
        match "Delete".parse() {
            Ok(delete) => entry.on_key(delete, Message::CloseTab(name)),
            Err(_) => entry,
        }
        .into()
    };
    let items = open.then(|| tabs.iter().map(entry).collect());
    let button = input::button("Tabs", Some(Message::Open)).stop().expanded(open);
    Menu::new(button, "All tabs", items, Message::Close).into()
}
```

| Light | Dark |
| --- | --- |
| ![Four tabs with their folders in a paler colour, two of them moved in, one with the keyboard on it, in light colours](pictures/menu-tabs-light.png) | ![The same in dark colours](pictures/menu-tabs-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `Menu::new(button, label, items, on_close)` | A menu at a button. `items` are the entries while it is open, `None` closes it. The label names the menu, nobody sees it. |
| `Menu::context(content, label, items, on_open, on_close)` | A menu at the pointer. `on_open` comes with a right click, with a finger that rests there for half a second, and with the menu key or Shift+F10 while the focus is inside. |
| `.look(look::Menu)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |
| `.page(number)` | For entries that come in turns, such as first those that are there and then those that had to be loaded. With another number the menu begins anew at the top, without closing. |
| `.pictures(Pictures)` | Makes the pictures of the entries from their numbers, see [Icons](Icons.md) |
| `.drawn_keys()` | The keys of the entries are [drawn as keys](Drawn-keys.md) |
| `.density(Density)` | The height of the entries, see [Distances and density](Distances-and-density.md) |

An `Item` is an `Item::Entry`, an `Item::Heading` with words above the entries that follow, or an `Item::Line`. Lines at the edge and double ones are left out. An `Entry` becomes an item with `into`:

| Call | What it does |
| --- | --- |
| `Entry::new(words, message)` | Closes the menu and sends the message. `None` disables it, then it is pale and has a dotted edge. |
| `Entry::submenu(words, items)` | Opens more entries beside it. Without anything to choose in it, it is disabled. |
| `.expanded(open, message)` | For a submenu that your program keeps open or closed: `open` says how it is, and `message` gets `true` or `false` when somebody opens or closes it. When the whole menu closes, only `on_close` comes. |
| `.icon(Icon)` | An icon before the words, see [Icons](Icons.md) |
| `.picture(number)` | A picture of your own there, such as the icon of another program. The menu needs `.pictures(…)`, else the icon shows. |
| `.shortcut(keys)` | Shows the keys that do the same. The program itself has to listen for them. |
| `.checked(bool)` | A tick before the words when it is on, and room for one when it is off |
| `.chosen(bool)` | For the one of several that holds, such as an order: a dot where the tick would be. Your program turns the others off. |
| `.acts()` | For something to do among such values, such as "Other colour...". Its words begin where theirs do, also when it is the only entry. |
| `.stays()` | The menu stays open after it, for one of several that are turned on and off |
| `.swatch(color)` | A spot of this colour where the icon stands. The words have to name the colour. |
| `.font(font, size)` | The words in another font, for a list of fonts or sizes. Without a size they have the usual one. |
| `.sign(Icon)` | A sign at the right edge. Say in words somewhere else what it means. |
| `.detail(words)` | More words behind the label, in a paler colour, such as the folder of a file. Without room for both they are shortened first. |
| `.inward(steps)` | Moves the words in, for entries below others as in a tree |
| `.on_key(chord, message)` | What a key does while the keyboard is on this entry, such as Delete. The menu stays open and shows nothing of it. The keyboard stays with the entry when your program moves it, and goes to the next one when it is gone. |
| `.reason(words)` | Why it is disabled. Only a disabled one shows it. |

## Keyboard

| Key | What happens |
| --- | --- |
| Up, Down | go to the next entry that can be used, round the end |
| Home, End, Page up, Page down | go to the first or the last one |
| Enter, Space | choose the entry |
| Right, Left | go into a submenu and back |
| A letter | chooses the entry that has it. `"&Copy"` marks one; every other entry gets one that is free. |
| Escape, the menu key, Shift+F10 | close all of it |

## Take care

- `on_close` comes with Escape, with a click beside the menu and before the message of an entry, so your `update` gets both. A right click beside it also reaches what lies below.
- An `&` in the words marks a letter and is not shown. For words that somebody typed, such as the name of a file, write `&&` for each `&`.
- A menu that is longer than its room scrolls with the wheel, the keys or a finger, and a finger that scrolls chooses nothing. Keep it short all the same.
- When a resting finger opens `Menu::context`, letting it go presses nothing below it. Nobody sees that a thing has such a menu, so give the same entries a button, too.
- Fingers are only tested in simulation.
- Name the thing that is lost: "Delete 3 files". An entry has no colour for danger.
