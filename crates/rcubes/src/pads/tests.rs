use std::time::Duration;

use iced_core::keyboard::{Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::widget::operation::{Operation as _, Outcome, black_box};
use iced_core::{Event as Input, Point, Theme, Vector, keyboard, touch, window};
use iced_runtime::Task;
use iced_widget::container;
use rcubes_test::{Element, Rig};

use super::{empty, pad, pads};
use crate::access;
use crate::focus::Window;
use crate::look;
use crate::theme::{Colors, Rgb, Role};

const RED: Rgb = Rgb([240, 150, 150]);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Message {
    Hold(usize, bool),
    Other(usize),
}

use Message::{Hold, Other};

#[derive(Default)]
struct App {
    heard: Vec<Message>,
    long: bool,
}

type Tested = Rig<App, Message>;

/// Four beside each other, 94 wide with 8 between them, and six in all.
fn view(app: &App) -> Element<'_, Message> {
    let keys = [
        pad("1", "Intro").color(RED),
        pad("2", "Drop").color(RED).on(true),
        empty("3", "Empty"),
        pad("4", "End").enabled(false),
        empty("5", "Empty"),
        pad("6", "Out"),
    ];
    let mut all = pads("Places", 4, keys).on_hold(Hold).on_other(Other);
    if app.long {
        all = all.long_hold();
    }
    Window::new(container(all).width(400)).into()
}

fn rig(long: bool) -> Tested {
    let update = |app: &mut App, message| {
        app.heard.push(message);
        Task::none()
    };
    let app = App {
        long,
        ..App::default()
    };
    let mut rig = Rig::new(app, view, update, (400.0, 130.0));
    // One clock for both, however busy the machine is.
    rig.now = crate::clock::now();
    rig
}

fn at(nth: usize) -> Point {
    let (column, line) = ((nth % 4) as f32, (nth / 4) as f32);
    Point::new(47.0 + column * 102.0, 28.0 + line * 64.0)
}

fn finger(id: u64, position: Point, down: bool) -> Input {
    let id = touch::Finger(id);
    Input::Touch(if down {
        touch::Event::FingerPressed { id, position }
    } else {
        touch::Event::FingerLifted { id, position }
    })
}

#[test]
fn a_key_acts_when_it_goes_down() {
    let mut rig = rig(false);
    rig.hold(at(5), Button::Left);
    assert_eq!(rig.app.heard, [Hold(5, true)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.heard, [Hold(5, true), Hold(5, false)]);
    rig.app.heard.clear();
    rig.click(at(3));
    assert!(rig.app.heard.is_empty(), "it is disabled");
    rig.hold(at(0), Button::Left);
    rig.point(at(1));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.heard, [Hold(0, true), Hold(0, false)]);
    rig.app.heard.clear();
    rig.hold(at(0), Button::Left);
    rig.send(Input::Window(window::Event::Unfocused));
    assert_eq!(rig.app.heard, [Hold(0, true), Hold(0, false)]);
}

#[test]
fn several_fingers_hold_several() {
    let mut rig = rig(false);
    for (id, nth, down) in [(1, 0, true), (2, 1, true), (1, 0, false), (2, 1, false)] {
        rig.point(at(nth));
        rig.send(finger(id, at(nth), down));
    }
    let wanted = [Hold(0, true), Hold(1, true), Hold(0, false), Hold(1, false)];
    assert_eq!(rig.app.heard, wanted);
}

#[test]
fn the_other_thing_does_not_press_it() {
    let mut rig = rig(false);
    rig.hold(at(0), Button::Right);
    rig.let_go(Button::Right);
    assert_eq!(rig.app.heard, [Other(0)]);
    rig.app.heard.clear();
    let shift = keyboard::Event::ModifiersChanged(Modifiers::SHIFT);
    rig.send(Input::Keyboard(shift));
    rig.click(at(1));
    let none = keyboard::Event::ModifiersChanged(Modifiers::empty());
    rig.send(Input::Keyboard(none));
    rig.hold(at(3), Button::Right);
    assert_eq!(rig.app.heard, [Other(1)], "the fourth is disabled");
    rig.app.heard.clear();
    rig.named(Named::Tab);
    rig.named(Named::Delete);
    assert!(matches!(rig.app.heard[..], [Other(_)]));
}

#[test]
fn a_long_hold_does_it_once_and_only_if_wanted() {
    for long in [false, true] {
        let mut rig = rig(long);
        rig.hold(at(0), Button::Left);
        rig.now += Duration::from_millis(400);
        rig.frame();
        assert_eq!(rig.app.heard, [Hold(0, true)]);
        for _ in 0..2 {
            rig.now += Duration::from_millis(400);
            rig.frame();
        }
        rig.let_go(Button::Left);
        let others = rig.app.heard.iter().filter(|heard| **heard == Other(0));
        assert_eq!(others.count(), usize::from(long));
        assert_eq!(rig.app.heard.last(), Some(&Hold(0, false)));
    }
}

#[test]
fn the_arrows_go_through_the_grid_and_space_holds() {
    let mut rig = rig(false);
    rig.named(Named::Tab);
    for (key, nth) in [
        (Named::Home, 0),
        (Named::ArrowRight, 1),
        (Named::ArrowDown, 5),
        (Named::ArrowLeft, 4),
        (Named::ArrowUp, 0),
        (Named::End, 5),
    ] {
        rig.named(key);
        rig.app.heard.clear();
        rig.named(Named::Space);
        assert_eq!(rig.app.heard.first(), Some(&Hold(nth, true)), "{key:?}");
        let up = keyboard::Event::KeyReleased {
            key: keyboard::Key::Named(Named::Space),
            modified_key: keyboard::Key::Named(Named::Space),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Space),
            location: keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
        };
        rig.send(Input::Keyboard(up));
        assert_eq!(rig.app.heard, [Hold(nth, true), Hold(nth, false)]);
    }
}

#[test]
fn they_say_and_show_what_they_are() {
    let mut rig = rig(false);
    let all = rig.result(access::tree()).expect("the grid");
    let keys = all.iter().filter(|one| one.info.label != "Places");
    let keys: Vec<_> = keys.collect();
    let labels: Vec<_> = keys.iter().map(|one| one.info.label.as_str()).collect();
    assert_eq!(labels, ["1 Intro", "2 Drop", "3", "4 End", "5", "6 Out"]);
    assert_eq!(keys[2].info.state.value.as_deref(), Some("Empty"));
    assert!(keys[3].info.state.disabled);
    let (size, dots) = rig.picture(&Theme::Dark, 1.0);
    let ground = |nth: usize| {
        let at = at(nth) + Vector::new(35.0, 0.0);
        let place = (at.y as usize * size.width as usize + at.x as usize) * 4;
        Rgb([dots[place], dots[place + 1], dots[place + 2]])
    };
    let role = |role| Colors::of(&Theme::Dark).get(role);
    assert_eq!(ground(0), role(Role::Surface));
    assert_eq!(ground(1), RED);
    assert_eq!(ground(2), role(Role::Background));
}

#[test]
fn at_rest_nothing_is_painted() {
    assert_eq!(rig(true).restless(), None);
}

#[test]
fn a_look_of_the_program_has_the_number_alone() {
    let view = |(): &()| -> Element<'_, Message> {
        let look = look::Pads::new(|_, status| {
            let ground = status.color.unwrap_or(Rgb([0, 0, 0]));
            container::background(iced_core::Color::from(ground))
        });
        let keys = [pad("1", "Intro").color(RED), empty("2", "Empty")];
        let all = pads("Places", 2, keys).height(20.0);
        let all = all.look(look.number(18.0)).on_hold(Hold);
        container(all).width(200).into()
    };
    let mut rig = Rig::new((), view, |(), _| Task::none(), (200.0, 60.0));
    let texts = rig.texts();
    let words: Vec<_> = texts.iter().map(|(words, _)| words.as_str()).collect();
    assert_eq!(words, ["1", "2"], "no name");
    let mut tree = access::tree();
    rig.operate(&mut black_box(&mut tree));
    let Outcome::Some(nodes) = tree.finish() else {
        panic!("no nodes");
    };
    assert!(nodes.iter().any(|node| node.info.label == "1 Intro"));
    // All of the first one has its colour though it is not on, and it is 28 high.
    let (size, dots) = rig.picture(&Theme::Dark, 1.0);
    let at = |x: usize, y: usize| {
        let at = (y * size.width as usize + x) * 4;
        Rgb([dots[at], dots[at + 1], dots[at + 2]])
    };
    assert_eq!([at(1, 1), at(90, 26)], [RED; 2]);
    assert_ne!(at(1, 30), RED);
}

#[test]
fn a_pad_has_a_hint_and_says_that_it_could_be_on() {
    struct App {
        tip: bool,
        heard: Vec<bool>,
    }
    let view = |app: &App| -> Element<'_, bool> {
        let first = pad("1", "Lake").on(false);
        let first = if app.tip {
            first.tip("Lake in the morning")
        } else {
            first
        };
        let all = pads("Pictures", 2, [first, pad("2", "Hill")]).on_hold(|_, down| down);
        container(all).width(200).into()
    };
    let update = |app: &mut App, down| {
        app.heard.push(down);
        Task::none()
    };
    let (tip, heard) = (true, Vec::new());
    let mut rig = Rig::new(App { tip, heard }, view, update, (300.0, 200.0));
    let nodes = |rig: &mut Rig<App, bool>| rig.result(access::tree()).expect("at once");
    let checked = |rig: &mut Rig<App, bool>, label: &str| {
        let found = nodes(rig).into_iter().find(|node| node.info.label == label);
        found.expect(label).info.state.checked
    };
    assert_eq!(checked(&mut rig, "1 Lake"), Some(false));
    assert_eq!(checked(&mut rig, "2 Hill"), None, "nobody said that it can");
    rig.point(Point::new(40.0, 20.0));
    rig.frame();
    rig.now += std::time::Duration::from_secs(1);
    rig.frame();
    let shows = |rig: &mut Rig<App, bool>| {
        let nodes = nodes(rig).into_iter();
        let mut hints = nodes.filter(|node| node.info.role == access::Role::Tooltip);
        hints.any(|hint| hint.info.label == "Lake in the morning")
    };
    assert!(shows(&mut rig));
    // A hint that goes lets go of nothing.
    rig.hold(Point::new(40.0, 20.0), Button::Left);
    rig.app.tip = false;
    rig.frame();
    assert_eq!(rig.app.heard, [true]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.heard, [true, false]);
}
