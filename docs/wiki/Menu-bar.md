# Menu bar

The menus of a program in a row at the top of the window, as Windows and Linux have them.

| Light | Dark |
| --- | --- |
| ![A row with File, Edit and View. Below View is its open menu with three orders, a dot stands before the one that holds, in light colours](pictures/menu-bar-light.png) | ![The same menu in dark colours](pictures/menu-bar-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/menu-bar-high-contrast.png) | ![The same in light high contrast](pictures/menu-bar-high-contrast-light.png) |

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::float::{Entry, Item};
use rcubes::input;
use rcubes::menu_bar::{self, MenuBar, Title};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Bar(menu_bar::State),
    New,
    Open(&'static str),
    Copy,
    Hidden(bool),
    Order(usize),
    Name(String),
}

const ORDERS: [&str; 3] = ["By &name", "By &date", "By &size"];

#[derive(Default)]
struct App {
    /// Which menu is open. Only the bar knows what is in it.
    bar: menu_bar::State,
    hidden: bool,
    order: usize,
    name: String,
}

impl App {
    fn titles(&self) -> Vec<Title<Message>> {
        let open = |name| Entry::new(name, Some(Message::Open(name))).into();
        let new = Entry::new("&New", Some(Message::New)).shortcut("Ctrl+N");
        let recent = Entry::submenu("&Recent", vec![open("Minutes"), open("Plan")]);
        let copy = Entry::new("&Copy", Some(Message::Copy)).shortcut("Ctrl+C");
        let hidden = Entry::new("&Hidden files", Some(Message::Hidden(!self.hidden)));
        let mut view = vec![hidden.checked(self.hidden).into(), Item::Line];
        // One of several holds: a dot says which, not a tick.
        view.extend(ORDERS.iter().enumerate().map(|(at, words)| {
            let order = Entry::new(*words, Some(Message::Order(at)));
            order.chosen(self.order == at).into()
        }));
        vec![
            Title::new("&File", vec![new.into(), recent.into()]),
            // Without a message an entry is disabled.
            Title::new("&Edit", vec![copy.into(), Entry::new("&Paste", None).into()]),
            Title::new("&View", view),
        ]
    }

    fn view(&self) -> Element<'_, Message> {
        let bar = MenuBar::new("Menu bar", self.titles(), self.bar, Message::Bar).more("More menus");
        let name = input::field("Name", &self.name).on_input(Message::Name);
        column![bar, name].spacing(space::MEDIUM).into()
    }

    fn update(&mut self, message: Message) {
        match message {
            // It comes before the message of an entry.
            Message::Bar(state) => self.bar = state,
            Message::Hidden(on) => self.hidden = on,
            Message::Order(order) => self.order = order,
            Message::Name(name) => self.name = name,
            Message::New | Message::Open(_) | Message::Copy => {}
        }
    }
}
```

Without room for all titles the last ones go behind a button. Their letters open them all the same:

| Light | Dark |
| --- | --- |
| ![A narrow window with a button behind the first titles, and below it the titles without room as submenus, in light colours](pictures/menu-bar-narrow-light.png) | ![The same in dark colours](pictures/menu-bar-narrow-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `MenuBar::new(label, titles, state, on_change)` | The label names the bar, nobody sees it. Your program keeps the `State` and gives it back; `State::default()` is closed. |
| `.more(label)` | Names the button for the titles that have no room |
| `.enabled(bool)` | `false` makes the bar grey, for as long as a dialog is open |
| `.led_by(Lead)` | Which keys lead into the bar: `Lead::All`, only Alt with the letter of a title (`Lead::Letters`), or none (`Lead::Pointer`), for as long as a terminal wants them. An open menu has its keys in any case. |
| `.in_place()` | Submenus open below their entry in the same menu, not beside it |
| `.drawn_keys()` | The keys of the entries are [drawn as keys](Drawn-keys.md) |
| `.density(Density)` | The height of the entries, see [Distances and density](Distances-and-density.md) |
| `.look(look::MenuBar)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |

`Title::new("&File", items)` is a title and what is below it. The items are those of a [Menu](Menu.md): entries, submenus, headings and lines. `state.is_open()` says whether a menu is open, `state.is_active()` also when only a title is marked.

## Keyboard

| Key | What happens |
| --- | --- |
| Alt and a letter, on a Mac Ctrl+Option | opens the menu whose title has the letter |
| Alt alone, F10 | marks the first title without opening it, and once more leads back |
| Left, Right | go to the title beside it. While a menu is open, that of the next title opens. |
| Down, Up, Enter, Space | open the menu of the marked title |
| Up, Down, Enter, a letter | choose in the menu, as in every [Menu](Menu.md). Right opens a submenu, Left closes it. |
| Escape | closes everything |

Afterwards the keyboard is where it was, in a field also at the same place in the text. Tab passes the bar by.

A click opens a menu, and from then on it follows the pointer from title to title. The next click on the title closes it.

## Submenus in place

With `.in_place()` a submenu opens below its entry, moved in a little, and the rest of the menu makes room. That is good for narrow windows. Only a click, Enter, Space, Right or its letter opens it; the pointer alone does not. Another submenu closes the first. Left and Escape close the submenu, and the next Escape the menu. A letter means the entries of the open submenu first. Enter closes a menu in which nothing is marked.

`look::Menu::folds` chooses the two signs, for closed and open.

## Beside a ribbon

A window can have a menu bar and a [ribbon](Ribbon.md). Then the ribbon goes first: Alt alone, F10 and each letter that one of its tabs has are the ribbon's. The menu bar has the pointer and the letters that are left, so give both different ones. A ribbon without letters leaves everything to the bar. While a menu is open, Alt and F10 only close it.

A ribbon whose look has `takes_alt()` takes every letter with Alt that reaches it. Put the menu bar above it, then the bar has its letters first.

## On a Mac

There the menus of a program stand at the upper edge of the screen and belong to the system. rCubes does not do that: it draws the bar in the window, also on a Mac. Your program can hand its menus to the system itself, for example with the crate [`muda`](https://docs.rs/muda).

**Nobody has tried this with rCubes.** The steps below come from reading the documentation of `muda` 0.22.3 and the sources of `iced_winit` 0.14.1 and `winit` 0.30.13. They were not built and not run on a Mac.

1. Build the menus from your own list of commands, once for the system and once for `MenuBar`. A `Title` cannot be read back.
2. Only a `Submenu` can stand in the row of a `muda::Menu`. The example of `muda` puts one for the program itself first, with "About", "Hide" and "Quit" as `PredefinedMenuItem`.
3. Call `menu.init_for_nsapp()` on the main thread, and keep the menu as long as the program runs. Do it in `update`, when the first window has opened, and not in the function that starts your state: iced calls that one before the event loop runs, and `winit` sets a menu of its own when the loop begins.
4. `MenuEvent::set_event_handler` tells which entry was chosen, by its id. Send that through a channel to a `Subscription`, so that iced wakes up. There is one handler for the whole process.
5. Leave the `MenuBar` out of your `view` on a Mac.
6. The system does not ask again what holds. When your state changes, call `set_enabled` and `set_checked` on the entries.

```rust,ignore
// Not built and not tried.
let new = MenuItem::with_id("new", "New", true, Some("CmdOrCtrl+N".parse()?));
let menu = Menu::with_items(&[
    &Submenu::with_items("Name of the program", true, &[&PredefinedMenuItem::quit(None)])?,
    &Submenu::with_items("File", true, &[&new])?,
])?;
#[cfg(target_os = "macos")]
menu.init_for_nsapp();
```

A shortcut that stands in such a menu is caught by the system. Do not listen for it a second time, or the command may run twice.

## Take care

- Keep the `State` and give it back in the next `view`, or no menu stays open. The message with it comes before the one of the entry.
- An `&` in a title marks its letter; every other title gets one that is free. For a plain `&` write `&&`.
- The bar shows the keys of an entry, but your program has to listen for them.
- Put the bar into the `Window` with the rest of the content, or the keyboard does not find back.
- One bar for each window. A second one gets the pointer, but the letters go to the first.
- Fingers are only tested in simulation.
