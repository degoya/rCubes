//! Buttons that stay pressed, groups, options beside each other, two parts, links, back and forward.

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::{Event, Point, Size, Theme, mouse, touch};
use iced_runtime::Task;
use iced_widget::{Column, button::Status, column, container};
use rcubes_test::{Element, Rig};

use crate::access::{Node, Role};
use crate::float::{Entry, Menu};
use crate::focus::Window;
use crate::icon::Icon;
use crate::input::button::{Part as Stands, standing};
use crate::input::{
    Kind, back_forward, button, button_group, icon_button, link, linked_text, radio, segments,
    split_button,
};
use crate::look;
use crate::theme::{Colors, Density, Rgb, Role as Colour};

#[derive(Default)]
struct App {
    said: Vec<String>,
    bold: bool,
    view: usize,
    open: bool,
    disabled: bool,
    last: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Say(&'static str),
    Bold,
    View(usize),
    Open(bool),
}

type Tested = Rig<App, Message>;

const VIEWS: [(usize, &str); 3] = [(0, "Day"), (1, "Week"), (2, "Month")];

fn view(app: &App) -> Element<'_, Message> {
    let may = |message| (!app.disabled).then_some(message);
    let say = |words| may(Message::Say(words));
    let views = segments("Shows", VIEWS, Some(app.view)).id("views");
    let views = if app.disabled {
        views
    } else {
        views.on_choose(Message::View)
    };
    let send = button("Send", say("send")).kind(Kind::Main);
    let send = split_button(send, "Ways to send", may(Message::Open(true))).open(app.open);
    let ways = || {
        let later = Entry::new("Later", Some(Message::Say("later")));
        vec![later.into(), Entry::new("Never", None).into()]
    };
    let text = linked_text([
        "Read the ".into(),
        link("terms", say("terms")).into(),
        " and the ".into(),
        link("rules of the house", say("rules")).into(),
        ".".into(),
    ]);
    let content = column![
        button("Star", may(Message::Bold)).on(app.bold),
        button_group(
            "Style",
            [
                icon_button(Icon::Edit, "Bold", may(Message::Bold)).on(app.bold),
                button("Wide", say("wide")),
                button("Low", say("low")).on(false),
            ],
        ),
        views,
        Menu::new(
            send,
            "Ways to send",
            app.open.then(ways),
            Message::Open(false)
        ),
        link("Help", say("help")),
        text,
        back_forward(
            ["Back", "Forward"],
            [say("back"), may(Message::Say("on")).filter(|_| !app.last)]
        ),
    ];
    Window::new(iced_widget::scrollable(content.spacing(12).padding(8))).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Say(words) => app.said.push(words.to_owned()),
        Message::Bold => app.bold = !app.bold,
        Message::View(view) => app.view = view,
        Message::Open(open) => app.open = open,
    }
    Task::none()
}

fn rig(app: App) -> Tested {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new(app, view, update, (420.0, 460.0))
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

#[track_caller]
fn lead(rig: &mut Tested, label: &str) {
    for _ in 0..30 {
        if focused(rig).as_deref() == Some(label) {
            return;
        }
        rig.named(Named::Tab);
    }
    panic!("Tab does not reach {label}");
}

#[test]
fn each_says_what_it_is_and_how() {
    let mut rig = rig(App {
        bold: true,
        view: 1,
        ..App::default()
    });
    let star = node(&mut rig, "Star").info;
    assert_eq!((star.role, star.state.checked), (Role::Button, Some(true)));
    assert_eq!(node(&mut rig, "Style").info.role, Role::Group);
    assert_eq!(node(&mut rig, "Bold").info.state.checked, Some(true));
    assert_eq!(node(&mut rig, "Low").info.state.checked, Some(false));
    assert_eq!(node(&mut rig, "Wide").info.state.checked, None);
    let shows = node(&mut rig, "Shows").info;
    assert_eq!(shows.role, Role::Radio);
    assert_eq!(shows.state.value.as_deref(), Some("Week"));
    assert_eq!(shows.state.position, Some((2, 3)));
    let arrow = node(&mut rig, "Ways to send").info;
    assert_eq!(arrow.state.expanded, Some(false));
    assert_eq!(arrow.state.checked, None);
    for words in ["Help", "terms", "rules of the house"] {
        assert_eq!(node(&mut rig, words).info.role, Role::Link);
    }
    assert_eq!(node(&mut rig, "Forward").info.role, Role::Button);
}

#[test]
fn nothing_to_click_is_too_small_also_in_the_lowest_height() {
    let mut rig = rig(App::default());
    for node in nodes(&mut rig) {
        let Size { width, height } = node.bounds.size();
        assert!(width >= 24.0 && height >= 24.0, "{node:?}");
    }
}

#[test]
fn what_is_disabled_says_so_and_does_nothing() {
    let mut rig = rig(App {
        disabled: true,
        bold: true,
        ..App::default()
    });
    for node in nodes(&mut rig) {
        if node.info.role != Role::Group {
            assert!(node.info.state.disabled, "{node:?}");
            rig.click(node.bounds.center());
        }
    }
    rig.named(Named::Tab);
    rig.press(Key::Named(Named::ArrowDown), Modifiers::ALT);
    assert_eq!(focused(&mut rig), None);
    assert!(rig.app.said.is_empty() && rig.app.bold && rig.app.view == 0 && !rig.app.open);
}

#[test]
fn enter_and_space_switch_and_the_focus_stays() {
    let mut rig = rig(App::default());
    lead(&mut rig, "Star");
    rig.named(Named::Space);
    assert!(rig.app.bold);
    rig.named(Named::Enter);
    assert!(!rig.app.bold);
    assert_eq!(focused(&mut rig).as_deref(), Some("Star"));
}

#[test]
fn the_arrows_go_through_a_group() {
    let mut rig = rig(App::default());
    lead(&mut rig, "Bold");
    let mut way = Vec::new();
    for key in [
        Named::ArrowRight,
        Named::ArrowRight,
        Named::ArrowRight,
        Named::ArrowLeft,
    ] {
        rig.named(key);
        way.extend(focused(&mut rig));
    }
    assert_eq!(way, ["Wide", "Low", "Bold", "Low"]);
}

#[test]
fn options_are_one_stop_and_the_arrows_choose() {
    let mut rig = rig(App::default());
    lead(&mut rig, "Shows");
    rig.named(Named::ArrowRight);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.view, 2);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.view, 2, "it stops at the end");
    rig.named(Named::ArrowLeft);
    assert_eq!(
        (rig.app.view, focused(&mut rig).as_deref()),
        (1, Some("Shows"))
    );
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig).as_deref(), Some("Send"));
    let at = rig.find("Day");
    rig.click(at);
    assert_eq!(rig.app.view, 0);
}

#[test]
fn a_split_button_acts_with_one_part_and_opens_with_the_other() {
    let mut rig = rig(App::default());
    let at = rig.find("Send");
    rig.click(at);
    assert_eq!((rig.app.said.len(), rig.app.open), (1, false));
    let arrow = node(&mut rig, "Ways to send").bounds.center();
    rig.click(arrow);
    assert!(rig.app.open);
    assert_eq!(
        node(&mut rig, "Ways to send").info.state.expanded,
        Some(true)
    );
    let menu = rig.find("Later");
    assert!(menu.y > arrow.y);
    rig.click(arrow);
    assert!(!rig.app.open, "the arrow closes it again");
    rig.click(arrow);
    let later = rig.find("Later");
    rig.click(later);
    assert_eq!(
        (&*rig.app.said, rig.app.open),
        (&["send".to_owned(), "later".to_owned()][..], false)
    );
}

#[test]
fn alt_with_an_arrow_opens_from_both_parts_and_enter_acts() {
    for (part, key, modifiers) in [
        ("Send", Named::ArrowDown, Modifiers::ALT),
        ("Ways to send", Named::ArrowDown, Modifiers::ALT),
        ("Send", Named::F4, Modifiers::empty()),
    ] {
        let mut rig = rig(App::default());
        lead(&mut rig, part);
        rig.press(Key::Named(key), modifiers);
        assert!(rig.app.open, "{part} {key:?}");
        assert!(rig.app.said.is_empty());
        rig.named(Named::Escape);
        assert!(!rig.app.open);
        assert_eq!(focused(&mut rig).as_deref(), Some(part));
    }
    let mut rig = rig(App::default());
    lead(&mut rig, "Send");
    rig.named(Named::Enter);
    rig.named(Named::Space);
    assert_eq!(rig.app.said, ["send", "send"]);
    rig.named(Named::ArrowDown);
    assert!(!rig.app.open, "an arrow alone opens nothing");
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(rig.app.open);
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowUp);
    rig.named(Named::Enter);
    assert_eq!(rig.app.said.last().map(String::as_str), Some("later"));
}

#[test]
fn a_link_in_a_text_is_pressed_on_each_of_its_lines_and_nowhere_else() {
    let mut rig = rig(App::default());
    rig.resize((120.0, 620.0));
    let link = node(&mut rig, "rules of the house").bounds;
    assert!(link.height > 40.0, "it goes over two lines: {link:?}");
    let mut hits = Vec::new();
    for x in (0..10).map(|x| 10.0 + x as f32 * 10.0) {
        for y in [link.y + 6.0, link.y + link.height - 6.0] {
            rig.point(Point::new(x, y));
            let over = rig.interaction() == mouse::Interaction::Pointer;
            rig.app.said.clear();
            rig.click(Point::new(x, y));
            assert_eq!(over, !rig.app.said.is_empty(), "{x} {y}");
            hits.push((y > link.center_y(), rig.app.said.first().cloned()));
        }
    }
    for below in [false, true] {
        let rules = hits
            .iter()
            .filter(|(line, said)| *line == below && said.as_deref() == Some("rules"));
        let rules = rules.count();
        assert!((1..10).contains(&rules), "{below}: {hits:?}");
    }
    lead(&mut rig, "rules of the house");
    rig.app.said.clear();
    rig.named(Named::Enter);
    assert_eq!(rig.app.said, ["rules"]);
}

#[test]
fn back_and_forward_are_a_row_and_a_disabled_one_is_passed_over() {
    let mut rig = rig(App::default());
    lead(&mut rig, "Back");
    rig.named(Named::Enter);
    rig.named(Named::ArrowRight);
    rig.named(Named::Space);
    assert_eq!(rig.app.said, ["back", "on"]);
    rig.app.last = true;
    rig.frame();
    assert!(node(&mut rig, "Forward").info.state.disabled);
    lead(&mut rig, "Back");
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig).as_deref(), Some("Back"));
}

#[test]
fn one_finger_is_enough_and_a_second_changes_nothing() {
    let mut rig = rig(App::default());
    let (first, second) = (touch::Finger(1), touch::Finger(2));
    let down = |id, position| Event::Touch(touch::Event::FingerPressed { id, position });
    let up = |id, position| Event::Touch(touch::Event::FingerLifted { id, position });
    let away = Point::new(400.0, 440.0);
    for (label, said) in [
        ("Wide", "wide"),
        ("Send", "send"),
        ("Help", "help"),
        ("Back", "back"),
    ] {
        let at = node(&mut rig, label).bounds.center();
        rig.app.said.clear();
        rig.send(down(first, at));
        rig.send(down(second, away));
        rig.send(up(second, away));
        assert!(rig.app.said.is_empty(), "{label}");
        rig.send(up(first, at));
        assert_eq!(rig.app.said, [said]);
        rig.send(down(first, at));
        rig.send(up(first, away));
        rig.send(down(first, at));
        rig.send(down(second, at));
        rig.send(up(second, at));
        rig.send(up(first, at));
        assert_eq!(
            rig.app.said,
            [said, said],
            "two fingers on it are one press"
        );
    }
    let week = rig.find("Week");
    rig.send(down(first, week));
    rig.send(down(second, away));
    rig.send(up(second, away));
    rig.send(up(first, week));
    assert_eq!(rig.app.view, 1);
}

#[test]
fn all_can_be_read_in_a_narrow_window() {
    for size in [(420.0, 460.0), (260.0, 300.0)] {
        for disabled in [false, true] {
            let mut rig = rig(App {
                disabled,
                ..App::default()
            });
            let found = rig.misfits_in(&iced_core::Theme::Light, &[size]);
            assert!(found.is_empty(), "{size:?}: {found:?}");
            rig.resize(size);
            for node in nodes(&mut rig) {
                let right = node.bounds.x + node.bounds.width;
                assert!(right <= size.0 + 0.5, "{size:?}: {node:?}");
            }
        }
    }
}

/// A row of the program with what this family has: the arrows go through all of it.
#[test]
fn the_parts_work_in_the_row_of_another_block() {
    fn view((): &()) -> Element<'_, ()> {
        let split = split_button(button("Send", Some(())), "Ways", Some(()));
        let all = iced_widget::row![
            button("Pin", Some(())).on(true),
            split,
            button_group("Style", [button("A", Some(())), button("B", Some(()))]),
            button("End", Some(())),
        ];
        Window::new(crate::input::segments::in_row(all, None)).into()
    }
    let mut rig = Rig::new((), view, |(), ()| Task::none(), (500.0, 60.0));
    rig.named(Named::Tab);
    let mut way = Vec::new();
    for _ in 0..7 {
        let nodes = rig.result(crate::access::tree()).unwrap_or_default();
        way.extend(
            nodes
                .into_iter()
                .find(|node| node.focused)
                .map(|node| node.info.label),
        );
        rig.named(Named::ArrowRight);
    }
    assert_eq!(way, ["Pin", "Send", "Ways", "A", "B", "End", "Pin"]);
}

#[test]
fn every_look_can_be_read_and_says_without_colours_what_is_on() {
    let solid = |color: iced_core::Color| {
        let [red, green, blue, _] = color.into_rgba8();
        Rgb([red, green, blue])
    };
    for colors in Colors::ALL {
        for kind in [Kind::Main, Kind::Secondary, Kind::Quiet, Kind::Danger] {
            for part in [Stands::Alone, Stands::InGroup, Stands::Acts, Stands::Opens] {
                for status in [Status::Active, Status::Hovered, Status::Pressed] {
                    let [off, on] =
                        [false, true].map(|on| standing(&colors, (kind, part), on, status));
                    for style in [off, on] {
                        let ground = match style.background {
                            Some(iced_core::Background::Color(color)) => solid(color),
                            _ => colors.get(Colour::Surface),
                        };
                        let seen = solid(style.text_color).contrast(ground);
                        assert!(seen >= 4.5, "{kind:?} {part:?} {status:?}: {seen}");
                    }
                    assert!(on.border.width > off.border.width, "a thicker edge");
                    let edge = solid(on.border.color);
                    for ground in [Colour::Surface, Colour::Background, Colour::Selection] {
                        let seen = edge.contrast(colors.get(ground));
                        assert!(seen >= 3.0, "{ground:?} {status:?}: {seen}");
                    }
                }
            }
        }
    }
}

#[test]
fn all_heights_are_those_of_a_button() {
    fn view((): &()) -> Element<'_, ()> {
        let rows = Density::ALL.map(|density| {
            let one = || button("One", Some(())).density(density);
            iced_widget::row![
                one(),
                one().on(true),
                split_button(one(), "Ways", Some(())),
                container(button_group("Group", [one()]).density(density)),
                segments("Segments", [((), "One")], None)
                    .on_choose(|()| ())
                    .density(density),
            ]
            .into()
        });
        Column::with_children(rows).into()
    }
    let mut rig = Rig::new((), view, |(), ()| Task::none(), (500.0, 200.0));
    let heights = rig.result(crate::access::tree()).unwrap_or_default();
    let heights: Vec<_> = heights.iter().map(|node| node.bounds.height).collect();
    let wanted = Density::ALL.map(|density| [density.control(); 7]).concat();
    assert_eq!(heights, wanted);
}

#[test]
fn radio_buttons_with_a_look_are_those_of_iced() {
    fn iced(_: &()) -> Element<'_, i32> {
        let one = |at: i32, name: &'static str| {
            iced_widget::radio(name, at, Some(1), |at| at)
                .size(14)
                .text_size(13)
                .text_wrapping(iced_core::text::Wrapping::WordOrGlyph)
                .width(iced_core::Length::Fill)
                .style(iced_widget::radio::default)
        };
        container(column![one(1, "Small"), one(2, "Large")].spacing(6))
            .width(200)
            .into()
    }
    fn ours(_: &()) -> Element<'_, i32> {
        let look = look::Radio::new(iced_widget::radio::default);
        let look = look.size(14.0).text(13).spacing(6.0);
        let one = radio("Size", [(1, "Small"), (2, "Large")], Some(1));
        container(one.bare().look(look).on_choose(|at| at))
            .width(200)
            .into()
    }
    let picture = |view| {
        let mut rig = Rig::new((), view, |(), _| Task::none(), (200.0, 80.0));
        rig.picture(&Theme::Dark, 1.0).1
    };
    assert_eq!(picture(iced), picture(ours));
}

#[test]
fn radio_buttons_can_stand_beside_each_other() {
    let view = |(): &()| -> Element<'_, i32> {
        let one = radio("Size", [(1, "Small"), (2, "Large")], Some(1));
        container(one.beside(16.0).on_choose(|at| at)).into()
    };
    let mut rig = Rig::new((), view, |(), _| Task::none(), (300.0, 80.0));
    let texts = rig.texts();
    let place = |words: &str| {
        let found = texts.iter().find(|(one, _)| one == words);
        found.expect("the words").1
    };
    assert!((place("Small").y - place("Large").y).abs() < 0.5);
    assert!(place("Small").x < place("Large").x);
    assert!(place("Size").y < place("Small").y);
}
