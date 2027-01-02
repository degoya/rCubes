# Ribbon

Tabs with groups of large and small commands, for a program with more commands than a row of buttons can hold. When the window gets narrower, the commands give way step by step, and what has no room left is in a list.

| Light | Dark |
| --- | --- |
| ![A ribbon with two tabs and three groups of commands](pictures/ribbon-light.png) | ![The same in dark colours](pictures/ribbon-dark.png) |

A small program does without it, so it is a feature. It brings no other package along:

```toml
rcubes = { version = "0.14", features = ["ribbon"] }
```

```rust
use rcubes::Element;
use rcubes::float::Entry;
use rcubes::icon::Icon;
use rcubes::ribbon::{self, Command, Group, Quick, Ribbon, Tab, Words};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Start,
    View,
    Own,
}

#[derive(Debug, Clone)]
enum Message {
    /// Something in the ribbon itself, such as another tab or an open menu.
    Ribbon(ribbon::Event<Page>),
    Run(&'static str),
    ShowNames(bool),
}

struct Photos {
    ribbon: ribbon::State<Page>,
    own: Own,
    names: bool,
    done: Vec<&'static str>,
}

/// The name of a command, which is also its message here.
fn command(name: &'static str, icon: Icon) -> Command<'static, Message> {
    Command::new(name, name, icon, Some(Message::Run(name)))
}

impl Photos {
    fn new() -> Self {
        Self {
            ribbon: ribbon::State::new(Page::Start),
            own: Own {
                title: "My tools".to_owned(),
                groups: vec![("Every day".to_owned(), vec!["Share", "Print"])],
            },
            names: true,
            done: Vec::new(),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let tabs = vec![
            Tab::new(Page::Start, "Start").letters("S"),
            Tab::new(Page::View, "View").letters("V"),
            own_tab(&self.own),
        ];
        let groups = match self.ribbon.tab() {
            Page::Start => start(),
            Page::Own => own_groups(&self.own),
            Page::View => vec![
                Group::new("Show").stack([Command::new(
                    "names",
                    "Names",
                    Icon::Show,
                    Some(Message::ShowNames(!self.names)),
                )
                .check(self.names)
                .letters("N")]),
            ],
        };
        let words = Words::new("Commands")
            .all_tabs("All tabs")
            .more("More commands")
            .fold("Hide the commands")
            .unfold("Show the commands");
        Ribbon::new(words, &self.ribbon, tabs, groups, Message::Ribbon)
            .quick(quick())
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Ribbon(event) => self.ribbon.update(event),
            Message::Run(name) => self.done.push(name),
            Message::ShowNames(names) => self.names = names,
        }
    }
}

fn start() -> Vec<Group<'static, Message>> {
    // With a message and a menu it has two parts.
    let import = command("Import", Icon::Import).menu("Import from", || {
        ["Camera", "Folder"]
            .map(|from| Entry::new(from, Some(Message::Run(from))).into())
            .into()
    });
    vec![
        Group::new("New")
            .large(command("New album", Icon::FolderAdd).letters("N"))
            .large(import.letters("I")),
        // The first to lose their words.
        Group::new("Edit").quiet([
            command("Cut", Icon::Cut).letters("X").hint("Cut (Ctrl+X)"),
            command("Copy", Icon::Copy)
                .letters("C")
                .hint("Copy (Ctrl+C)"),
            // Without a message it is disabled.
            Command::new("Undo", "Undo", Icon::Undo, None).letters("U"),
        ]),
        Group::new("Give away")
            .large(command("Share", Icon::Share).letters("A"))
            .large(command("Print", Icon::Print).letters("P"))
            .large(command("Export", Icon::Export).letters("E"))
            .launcher(command("Settings of the printer", Icon::Settings).letters("O")),
    ]
}
```

The program keeps the `ribbon::State`: which tab is chosen, what is open, and whether only the tabs show. Whatever happens in the ribbon itself comes as an `Event` for `State::update`.

In a narrow window a button opens the list of what has no room. Before that the ribbon gives up in this order, each step only while it is still too wide: commands that go first are left out, quiet ones lose their words from the left, whole groups get small from the right, commands that go late move into the list, and then whole groups do, from the right.

| Light | Dark |
| --- | --- |
| ![Two groups are gone from the band and stand in an open list](pictures/ribbon-narrow-light.png) | ![The same in dark colours](pictures/ribbon-narrow-dark.png) |

After Alt or F10 letters show: first those of the tabs, then those of the commands.

| Light | Dark |
| --- | --- |
| ![Each command has a small sign with its letter](pictures/ribbon-letters-light.png) | ![The same in dark colours](pictures/ribbon-letters-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `Ribbon::new(words, &state, tabs, groups, message)` | The ribbon with the groups of the chosen tab, `State::tab` |
| `.first(Command)` | A command before the tabs that looks like one of them, such as "File" with its menu |
| `.end(Command)` | Another button at the end of the band, in place of the one that folds the ribbon |
| `.look(look::Ribbon)` | The colours and habits of your program, see [Look of your program](Look-of-your-program.md). `look::Ribbon::default()` is the usual one, for changing only a part of it, such as `.quick(28.0)`; nothing in it gets smaller than 24. |
| `.covered(bool)` | Whether something of your program lies above it and has the keys. Then Alt and F10 show no letters, and no hint shows. |
| `.hints(bool)` | Whether hints show, for a program with a menu of its own open somewhere else |
| `.beside(commands)` | Commands at the end of the row of tabs, such as "Close" |
| `.quick(Quick)` | A bar with commands that are always in sight: `Quick::above(label, commands)`, `Quick::below` the band or `Quick::in_row` of the tabs. The same command can stand in the band, too. In a bar a command shows its words unless it is `.alone()`. What has no room there is cut off; its letters still lead to it. |
| `.one_row(bool)` | Shows the commands in one row of small ones, without the names of the groups |
| `.panel(name, content)` | What stands in the panel of the command with this name, see below. It is asked only while the panel is open. |
| `.led()` | Your program leads the keys and gives them to `Ribbon::press`, see below |
| `.led_list()` | The list of the commands without room leaves the keyboard to your program, too. `Ribbon::press` closes it with Escape. |
| `.still()` | Only a picture of it, for a page where somebody chooses its form |
| `Words::new(tabs)` | What the tabs are for, such as "Commands". `.all_tabs()`, `.more()`, `.fold()` and `.unfold()` are the hints of the four buttons that the ribbon brings along: the list of all tabs, the list of commands without room, folding and unfolding. Give all of them. |
| `Tab::new(key, title)` | A tab. `.letters("S")` is what chooses it after Alt, one letter only. `.shrinks()` is for one that somebody named: its title is cut when the tabs have too little room. No other one is. |

What a `Group::new(label)` holds is added from left to right:

| Call | What it does |
| --- | --- |
| `.large(Command)` | A large command. In a narrow ribbon up to three of them stand below each other as small ones. |
| `.stack(commands)` | Small commands below each other, three to a column |
| `.quiet(commands)` | The same for commands that everybody knows by their icon. They are the first to lose their words. |
| `.rows(rows)` | Up to three rows of small commands, most of them `.alone()` or a `.field(width, value)` |
| `.gallery(all, rows)` | A list of any length in the band, such as steps that somebody put together: three rows that scroll, and `all`, a button with all of them. Where the rows have no room, `all` stands there with its own words. |
| `.launcher(Command)` | A small button in the corner, for a dialog with everything about the group |

A command is made with `Command::new(name, label, icon, message)`. Its name tells it from all others and is never shown. Without a message it is disabled.

| Call | What it does |
| --- | --- |
| `.menu(label, entries)` | Opens a [menu](Menu.md). With a message, too, the command has two parts: one sends it, the arrow opens the menu. |
| `.menu_lit(way)`, `.menu_on_lit(message)` | Your program has the keyboard of the menu and says which entry it is on, as in a [menu](Menu.md) |
| `.split()` | For one with a menu whose message comes and goes: it always has two parts, and the one that acts is disabled without a message. Else the band moves when it gets one. |
| `.enabled(bool)` | Disables one that has only a menu |
| `.on(bool)` | For a command that stays pressed |
| `.check(bool)` | Shows a box that is ticked or not in place of the icon |
| `.panel(Panel)` | Opens a surface of your program, such as a choice of colours. The label is enough, or a `Panel::new(label)`. It stays open until your program closes it, or somebody clicks beside it or presses Escape. `Panel::led` leaves the keyboard to your program. `Panel::as_wide` makes it at least as wide as the command, which is seen in the list of what has no room. |
| `.no_arrow()` | Shows no arrow although it opens something |
| `.listed(words)` | Other words, without an arrow, in the list of what has no room |
| `.stroke(color)` | A stroke of this colour below the icon, such as the colour that the command gives now |
| `.typing(Typing)` | Lets somebody type into the field, see below |
| `.keys(keys)` | The keys that do the same, in words, for a screen reader |
| `.reason(words)` | Why it is disabled. Only a disabled one shows it, below its hint. |
| `.letters_act()` | For one with two parts: its letters send the message and do not open the menu |
| `.page(number)` | With another number an open menu begins anew, for entries that come later |
| `.id(id)` | Its name for operations and tests |
| `.alone()` | Shows only the icon; the label is the hint |
| `.field(width, value)` | Shows a field with a value, for a command with a menu to choose from. In the list the value stands behind the label. |
| `.plain_field(width, value)` | The same without the icon, for a value that says itself what it is, such as the name of a font. It may be empty, and it stays a field in the list. |
| `.hint(text)` | Explains it, for example with its shortcut |
| `.letters("RN")` | One or two letters that reach it after Alt and the letter of its tab. In a quick access bar, beside the tabs and before them it is only one: longer ones do not show and lead nowhere. |
| `.gives(Gives)` | When it gives way: `Gives::WithGroup`, `Gives::First` without a place in the list, or `Gives::Late` into the list |

And from the program:

| Call | What it does |
| --- | --- |
| `State::new(tab)` | With this tab chosen |
| `State::choose(tab)` | Chooses another one |
| `State::fold(bool)` | Shows only the tabs, for a shortcut such as Ctrl+F1. `State::is_folded` says how it is, to save it. |
| `State::show(Display)` | How much of it shows: `Display::All`, `Display::Tabs` or `Display::Away`, a thin line for a window that fills the screen. `State::display` says it, to save it. |
| `State::peek(bool)` | Brings one that is away back for now. A click on the line, Alt and a menu that opens do it, too, and it stays until Escape, its arrow or `State::show`. |
| `State::turn()` | Folds it or brings it back, for one key |
| `State::show_letters(Letters)` | Shows the letters of the tabs or of the commands. `State::letters` says which ones show. |
| `State::open(name)` | Opens the menu or the panel of a command, wherever it stands now. Without room it opens at the button of the list, or with `Ribbon::menus_in_list` at its place in the list, which opens with it. Without a command of this name, or with a disabled one, nothing opens. A folded ribbon shows all again for a command in the band, and the state hears of it with the next frame. |
| `State::close()` | Closes the menu, the list and the letters. `State::is_open` says whether there is anything to close. |

## One row, and lists in the band

With `.one_row(true)` the commands stand in their order as small ones. Those from `.quiet` and `.rows` show only their icons, and launchers do not show, but their letters still lead to them. What `Gives::First` marks shows only when everything fits, `Gives::Late` goes into the list first, and then the end of the row. The height is `look::Ribbon::one_row`. A field that can only be typed in stays a field; one that has a menu, too, becomes an icon, unless it is a `.plain_field`.

A `Group::gallery` scrolls with its buttons, the wheel, a finger and the arrow keys, and keeps its place as long as the ribbon is in the window, also over another tab, one row and a folded ribbon. A long name is cut, and its hint shows all of it. In a narrow band and in one row it is one button. A `.stroke` is not drawn in its rows.

## Fields to type in

A field takes a `Typing::new(typed, message)`. It shows its value until somebody opens it. Then everything in it is marked, the letters go into it and lead to an entry of the menu below, and the arrows go through the entries. Enter takes the entry, or sends what was typed with `.on_submit(message)`. Your program keeps what is typed.

A field without a menu and without a panel can always be typed in. One with a menu needs a `focus::Window` round the view: without it nothing gives it the keyboard.

## Tabs and groups that somebody puts together

The ribbon takes the tabs and the groups anew for each view, and their titles can come from anywhere. So your program keeps the order, the names and what is hidden, saves it as it likes, and gives the ribbon only what shows. Give a tab that somebody named `.shrinks()`.

```rust
/// A tab that somebody put together. The program keeps and saves it.
struct Own {
    title: String,
    /// The name of each group, and the commands in it.
    groups: Vec<(String, Vec<&'static str>)>,
}

fn own_tab(own: &Own) -> Tab<Page> {
    // Its name can be long, so it is cut before the others have no room.
    Tab::new(Page::Own, own.title.clone())
        .letters("O")
        .shrinks()
}

fn own_groups(own: &Own) -> Vec<Group<'static, Message>> {
    let of = |(name, commands): &(String, Vec<&'static str>)| {
        let commands = commands.iter().map(|name| command(name, Icon::Confirm));
        Group::new(name.clone()).stack(commands)
    };
    own.groups.iter().map(of).collect()
}

/// The same commands in sight on every tab.
fn quick() -> Quick<'static, Message> {
    let undo = command("Undo", Icon::Undo).letters("1");
    let print = command("Print", Icon::Print).letters("2");
    Quick::above("Quick access", [undo, print])
}
```

A single command stands outside of a ribbon with `Loose::new(command, &state, message)`, for the page where somebody chooses commands, or for a row of tools.

## Keys in the hands of your program

With `.led()` the ribbon hears neither Alt nor F10 nor a letter. Your program makes the same ribbon and asks `Ribbon::press(event)`. The answer is a `Pressed`: its `messages` go into your `update` in their order, and when it `takes` the key, nobody else should get it. This also works in a test without a window. What ends the letters without a key the ribbon still says itself, as an event for `State::update`: a click hides them, and a click, the wheel or another window forgets that Alt is down. Ask it for Alt, F10 and Escape, and for all keys while `State::is_open` says yes: making the ribbon costs time. An event of the ribbon says with `Event::opens()` which command is to open, and in which part.

`Ribbon::measured(width, size, font)` gives a `Measured`: how high the ribbon is in that width and which commands are in the list. A program that makes the state anew for each view keeps `State::is_alt_down` as well and sets it with `State::hold_alt`. `Event::tab` says which tab somebody clicked, also when it was chosen already.

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the command before the tabs, to the tabs, to the band and on. All commands together are one stop. |
| Arrows, on the tabs | choose a tab |
| Arrows, in the band and in the list | go to the next and the previous command |
| Enter, Space | run the command or open its menu |
| Escape | closes the menu or the list; the focus goes back to its button |
| Alt alone, F10 | show the letters of the tabs, and hide them again |
| Alt and the letter of a tab, on a Mac Ctrl+Option | go to the commands of that tab at once |
| Letters | choose a tab, then run a command, also one that is in the list |
| Escape, with letters | one step back |
| Any other key that writes or deletes, with letters | nothing, also in a field that has the keyboard |

## Take care

- In a window that also has a [menu bar](Menu-bar.md) the ribbon has Alt alone, F10 and the letters of its tabs. The bar gets the letters that are left.
- A box, a field, a launcher, `.first` and `.end` are too small for two parts. With a menu they only open it, and their message is not sent.
- A menu whose entry is made with `.stays()` stays open after it, see [Menu](Menu.md).
- It takes Alt and F10 while it is in the view and a tab has letters, so a window has only one. Below an open dialog or popover of `rcubes` it leaves them alone, but it knows of them only within a `focus::Window`. For a layer of your own, such as a password dialog in an `opaque`, and for all of them without the window, say so with `.covered(true)`, or the letters run commands behind it. A letter in a label of the window goes before the same letter of a tab.
- No letters may be the beginning of others in the same tab: "R" would run before "RN" can be typed.
- The band is as wide as its room and has always the same height, so nothing below it moves when the tab changes.
- Make the name of a command from what it is, not from its label. The focus and the open menu belong to the name.
- Each command stays in the ribbon also when it cannot be used now. One that comes and goes moves all others.
