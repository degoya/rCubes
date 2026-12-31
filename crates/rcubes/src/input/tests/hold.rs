use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::{Event, Point, touch, window};
use iced_runtime::Task;
use iced_widget::{Space, column, scrollable};
use rcubes_test::{Element, Rig};

use super::super::{button, hold, segments};
use super::nodes;
use crate::focus::HELD;
use crate::focus::{Marked, Window};

#[derive(Default)]
struct App {
    said: Vec<(usize, bool)>,
    disabled: bool,
}

type Tested = Rig<App, (usize, bool)>;

fn rig() -> Tested {
    let view = |app: &App| -> Element<'_, (usize, bool)> {
        let one = |at: usize, words: &str| {
            let button = button(Marked::parse(words), (!app.disabled).then_some(()));
            hold(button, move |held| (at, held))
        };
        let both = column![one(0, "&Cue"), one(1, "Push"), Space::new().height(600)];
        Window::new(scrollable(both.spacing(8))).into()
    };
    let update = |app: &mut App, message| {
        app.said.push(message);
        Task::none()
    };
    Rig::new(App::default(), view, update, (200.0, 200.0))
}

fn middle(rig: &mut Tested, at: usize) -> Point {
    nodes(rig)[at].bounds.center()
}

fn said(rig: &mut Tested) -> Vec<(usize, bool)> {
    std::mem::take(&mut rig.app.said)
}

fn up(key: Named) -> Event {
    Event::Keyboard(keyboard::Event::KeyReleased {
        key: Key::Named(key),
        modified_key: Key::Named(key),
        physical_key: keyboard::key::Physical::Unidentified(
            keyboard::key::NativeCode::Unidentified,
        ),
        location: keyboard::Location::Standard,
        modifiers: Modifiers::empty(),
    })
}

#[test]
fn the_mouse_holds_it() {
    let mut rig = rig();
    let at = middle(&mut rig, 0);
    rig.hold(at, Button::Left);
    assert_eq!(said(&mut rig), [(0, true)], "at once");
    rig.point(at + iced_core::Vector::new(2.0, 1.0));
    assert!(said(&mut rig).is_empty());
    rig.let_go(Button::Left);
    assert_eq!(said(&mut rig), [(0, false)]);
    rig.hold(at, Button::Right);
    rig.let_go(Button::Right);
    assert!(said(&mut rig).is_empty());
}

#[test]
fn whatever_ends_it_there_is_one_end() {
    let gone = Point::new(190.0, 190.0);
    let ways: [fn(&mut Tested, Point); 4] = [
        |rig, gone| rig.point(gone),
        |rig, _| rig.send(Event::Window(window::Event::Unfocused)),
        |rig, _| rig.send(Event::Mouse(mouse::Event::CursorLeft)),
        |rig, _| {
            rig.app.disabled = true;
            rig.frame();
        },
    ];
    for (which, way) in ways.into_iter().enumerate() {
        let mut rig = rig();
        let at = middle(&mut rig, 0);
        rig.hold(at, Button::Left);
        way(&mut rig, gone);
        rig.point(at);
        rig.let_go(Button::Left);
        assert_eq!(said(&mut rig), [(0, true), (0, false)], "way {which}");
    }
}

#[test]
fn keys_hold_it_and_do_not_repeat() {
    let mut rig = rig();
    rig.named(Named::Tab);
    for key in [Named::Space, Named::Enter] {
        let down = |repeat| {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(key),
                modified_key: Key::Named(key),
                physical_key: keyboard::key::Physical::Unidentified(
                    keyboard::key::NativeCode::Unidentified,
                ),
                location: keyboard::Location::Standard,
                modifiers: Modifiers::empty(),
                text: None,
                repeat,
            })
        };
        rig.send(down(false));
        assert_eq!(said(&mut rig), [(0, true)], "{key:?}");
        rig.send(down(true));
        rig.send(down(true));
        assert!(said(&mut rig).is_empty(), "{key:?}");
        rig.send(up(key));
        assert_eq!(said(&mut rig), [(0, false)], "{key:?}");
    }
}

#[test]
fn a_letter_presses_and_lets_go() {
    let mut rig = rig();
    rig.press(Key::Character("c".into()), HELD);
    rig.frame();
    assert_eq!(said(&mut rig), [(0, true), (0, false)]);
}

#[test]
fn two_fingers_hold_two() {
    let mut rig = rig();
    let places = [middle(&mut rig, 0), middle(&mut rig, 1)];
    let touched = |rig: &mut Tested, at: usize, event: fn(touch::Finger, Point) -> touch::Event| {
        rig.send(Event::Touch(event(touch::Finger(at as u64), places[at])));
    };
    let down = |id, position| touch::Event::FingerPressed { id, position };
    let lift = |id, position| touch::Event::FingerLifted { id, position };
    for at in [0, 1] {
        rig.point(places[at]);
        touched(&mut rig, at, down);
    }
    assert_eq!(said(&mut rig), [(0, true), (1, true)]);
    touched(&mut rig, 0, lift);
    assert_eq!(said(&mut rig), [(0, false)]);
    rig.send(Event::Touch(touch::Event::FingerMoved {
        id: touch::Finger(1),
        position: Point::new(180.0, 180.0),
    }));
    touched(&mut rig, 1, lift);
    assert_eq!(said(&mut rig), [(1, false)]);
}

#[test]
fn a_disabled_one_says_nothing() {
    let mut rig = rig();
    rig.app.disabled = true;
    rig.frame();
    let at = middle(&mut rig, 0);
    rig.click(at);
    rig.named(Named::Tab);
    rig.named(Named::Space);
    assert!(said(&mut rig).is_empty());
}

#[test]
fn a_name_tells_two_with_the_same_word_apart() {
    let view = |(): &()| -> Element<'_, ()> {
        let one = |name: &str| hold(button("Play", Some(())).name(name), |_| ());
        let choice = segments("Side", [(0, "\u{b7}"), (1, "L")], Some(0))
            .names(["None", "Left"])
            .on_choose(|_| ());
        let both = column![one("Play, left"), one("Play, right"), choice];
        Window::new(both).into()
    };
    let mut rig = Rig::new((), view, |(), ()| Task::none(), (200.0, 200.0));
    let nodes = nodes(&mut rig);
    let labels: Vec<_> = nodes.iter().map(|node| node.info.label.as_str()).collect();
    assert_eq!(labels, ["Play, left", "Play, right", "Side"]);
    assert_eq!(nodes[2].info.state.value.as_deref(), Some("None"));
    // What shows stays.
    let texts = rig.texts();
    assert_eq!(texts.iter().filter(|(words, _)| words == "Play").count(), 2);
}
