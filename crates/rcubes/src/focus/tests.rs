use iced_core::keyboard::{self, Key, Location, Modifiers, key};
use iced_core::widget::operation::{Outcome, black_box, focusable};
use iced_core::widget::{Id, Operation};
use iced_core::{Event, Length, Point, Theme, window};
use iced_runtime::Task;
use iced_widget::{button, checkbox, column, opaque, row, scrollable, space, stack, text_input};
use key::Named;
use rcubes_test::{Element, Rig};

use super::{Area, Label, Marked, Stop, Window, neighbours};
use crate::access::{self, Node, Role};

mod questions;

const SIZES: [&str; 3] = ["Small", "Middle", "Large"];

#[derive(Default)]
struct App {
    window: Option<window::Id>,
    saved: u32,
    on: bool,
    size: usize,
    name: String,
    /// The questions that are open, and whether nobody expects them.
    questions: Vec<&'static str>,
    unasked: bool,
    answers: Vec<&'static str>,
    seen: Vec<Named>,
    disabled: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Save,
    On(bool),
    Size(&'static str),
    Name(String),
    Ask(&'static str),
    AskFor(&'static str),
    Answer(&'static str),
    Seen(Named),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Save => app.saved += 1,
        Message::On(on) => app.on = on,
        Message::Size(size) => app.size = SIZES.iter().position(|one| *one == size).unwrap_or(9),
        Message::Name(name) => app.name = name,
        Message::Ask(question) => app.questions.push(question),
        Message::AskFor(question) => {
            app.questions.push(question);
            return iced_runtime::widget::operation::focus("yes");
        }
        Message::Answer(answer) => {
            app.questions.pop();
            app.answers.push(answer);
        }
        Message::Seen(key) => app.seen.push(key),
    }
    Task::none()
}

fn unused(event: &Event) -> Option<Message> {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(key),
            ..
        }) => Some(Message::Seen(*key)),
        _ => None,
    }
}

fn press<'a>(text: &str, message: Option<Message>) -> Stop<'a, Message> {
    let marked = Marked::parse(text);
    let letter = marked.letter;
    let label = marked.text.clone();
    let shown = button(Label::new(marked)).on_press_maybe(message.clone());
    Stop::button(shown, label, message).letter(letter)
}

fn question<'a>(name: &'static str, unasked: bool) -> Element<'a, Message> {
    let answers = row![
        press("&Yes", Some(Message::Answer("yes"))).id("yes"),
        press("&More", Some(Message::Ask("Really"))),
        press("&No", Some(Message::Answer("no"))).safe(),
    ];
    let area = Area::new(column![answers.spacing(8)].padding(8), name);
    opaque(if unasked { area.unasked() } else { area })
}

fn view(app: &App) -> Element<'_, Message> {
    let (before, after) = neighbours(&SIZES, SIZES.get(app.size));
    let choose = |size: Option<&&'static str>| size.map(|size| Message::Size(size));
    let sizes = row(SIZES.map(|size| button(size).on_press(Message::Size(size)).into()));
    let toggle = checkbox(app.on).label("On").on_toggle(Message::On);
    let page = column![
        press("&Save", (!app.disabled).then_some(Message::Save)),
        Stop::toggle(toggle, "On", Some(Message::On(!app.on)))
            .checked(app.on)
            .letter(Some('o')),
        Stop::choice(sizes, "Size", choose(before), choose(after))
            .value(SIZES[app.size])
            .letter(Some('z')),
        Stop::field(
            text_input("Name", &app.name)
                .id("name")
                .on_input(Message::Name),
            "Name"
        )
        .letter(Some('n')),
        press("&Delete", Some(Message::Ask("Delete"))),
        press("For&mat", Some(Message::AskFor("Format"))),
    ]
    .spacing(12)
    .padding(8);
    let layers = app.questions.iter().map(|name| question(name, app.unasked));
    let window = Window::new(stack(std::iter::once(page.into()).chain(layers)));
    match app.window {
        Some(id) => window.id(id),
        None => window,
    }
    .into()
}

fn rig(app: App) -> Rig<App, Message> {
    Rig::new(app, view, update, (400.0, 400.0)).unused(unused)
}

fn nodes<App, Message: Send + 'static>(rig: &mut Rig<App, Message>) -> Vec<Node> {
    let mut tree = access::tree();
    rig.operate(&mut black_box(&mut tree));
    match tree.finish() {
        Outcome::Some(nodes) => nodes,
        _ => Vec::new(),
    }
}

/// The label of what has the focus.
fn focused<App, Message: Send + 'static>(rig: &mut Rig<App, Message>) -> String {
    let nodes = nodes(rig);
    let mut focused = nodes.into_iter().filter(|node| node.focused);
    let label = focused.next().map(|node| node.info.label);
    assert!(focused.next().is_none(), "only one has the focus");
    label.unwrap_or_default()
}

fn walk(rig: &mut Rig<App, Message>, times: usize, modifiers: Modifiers) -> Vec<String> {
    let mut seen = Vec::new();
    for _ in 0..times {
        rig.press(Key::Named(Named::Tab), modifiers);
        seen.push(focused(rig));
    }
    seen
}

fn alt(rig: &mut Rig<App, Message>, letter: &str) {
    rig.press(Key::Character(letter.into()), held());
}

fn held() -> Modifiers {
    if cfg!(target_os = "macos") {
        Modifiers::ALT | Modifiers::CTRL
    } else {
        Modifiers::ALT
    }
}

fn down(key: Key, physical_key: key::Physical, modifiers: Modifiers, repeat: bool) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        modified_key: key.clone(),
        key,
        physical_key,
        location: Location::Standard,
        modifiers,
        text: None,
        repeat,
    })
}

const NOWHERE: key::Physical = key::Physical::Unidentified(key::NativeCode::Unidentified);

#[test]
fn tab_goes_round_in_reading_order() {
    let mut rig = rig(App::default());
    let order = ["Save", "On", "Size", "Name", "Delete", "Format"];
    assert_eq!(walk(&mut rig, 6, Modifiers::empty()), order);
    assert_eq!(walk(&mut rig, 1, Modifiers::empty()), ["Save"]);
    let back = ["Format", "Delete", "Name"];
    assert_eq!(walk(&mut rig, 3, Modifiers::SHIFT), back);
    walk(&mut rig, 1, Modifiers::CTRL);
    assert_eq!(focused(&mut rig), "Name", "Ctrl+Tab is the program's");
    assert_eq!(rig.app.seen, [Named::Tab]);
}

#[test]
fn a_disabled_one_is_no_stop() {
    let mut rig = rig(App {
        disabled: true,
        ..App::default()
    });
    assert_eq!(walk(&mut rig, 1, Modifiers::empty()), ["On"]);
    alt(&mut rig, "s");
    assert_eq!((rig.app.saved, focused(&mut rig)), (0, "On".into()));
    rig.app.disabled = false;
    assert_eq!(walk(&mut rig, 1, Modifiers::SHIFT), ["Save"]);
    rig.app.disabled = true;
    rig.frame();
    assert_eq!(focused(&mut rig), "", "it loses the focus");
}

#[test]
fn the_keys_do_what_they_do_in_windows() {
    let mut rig = rig(App::default());
    walk(&mut rig, 1, Modifiers::empty());
    rig.named(Named::Enter);
    rig.named(Named::Space);
    assert_eq!(rig.app.saved, 2);
    rig.named(Named::ArrowDown);
    walk(&mut rig, 1, Modifiers::empty());
    rig.named(Named::Space);
    assert!(rig.app.on);
    rig.named(Named::Enter);
    assert!(rig.app.on);
    walk(&mut rig, 1, Modifiers::empty());
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.size, 2);
    rig.named(Named::ArrowRight);
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.size, 1);
    // What nobody used is for the program, for example for its main button.
    let left = [Named::ArrowDown, Named::Enter, Named::ArrowRight];
    assert_eq!(rig.app.seen, left);
}

#[test]
fn a_held_key_presses_only_once() {
    let mut rig = rig(App::default());
    walk(&mut rig, 1, Modifiers::empty());
    for repeat in [false, true, true] {
        rig.send(down(
            Key::Named(Named::Enter),
            NOWHERE,
            Modifiers::empty(),
            repeat,
        ));
    }
    assert_eq!((rig.app.saved, rig.app.seen.len()), (1, 0));
}

#[test]
fn a_click_takes_the_ring_and_tab_goes_on_from_there() {
    let mut rig = rig(App::default());
    walk(&mut rig, 1, Modifiers::empty());
    let on = rig.find("On");
    rig.click(on);
    assert_eq!((rig.app.on, focused(&mut rig)), (true, String::new()));
    assert_eq!(walk(&mut rig, 1, Modifiers::empty()), ["Size"]);
    rig.click(Point::new(390.0, 390.0));
    assert_eq!(walk(&mut rig, 1, Modifiers::empty()), ["Save"]);
}

/// The dots of the window where two pictures differ.
fn differ(one: &[u8], other: &[u8]) -> usize {
    let dots = one.chunks(4).zip(other.chunks(4));
    dots.filter(|(one, other)| one != other).count()
}

#[test]
fn the_ring_and_the_underline_are_drawn() {
    let mut rig = rig(App::default());
    let theme = Theme::Light;
    let plain = rig.picture(&theme, 1.0).1;
    walk(&mut rig, 1, Modifiers::empty());
    let ring = rig.picture(&theme, 1.0).1;
    assert!(differ(&plain, &ring) > 100);
    rig.click(Point::new(390.0, 390.0));
    let after = rig.picture(&theme, 1.0).1;
    assert_eq!(differ(&plain, &after), 0);
    let hold = |modifiers| Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers));
    rig.send(hold(held()));
    let lined = rig.picture(&theme, 1.0).1;
    assert!(differ(&after, &lined) > 5);
    rig.send(Event::Window(window::Event::Unfocused));
    assert_eq!(differ(&after, &rig.picture(&theme, 1.0).1), 0);
}

#[test]
fn letters_press_lead_and_write_nothing() {
    let mut rig = rig(App::default());
    alt(&mut rig, "n");
    assert_eq!(focused(&mut rig), "Name");
    rig.write("sons");
    assert_eq!(rig.app.name, "sons", "without Alt they write");
    alt(&mut rig, "s");
    assert_eq!((rig.app.saved, focused(&mut rig)), (1, "Save".into()));
    alt(&mut rig, "o");
    assert!(rig.app.on);
    alt(&mut rig, "z");
    assert_eq!((rig.app.size, focused(&mut rig)), (0, "Size".into()));
    rig.write("s");
    assert_eq!((rig.app.saved, rig.app.name.as_str()), (1, "sons"));
}

#[test]
fn other_keyboards_and_altgr() {
    let mut rig = rig(App::default());
    let cyrillic = Key::Character("ы".into());
    let place = key::Physical::Code(key::Code::KeyS);
    rig.send(down(cyrillic.clone(), place, held(), false));
    assert_eq!(rig.app.saved, 1);
    rig.send(down(cyrillic, place, held(), true));
    assert_eq!(rig.app.saved, 1, "held for long");
    let altgr = if cfg!(target_os = "macos") {
        Modifiers::ALT
    } else {
        Modifiers::ALT | Modifiers::CTRL
    };
    rig.press(Key::Character("s".into()), altgr);
    assert_eq!(rig.app.saved, 1);
}

#[test]
fn one_letter_for_two_takes_turns() {
    fn view(_: &App) -> Element<'_, Message> {
        let save = |text| press(text, Some(Message::Save));
        Window::new(column![
            save("&Save"),
            save("&Send"),
            save("&Я"),
            save("Sen&d")
        ])
        .into()
    }
    let mut rig = Rig::new(App::default(), view, update, (400.0, 400.0));
    for wanted in ["Save", "Send", "Save"] {
        alt(&mut rig, "s");
        assert_eq!((rig.app.saved, focused(&mut rig)), (0, wanted.into()));
    }
    // The letter that is on the key counts before the place of the key.
    let place = key::Physical::Code(key::Code::KeyD);
    rig.send(down(Key::Character("я".into()), place, held(), false));
    assert_eq!((rig.app.saved, focused(&mut rig)), (1, "Я".into()));
}

#[test]
fn a_field_may_be_disabled_too() {
    fn view(app: &App) -> Element<'_, Message> {
        let field = |label| Stop::field(text_input("", &app.name).on_input(Message::Name), label);
        Window::new(column![
            field("One").letter(Some('o')),
            field("Two").letter(Some('t')).enabled(false),
            field("Three").letter(Some('h')),
        ])
        .into()
    }
    let mut rig = Rig::new(App::default(), view, update, (400.0, 400.0));
    let mut seen = Vec::new();
    for _ in 0..3 {
        rig.named(Named::Tab);
        seen.push(focused(&mut rig));
    }
    assert_eq!(seen, ["One", "Three", "One"]);
    alt(&mut rig, "t");
    assert_eq!(focused(&mut rig), "One");
    alt(&mut rig, "h");
    assert_eq!(focused(&mut rig), "Three");
}

#[test]
fn windows_do_not_disturb_each_other() {
    let ids = [window::Id::unique(), window::Id::unique()];
    let mut rigs = ids.map(|id| {
        rig(App {
            window: Some(id),
            ..App::default()
        })
    });
    walk(&mut rigs[0], 1, Modifiers::empty());
    walk(&mut rigs[1], 2, Modifiers::empty());
    // As iced does it: one operation for all windows.
    let name = super::window::name(ids[1]);
    let focus = focusable::focus::<()>(Id::new("name"));
    let mut focus = iced_core::widget::operation::scope(name, focus);
    for rig in &mut rigs {
        rig.operate(&mut focus);
    }
    let [one, other] = &mut rigs;
    assert_eq!(
        (focused(one), focused(other)),
        ("Save".into(), "Name".into())
    );
}

#[test]
fn a_test_finds_things_by_role_and_name() {
    let mut rig = rig(App {
        on: true,
        disabled: true,
        ..App::default()
    });
    alt(&mut rig, "d");
    let nodes = nodes(&mut rig);
    let find = |role, label: &str| {
        let mut found = nodes.iter();
        found
            .find(|node| node.info.role == role && node.info.label == label)
            .unwrap_or_else(|| panic!("{label} is missing in {nodes:#?}"))
    };
    assert!(find(Role::Button, "Save").info.state.disabled);
    assert_eq!(find(Role::Checkbox, "On").info.state.checked, Some(true));
    let size = find(Role::Select, "Size");
    assert_eq!(size.info.state.value.as_deref(), Some("Small"));
    assert!(!find(Role::Field, "Name").focused);
    find(Role::Dialog, "Delete");
    let yes = find(Role::Button, "Yes");
    assert_eq!(yes.id, Some(Id::new("yes")));
    let at = yes.bounds.center();
    rig.click(at);
    assert_eq!(rig.app.answers, ["yes"]);
}

fn names(app: &App) -> Element<'_, Message> {
    let rows = |all: std::ops::Range<usize>| {
        let rows = all.map(|row| press(&format!("Row {row}"), Some(Message::Save)).into());
        column(rows).spacing(8).padding(4)
    };
    let inner = scrollable(rows(0..9)).height(100.0);
    let inner = if app.on { inner.anchor_bottom() } else { inner };
    let page = column![rows(100..109), inner, space().height(500), rows(200..201)];
    Window::new(scrollable(page).height(Length::Fill)).into()
}

#[test]
fn what_gets_the_focus_comes_into_sight() {
    for on in [false, true] {
        let app = App {
            on,
            ..App::default()
        };
        let mut rig = Rig::new(app, names, update, (300.0, 200.0));
        for modifiers in [Modifiers::empty(), Modifiers::SHIFT] {
            for _ in 0..19 {
                rig.press(Key::Named(Named::Tab), modifiers);
                let label = focused(&mut rig);
                let texts = rig.texts();
                let seen = texts.iter().find(|(text, _)| *text == label);
                let height = seen.map(|(_, place)| place.height);
                assert!(height > Some(20.0), "{label}, {on}: {height:?}");
            }
        }
    }
}
