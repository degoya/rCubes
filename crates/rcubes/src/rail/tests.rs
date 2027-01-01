mod led;
mod menus;
mod takes;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::{Event, Theme, mouse, touch};
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::{Place, rail};
use crate::access::{Node, Role};
use crate::float::Entry;
use crate::focus::Window;
use crate::icon::Icon;
use crate::input::button;

const NAMES: [(&str, Icon); 5] = [
    ("Files", Icon::Folder),
    ("Search", Icon::Search),
    ("Changes", Icon::Edit),
    ("Notes", Icon::Info),
    ("Away", Icon::Lock),
];

#[derive(Default)]
struct App {
    here: usize,
    named: bool,
    menu: bool,
    said: Vec<&'static str>,
}

#[derive(Debug, Clone)]
enum Message {
    Go(usize),
    Menu(bool),
    Say(&'static str),
}

type Tested = Rig<App, Message>;

fn view(app: &App) -> Element<'_, Message> {
    let place = |at: usize, (name, icon): (&str, Icon)| {
        let press = (name != "Away").then_some(Message::Go(at));
        Place::new(icon, name, press).chosen(app.here == at)
    };
    let places = NAMES.into_iter().enumerate().map(|(at, one)| {
        let place = place(at, one);
        match at {
            0 => place.keys("Ctrl+1").menu(
                "About the files",
                (app.menu).then(|| vec![Entry::new("Empty", Some(Message::Say("empty"))).into()]),
                Message::Menu(true),
                Message::Menu(false),
            ),
            1 => place.dot(Some("new results")),
            2 => place.marked(true),
            _ => place,
        }
    });
    let places = rail("Places", "More places", places)
        .apart([place(9, ("Settings", Icon::Settings))])
        .named(app.named);
    let page = button("Page", Some(Message::Say("page")));
    Window::new(iced_widget::row![places, page]).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Go(to) => app.here = to,
        Message::Menu(open) => app.menu = open,
        Message::Say(words) => app.said.push(words),
    }
    Task::none()
}

fn rig(named: bool, height: f32) -> Tested {
    rcubes_test::load_font(crate::icon::FONT);
    let app = App {
        named,
        ..App::default()
    };
    Rig::new(app, view, update, (400.0, height))
}

fn nodes(rig: &mut Tested) -> Vec<Node> {
    rig.result(crate::access::tree()).expect("at once")
}

#[track_caller]
fn node(rig: &mut Tested, label: &str) -> Node {
    let found = nodes(rig).into_iter().find(|node| node.info.label == label);
    found.unwrap_or_else(|| panic!("no {label}"))
}

fn focused(rig: &mut Tested) -> Option<String> {
    let found = nodes(rig).into_iter().find(|node| node.focused);
    found.map(|node| node.info.label)
}

fn labels(rig: &mut Tested, role: Role) -> Vec<String> {
    let nodes = nodes(rig).into_iter();
    let nodes = nodes.filter(|node| node.info.role == role);
    nodes.map(|node| node.info.label).collect()
}

#[test]
fn a_press_leads_there_and_each_says_what_it_is() {
    for named in [false, true] {
        let mut rig = rig(named, 600.0);
        assert_eq!(node(&mut rig, "Places").info.role, Role::Group);
        assert_eq!(node(&mut rig, "Files").info.state.checked, Some(true));
        let files = node(&mut rig, "Files").info.state.keys;
        assert_eq!(files.as_deref(), Some("Ctrl+1"));
        let search = node(&mut rig, "Search");
        assert_eq!(search.info.description.as_deref(), Some("new results"));
        assert_eq!(search.info.state.checked, Some(false));
        assert!(node(&mut rig, "Away").info.state.disabled);
        rig.click(search.bounds.center());
        assert_eq!(rig.app.here, 1);
        assert_eq!(node(&mut rig, "Search").info.state.checked, Some(true));
        let (id, position) = (touch::Finger(1), node(&mut rig, "Settings").bounds.center());
        rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
        rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
        assert_eq!(rig.app.here, 9);
        let last = node(&mut rig, "Settings").bounds;
        assert!(last.y + last.height > 590.0, "at the bottom: {last:?}");
    }
}

#[test]
fn one_stop_and_the_arrows_go_round() {
    let mut rig = rig(false, 600.0);
    rig.named(Named::Tab);
    let mut way: Vec<_> = focused(&mut rig).into_iter().collect();
    for key in [
        Named::ArrowDown,
        Named::ArrowDown,
        Named::ArrowDown,
        Named::ArrowDown,
        Named::ArrowDown,
        Named::ArrowUp,
        Named::Home,
        Named::End,
    ] {
        rig.named(key);
        way.extend(focused(&mut rig));
    }
    let wanted = [
        "Files", "Search", "Changes", "Notes", "Settings", "Files", "Settings", "Files", "Settings",
    ];
    assert_eq!(way, wanted);
    assert_eq!(rig.app.here, 0, "the arrows lead nowhere yet");
    rig.named(Named::Enter);
    assert_eq!(rig.app.here, 9);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig).as_deref(), Some("Page"));
}

#[test]
fn in_a_low_window_the_others_are_behind_the_last_one() {
    for named in [false, true] {
        for height in (130..700).step_by(3) {
            let mut rig = rig(named, height as f32);
            let mut show = labels(&mut rig, Role::Button);
            show.retain(|label| label != "Page");
            for node in nodes(&mut rig) {
                let end = node.bounds.y + node.bounds.height;
                assert!(end <= height as f32 + 0.5, "{height}: {node:?}");
            }
            assert_eq!(show.pop().as_deref(), Some("Settings"), "{height}");
            if show.last().is_some_and(|last| last == "More places") {
                show.pop();
                let at = node(&mut rig, "More places").bounds.center();
                rig.click(at);
                let hidden = NAMES.len() - show.len();
                let entries = labels(&mut rig, Role::MenuItem);
                assert_eq!(entries.len(), hidden, "{height}: {entries:?}");
                if show.len() < 2 {
                    let at = node(&mut rig, "Search (new results)").bounds.center();
                    rig.click(at);
                    assert_eq!(rig.app.here, 1);
                    let more = node(&mut rig, "More places").info;
                    assert_eq!(more.description.as_deref(), Some("new results"));
                }
            }
            let names = NAMES.map(|(name, _)| name);
            assert_eq!(show, names[..show.len()], "{height}");
        }
    }
}

#[test]
fn a_place_has_a_menu_of_its_own() {
    let mut rig = rig(false, 600.0);
    let at = node(&mut rig, "Files").bounds.center();
    rig.hold(at, mouse::Button::Right);
    rig.let_go(mouse::Button::Right);
    assert!(rig.app.menu);
    let at = node(&mut rig, "Empty").bounds.center();
    rig.click(at);
    assert_eq!((&*rig.app.said, rig.app.menu), (&["empty"][..], false));
    for _ in 0..10 {
        if focused(&mut rig).as_deref() == Some("Files") {
            break;
        }
        rig.named(Named::Tab);
    }
    assert_eq!(focused(&mut rig).as_deref(), Some("Files"));
    rig.press(Key::Named(Named::F10), Modifiers::SHIFT);
    assert!(rig.app.menu);
}

#[test]
fn the_name_is_in_a_hint_or_below_the_icon() {
    for (named, label, hint) in [
        (false, "Files", Some("Files (Ctrl+1)")),
        (false, "Search", Some("Search (new results)")),
        (false, "Notes", Some("Notes")),
        (true, "Notes", None),
        (true, "Search", Some("Search (new results)")),
    ] {
        let mut rig = rig(named, 600.0);
        let face = node(&mut rig, label).bounds;
        assert_eq!(rig.texts().iter().any(|(words, _)| words == label), named);
        rig.point(face.center());
        rig.frame();
        rig.now += std::time::Duration::from_millis(500);
        rig.frame();
        let shown = labels(&mut rig, Role::Tooltip);
        assert_eq!(shown.first().map(String::as_str), hint);
        if let Some(hint) = hint {
            let nodes = nodes(&mut rig);
            let hint = nodes
                .iter()
                .find(|node| node.info.label == hint && node.info.role == Role::Tooltip);
            let hint = hint.expect("shows").bounds;
            assert!(hint.x >= face.x + face.width, "beside, not on the next one");
        }
    }
}

#[test]
fn all_can_be_read_and_pressed() {
    for named in [false, true] {
        for size in [(400.0, 600.0), (400.0, 340.0)] {
            let mut rig = rig(named, size.1);
            rig.resize(size);
            for node in nodes(&mut rig) {
                if node.info.role == Role::Button {
                    let bounds = node.bounds;
                    assert!(bounds.width >= 24.0 && bounds.height >= 24.0, "{node:?}");
                }
            }
            let found = rig.misfits_in(&Theme::Light, &[size]);
            assert!(found.is_empty(), "{named} {size:?}: {found:?}");
        }
    }
}
