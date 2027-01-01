# Commands

What your program can do, said once: name, icon, shortcut, whether it can be used and whether it is on. Buttons, menus, the toolbar, the palette and the keys take it from there.

| Light | Dark |
| --- | --- |
| ![An open menu with New and Save, their icons and their keys. Save is pale, and below it stands why, in light colours](pictures/commands-light.png) | ![The same in dark colours](pictures/commands-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/commands-high-contrast.png) | ![The same in light high contrast](pictures/commands-high-contrast-light.png) |

```rust
use iced::Fill;
use iced::widget::column;
use rcubes::Element;
use rcubes::command::{Command, Shortcuts};
use rcubes::focus::Window;
use rcubes::icon::Icon;
use rcubes::input::Kind;
use rcubes::menu_bar::{MenuBar, State, Title};
use rcubes::shortcut::Chord;
use rcubes::theme::space;
use rcubes::toolbar::toolbar;

#[derive(Debug, Clone)]
enum Message {
    New,
    Save,
    SmallRows,
    Menus(State),
}

#[derive(Default)]
struct App {
    changed: bool,
    small: bool,
    menus: State,
}

/// With signs on a Mac, in words elsewhere.
fn shown(chord: &Chord) -> String {
    chord.shown(|_key| None)
}

impl App {
    /// What the program can do. Everything about a command stands here and nowhere else.
    fn commands(&self, shown: fn(&Chord) -> String) -> [Command<Message>; 3] {
        let keys = |keys: &str| keys.parse().ok();
        [
            Command::new("&New", Some(Message::New))
                .icon(Icon::Add)
                .shortcut(keys("Ctrl+N"), shown),
            Command::new("&Save", self.changed.then_some(Message::Save))
                .icon(Icon::Save)
                .shortcut(keys("Ctrl+S"), shown)
                .reason("Nothing has changed"),
            Command::new("Small &rows", Some(Message::SmallRows))
                .shortcut(keys("F6"), shown)
                .on(self.small),
        ]
    }

    /// The program gives the `shown` above. A test gives one that is the same on every system.
    fn view(&self, shown: fn(&Chord) -> String) -> Element<'_, Message> {
        let all = self.commands(shown);
        let [new, save, small] = &all;
        let titles = vec![
            Title::new("&File", vec![new.entry().into(), save.entry().into()]),
            Title::new("&View", vec![small.entry().into()]),
        ];
        let page = column![
            MenuBar::new("Menus", titles, self.menus, Message::Menus),
            toolbar("Tools", "More tools", [new.tool(), save.tool(), small.tool()]),
            save.button().kind(Kind::Main),
        ];
        let page = page.spacing(space::MEDIUM).width(Fill).height(Fill);
        // Round everything, so that it hears a key last.
        Shortcuts::new(Window::new(page), &all).into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::New => self.changed = true,
            Message::Save => self.changed = false,
            Message::SmallRows => self.small = !self.small,
            Message::Menus(state) => self.menus = state,
        }
    }
}
```

Make the commands anew for each view, as you do with buttons. So a command always says how it is now, and nothing has to be kept in step.

You do not have to use this. What a command makes are the usual blocks, and you can go on with them: `save.button().kind(Kind::Main)`, `sort.entry().chosen(true)`.

## Command

| Call | What it does |
| --- | --- |
| `Command::new(label, message)` | Its name and what it sends. Without a message it is disabled everywhere, and its keys do nothing. `"&Save"` marks the letter for menus and buttons. |
| `.icon(Icon)` | Its icon |
| `.shortcut(chord, shown)` | The [chord](Shortcut.md) that does the same, or `None` when somebody has taken it away, and a function that says it in the language of your program |
| `.also(chord)` | Other keys that do the same and stand nowhere |
| `.repeats()` | A key that is held does it again and again, such as for "Undo". Else it does it once. |
| `.on(on)` | Whether it is on, for one that is turned on and off |
| `.reason(words)` | Why it cannot be used. Shows only while it is disabled. |
| `.says(words)` | What it would do just now, such as "Undo delete" for "Undo". Menus, hints and the palette show it. A button keeps its name, because with other words it would be another one and lose the focus. |
| `.group(words)`, `.keywords(words)` | For the palette: where it belongs, and other words that find it |
| `.label()`, `.message()`, `.chords()` | What was said, such as to look whether a shortcut is taken |

## Where it goes

| Call | What it makes |
| --- | --- |
| `.button()` | A [button](Buttons.md) with its icon and its name |
| `.icon_button()` | One with the icon alone. Put it into a [tooltip](Tooltip.md) with `.hint()`, which is the name, the keys and the reason. |
| `.tool()`, `.worded_tool()` | A tool of a [toolbar](Toolbar.md), with the icon alone or with the name, too. Without an icon both have the name. |
| `.entry()` | An entry of a [menu](Menu.md) or a [menu bar](Menu-bar.md) |
| `.palette_entry()` | An entry of a [palette](Command-palette.md). `Outcome::Run` gives the message. |
| `.ribbon(name)` | A command of a [ribbon](Ribbon.md), with the feature `ribbon` |

## Shortcuts

`Shortcuts::new(content, &commands)` goes round everything in a window, also round the `focus::Window`, and answers the keys. It hears each key last, so what something in the window has used does nothing here:

- **While somebody writes in a field**, the field keeps every key without Ctrl and Alt but F1 to F24, and Ctrl+C, Ctrl+X, Ctrl+V and Ctrl+A. It keeps Ctrl+Z and Ctrl+Y, too, as long as it has its own [undo](Undo.md#beside-the-undo-of-a-field). Ctrl+S still saves. An editor that is only read counts as a field, too. A list, a table or a calendar does not, so Delete and Ctrl+C reach your commands there, unless the block uses them itself.
- **While a dialog, a popover, a menu or a palette is open**, and while a [shortcut is recorded](Shortcut.md), no command answers. A dialog that has commands of its own gets a `Shortcuts` round its content.
- **A disabled command** leaves its keys alone. Of several commands with the same keys the first one that can be used answers.
- **AltGr** writes other letters. `N` alone does not answer when it writes "ñ".
- **A keyboard with other letters** than Latin ones is asked for the Latin letter at the same place, too: Ctrl+S works with a Russian one.

A key that was answered is captured, so a program that also listens with `iced::event::listen` does not act a second time.

## Take care

- Put `Shortcuts` round the whole window, or round the content of a dialog, and never round a part of a page. It sees only the fields inside it, so a letter that somebody writes in a field beside it would run a command, too.
- Look in `update` once more whether the command can be used. Its message may come after it was disabled: a key that is pressed twice at once comes before the next view, and a palette that is open still has the command as it was.
- Leave `Shortcuts` round the content, also when there is no command just now. Else the content begins anew.
- With two windows give each its own.
- Give your text fields an `.id`. Without one the keyboard does not find back to a field after a menu when the command has disabled or enabled a tool above it.
- Which shortcuts are taken your program has to look up itself, with `.chords()`.
- A shortcut of several steps, such as Ctrl+K and then S, is not for this. See [Drawn keys](Drawn-keys.md) for a list of what is possible next.
- The palette does not say whether a command is on. Say it there with a note: `bold.palette_entry().note("on")`.
