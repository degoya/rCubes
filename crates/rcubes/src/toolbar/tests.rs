use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::{Event, Point, touch};
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::{Tool, room_for, toolbar};
use crate::access::{Node, Role};
use crate::float::{Entry, Menu};
use crate::focus::Window;
use crate::icon::Icon;
use crate::input::{Kind, button, color_button, icon_button};
use crate::theme::{Density, Rgb};

#[derive(Default)]
struct App {
    said: Vec<&'static str>,
    bold: bool,
    upright: bool,
    apart: bool,
    framed: bool,
    disabled: bool,
    menu: bool,
    icon: Option<f32>,
}

#[derive(Debug, Clone)]
enum Message {
    Say(&'static str),
    Bold,
    Menu(bool),
}

type Tested = Rig<App, Message>;

/// Every kind of tool there is.
fn tools(app: &App) -> Vec<Tool<Message>> {
    let say = |words| (!app.disabled).then_some(Message::Say(words));
    let inner = Entry::new("Third", say("third"));
    let ways = vec![
        Entry::new("Later", say("later")).into(),
        Entry::new("Never", None).into(),
        Entry::submenu("Even more", vec![inner.into()]).into(),
    ];
    let sorts = vec![Entry::new("By name", say("by name")).into()];
    vec![
        Tool::new(icon_button(Icon::Add, "New", say("new"))).keys("Ctrl+N"),
        Tool::new(button("Open", say("open")).icon(Icon::Folder))
            .context(vec![Entry::new("Remove Open", say("remove open")).into()]),
        Tool::line(),
        Tool::new(button("Bold", (!app.disabled).then_some(Message::Bold)).on(app.bold)),
        Tool::new(button("Locked", None)),
        Tool::split(button("Send", say("send")), "Ways to send", ways),
        Tool::line(),
        Tool::menu(icon_button(Icon::Edit, "Sort", None), sorts)
            .context(vec![Entry::new("Remove Sort", say("remove sort")).into()]),
        color_button("Ink", Rgb([200, 30, 30]), "Red", say("ink")).into(),
        Tool::menu(button("Nothing", None), Vec::new()),
        Tool::new(button("Last", say("last"))),
    ]
}

fn view(app: &App) -> Element<'_, Message> {
    let bar = toolbar("Tools", "More tools", tools(app));
    let bar = if app.upright { bar.upright() } else { bar };
    let bar = if app.framed { bar.framed() } else { bar };
    let bar = match app.icon {
        Some(size) => bar.icon_size(size),
        None => bar,
    };
    let help = icon_button(Icon::Info, "Help", Some(Message::Say("help")));
    let bar = if app.apart {
        bar.apart([help.into()])
    } else {
        bar
    };
    let own = vec![Entry::new("Arrange", Some(Message::Say("arrange"))).into()];
    let bar = Menu::context(
        bar,
        "About the tools",
        app.menu.then_some(own),
        Message::Menu(true),
        Message::Menu(false),
    );
    let before = button("Before", Some(Message::Say("before")));
    let after = button("After", Some(Message::Say("after")));
    if app.upright {
        Window::new(iced_widget::row![before, bar, after]).into()
    } else {
        Window::new(iced_widget::column![before, bar, after]).into()
    }
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Say(words) => app.said.push(words),
        Message::Bold => app.bold = !app.bold,
        Message::Menu(open) => app.menu = open,
    }
    Task::none()
}

fn rig(app: App, size: (f32, f32)) -> Tested {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new(app, view, update, size)
}

fn nodes(rig: &mut Tested) -> Vec<Node> {
    rig.result(crate::access::tree()).expect("at once")
}

fn labels(rig: &mut Tested, role: Role) -> Vec<String> {
    let nodes = nodes(rig).into_iter();
    let nodes = nodes.filter(|node| node.info.role == role);
    nodes.map(|node| node.info.label).collect()
}

/// The names in the bar.
fn shown(rig: &mut Tested) -> Vec<String> {
    let mut all = labels(rig, Role::Button);
    all.retain(|label| label != "Before" && label != "After");
    all
}

#[track_caller]
fn node(rig: &mut Tested, label: &str) -> Node {
    let found = nodes(rig).into_iter().find(|node| node.info.label == label);
    found.unwrap_or_else(|| panic!("no {label}"))
}

fn focused(rig: &mut Tested) -> Option<String> {
    // The last one: while a menu is open, the button that opened it has it, too.
    let found = nodes(rig).into_iter().rfind(|node| node.focused);
    found.map(|node| node.info.label)
}

#[track_caller]
fn press(rig: &mut Tested, label: &str) {
    let at = node(rig, label).bounds.center();
    rig.click(at);
}

const ALL: [&str; 10] = [
    "New",
    "Open",
    "Bold",
    "Locked",
    "Send",
    "Ways to send",
    "Sort",
    "Ink",
    "Nothing",
    "Last",
];

/// For every width: a front part shows whole and in its order, and all the others are behind the button
/// with their names.
#[test]
fn at_every_width_nothing_is_lost() {
    for (apart, upright) in [(false, false), (true, false), (false, true)] {
        let app = App {
            apart,
            upright,
            ..App::default()
        };
        let mut rig = rig(app, (100.0, 100.0));
        let mut before = 0;
        for room in (100..=2000).step_by(if cfg!(debug_assertions) { 7 } else { 1 }) {
            let room = room as f32;
            let size = if upright {
                (900.0, room)
            } else {
                (room, 200.0)
            };
            rig.resize(size);
            let mut show = shown(&mut rig);
            for node in nodes(&mut rig) {
                let bounds = node.bounds;
                let end = Point::new(bounds.x + bounds.width, bounds.y + bounds.height);
                let is_in = end.x <= size.0 + 0.5 && end.y <= size.1 + 0.5;
                assert!(is_in, "{room}: {} at {bounds:?}", node.info.label);
            }
            if apart {
                assert_eq!(show.pop().as_deref(), Some("Help"), "{room}");
            }
            let hides = show.last().is_some_and(|last| last == "More tools");
            if hides {
                show.pop();
            }
            assert_eq!(show, ALL[..show.len()], "{room}");
            assert_eq!(hides, show.len() < ALL.len(), "{room}");
            assert!(show.len() >= before, "{room}: a wider one shows no less");
            before = show.len();
            if hides {
                press(&mut rig, "More tools");
                let rest = labels(&mut rig, Role::MenuItem);
                let hidden = ALL[show.len()..].iter();
                for label in hidden.map(|label| if *label == "Ink" { "Ink: Red" } else { label }) {
                    assert!(
                        rest.iter().any(|one| one == label),
                        "{room}: {label} in {rest:?}"
                    );
                }
                rig.named(Named::Escape);
            }
        }
        assert_eq!(before, ALL.len());
    }
}

/// What the program may ask is what the bar does.
#[test]
fn the_function_says_what_shows() {
    let mut rig = rig(App::default(), (2000.0, 200.0));
    let widths: Vec<_> = ["New", "Open"]
        .map(|label| node(&mut rig, label).bounds.width)
        .into();
    // The two and the button fit, and a third would not.
    let more = 28.0;
    let room = widths.iter().sum::<f32>() + more + 8.0;
    rig.resize((room, 200.0));
    assert_eq!(shown(&mut rig), ["New", "Open", "More tools"]);
    rig.resize((room - 1.0, 200.0));
    assert_eq!(shown(&mut rig), ["New", "More tools"]);
    let lengths = [&widths[..], &[500.0]].concat();
    assert_eq!(room_for(&lengths, more, 4.0, room), 2);
    assert_eq!(room_for(&lengths, more, 4.0, room - 1.0), 1);
}

/// With the mouse, the keyboard and a finger: each entry behind the button does what its tool does.
#[test]
fn every_entry_behind_the_button_works() {
    let wanted = [
        ("New", "new"),
        ("Open", "open"),
        ("Send", "send"),
        ("Ink: Red", "ink"),
        ("Last", "last"),
    ];
    let narrow = (50.0, 600.0);
    for by in ["mouse", "keyboard", "finger"] {
        for (label, said) in wanted {
            let mut rig = rig(App::default(), narrow);
            assert_eq!(shown(&mut rig), ["More tools"]);
            match by {
                "mouse" => {
                    press(&mut rig, "More tools");
                    press(&mut rig, label);
                }
                "finger" => {
                    for label in ["More tools", label] {
                        let position = node(&mut rig, label).bounds.center();
                        let id = touch::Finger(1);
                        rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
                        rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
                    }
                }
                _ => {
                    rig.named(Named::Tab);
                    rig.named(Named::Tab);
                    assert_eq!(focused(&mut rig).as_deref(), Some("More tools"));
                    rig.named(Named::Enter);
                    for _ in 0..12 {
                        if focused(&mut rig).as_deref() == Some(label) {
                            break;
                        }
                        rig.named(Named::ArrowDown);
                    }
                    rig.named(Named::Enter);
                }
            }
            assert_eq!(rig.app.said, [said], "{by}: {label}");
            assert!(labels(&mut rig, Role::Menu).is_empty(), "the menu is gone");
        }
    }
    let mut rig = rig(App::default(), narrow);
    press(&mut rig, "More tools");
    assert!(node(&mut rig, "Locked").info.state.disabled);
    assert!(node(&mut rig, "Nothing").info.state.disabled);
    assert_eq!(node(&mut rig, "Bold").info.state.checked, Some(false));
    press(&mut rig, "Bold");
    press(&mut rig, "More tools");
    assert_eq!(node(&mut rig, "Bold").info.state.checked, Some(true));
    // Two submenus, one in the other.
    press(&mut rig, "Ways to send");
    press(&mut rig, "Even more");
    press(&mut rig, "Third");
    assert_eq!(rig.app.said, ["third"]);
    press(&mut rig, "More tools");
    press(&mut rig, "Sort");
    press(&mut rig, "By name");
    assert_eq!(rig.app.said, ["third", "by name"]);
}

#[test]
fn a_tool_with_a_menu_opens_it_and_shuts_it() {
    for upright in [false, true] {
        let app = App {
            upright,
            ..App::default()
        };
        let mut rig = rig(app, (900.0, 900.0));
        press(&mut rig, "Sort");
        assert_eq!(node(&mut rig, "Sort").info.state.expanded, Some(true));
        press(&mut rig, "Sort");
        assert!(
            labels(&mut rig, Role::Menu).is_empty(),
            "the same again shuts it"
        );
        press(&mut rig, "Sort");
        press(&mut rig, "By name");
        assert_eq!(rig.app.said, ["by name"]);
        press(&mut rig, "Ways to send");
        press(&mut rig, "Later");
        press(&mut rig, "Send");
        assert_eq!(rig.app.said, ["by name", "later", "send"]);
        assert!(node(&mut rig, "Nothing").info.state.disabled);
    }
}

#[test]
fn one_stop_for_tab_and_the_arrows_home_and_end() {
    for upright in [false, true] {
        let app = App {
            upright,
            ..App::default()
        };
        let mut rig = rig(app, (900.0, 900.0));
        let (on, back) = if upright {
            (Named::ArrowDown, Named::ArrowUp)
        } else {
            (Named::ArrowRight, Named::ArrowLeft)
        };
        rig.named(Named::Tab);
        rig.named(Named::Tab);
        let mut way: Vec<_> = focused(&mut rig).into_iter().collect();
        for key in [on, on, on, on, on, on, on, on, back, back] {
            rig.named(key);
            way.extend(focused(&mut rig));
        }
        let wanted: &[&str] = if upright {
            // The second part of a tool stands beside the first one.
            &[
                "New", "Open", "Bold", "Send", "Sort", "Ink", "Last", "New", "Open", "New", "Last",
            ]
        } else {
            &[
                "New",
                "Open",
                "Bold",
                "Send",
                "Ways to send",
                "Sort",
                "Ink",
                "Last",
                "New",
                "Last",
                "Ink",
            ]
        };
        assert_eq!(way, wanted, "{upright}");
        if upright {
            rig.named(Named::Home);
            for key in [on, on, on, Named::ArrowRight] {
                rig.named(key);
            }
            assert_eq!(focused(&mut rig).as_deref(), Some("Ways to send"));
        }
        rig.named(Named::Home);
        assert_eq!(focused(&mut rig).as_deref(), Some("New"));
        rig.named(Named::End);
        assert_eq!(focused(&mut rig).as_deref(), Some("Last"));
        rig.named(Named::ArrowUp);
        rig.named(Named::ArrowDown);
        rig.named(Named::Tab);
        assert_eq!(
            focused(&mut rig).as_deref(),
            Some("After"),
            "out of the bar"
        );
        rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
        assert_eq!(focused(&mut rig).as_deref(), Some("New"), "and back in");
    }
}

#[test]
fn the_menu_key_opens_the_menu_of_the_bar() {
    for (key, modifiers) in [
        (Named::ContextMenu, Modifiers::empty()),
        (Named::F10, Modifiers::SHIFT),
    ] {
        let mut rig = rig(App::default(), (300.0, 300.0));
        rig.named(Named::Tab);
        rig.press(Key::Named(key), modifiers);
        assert!(!rig.app.menu, "outside of the bar");
        rig.named(Named::Tab);
        rig.press(Key::Named(key), modifiers);
        assert!(rig.app.menu);
        press(&mut rig, "Arrange");
        assert_eq!(rig.app.said, ["arrange"]);
        assert_eq!(focused(&mut rig).as_deref(), Some("New"), "and back");
    }
}

/// A tool may have a menu of its own beside that of the bar, with a right click, a resting finger and
/// the menu key.
#[test]
fn a_tool_knows_its_own_menu() {
    let right = |rig: &mut Tested, label: &str| {
        let at = node(rig, label).bounds.center();
        rig.point(at);
        rig.hold(at, iced_core::mouse::Button::Right);
        rig.let_go(iced_core::mouse::Button::Right);
        rig.frame();
    };
    for upright in [false, true] {
        let app = App {
            upright,
            ..App::default()
        };
        let mut rig = rig(app, (900.0, 900.0));
        for (tool, entry, said) in [
            ("Open", "Remove Open", "remove open"),
            ("Sort", "Remove Sort", "remove sort"),
        ] {
            right(&mut rig, tool);
            assert_eq!(labels(&mut rig, Role::Menu), [tool]);
            assert!(!rig.app.menu, "not that of the bar");
            assert_eq!(rig.app.said, [""; 0], "and nothing is pressed");
            press(&mut rig, entry);
            assert_eq!(rig.app.said.pop(), Some(said));
            assert!(labels(&mut rig, Role::Menu).is_empty(), "it is gone");
        }
        // Its other menu stays what it was.
        press(&mut rig, "Sort");
        press(&mut rig, "By name");
        assert_eq!(rig.app.said.pop(), Some("by name"));
        right(&mut rig, "New");
        assert!(rig.app.menu, "a tool without one has that of the bar");
    }

    let mut rig = rig(App::default(), (900.0, 300.0));
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    rig.named(Named::ContextMenu);
    assert_eq!(labels(&mut rig, Role::Menu), ["Open"]);
    rig.named(Named::Escape);
    assert!(labels(&mut rig, Role::Menu).is_empty());
    assert_eq!(focused(&mut rig).as_deref(), Some("Open"), "and back");
    assert!(!rig.app.menu);

    // It goes with its tool.
    rig.named(Named::ContextMenu);
    rig.resize((60.0, 300.0));
    assert!(labels(&mut rig, Role::Menu).is_empty());
    rig.resize((900.0, 300.0));
    assert!(labels(&mut rig, Role::Menu).is_empty(), "for good");
}

/// The keyboard goes with what has no room, to the button behind which it is, and comes back.
#[test]
fn the_keyboard_is_not_lost_when_the_bar_gets_narrow() {
    for upright in [false, true] {
        let app = App {
            upright,
            ..App::default()
        };
        let mut rig = rig(app, (900.0, 900.0));
        rig.named(Named::Tab);
        rig.named(Named::Tab);
        rig.named(Named::End);
        assert_eq!(focused(&mut rig).as_deref(), Some("Last"));
        let low = if upright {
            (900.0, 100.0)
        } else {
            (180.0, 900.0)
        };
        rig.resize(low);
        assert_eq!(focused(&mut rig).as_deref(), Some("More tools"));
        let count = nodes(&mut rig).iter().filter(|node| node.focused).count();
        assert_eq!(count, 1);
        rig.named(Named::ArrowLeft);
        rig.named(Named::ArrowRight);
        rig.named(Named::End);
        assert_eq!(focused(&mut rig).as_deref(), Some("More tools"));
        rig.resize((900.0, 900.0));
        let now = focused(&mut rig).expect("still in the bar");
        assert!(ALL.contains(&now.as_str()), "{now}");
        rig.named(Named::Home);
        rig.resize(low);
        assert_eq!(focused(&mut rig).as_deref(), Some("New"), "it still shows");
    }
}

/// An open menu whose tool loses its room goes, and comes not back by itself.
#[test]
fn an_open_menu_goes_with_its_tool() {
    let mut rig = rig(App::default(), (900.0, 300.0));
    press(&mut rig, "Sort");
    assert_eq!(labels(&mut rig, Role::Menu), ["Sort"]);
    rig.resize((180.0, 300.0));
    assert!(labels(&mut rig, Role::Menu).is_empty());
    press(&mut rig, "More tools");
    assert_eq!(labels(&mut rig, Role::Menu), ["More tools"]);
    rig.resize((900.0, 300.0));
    rig.resize((180.0, 300.0));
    assert!(labels(&mut rig, Role::Menu).is_empty());
}

#[test]
fn it_says_what_it_is() {
    let mut rig = rig(
        App {
            bold: true,
            ..App::default()
        },
        (900.0, 300.0),
    );
    assert_eq!(node(&mut rig, "Tools").info.role, Role::Group);
    let new = node(&mut rig, "New").info;
    assert_eq!(new.state.keys.as_deref(), Some("Ctrl+N"));
    assert_eq!(node(&mut rig, "Bold").info.state.checked, Some(true));
    assert_eq!(node(&mut rig, "Sort").info.state.expanded, Some(false));
    assert_eq!(
        node(&mut rig, "Ink").info.state.value.as_deref(),
        Some("Red")
    );
    rig.resize((180.0, 300.0));
    let more = node(&mut rig, "More tools").info.state;
    assert_eq!((more.expanded, more.checked), (Some(false), None));
}

/// Whether a hint follows the pointer, and what is in it.
#[test]
fn an_icon_and_keys_have_a_hint() {
    let mut rig = rig(App::default(), (900.0, 300.0));
    for (label, hint) in [
        ("New", Some("New (Ctrl+N)")),
        ("Open", None),
        ("Sort", Some("Sort")),
    ] {
        let at = node(&mut rig, label).bounds.center();
        rig.point(at);
        rig.now += std::time::Duration::from_millis(500);
        rig.frame();
        let hints = labels(&mut rig, Role::Tooltip);
        assert_eq!(hints.first().map(String::as_str), hint, "{label}");
    }
}

#[test]
fn nothing_is_smaller_than_a_finger_needs_and_all_can_be_read() {
    for icon in [None, Some(24.0), Some(48.0)] {
        for (upright, framed) in [(false, false), (false, true), (true, true)] {
            for size in [(900.0, 900.0), (640.0, 320.0)] {
                let app = App {
                    upright,
                    framed,
                    icon,
                    ..App::default()
                };
                let mut rig = rig(app, size);
                for node in nodes(&mut rig) {
                    if node.info.role == Role::Button {
                        let Point { x, y } = Point::new(node.bounds.width, node.bounds.height);
                        assert!(x >= 24.0 && y >= 24.0, "{} is {x} × {y}", node.info.label);
                    }
                }
                let found = rig.misfits_in(&iced_core::Theme::Light, &[size]);
                assert!(found.is_empty(), "{size:?}: {found:?}");
            }
        }
    }
}

/// All in one bar have one height, whatever they are.
#[test]
fn all_tools_are_equally_high() {
    fn view((density, icon): &(Density, f32)) -> Element<'_, ()> {
        let ways = || vec![Entry::new("Later", Some(())).into()];
        let tools = [
            Tool::new(icon_button(Icon::Add, "New", Some(()))),
            Tool::new(button("Open", Some(())).icon(Icon::Folder)),
            Tool::new(button("Main", Some(())).kind(Kind::Main)),
            Tool::split(button("Send", Some(())), "Ways", ways()),
            Tool::menu(button("Sort", None), ways()),
        ];
        toolbar("Tools", "More", tools)
            .density(*density)
            .icon_size(*icon)
            .into()
    }
    let sizes = [16.0, 24.0, 48.0].map(|icon| Density::ALL.map(|density| (density, icon)));
    for (density, icon) in sizes.into_iter().flatten() {
        let mut rig = Rig::new((density, icon), view, |_, ()| Task::none(), (900.0, 100.0));
        let nodes = rig.result(crate::access::tree()).unwrap_or_default();
        for node in nodes {
            let wanted = density.control().max(icon + 8.0);
            assert_eq!(node.bounds.height, wanted, "{icon}: {}", node.info.label);
        }
    }
}

/// Pictures of the program: one plain colour for each number, which nothing else has.
mod pictures {
    use iced_core::{Color, Length, Theme};
    use iced_widget::{container, space};

    use super::*;
    use crate::icon::Pictures;

    const FIRST: [u8; 3] = [250, 10, 200]; // fixed-colour: to find it in the picture
    const SECOND: [u8; 3] = [10, 250, 60]; // fixed-colour: to find it in the picture

    fn made<'a>() -> Pictures<'a> {
        Pictures::new(|number, _| {
            let [r, g, b] = if number == 1 { FIRST } else { SECOND };
            let color = Color::from_rgb8(r, g, b); // fixed-colour: to find it in the picture
            let spot = container(space()).width(Length::Fill).height(Length::Fill);
            spot.style(move |_| container::background(color)).into()
        })
    }

    /// How wide and high the colour is in the picture, once it is there.
    fn found(rig: &mut Tested, color: [u8; 3]) -> Option<(usize, usize)> {
        let (size, dots) = rig.picture(&Theme::Light, 1.0);
        let width = size.width as usize;
        let has = |dot: &[u8; 4]| dot[..3] == color;
        let lines = dots.chunks_exact(width * 4);
        let lines = lines.map(|line| {
            line.as_chunks::<4>()
                .0
                .iter()
                .filter(|dot| has(dot))
                .count()
        });
        let lines: Vec<_> = lines.filter(|many| *many > 0).collect();
        Some((*lines.iter().max()?, lines.len()))
    }

    fn bar(app: &App) -> Element<'_, Message> {
        let say = |words| Some(Message::Say(words));
        let deep = vec![Entry::new("Deep", say("deep")).picture(2).into()];
        let tools = vec![
            Tool::new(icon_button(Icon::Add, "Program", say("program")).picture(1)),
            Tool::split(button("Send", say("send")).picture(2), "Ways", Vec::new()),
            Tool::menu(button("Menu", None), deep),
        ];
        let bar = toolbar("Tools", "More", tools).icon_size(app.icon.unwrap_or(16.0));
        let shown: Element<'_, Message> = if app.bold {
            bar.pictures(made()).into()
        } else {
            bar.into()
        };
        Window::new(shown).into()
    }

    fn rig(shown: bool, icon: f32, width: f32) -> Tested {
        rcubes_test::load_font(crate::icon::FONT);
        let app = App {
            bold: shown,
            icon: Some(icon),
            ..App::default()
        };
        Rig::new(app, bar, |_, _| Task::none(), (width, 300.0))
    }

    #[test]
    fn they_stand_where_the_icons_would() {
        for size in [16.0, 32.0] {
            let mut bar = rig(true, size, 500.0);
            let wanted = Some((size as usize, size as usize));
            assert_eq!(found(&mut bar, FIRST), wanted);
            assert_eq!(found(&mut bar, SECOND), wanted, "in a tool of two parts");
        }
        assert_eq!(found(&mut rig(false, 16.0, 500.0), FIRST), None);
    }

    #[test]
    fn a_menu_shows_them_too_and_one_without_room_keeps_its_own() {
        use iced_core::keyboard::key::Named;
        let mut bar = rig(true, 16.0, 40.0);
        assert_eq!(found(&mut bar, FIRST), None, "no room");
        bar.named(Named::Tab);
        bar.named(Named::Enter);
        let (wide, high) = found(&mut bar, FIRST).expect("in the menu of the last button");
        assert!(wide == high && wide >= 12, "{wide} {high}");
        let shown = |pictures| {
            let mut bar = rig(pictures, 16.0, 40.0);
            bar.named(Named::Tab);
            bar.named(Named::Enter);
            let nodes = bar.result(crate::access::tree()).expect("nodes");
            nodes
                .iter()
                .map(|node| node.bounds.width)
                .collect::<Vec<_>>()
        };
        assert_eq!(shown(true), shown(false), "nothing else moves");
    }

    #[test]
    fn a_button_alone_and_one_of_a_program_have_theirs() {
        fn view(app: &App) -> Element<'_, Message> {
            let button = button("Program", Some(Message::Bold)).picture(1);
            let look = crate::look::Button::new(iced_widget::button::text).icon(24, 4.0);
            let button = if app.bold { button.look(look) } else { button };
            button.pictured(&made()).into()
        }
        for (own, wanted) in [(false, 16), (true, 24)] {
            let app = App {
                bold: own,
                ..App::default()
            };
            let mut rig = Rig::new(app, view, |_, _| Task::none(), (200.0, 60.0));
            assert_eq!(found(&mut rig, FIRST), Some((wanted, wanted)));
        }
    }
}
