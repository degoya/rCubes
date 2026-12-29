//! What a ribbon does.

use iced_core::keyboard::key::{Code, Named, Physical};
use iced_core::keyboard::{self, Key, Location, Modifiers};
use iced_core::mouse::{self, Button};
use iced_core::{Event, Length, Point, Theme, touch, window};
use iced_runtime::Task;
use iced_widget::{Space, column, container};
use rcubes_test::{Element, Rig};

mod contents;
mod edges;
mod keys;
mod leading;
mod rows;
mod small;
mod surround;

use super::{Command, Gives, Group, Ribbon, State, Tab, Words};
use crate::access::{self, Node, Role};
use crate::date;
use crate::float::{Entry, Popover};
use crate::focus::{HELD, Marked, Stop, Window};
use crate::icon::Icon;
use crate::input;
use crate::look;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    View,
}

#[derive(Debug, Clone)]
enum Message {
    Ribbon(super::Event<Page>),
    Do(&'static str),
    Typed(String),
    Grid,
    Panel,
}

type Groups = fn() -> Vec<Group<'static, Message>>;

struct App {
    state: State<Page>,
    grid: bool,
    text: String,
    log: Vec<&'static str>,
    look: Option<look::Ribbon>,
    /// Other groups than those of the tabs.
    groups: Option<Groups>,
    /// No tab has a letter.
    bare: bool,
    /// A panel of the program with a field is open.
    panel: bool,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Ribbon(event) => app.state.update(event),
        Message::Do(what) => app.log.push(what),
        Message::Typed(text) => app.text = text,
        Message::Grid => app.grid = !app.grid,
        Message::Panel => app.panel = !app.panel,
    }
    Task::none()
}

fn command(name: &'static str, icon: Icon) -> Command<'static, Message> {
    Command::new(name, name, icon, Some(Message::Do(name)))
}

fn opens(name: &'static str, icon: Icon, entries: [&'static str; 2]) -> Command<'static, Message> {
    Command::new(name, name, icon, None).menu(name, move || {
        let entry = |words| Entry::new(words, Some(Message::Do(words))).into();
        entries.map(entry).into()
    })
}

fn home() -> Vec<Group<'static, Message>> {
    let paste = command("Paste", Icon::Paste)
        .menu("Paste as", || {
            vec![Entry::new("As text", Some(Message::Do("As text"))).into()]
        })
        .letters("V")
        .hint("Paste (Ctrl+V)");
    let clipboard = Group::new("Clipboard")
        .large(paste)
        .quiet([
            command("Cut", Icon::Cut).letters("X"),
            command("Copy", Icon::Copy).letters("C"),
            Command::new("Undo", "Undo", Icon::Undo, None).letters("U"),
        ])
        .launcher(command("Clipboard settings", Icon::Settings).letters("FO"));
    let folder = Group::new("Folder")
        .large(command("New folder", Icon::Folder).letters("N"))
        .large(command("New file", Icon::File))
        .large(command("Search", Icon::Search))
        .stack([
            command("Rename", Icon::Rename).letters("RN"),
            command("Move to another place", Icon::Folder).letters("RM"),
            opens("Sort", Icon::Filter, ["By name", "By date"]).letters("S"),
        ]);
    let gone = Group::new("More").rows([[
        command("First", Icon::Add).alone().gives(Gives::First),
        command("Late", Icon::Delete).alone().gives(Gives::Late),
        command("Print", Icon::Print).alone().letters("P"),
    ]]);
    vec![clipboard, folder, gone]
}

fn words() -> Words {
    Words::new("Commands")
        .all_tabs("All tabs")
        .more("More commands")
        .fold("Hide the commands")
        .unfold("Show the commands")
}

fn view(app: &App) -> Element<'_, Message> {
    let groups = match app.state.tab() {
        _ if app.groups.is_some() => app.groups.map_or_else(Vec::new, |groups| groups()),
        Page::Home => home(),
        Page::View => vec![
            Group::new("Show")
                .stack([
                    Command::new("Grid", "Grid", Icon::File, Some(Message::Grid))
                        .check(app.grid)
                        .letters("G"),
                    command("Names", Icon::Info).on(true),
                ])
                .large(command("New message from template", Icon::Add).menu("Templates", Vec::new))
                .large(command("Print", Icon::Print))
                .rows([[opens("Zoom", Icon::Search, ["100 %", "200 %"]).field(90.0, "100 %")]]),
        ],
    };
    let words = words();
    let tabs = vec![
        Tab::new(Page::Home, "Home").letters(if app.bare { "" } else { "H" }),
        Tab::new(Page::View, "View").letters(if app.bare { "" } else { "W" }),
    ];
    let file = opens("File", Icon::File, ["Open", "Close"]);
    let file = file.letters(if app.bare { "" } else { "F" });
    let mut ribbon = Ribbon::new(words, &app.state, tabs, groups, Message::Ribbon).first(file);
    if let Some(look) = &app.look {
        ribbon = ribbon.look(look.clone());
    }
    let field = input::field("Name", &app.text)
        .id("name")
        .on_input(Message::Typed);
    // no-keyboard: the stop goes round it
    let below = iced_widget::button("Below").on_press(Message::Do("Below"));
    let below = Stop::button(below, "Below", Some(Message::Do("Below")));
    let beyond = Marked::parse("Be&yond");
    let beyond = input::button(beyond, Some(Message::Do("Beyond")));
    let panel = app.panel.then(|| {
        let field = input::field("Inside", &app.text).on_input(Message::Typed);
        container(field).width(200).into()
    });
    let panel = Popover::new(Space::new().height(1), "Panel", panel, Message::Panel);
    let all = column![
        ribbon,
        panel,
        field,
        below,
        beyond,
        Space::new().height(Length::Fill)
    ]
    .spacing(20);
    Window::new(container(all).padding(10)).into()
}

type Tested = Rig<App, Message>;

fn rig(width: f32) -> Tested {
    rcubes_test::load_font(crate::icon::FONT);
    let app = App {
        state: State::new(Page::Home),
        grid: false,
        text: String::new(),
        log: Vec::new(),
        look: None,
        groups: None,
        bare: false,
        panel: false,
    };
    Rig::new(app, view, update, (width, 500.0))
}

fn nodes(rig: &mut Tested) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn named(rig: &mut Tested, label: &str) -> Option<Node> {
    let mut nodes = nodes(rig).into_iter();
    nodes.find(|node| node.info.label == label && node.info.role != Role::Menu)
}

fn node(rig: &mut Tested, label: &str) -> Node {
    named(rig, label).unwrap_or_else(|| panic!("no {label}: {:?}", nodes(rig)))
}

fn focused(rig: &mut Tested) -> String {
    let nodes = nodes(rig).into_iter();
    let mut focused = nodes.filter(|node| node.focused);
    focused
        .next()
        .map_or_else(String::new, |node| node.info.label)
}

fn click(rig: &mut Tested, label: &str) {
    let at = node(rig, label).bounds.center();
    rig.click(at);
}

fn log(rig: &mut Tested) -> Vec<&'static str> {
    std::mem::take(&mut rig.app.log)
}

fn alt(rig: &mut Tested) {
    rig.press(Key::Named(Named::Alt), Modifiers::ALT);
}

#[test]
fn a_click_runs_a_command_and_not_one_that_is_disabled() {
    let mut rig = rig(1200.0);
    for name in ["Cut", "New folder", "Print", "Clipboard settings", "Paste"] {
        click(&mut rig, name);
        assert_eq!(log(&mut rig), [name]);
    }
    let undo = node(&mut rig, "Undo");
    assert!(undo.info.state.disabled);
    rig.click(undo.bounds.center());
    assert!(log(&mut rig).is_empty());
}

#[test]
fn a_split_command_has_a_part_that_acts_and_one_with_its_menu() {
    let mut rig = rig(1200.0);
    let arrow = node(&mut rig, "Paste as");
    assert_eq!(arrow.info.state.expanded, Some(false));
    rig.click(arrow.bounds.center());
    assert!(rig.app.state.is_open());
    assert!(log(&mut rig).is_empty());
    assert_eq!(node(&mut rig, "Paste as").info.state.expanded, Some(true));
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["As text"]);
    assert!(!rig.app.state.is_open(), "the choice closes it");
}

#[test]
fn a_menu_closes_with_escape_and_the_focus_is_back_at_its_command() {
    let mut rig = rig(1200.0);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Paste");
    for _ in 0..10 {
        rig.named(Named::ArrowRight);
    }
    assert_eq!(focused(&mut rig), "Sort");
    rig.named(Named::Enter);
    assert!(rig.app.state.is_open());
    rig.named(Named::Escape);
    assert!(!rig.app.state.is_open());
    assert_eq!(focused(&mut rig), "Sort");
}

#[test]
fn all_commands_are_one_stop_for_tab() {
    let mut rig = rig(1200.0);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "File");
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Home");
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Paste");
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig), "Paste as");
    rig.named(Named::ArrowRight);
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["Cut"]);
    // Out of its middle, too.
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Name");
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    assert_eq!(focused(&mut rig), "Paste", "in at its first command");
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    assert_eq!(focused(&mut rig), "Home");
}

#[test]
fn a_tab_brings_its_groups() {
    let mut rig = rig(1200.0);
    click(&mut rig, "View");
    assert_eq!(*rig.app.state.tab(), Page::View);
    assert!(named(&mut rig, "Cut").is_none());
    let grid = node(&mut rig, "Grid");
    assert_eq!(grid.info.role, Role::Checkbox);
    assert_eq!(grid.info.state.checked, Some(false));
    rig.click(grid.bounds.center());
    assert_eq!(node(&mut rig, "Grid").info.state.checked, Some(true));
    assert_eq!(node(&mut rig, "Names").info.state.checked, Some(true));
    let zoom = node(&mut rig, "Zoom");
    assert_eq!(zoom.info.state.value.as_deref(), Some("100 %"));
    assert_eq!(zoom.info.state.expanded, Some(false));
    rig.click(zoom.bounds.center());
    assert_eq!(node(&mut rig, "Zoom").info.state.expanded, Some(true));
}

#[test]
fn a_command_that_gets_small_keeps_the_focus() {
    let mut rig = rig(1200.0);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    for _ in 0..4 {
        rig.named(Named::ArrowRight);
    }
    assert_eq!(focused(&mut rig), "Clipboard settings");
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig), "New folder");
    let large = node(&mut rig, "New folder").bounds.height;
    let mut width = 1200.0;
    while node(&mut rig, "New folder").bounds.height >= large {
        width -= 10.0;
        rig.resize((width, 500.0));
    }
    assert_eq!(focused(&mut rig), "New folder");
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["New folder"]);
}

#[test]
fn what_has_no_room_is_in_the_list() {
    let mut rig = rig(300.0);
    assert!(named(&mut rig, "Rename").is_none());
    click(&mut rig, "More commands");
    let names = ["New folder", "Rename", "Sort", "Late", "Print"];
    for name in names {
        assert!(named(&mut rig, name).is_some(), "{name}");
    }
    click(&mut rig, "Rename");
    assert_eq!(log(&mut rig), ["Rename"]);
    assert!(!rig.app.state.is_open(), "a command closes the list");
    // A menu in the list leaves it open until something is chosen.
    click(&mut rig, "More commands");
    click(&mut rig, "Sort");
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["By date"]);
    assert!(!rig.app.state.is_open());
}

#[test]
fn the_list_is_walked_with_the_arrows_and_closed_with_escape() {
    let mut rig = rig(300.0);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    while focused(&mut rig) != "More commands" {
        rig.named(Named::ArrowRight);
    }
    rig.named(Named::Enter);
    let first = focused(&mut rig);
    rig.named(Named::ArrowDown);
    assert_ne!(focused(&mut rig), first);
    rig.named(Named::Escape);
    assert!(!rig.app.state.is_open());
    assert_eq!(focused(&mut rig), "More commands");
}

#[test]
fn a_shortcut_opens_a_menu_wherever_its_command_is() {
    for width in [1200.0, 300.0] {
        let mut rig = rig(width);
        rig.app.state.fold(true);
        rig.app.state.open("Sort");
        rig.frame();
        rig.named(Named::Enter);
        assert_eq!(log(&mut rig), ["By name"], "{width}");
        assert!(!rig.app.state.is_folded());
    }
}

#[test]
fn it_folds_to_its_tabs_and_a_tab_unfolds_it() {
    let mut rig = rig(1200.0);
    click(&mut rig, "Hide the commands");
    assert!(rig.app.state.is_folded());
    assert!(named(&mut rig, "Cut").is_none());
    let below = node(&mut rig, "Below").bounds.y;
    click(&mut rig, "Show the commands");
    assert!(node(&mut rig, "Below").bounds.y > below + 50.0);
    click(&mut rig, "Hide the commands");
    click(&mut rig, "View");
    assert!(!rig.app.state.is_folded());
    assert!(named(&mut rig, "Grid").is_some());
    // Also the tab that is chosen already.
    click(&mut rig, "Hide the commands");
    click(&mut rig, "View");
    assert!(!rig.app.state.is_folded());
}

#[test]
fn letters_after_alt_lead_to_a_command() {
    let mut rig = rig(1200.0);
    alt(&mut rig);
    assert!(rig.app.state.is_open());
    rig.write("h");
    rig.write("r");
    assert!(log(&mut rig).is_empty(), "two begin with it");
    rig.write("m");
    assert_eq!(log(&mut rig), ["Move to another place"]);
    assert!(!rig.app.state.is_open());
    // Alt with the letter of a tab goes straight to its commands.
    rig.press(Key::Character("w".into()), HELD);
    assert_eq!(*rig.app.state.tab(), Page::View);
    rig.write("g");
    assert!(rig.app.grid);
    // One without room is reached all the same.
    rig.resize((300.0, 500.0));
    rig.named(Named::F10);
    rig.write("hp");
    assert_eq!(log(&mut rig), ["Print"]);
}

#[test]
fn letters_open_menus_and_do_nothing_for_what_is_disabled() {
    let mut rig = rig(1200.0);
    alt(&mut rig);
    rig.write("hs");
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["By name"]);
    alt(&mut rig);
    rig.write("f");
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["Open"]);
    alt(&mut rig);
    rig.write("hu");
    assert!(log(&mut rig).is_empty());
    assert!(!rig.app.state.is_open());
}

#[test]
fn escape_goes_back_and_a_click_ends_the_letters() {
    let mut rig = rig(1200.0);
    alt(&mut rig);
    rig.write("hr");
    rig.named(Named::Escape);
    rig.write("rn");
    assert_eq!(log(&mut rig), ["Rename"]);
    alt(&mut rig);
    rig.write("h");
    rig.named(Named::Escape);
    rig.write("w");
    assert_eq!(*rig.app.state.tab(), Page::View);
    rig.named(Named::Escape);
    rig.named(Named::Escape);
    assert!(!rig.app.state.is_open());
    alt(&mut rig);
    alt(&mut rig);
    assert!(!rig.app.state.is_open(), "Alt once more ends them, too");
    alt(&mut rig);
    click(&mut rig, "Below");
    assert_eq!(log(&mut rig), ["Below"], "the click is not lost");
    assert!(!rig.app.state.is_open());
}

#[test]
fn a_field_does_not_write_the_letters() {
    let mut rig = rig(1200.0);
    let at = node(&mut rig, "Name").bounds;
    rig.click(Point::new(at.x + 20.0, at.y + at.height - 10.0));
    rig.write("ab");
    assert_eq!(rig.app.text, "ab");
    alt(&mut rig);
    rig.write("hx");
    assert_eq!(log(&mut rig), ["Cut"]);
    assert_eq!(rig.app.text, "ab");
    rig.write("c");
    assert_eq!(rig.app.text, "abc", "it still has the keyboard");
}

#[test]
fn alt_with_something_else_shows_no_letters() {
    let mut rig = rig(1200.0);
    let down = |key: Named, modifiers| {
        let physical = iced_core::keyboard::key::Physical::Unidentified(
            iced_core::keyboard::key::NativeCode::Unidentified,
        );
        let key = Key::Named(key);
        let location = iced_core::keyboard::Location::Standard;
        [
            Event::Keyboard(iced_core::keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key.clone(),
                physical_key: physical,
                location,
                modifiers,
                text: None,
                repeat: false,
            }),
            Event::Keyboard(iced_core::keyboard::Event::KeyReleased {
                key: key.clone(),
                modified_key: key,
                physical_key: physical,
                location,
                modifiers,
            }),
        ]
    };
    let [press, release] = down(Named::Alt, Modifiers::ALT);
    let [f4, _] = down(Named::F4, Modifiers::ALT);
    let click = Event::Mouse(mouse::Event::ButtonPressed(Button::Left));
    let away = Event::Window(window::Event::Unfocused);
    for between in [f4, click, away] {
        rig.send(press.clone());
        rig.send(between.clone());
        rig.send(release.clone());
        assert!(!rig.app.state.is_open(), "{between:?}");
    }
    let [press, _] = down(Named::Alt, Modifiers::ALT | Modifiers::CTRL);
    rig.send(press);
    rig.send(release);
    assert!(!rig.app.state.is_open(), "AltGr is Ctrl and Alt");
    // The letter of a label goes to the window before the ribbon hears of it. Alt may come up first.
    let [press, release] = down(Named::Alt, Modifiers::ALT);
    rig.send(press);
    let letter = Key::Character("y".into());
    let mut pressed = down(Named::F4, HELD)[0].clone();
    if let Event::Keyboard(iced_core::keyboard::Event::KeyPressed { key, .. }) = &mut pressed {
        *key = letter;
    }
    rig.send(pressed);
    assert_eq!(log(&mut rig), ["Beyond"]);
    rig.send(release);
    assert!(!rig.app.state.is_open(), "Alt had a letter");
    rig.press(Key::Character("q".into()), HELD);
    assert!(!rig.app.state.is_open(), "no tab has it");
}

#[test]
fn one_finger_runs_a_command_and_a_second_changes_nothing() {
    let mut rig = rig(1200.0);
    let (cut, copy) = (node(&mut rig, "Cut").bounds, node(&mut rig, "Copy").bounds);
    let finger = |id, at: Point, down| {
        let (id, position) = (touch::Finger(id), at);
        Event::Touch(if down {
            touch::Event::FingerPressed { id, position }
        } else {
            touch::Event::FingerLifted { id, position }
        })
    };
    rig.send(finger(1, cut.center(), true));
    rig.send(finger(1, cut.center(), false));
    assert_eq!(log(&mut rig), ["Cut"]);
    rig.send(finger(1, cut.center(), true));
    rig.send(finger(2, copy.center(), true));
    rig.send(finger(2, copy.center(), false));
    assert!(log(&mut rig).is_empty());
    rig.send(finger(1, cut.center(), false));
    assert_eq!(log(&mut rig), ["Cut"]);
}

#[test]
fn a_reader_hears_what_belongs_together() {
    let mut rig = rig(1200.0);
    let nodes = nodes(&mut rig);
    let at = |label: &str, role| {
        let mut nodes = nodes.iter();
        let found = nodes.position(|node| node.info.label == label && node.info.role == role);
        found.unwrap_or_else(|| panic!("no {label}"))
    };
    let (clipboard, folder) = (at("Clipboard", Role::Heading), at("Folder", Role::Heading));
    assert!(clipboard < at("Paste", Role::Button));
    assert!(at("Clipboard settings", Role::Button) < folder);
    assert!(folder < at("Rename", Role::Button));
    let paste = &nodes[at("Paste", Role::Button)];
    assert_eq!(paste.info.description.as_deref(), Some("Paste (Ctrl+V)"));
}

/// In every width everything stands inside, apart from the others, and large enough for a finger.
#[test]
fn nothing_is_too_small_or_outside() {
    let mut rig = rig(1200.0);
    for page in [Page::Home, Page::View] {
        rig.app.state.choose(page);
        for width in (240..=1200).step_by(7) {
            rig.resize((width as f32, 500.0));
            let mut places = Vec::new();
            for node in nodes(&mut rig) {
                if !matches!(node.info.role, Role::Button | Role::Checkbox | Role::Tab) {
                    continue;
                }
                let (label, at) = (&node.info.label, node.bounds);
                assert!(
                    at.width >= 24.0 && at.height >= 24.0,
                    "{width} {label} {at:?}"
                );
                assert!(at.x + at.width <= width as f32, "{width} {label} {at:?}");
                for (other, place) in &places {
                    let both = at.intersection(place);
                    let apart = both.is_none_or(|both| both.width < 0.1 || both.height < 0.1);
                    assert!(apart, "{width} {label} {other}");
                }
                places.push((label.clone(), at));
            }
        }
    }
}

#[test]
fn every_word_can_be_read() {
    let mut rig = rig(1200.0);
    let theme = Theme::Light;
    let windows = [
        (1920.0, 1080.0),
        (1280.0, 800.0),
        (800.0, 900.0),
        (520.0, 900.0),
    ];
    assert_eq!(rig.misfits_in(&theme, &windows), Vec::<String>::new());
    rig.app.state.choose(Page::View);
    assert_eq!(rig.misfits_in(&theme, &windows), Vec::<String>::new());
    rig.app.state.choose(Page::Home);
    rig.resize((300.0, 500.0));
    click(&mut rig, "More commands");
    assert_eq!(rig.misfits(&theme), Vec::<String>::new());
}

#[test]
fn it_rests() {
    let mut rig = rig(700.0);
    let at = node(&mut rig, "Paste").bounds.center();
    rig.point(at);
    assert_eq!(rig.restless(), None);
    alt(&mut rig);
    assert_eq!(rig.restless(), None);
}

#[test]
fn without_a_group_and_without_a_width_it_stands() {
    let look = |state: &State<Page>| -> Element<'static, Message> {
        let words = words();
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let ribbon = Ribbon::new(words, state, tabs, Vec::new(), Message::Ribbon);
        ribbon.into()
    };
    let ask = |state: &mut State<Page>, message| {
        if let Message::Ribbon(event) = message {
            state.update(event);
        }
        Task::none()
    };
    let mut rig = Rig::new(State::new(Page::Home), look, ask, (100.0, 200.0));
    rig.resize((0.0, 0.0));
    rig.resize((3000.0, 200.0));
}

/// A program that leads the keyboard itself has no window of the library round it.
#[test]
fn it_works_without_a_window_of_the_library() {
    let show = |state: &State<Page>| -> Element<'static, super::Event<Page>> {
        let large = |name| Command::new(name, "Some long words", Icon::Add, None).letters("A");
        let groups = ["One", "Two"].map(|name| Group::new(name).large(large(name)));
        let words = words();
        let tabs = vec![Tab::new(Page::Home, "Home").letters("H")];
        Ribbon::new(words, state, tabs, groups.into(), |event| event).into()
    };
    let ask = |state: &mut State<Page>, event| {
        state.update(event);
        Task::none()
    };
    for way in 0..2 {
        let mut rig = Rig::new(State::new(Page::Home), show, ask, (170.0, 300.0));
        if way == 0 {
            let nodes = rig.result(access::tree()).unwrap_or_default();
            let more = nodes.iter().find(|node| node.info.label == "More commands");
            rig.click(more.expect("a list").bounds.center());
        } else {
            rig.named(Named::F10);
            rig.write("h");
        }
        assert!(rig.app.is_open(), "{way} {:?}", rig.app);
    }
}

/// A key as a keyboard sends it: what it writes and where it lies.
fn key(key: Key, place: Code, modifiers: Modifiers, writes: Option<&str>) -> [Event; 2] {
    let (physical_key, location) = (Physical::Code(place), Location::Standard);
    let modified_key = key.clone();
    [
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: modified_key.clone(),
            physical_key,
            location,
            modifiers,
            text: writes.map(Into::into),
            repeat: false,
        }),
        Event::Keyboard(keyboard::Event::KeyReleased {
            key,
            modified_key,
            physical_key,
            location,
            modifiers,
        }),
    ]
}

fn write(rig: &mut Tested, what: &str, place: Code) {
    let letter = Key::Character(what.into());
    for event in key(letter, place, Modifiers::empty(), Some(what)) {
        rig.send(event);
    }
}

/// Puts the keyboard into the field below the ribbon.
fn into_field(rig: &mut Tested) {
    let at = node(rig, "Name").bounds;
    rig.click(Point::new(at.x + 20.0, at.y + at.height - 10.0));
}

#[test]
fn without_letters_alt_and_f10_are_left_alone() {
    let mut rig = rig(1200.0);
    rig.app.bare = true;
    into_field(&mut rig);
    rig.named(Named::F10);
    rig.write("a");
    alt(&mut rig);
    rig.write("b");
    assert_eq!(rig.app.text, "ab");
    assert!(!rig.app.state.is_open());
    // The tabs have letters, the commands of the chosen one have none.
    rig.app.bare = false;
    rig.app.groups = Some(|| vec![Group::new("One").large(command("Cut", Icon::Cut))]);
    rig.named(Named::F10);
    rig.write("h");
    assert!(!rig.app.state.is_open());
    rig.write("c");
    assert_eq!(rig.app.text, "abc");
}

#[test]
fn no_key_writes_while_the_letters_show() {
    let mut rig = rig(1200.0);
    rig.app.groups = Some(|| {
        let one = command("Cut", Icon::Cut).letters("1");
        vec![Group::new("One").large(one)]
    });
    into_field(&mut rig);
    rig.named(Named::F10);
    write(&mut rig, "-", Code::Minus);
    rig.write("h");
    write(&mut rig, ".", Code::Period);
    rig.named(Named::Space);
    assert!(log(&mut rig).is_empty());
    assert_eq!(rig.app.text, "");
    // The key of the 1 on a French keyboard.
    write(&mut rig, "&", Code::Digit1);
    assert_eq!(log(&mut rig), vec!["Cut"]);
    assert_eq!(rig.app.text, "");
    write(&mut rig, "&", Code::Digit1);
    assert_eq!(rig.app.text, "&");
}

#[test]
fn a_panel_of_the_program_keeps_its_keys() {
    let mut rig = rig(1200.0);
    rig.app.panel = true;
    rig.frame();
    let at = node(&mut rig, "Inside").bounds;
    rig.click(Point::new(at.x + 20.0, at.y + at.height - 10.0));
    // Option writes on a Mac, and Alt does on some keyboards.
    let [down, up] = key(Key::Named(Named::Alt), Code::AltLeft, Modifiers::ALT, None);
    rig.send(down);
    let at_sign = Key::Character("@".into());
    for event in key(at_sign, Code::KeyL, Modifiers::ALT, Some("@")) {
        rig.send(event);
    }
    rig.send(up);
    assert!(!rig.app.state.is_open(), "Alt had a letter");
    rig.named(Named::F10);
    alt(&mut rig);
    assert!(!rig.app.state.is_open(), "the panel lies above");
    rig.named(Named::Escape);
    assert!(!rig.app.panel);
    rig.named(Named::F10);
    assert!(rig.app.state.is_open());
}

#[test]
fn nothing_is_open_that_does_not_show() {
    let sort = || vec![Group::new("One").stack([opens("Sort", Icon::Filter, ["A", "B"])])];
    let mut rig = rig(1200.0);
    rig.app.state.open("nothing");
    rig.frame();
    assert!(!rig.app.state.is_open(), "nobody has this name");
    rig.app.groups = Some(sort);
    rig.app.state.open("Sort");
    rig.frame();
    assert!(rig.app.state.is_open());
    rig.app.groups = Some(Vec::new);
    rig.frame();
    assert!(!rig.app.state.is_open(), "its command is gone");
    rig.app.groups = Some(sort);
    rig.frame();
    assert!(!rig.app.state.is_open(), "it does not come back by itself");
    rig.app.groups = Some(|| {
        let sort = opens("Sort", Icon::Filter, ["A", "B"]).enabled(false);
        vec![Group::new("One").stack([sort])]
    });
    rig.app.state.open("Sort");
    rig.frame();
    assert!(!rig.app.state.is_open(), "it is disabled");
    rig.app.groups = None;
    rig.resize((300.0, 500.0));
    click(&mut rig, "More commands");
    assert!(rig.app.state.is_open());
    rig.resize((1200.0, 500.0));
    assert!(!rig.app.state.is_open(), "everything has room");
}

#[test]
fn the_focus_goes_to_the_button_behind_which_its_command_is() {
    let mut rig = rig(1200.0);
    for _ in 0..3 {
        rig.named(Named::Tab);
    }
    while focused(&mut rig) != "Hide the commands" {
        rig.named(Named::ArrowRight);
    }
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "Show the commands");
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "Hide the commands");
    while focused(&mut rig) != "Print" {
        rig.named(Named::ArrowLeft);
    }
    rig.resize((300.0, 500.0));
    assert_eq!(focused(&mut rig), "More commands");
}

#[test]
fn the_list_shows_the_value_of_a_field() {
    let mut rig = rig(1200.0);
    rig.app.groups = Some(|| {
        let font = opens("Font", Icon::Rename, ["Liberation", "Fira"]).field(136.0, "Liberation");
        vec![
            Group::new("One").large(command("Some more words", Icon::Add)),
            Group::new("Two").rows([[font]]),
        ]
    });
    rig.resize((230.0, 500.0));
    click(&mut rig, "More commands");
    let texts: Vec<_> = rig.texts().into_iter().map(|(text, _)| text).collect();
    assert!(texts.iter().any(|text| text == "Font"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "Liberation"), "{texts:?}");
    assert_eq!(rig.misfits(&Theme::Light), Vec::<String>::new());
}

#[test]
fn a_field_of_no_width_and_a_finger_that_never_ends() {
    let mut rig = rig(1200.0);
    let cut = node(&mut rig, "Cut").bounds.center();
    let down = |id| {
        let (id, position) = (touch::Finger(id), cut);
        Event::Touch(touch::Event::FingerPressed { id, position })
    };
    rig.send(down(1));
    rig.send(Event::Window(window::Event::Unfocused));
    rig.send(down(2));
    let (id, position) = (touch::Finger(2), cut);
    rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(log(&mut rig), ["Cut"]);
    rig.app.groups = Some(|| {
        let field = |name, width| opens(name, Icon::Add, ["A", "B"]).field(width, "A");
        let all = [("a", f32::NAN), ("b", f32::INFINITY), ("c", -5.0)];
        vec![Group::new("One").rows([all.map(|(name, width)| field(name, width))])]
    });
    rig.frame();
    rig.picture(&Theme::Light, 1.0);
}

/// Only a menu opens where one press cannot do two things, in the band as in the list.
#[test]
fn what_stands_beside_the_groups_is_named_and_whole() {
    let mut rig = rig(1200.0);
    rig.app.groups = Some(|| {
        let launcher = command("Dialog", Icon::Settings)
            .menu("Dialogs", Vec::new)
            .hint("All there is")
            .on(true);
        vec![
            Group::new("One").large(command("Some more words", Icon::Add)),
            Group::new("Two")
                .large(command("Cut", Icon::Cut))
                .launcher(launcher),
        ]
    });
    for width in [1200.0, 200.0] {
        rig.resize((width, 500.0));
        if width < 300.0 {
            click(&mut rig, "More commands");
        }
        assert!(
            named(&mut rig, "Dialogs").is_none(),
            "{width}: no second part"
        );
        let info = node(&mut rig, "Dialog").info;
        assert_eq!(info.description.as_deref(), Some("All there is"), "{width}");
        assert_eq!(info.state.checked, Some(true), "{width}");
        assert_eq!(info.state.expanded, Some(false), "{width}");
    }
}

fn own_look() -> look::Ribbon {
    look::Ribbon::new(
        |_, _| iced_widget::button::Style::default(),
        |_, _| iced_widget::button::Style::default(),
        look::RibbonStyle::of,
    )
}

#[test]
fn a_look_takes_alt_only_when_it_says_so() {
    for (look, takes) in [(own_look(), false), (own_look().takes_alt(), true)] {
        let mut rig = rig(1200.0);
        rig.app.look = Some(look);
        rig.press(Key::Character("q".into()), HELD);
        assert_eq!(rig.app.state.is_open(), takes);
    }
}

#[test]
fn the_letters_of_a_disabled_command_may_send_its_message() {
    for (look, does) in [
        (own_look(), &[][..]),
        (own_look().letters_always(), &["Cut"]),
    ] {
        let mut rig = rig(1200.0);
        rig.app.look = Some(look);
        rig.app.groups = Some(|| {
            let cut = command("Cut", Icon::Cut).enabled(false).letters("X");
            vec![Group::new("One").large(cut)]
        });
        rig.named(Named::F10);
        rig.write("hx");
        assert_eq!(log(&mut rig), does);
        assert!(!rig.app.state.is_open());
        click(&mut rig, "Cut");
        assert!(log(&mut rig).is_empty(), "a click never does");
    }
}

/// The band stands still when a command gets its message or loses it.
#[test]
fn a_split_command_keeps_its_width_and_its_parts() {
    fn group(large: bool, message: Option<Message>) -> Vec<Group<'static, Message>> {
        let one = Command::new("Follow up", "Follow up this message", Icon::Show, message);
        let one = one.split().menu("When", || {
            vec![Entry::new("Today", Some(Message::Do("Today"))).into()]
        });
        let group = Group::new("One");
        vec![if large {
            group.large(one)
        } else {
            group.stack([one])
        }]
    }
    let ways: [[Groups; 2]; 2] = [
        [
            || group(false, None),
            || group(false, Some(Message::Do("Follow up"))),
        ],
        [
            || group(true, None),
            || group(true, Some(Message::Do("Follow up"))),
        ],
    ];
    for [without, with] in ways {
        let mut rig = rig(1200.0);
        rig.app.groups = Some(with);
        rig.frame();
        let places = ["Follow up this message", "When"].map(|name| node(&mut rig, name).bounds);
        rig.app.groups = Some(without);
        rig.frame();
        let now = ["Follow up this message", "When"].map(|name| node(&mut rig, name).bounds);
        assert_eq!(places, now);
        assert!(node(&mut rig, "Follow up this message").info.state.disabled);
        click(&mut rig, "When");
        rig.named(Named::ArrowDown);
        rig.named(Named::Enter);
        assert_eq!(log(&mut rig), ["Today"]);
    }
}

#[test]
fn an_entry_may_leave_the_menu_open() {
    let mut rig = rig(1200.0);
    rig.app.groups = Some(|| {
        let days = Command::new("Days", "Days", Icon::Show, None).menu("Days", || {
            let day = |day| Entry::new(day, Some(Message::Do(day))).checked(true);
            vec![day("Monday").stays().into(), day("All").into()]
        });
        vec![Group::new("One").stack([days])]
    });
    click(&mut rig, "Days");
    rig.named(Named::ArrowDown);
    for _ in 0..2 {
        rig.named(Named::Enter);
        assert_eq!(log(&mut rig), ["Monday"]);
        assert!(rig.app.state.is_open());
    }
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["All"]);
    assert!(!rig.app.state.is_open());
}

#[test]
fn a_plain_field_shows_its_value_and_nothing_else() {
    let mut rig = rig(1200.0);
    rig.app.groups = Some(|| {
        let font = opens("Font", Icon::Rename, ["Liberation", "Fira"]);
        vec![Group::new("One").rows([[font.plain_field(136.0, "")]])]
    });
    rig.frame();
    assert!(rig.texts().iter().all(|(text, _)| text != "Font"));
    let info = node(&mut rig, "Font").info;
    assert_eq!(info.state.value.as_deref(), Some(""));
}

/// A page of a program that has a layer of its own above everything, with a window round it or not.
struct Layered {
    state: State<Page>,
    window: bool,
    above: bool,
    log: Vec<&'static str>,
}

#[test]
fn below_a_layer_of_the_program_no_letters_show() {
    let view = |app: &Layered| -> Element<'static, Message> {
        let cut = command("Cut", Icon::Cut).letters("X");
        let groups = vec![Group::new("One").large(cut)];
        let tabs = vec![Tab::new(Page::Home, "Home").letters("H")];
        let ribbon = Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon);
        let ribbon = ribbon.covered(app.above);
        let above = app.above.then(|| {
            let layer = container(Space::new()).width(Length::Fill);
            iced_widget::opaque(layer.height(Length::Fill))
        });
        let all = iced_widget::stack![ribbon].push(above);
        if app.window {
            Window::new(all).into()
        } else {
            all.into()
        }
    };
    let update = |app: &mut Layered, message| {
        match message {
            Message::Ribbon(event) => app.state.update(event),
            Message::Do(what) => app.log.push(what),
            _ => {}
        }
        Task::none()
    };
    for window in [false, true] {
        let app = Layered {
            state: State::new(Page::Home),
            window,
            above: true,
            log: Vec::new(),
        };
        let mut rig = Rig::new(app, view, update, (400.0, 300.0));
        rig.named(Named::F10);
        rig.write("hx");
        rig.press(Key::Named(Named::Alt), Modifiers::ALT);
        rig.write("hx");
        assert!(rig.app.log.is_empty() && !rig.app.state.is_open());
        rig.app.above = false;
        rig.named(Named::F10);
        assert!(rig.app.state.is_open(), "it lies on top again");
        rig.app.above = true;
        rig.frame();
        assert!(!rig.app.state.is_open(), "the layer came above the letters");
        rig.app.above = false;
        rig.named(Named::F10);
        rig.write("hx");
        assert_eq!(rig.app.log, ["Cut"]);
    }
}

#[test]
fn only_what_is_gone_is_closed() {
    let mut rig = rig(300.0);
    click(&mut rig, "More commands");
    click(&mut rig, "Sort");
    rig.app.groups = Some(|| {
        let mut groups = home();
        groups[1] = Group::new("Folder").large(command("New folder", Icon::Folder));
        groups
    });
    rig.frame();
    let list = |rig: &mut Tested| node(rig, "More commands").info.state.expanded;
    assert_eq!(list(&mut rig), Some(true), "only the menu is gone");
    rig.named(Named::Escape);
    assert!(!rig.app.state.is_open());
    // Something else opens before the program hears of it.
    rig.app.groups = None;
    rig.app.state.open("nothing");
    let now = iced_core::time::Instant::now();
    let messages = rig.ask(Event::Window(window::Event::RedrawRequested(now)));
    assert_eq!(messages.len(), 1);
    rig.app.state.open("Sort");
    rig.carry_out(messages);
    rig.frame();
    assert!(rig.app.state.is_open());
}

#[test]
fn each_thing_that_cannot_show_is_told() {
    let view = |(state, _): &(State<Page>, usize)| -> Element<'static, super::Event<Page>> {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        Ribbon::new(words(), state, tabs, Vec::new(), |event| event).into()
    };
    let update = |(state, told): &mut (State<Page>, usize), event| {
        state.update(event);
        *told += 1;
        if *told == 1 {
            state.open("another");
        }
        Task::none()
    };
    let mut state = State::new(Page::Home);
    state.open("nothing");
    let mut rig = Rig::new((state, 0), view, update, (400.0, 300.0));
    rig.frame();
    assert_eq!((rig.app.0.is_open(), rig.app.1), (false, 2));
    // A program that opens the same thing again and again does not hear of it for ever.
    let stubborn = |(state, told): &mut (State<Page>, usize), event| {
        state.update(event);
        *told += 1;
        state.open("nothing");
        Task::none()
    };
    let mut state = State::new(Page::Home);
    state.open("nothing");
    let mut rig = Rig::new((state, 0), view, stubborn, (400.0, 300.0));
    rig.frame();
    rig.frame();
    assert_eq!(rig.app.1, 1);
}

#[test]
fn the_focus_is_not_taken_from_a_field() {
    let mut rig = rig(1200.0);
    for _ in 0..3 {
        rig.named(Named::Tab);
    }
    while focused(&mut rig) != "Print" {
        rig.named(Named::ArrowRight);
    }
    let id = iced_core::widget::Id::new("name");
    rig.operate(&mut iced_core::widget::operation::focusable::focus::<()>(
        id,
    ));
    rig.resize((300.0, 500.0));
    let nodes = nodes(&mut rig).into_iter().filter(|node| node.focused);
    let names: Vec<_> = nodes.map(|node| node.info.label).collect();
    assert_eq!(names, ["Name"]);
}

#[test]
fn a_field_may_open_when_the_button_goes_down() {
    let mut rig = rig(1200.0);
    rig.app.look = Some(own_look().fields_on_press());
    rig.app.groups = Some(|| {
        let show = opens("Show as", Icon::Show, ["Free", "Busy"]).field(130.0, "Busy");
        let font = opens("Font", Icon::Show, ["Fira", "Fira Mono"]).plain_field(130.0, "Fira");
        vec![Group::new("One").rows([[show, font]])]
    });
    rig.frame();
    let at = node(&mut rig, "Show as").bounds;
    assert_eq!(at.height, 24.0);
    // Also on its edge, beside what is drawn.
    for y in [at.y + 0.5, at.center_y(), at.y + 23.5] {
        rig.hold(Point::new(at.center_x(), y), Button::Left);
        assert!(rig.app.state.is_open(), "{y}");
        rig.let_go(Button::Left);
        assert!(rig.app.state.is_open(), "{y}: letting go changes nothing");
        rig.named(Named::Escape);
        assert!(!rig.app.state.is_open());
    }
    rig.hold(at.center(), Button::Left);
    rig.let_go(Button::Left);
    rig.hold(at.center(), Button::Left);
    rig.let_go(Button::Left);
    assert!(!rig.app.state.is_open(), "once more closes it");
    let info = node(&mut rig, "Show as").info;
    assert_eq!(info.state.value.as_deref(), Some("Busy"));
    let font = node(&mut rig, "Font").bounds.center();
    rig.hold(font, Button::Left);
    assert!(!rig.app.state.is_open(), "a plain one is a button");
    rig.let_go(Button::Left);
    assert!(rig.app.state.is_open());
}

/// The month of a date has all keys, but is no area of the window.
#[test]
fn below_an_open_month_no_letters_show() {
    let view = |app: &(State<Page>, Vec<&'static str>)| -> Element<'static, Message> {
        let cut = command("Cut", Icon::Cut).letters("X");
        let tabs = vec![Tab::new(Page::Home, "Home").letters("H")];
        let groups = vec![Group::new("One").large(cut)];
        let ribbon = Ribbon::new(words(), &app.0, tabs, groups, Message::Ribbon);
        let day = date::Day::new(2027, 3, 9).expect("a day");
        let month = date::month("Start", None, day, crate::date::tests::Plain);
        let dates = date::Dates::new("dd.MM.yyyy");
        let field = date::field("Start", "", dates, month).on_input(Message::Typed);
        Window::new(column![ribbon, field]).into()
    };
    let update = |app: &mut (State<Page>, Vec<&'static str>), message| {
        match message {
            Message::Ribbon(event) => app.0.update(event),
            Message::Do(what) => app.1.push(what),
            _ => {}
        }
        Task::none()
    };
    let app = (State::new(Page::Home), Vec::new());
    let mut rig = Rig::new(app, view, update, (500.0, 500.0));
    let is_open = |rig: &mut Rig<_, Message>| {
        let nodes: Vec<Node> = rig.result(access::tree()).unwrap_or_default();
        nodes.iter().any(|node| node.info.role == Role::Dialog)
    };
    let field = |rig: &mut Rig<_, Message>| {
        let nodes: Vec<Node> = rig.result(access::tree()).unwrap_or_default();
        let mut nodes = nodes.into_iter();
        let field = nodes.find(|node| node.info.role == Role::Field);
        field.expect("the field").bounds
    };
    let at = field(&mut rig);
    rig.click(Point::new(at.x + 20.0, at.y + at.height - 10.0));
    rig.named(Named::F4);
    assert!(is_open(&mut rig));
    rig.named(Named::F10);
    rig.write("hx");
    rig.press(Key::Named(Named::Alt), Modifiers::ALT);
    rig.write("hx");
    assert!(rig.app.1.is_empty() && !rig.app.0.is_open());
    assert!(is_open(&mut rig));
    rig.named(Named::Escape);
    assert!(!is_open(&mut rig));
    rig.named(Named::F10);
    rig.write("hx");
    assert_eq!(rig.app.1, ["Cut"]);
}
