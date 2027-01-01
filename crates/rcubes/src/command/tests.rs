use iced_core::keyboard::key::{Code, Named, Physical};
use iced_core::keyboard::{self, Key, Location, Modifiers};
use iced_core::{Event, Length, Point};
use iced_runtime::Task;
use iced_widget::{column, container, row};
use rcubes_test::{Element, Rig};

use super::{Command, Shortcuts};
use crate::access::{Node, Role, tree};
use crate::chips::{Chip, Chips};
use crate::float::{self, Item, Menu, Popover, Tooltip};
use crate::focus::Window;
use crate::icon::Icon;
use crate::input::{button, field};
use crate::layout::{dialog, over};
use crate::list::{Chosen, Keys, List};
use crate::menu_bar::{MenuBar, State, Title};
use crate::palette::{Finder, Palette};
use crate::shortcut::{Chord, Record};
use crate::toolbar::toolbar;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Do(&'static str),
    Typed(String),
    Bar(State),
    Palette(crate::palette::Event),
    Chord,
    Close,
}

#[derive(Default)]
struct App {
    said: Vec<&'static str>,
    text: String,
    bar: State,
    disabled: bool,
    bold: bool,
    open: Open,
    finder: Option<Finder<Message>>,
    chosen: Chosen<i32>,
}

#[derive(Default, PartialEq)]
enum Open {
    #[default]
    Nothing,
    Dialog,
    Popover,
    Menu,
    Record,
}

fn chord(text: &str) -> Option<Chord> {
    Some(text.parse().expect("a chord"))
}

/// As a German program shows it, the same on every system.
fn shown(chord: &Chord) -> String {
    chord.words(|name| (name == "Ctrl").then(|| "Strg".to_owned()))
}

fn save(app: &App) -> Command<Message> {
    let save = (!app.disabled).then_some(Message::Do("save"));
    Command::new("&Save", save)
        .icon(Icon::Save)
        .shortcut(chord("Ctrl+S"), shown)
        .reason("Nothing has changed")
}

fn bold(app: &App) -> Command<Message> {
    let bold = (!app.disabled).then_some(Message::Do("bold"));
    Command::new("Bold", bold)
        .shortcut(chord("Ctrl+B"), shown)
        .on(app.bold)
}

fn commands(app: &App) -> Vec<Command<Message>> {
    let does = |name, keys| {
        let command = Command::new(name, Some(Message::Do(name)));
        command.shortcut(chord(keys), shown)
    };
    vec![
        save(app),
        bold(app),
        does("undo", "Ctrl+Y").also(chord("Ctrl+Z")).repeats(),
        does("copy", "Ctrl+C"),
        does("delete", "Delete"),
        does("up", "ArrowUp"),
        does("new", "N"),
        does("reload", "F5"),
        // Behind another one with the same keys, which goes first as long as it can be used.
        does("save the other", "Ctrl+S").also(chord("F12")),
    ]
}

fn view(app: &App) -> Element<'_, Message> {
    let all = commands(app);
    let name = field("Name", &app.text).on_input(Message::Typed);
    let secret = field("Password", &app.text)
        .on_input(Message::Typed)
        .secret();
    let opened = button("Opens", Some(Message::Do("opens")));
    let panel = || button("Inside", Some(Message::Do("inside"))).into();
    let opened: Element<'_, Message> = match app.open {
        Open::Menu => {
            let items = vec![save(app).entry().into()];
            Menu::new(opened, "Menu", Some(items), Message::Close).into()
        }
        _ => {
            let panel = (app.open == Open::Popover).then(panel);
            Popover::new(opened, "Popover", panel, Message::Close).into()
        }
    };
    let records = app.open == Open::Record;
    let page = Record::new(
        column![name, secret, opened],
        records,
        |_| Message::Chord,
        Message::Close,
    );
    let above: Option<Element<'_, Message>> = match app.open {
        Open::Dialog => {
            let content = button("In a dialog", Some(Message::Do("in a dialog")));
            let own = Command::new("own", Some(Message::Do("own"))).also(chord("Ctrl+B"));
            let content = Shortcuts::new(content, [&own]);
            Some(dialog("Question", content).into())
        }
        _ => None,
    };
    let page = container(page).width(Length::Fill).height(Length::Fill);
    Shortcuts::new(Window::new(over(page, above)), &all).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Do(what) => app.said.push(what),
        Message::Typed(text) => app.text = text,
        Message::Bar(state) => app.bar = state,
        Message::Palette(event) => {
            if let Some(finder) = &mut app.finder {
                finder.update(event);
            }
        }
        Message::Chord => app.said.push("a chord"),
        Message::Close => app.open = Open::Nothing,
    }
    Task::none()
}

type Tested = Rig<App, Message>;

fn rig(app: App) -> Tested {
    Rig::new(app, view, update, (500.0, 400.0))
}

fn ctrl(rig: &mut Tested, letter: &str) {
    rig.press(Key::Character(letter.into()), Modifiers::COMMAND);
}

#[track_caller]
fn says(rig: &mut Tested, what: &[&str]) {
    assert_eq!(std::mem::take(&mut rig.app.said), what);
}

fn nodes<A, M: Send + 'static>(rig: &mut Rig<A, M>) -> Vec<Node> {
    rig.result(tree()).expect("what is there")
}

#[track_caller]
fn node<A, M: Send + 'static>(rig: &mut Rig<A, M>, role: Role, label: &str) -> Node {
    let nodes = nodes(rig);
    let one = nodes
        .iter()
        .find(|node| node.info.role == role && node.info.label == label);
    one.unwrap_or_else(|| panic!("no {role:?} {label} in {nodes:#?}"))
        .clone()
}

#[test]
fn the_keys_of_a_command_send_its_message() {
    let mut rig = rig(App::default());
    ctrl(&mut rig, "s");
    says(&mut rig, &["save"]);
    ctrl(&mut rig, "y");
    ctrl(&mut rig, "z");
    says(&mut rig, &["undo", "undo"]);
    rig.named(Named::Delete);
    rig.press(Key::Character("n".into()), Modifiers::empty());
    says(&mut rig, &["delete", "new"]);
    ctrl(&mut rig, "q");
    rig.press(
        Key::Character("s".into()),
        Modifiers::CTRL | Modifiers::SHIFT,
    );
    says(&mut rig, &[]);
}

#[test]
fn a_key_that_was_used_is_told_to_nobody_else() {
    let mut rig = rig(App::default()).unused(|event| {
        matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. })
                if *key != Key::Named(Named::Tab)
        )
        .then_some(Message::Chord)
    });
    ctrl(&mut rig, "s");
    says(&mut rig, &["save"]);
    ctrl(&mut rig, "q");
    says(&mut rig, &["a chord"]);
}

#[test]
fn a_disabled_command_does_nothing_with_its_keys() {
    let mut rig = rig(App {
        disabled: true,
        ..App::default()
    });
    ctrl(&mut rig, "b");
    says(&mut rig, &[]);
    // Another one with the same keys may have them.
    ctrl(&mut rig, "s");
    says(&mut rig, &["save the other"]);
}

/// Presses a key without letting it go.
fn hold(rig: &mut Tested, key: &str, code: Code, repeat: bool) {
    let key = Key::Character(key.into());
    rig.send(Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Code(code),
        location: Location::Standard,
        modifiers: Modifiers::CTRL,
        text: None,
        repeat,
    }));
}

#[test]
fn a_key_that_is_held_acts_once_unless_it_repeats() {
    let mut rig = rig(App::default());
    for repeat in [false, true, true] {
        hold(&mut rig, "s", Code::KeyS, repeat);
    }
    says(&mut rig, &["save"]);
    for repeat in [false, true, true] {
        hold(&mut rig, "z", Code::KeyZ, repeat);
    }
    says(&mut rig, &["undo", "undo", "undo"]);
}

#[test]
fn a_keyboard_with_other_letters_reaches_them_too() {
    let mut rig = rig(App::default());
    hold(&mut rig, "ы", Code::KeyS, false);
    says(&mut rig, &["save"]);
    // A Latin one counts by its letters: here Y is where others have Z.
    hold(&mut rig, "q", Code::KeyS, false);
    says(&mut rig, &[]);
}

#[test]
fn a_field_keeps_what_it_needs() {
    let mut rig = rig(App::default());
    rig.named(Named::Tab);
    rig.write("n");
    assert_eq!(rig.app.text, "n");
    ctrl(&mut rig, "z");
    assert_eq!(rig.app.text, "", "its own undo");
    ctrl(&mut rig, "z");
    ctrl(&mut rig, "c");
    rig.named(Named::Delete);
    // It has no use for this one, but whoever writes does not mean the page.
    rig.named(Named::ArrowUp);
    says(&mut rig, &[]);
    ctrl(&mut rig, "s");
    rig.named(Named::F5);
    says(&mut rig, &["save", "reload"]);
    // The password copies nothing, and nothing else is copied either.
    rig.named(Named::Tab);
    ctrl(&mut rig, "c");
    says(&mut rig, &[]);
    // On a button they are free.
    rig.named(Named::Tab);
    ctrl(&mut rig, "c");
    ctrl(&mut rig, "z");
    rig.named(Named::ArrowUp);
    says(&mut rig, &["copy", "undo", "up"]);
}

/// A list, a field of iced itself and something disabled behind it.
fn beside(app: &App) -> Element<'_, Message> {
    const NAMES: [&str; 2] = ["Mia", "Noah"];
    let row = |at: usize| button(NAMES[at], Some(Message::Do("a row"))).into();
    let keys = Keys::from(&[0, 1][..]);
    let list = List::new("People", keys, &app.chosen, |at| NAMES[at].into(), row)
        .on_event(|_| Message::Do("the list"));
    let plain = iced_widget::text_input("Plain", &app.text).on_input(Message::Typed);
    let off = button("Off", None);
    let page = column![container(list).height(100), plain, off];
    Shortcuts::new(Window::new(page), &commands(app)).into()
}

#[test]
fn a_list_is_no_text_field() {
    let mut rig = Rig::new(App::default(), beside, update, (500.0, 400.0));
    rig.named(Named::Tab);
    assert!(node(&mut rig, Role::List, "People").focused);
    rig.named(Named::Delete);
    ctrl(&mut rig, "c");
    ctrl(&mut rig, "z");
    says(&mut rig, &["delete", "copy", "undo"]);
    // It looks for a row with this letter, also when there is none.
    rig.write("n");
    says(&mut rig, &["the list"]);
    rig.write("n");
    rig.write("q");
    rig.write("n");
    let said = std::mem::take(&mut rig.app.said);
    assert!(!said.contains(&"new"), "{said:?}");
}

/// Tab passes by the controls of a row, but one that was clicked has the focus.
#[test]
fn a_control_in_a_row_is_no_text_field_either() {
    fn nested(app: &App) -> Element<'_, Message> {
        let inner = |_| {
            let keys = Keys::from(&[0][..]);
            let name = |_| "Ada".to_owned();
            let row = |_| iced_widget::text("Ada").into();
            let list = List::new("Inner", keys, &app.chosen, name, row);
            let list = list.on_event(|_| Message::Do("inner"));
            container(list).height(28).into()
        };
        let keys = Keys::from(&[0][..]);
        let name = |_| "Outer".to_owned();
        let outer = List::new("Outer", keys, &app.chosen, name, inner);
        let outer = outer.on_event(|_| Message::Do("outer"));
        Shortcuts::new(Window::new(outer), &commands(app)).into()
    }
    let mut rig = Rig::new(App::default(), nested, update, (300.0, 200.0));
    let ada = rig.find("Ada");
    rig.click(ada);
    assert!(node(&mut rig, Role::List, "Inner").focused);
    rig.app.said.clear();
    ctrl(&mut rig, "c");
    says(&mut rig, &["copy"]);
}

#[test]
fn a_field_of_another_maker_keeps_its_keys_too() {
    let mut rig = Rig::new(App::default(), beside, update, (500.0, 400.0));
    // Between the list and what is disabled.
    rig.click(Point::new(30.0, 115.0));
    rig.write("a");
    assert_eq!(rig.app.text, "a");
    // It does nothing with this one itself.
    rig.named(Named::ArrowUp);
    says(&mut rig, &[]);
    rig.named(Named::F5);
    says(&mut rig, &["reload"]);
}

#[test]
fn another_letter_is_not_the_shortcut() {
    fn all(_: &App) -> Element<'_, Message> {
        let does = |name, keys| Command::new(name, Some(Message::Do(name))).also(chord(keys));
        let all = [
            does("n", "N"),
            does("shift n", "Shift+N"),
            does("shift i", "Shift+I"),
            does("shift 1", "Shift+1"),
            does("shift ü", "Shift+Ü"),
            does("ctrl n", "Ctrl+N"),
            does("ı", "ı"),
            does("delete", "Delete"),
            does("space", "Space"),
            does("slash", "Shift+7"),
        ];
        Shortcuts::new(Window::new("Page"), &all).into()
    }
    let mut rig = Rig::new(App::default(), all, update, (200.0, 100.0));
    let (none, shift) = (Modifiers::empty(), Modifiers::SHIFT);
    for (key, writes, modifiers, said) in [
        ("n", "n", none, Some("n")),
        // With Caps Lock.
        ("n", "N", none, Some("n")),
        // With AltGr, of which Linux says nothing.
        ("n", "ñ", none, None),
        ("n", "N", shift, Some("shift n")),
        ("n", "Ñ", shift, None),
        ("i", "İ", shift, Some("shift i")),
        ("1", "!", shift, Some("shift 1")),
        ("7", "/", shift, Some("slash")),
        ("ü", "è", shift, Some("shift ü")),
        ("n", "ñ", Modifiers::CTRL, Some("ctrl n")),
        ("ı", "I", none, Some("ı")),
    ] {
        rig.send(Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Character(key.into()),
            modified_key: Key::Character(writes.into()),
            physical_key: Physical::Code(Code::KeyN),
            location: Location::Standard,
            modifiers,
            text: Some(writes.into()),
            repeat: false,
        }));
        let heard = std::mem::take(&mut rig.app.said);
        assert_eq!(heard, Vec::from_iter(said), "{key} writes {writes}");
    }
    // With Num Lock the keys of the keypad write, and Linux still calls them by what they do without it.
    for (key, writes, said) in [
        (Named::Delete, Key::Character(",".into()), None),
        (Named::Delete, Key::Named(Named::Delete), Some("delete")),
        (Named::Space, Key::Character(" ".into()), Some("space")),
    ] {
        rig.send(Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(key),
            modified_key: writes.clone(),
            physical_key: Physical::Code(Code::NumpadDecimal),
            location: Location::Numpad,
            modifiers: none,
            text: None,
            repeat: false,
        }));
        let heard = std::mem::take(&mut rig.app.said);
        assert_eq!(heard, Vec::from_iter(said), "{key:?} writes {writes:?}");
    }
}

/// Whoever goes from the text onto a chip before it still fills in a field.
#[test]
fn chips_before_a_field_belong_to_it() {
    fn all(_: &App) -> Element<'_, Message> {
        let does = |name, keys| Command::new(name, Some(Message::Do(name))).also(chord(keys));
        let all = [
            does("copy", "Ctrl+C"),
            does("up", "ArrowUp"),
            does("save", "Ctrl+S"),
        ];
        let chips = vec![Chip::new("Mia"), Chip::new("Ben")];
        let field = Chips::new("To", chips, "", |_| Message::Do("chips"));
        Shortcuts::new(Window::new(field), &all).into()
    }
    let mut rig = Rig::new(App::default(), all, update, (300.0, 100.0));
    rig.named(Named::Tab);
    for _ in 0..2 {
        ctrl(&mut rig, "c");
        rig.named(Named::ArrowUp);
        says(&mut rig, &[]);
        // From the text onto the last chip.
        rig.named(Named::ArrowLeft);
    }
    ctrl(&mut rig, "s");
    says(&mut rig, &["save"]);
}

#[test]
fn what_is_open_stops_them() {
    for open in [Open::Dialog, Open::Popover, Open::Menu] {
        let mut rig = rig(App::default());
        rig.app.open = open;
        rig.frame();
        ctrl(&mut rig, "s");
        rig.named(Named::F5);
        says(&mut rig, &[]);
        rig.named(Named::Escape);
        assert!(rig.app.open == Open::Nothing || rig.app.open == Open::Dialog);
        rig.app.open = Open::Nothing;
        rig.frame();
        ctrl(&mut rig, "s");
        says(&mut rig, &["save"]);
    }
}

#[test]
fn a_dialog_can_have_commands_of_its_own() {
    let mut rig = rig(App {
        open: Open::Dialog,
        ..App::default()
    });
    ctrl(&mut rig, "b");
    says(&mut rig, &["own"]);
}

#[test]
fn a_recording_has_all_keys() {
    let mut rig = rig(App {
        open: Open::Record,
        ..App::default()
    });
    ctrl(&mut rig, "s");
    says(&mut rig, &["a chord"]);
}

/// Buttons, tools and a menu bar out of the same two commands.
fn places(app: &App) -> Element<'_, Message> {
    let (save, bold) = (save(app), bold(app));
    let undo = Command::new("&Undo", Some(Message::Do("undo"))).says("Undo delete");
    let entries: Vec<Item<Message>> = vec![
        save.entry().into(),
        bold.entry().into(),
        undo.entry().into(),
    ];
    let bar = MenuBar::new(
        "Menus",
        vec![Title::new("&File", entries)],
        app.bar,
        Message::Bar,
    );
    let buttons = row![
        save.button(),
        Tooltip::new(save.icon_button(), save.hint()),
        bold.button(),
    ];
    let tools = toolbar(
        "Tools",
        "More",
        [save.tool(), bold.tool(), undo.worded_tool()],
    );
    Window::new(column![bar, buttons, tools].spacing(40)).into()
}

fn placed(app: App) -> Tested {
    Rig::new(app, places, update, (500.0, 400.0))
}

#[test]
fn all_places_say_the_same() {
    let mut rig = placed(App {
        bold: true,
        ..App::default()
    });
    let all = nodes(&mut rig);
    let named = |name: &str| {
        let nodes = all.iter().filter(|node| node.info.label == name);
        nodes.map(|node| &node.info.state).collect::<Vec<_>>()
    };
    assert_eq!(named("Save").len(), 3, "two buttons and a tool");
    for state in named("Save") {
        assert_eq!(state.keys.as_deref(), Some("Strg+S"));
        assert!(!state.disabled && state.checked.is_none());
    }
    assert_eq!(named("Bold").len(), 2);
    for state in named("Bold") {
        assert_eq!(state.keys.as_deref(), Some("Strg+B"));
        assert_eq!(state.checked, Some(true));
    }
    // What it would do stands in the menu, and the tool keeps its name.
    assert_eq!(named("Undo").len(), 1);

    let file = rig.find("File");
    rig.click(file);
    let save = node(&mut rig, Role::MenuItem, "Save");
    assert_eq!(save.info.description.as_deref(), Some("Strg+S"));
    let bold = nodes(&mut rig);
    let bold = bold
        .iter()
        .rfind(|node| node.info.label == "Bold")
        .expect("the entry");
    assert_eq!(bold.info.state.checked, Some(true));
    node(&mut rig, Role::MenuItem, "Undo delete");
    let at = rig.find("Undo delete");
    rig.click(at);
    says(&mut rig, &["undo"]);
}

#[test]
fn a_disabled_command_is_so_everywhere() {
    let mut rig = placed(App {
        disabled: true,
        ..App::default()
    });
    let all = nodes(&mut rig);
    let saves: Vec<_> = (all.iter().filter(|node| node.info.label == "Save")).collect();
    assert_eq!(saves.len(), 3);
    assert!(saves.iter().all(|node| node.info.state.disabled));
    let file = rig.find("File");
    rig.click(file);
    assert!(node(&mut rig, Role::MenuItem, "Save").info.state.disabled);
    rig.find("Nothing has changed");
}

#[test]
fn a_hint_has_the_words_the_keys_and_the_reason() {
    let app = App::default();
    assert_eq!(save(&app).hint(), "Save (Strg+S)");
    let app = App {
        disabled: true,
        ..app
    };
    assert_eq!(save(&app).hint(), "Save (Strg+S)\nNothing has changed");
    let undo = Command::<()>::new("&Undo", None).says("Undo delete");
    assert_eq!(undo.hint(), "Undo delete");
    assert_eq!(undo.label(), "Undo");
}

#[test]
fn without_a_shortcut_nothing_is_said_of_keys() {
    let app = App::default();
    let plain = Command::new("Plain", Some(Message::Do("plain"))).shortcut(None, shown);
    assert!(plain.chords().is_empty());
    assert_eq!(plain.hint(), "Plain");
    let mut rig = Rig::new(
        app,
        |_: &App| {
            let plain = Command::new("Plain", Some(Message::Do("plain")));
            Window::new(plain.button()).into()
        },
        update,
        (200.0, 100.0),
    );
    assert_eq!(node(&mut rig, Role::Button, "Plain").info.state.keys, None);
}

#[test]
fn a_palette_finds_a_command_and_stops_the_keys() {
    fn palette(app: &App) -> Element<'_, Message> {
        let all = commands(app);
        let palette = app.finder.as_ref().map(|finder| {
            let palette = Palette::new("Commands", finder, Message::Palette);
            Element::from(palette)
        });
        Shortcuts::new(Window::new(over("Page", palette)), &all).into()
    }
    let mut app = App::default();
    app.finder = Some(finder(&app));
    let mut rig = Rig::new(app, palette, update, (500.0, 400.0));
    ctrl(&mut rig, "s");
    says(&mut rig, &[]);

    let mut finder = finder(&rig.app);
    finder.update(crate::palette::Event::Typed("disk".into()));
    let found = finder.update(crate::palette::Event::Take);
    assert_eq!(
        found,
        crate::palette::Outcome::Run(Message::Do("save")),
        "by another word for it"
    );
}

fn finder(app: &App) -> Finder<Message> {
    let save = save(app).group("File").keywords("disk");
    let undo = Command::new("Undo", Some(Message::Do("undo"))).says("Take back");
    Finder::new(vec![undo.palette_entry(), save.palette_entry()])
}

#[test]
fn an_entry_of_a_palette_has_everything_a_command_says() {
    let app = App {
        disabled: true,
        ..App::default()
    };
    let entry = save(&app).group("File").palette_entry();
    let wanted = crate::palette::Entry::new("Save", None)
        .group("File")
        .keys("Strg+S")
        .keywords("Save ")
        .note("Nothing has changed");
    assert_eq!(entry, wanted);
}

#[test]
fn an_entry_stays_the_usual_one() {
    let app = App::default();
    let ours = format!("{:?}", save(&app).entry());
    let usual = float::Entry::new("&Save", Some(Message::Do("save")))
        .icon(Icon::Save)
        .shortcut("Strg+S")
        .reason("Nothing has changed");
    assert_eq!(ours, format!("{usual:?}"));
}

#[cfg(feature = "ribbon")]
#[test]
fn a_ribbon_takes_it_too() {
    use crate::ribbon::{Event as Told, Group, Ribbon, State as Band, Tab, Words};

    #[derive(Debug, Clone)]
    enum Sent {
        Band(Told<u8>),
        Save,
    }
    fn update((band, _): &mut (Band<u8>, bool), sent: Sent) -> Task<Sent> {
        if let Sent::Band(event) = sent {
            band.update(event);
        }
        Task::none()
    }
    fn view((band, disabled): &(Band<u8>, bool)) -> Element<'_, Sent> {
        let save = Command::new("&Save", (!disabled).then_some(Sent::Save))
            .icon(Icon::Save)
            .shortcut(chord("Ctrl+S"), shown)
            .on(true)
            .reason("Nothing has changed");
        let group = Group::new("File").large(save.ribbon("save"));
        let tabs = vec![Tab::new(1, "Home")];
        let words = Words::new("Commands").all_tabs("All tabs");
        Window::new(Ribbon::new(words, band, tabs, vec![group], Sent::Band)).into()
    }
    for disabled in [false, true] {
        let mut rig = Rig::new((Band::new(1), disabled), view, update, (500.0, 200.0));
        let save = nodes(&mut rig);
        let save = save.iter().find(|node| node.info.label == "Save");
        let info = save.map(|node| node.info.clone()).expect("the command");
        assert_eq!(info.state.keys.as_deref(), Some("Strg+S"));
        assert_eq!(info.state.checked, Some(true));
        assert_eq!(info.state.disabled, disabled);
        let told = info.description.expect("a description");
        assert!(told.starts_with("Save (Strg+S)"), "{told}");
        assert_eq!(
            told.matches("Nothing has changed").count(),
            usize::from(disabled)
        );
    }
}
