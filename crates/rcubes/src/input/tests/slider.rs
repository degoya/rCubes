use std::time::Duration;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::{Event, Point, Rectangle, Theme, Vector, touch};
use iced_runtime::Task;
use iced_widget::{column, scrollable};
use rcubes_test::{Element, Rig};

use super::super::{field, slider};
use super::nodes;
use crate::access::{Node, Role};
use crate::focus::{Marked, Window};

struct App {
    value: f64,
    range: (f64, f64),
    changes: Vec<f64>,
    ends: usize,
    disabled: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            value: 40.0,
            range: (0.0, 100.0),
            changes: Vec::new(),
            ends: 0,
            disabled: false,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Change(f64),
    End,
    Name,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Change(value) => {
            app.value = value;
            app.changes.push(value);
        }
        Message::End => app.ends += 1,
        Message::Name => {}
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let mut volume = slider(
        Marked::parse("&Volume"),
        app.value,
        app.range.0..=app.range.1,
        format!("{} %", app.value),
    )
    .step(5.0)
    .fine(0.5)
    .usual(80.0)
    .on_end(Message::End)
    // The knob goes over 200 points.
    .width(216);
    if !app.disabled {
        volume = volume.on_change(Message::Change);
    }
    let name = field("Name", "").on_input(|_| Message::Name);
    Window::new(scrollable(
        column![volume, name, iced_widget::Space::new().height(900)].padding(8),
    ))
    .into()
}

fn rig(app: App) -> Rig<App, Message> {
    Rig::new(app, view, update, (300.0, 200.0))
}

fn volume(rig: &mut Rig<App, Message>) -> Node {
    nodes(rig).swap_remove(0)
}

/// The middle of the knob at a value from 0 to 100.
fn at(rig: &mut Rig<App, Message>, value: f32) -> Point {
    let place = volume(rig).bounds;
    Point::new(place.x + 8.0 + value * 2.0, place.center_y())
}

/// Lets the time go on.
fn rest(rig: &mut Rig<App, Message>) {
    rig.now += Duration::from_millis(600);
    rig.frame();
}

fn shift(rig: &mut Rig<App, Message>, held: bool) {
    let keys = if held {
        Modifiers::SHIFT
    } else {
        Modifiers::empty()
    };
    rig.send(Event::Keyboard(keyboard::Event::ModifiersChanged(keys)));
}

#[test]
fn it_says_what_it_is() {
    let mut rig = rig(App::default());
    let node = volume(&mut rig);
    assert_eq!(
        (node.info.role, &*node.info.label),
        (Role::Slider, "Volume")
    );
    assert_eq!(node.info.state.value.as_deref(), Some("40 %"));
    assert!(!node.info.state.disabled);
    let texts = rig.texts().into_iter().map(|(text, _)| text);
    let texts: Vec<_> = texts.collect();
    assert!(texts.contains(&"40 %".to_owned()), "{texts:?}");
}

#[test]
fn a_drag_is_one_thing_to_undo() {
    let mut rig = rig(App::default());
    let start = at(&mut rig, 41.0);
    rig.hold(start, Button::Left);
    assert!(rig.app.changes.is_empty(), "to take the knob moves nothing");
    // Below the line the hand still holds it.
    rig.point(start + Vector::new(20.0, 90.0));
    rig.point(start + Vector::new(24.0, 90.0));
    rig.point(start + Vector::new(900.0, 0.0));
    rig.point(start + Vector::new(-40.0, 0.0));
    rest(&mut rig);
    assert_eq!(
        (&*rig.app.changes, rig.app.ends),
        (&[50.0, 100.0, 20.0][..], 0)
    );
    rig.let_go(Button::Left);
    assert_eq!(rig.app.ends, 1);
    rig.point(start);
    rest(&mut rig);
    assert_eq!((rig.app.value, rig.app.ends), (20.0, 1));
}

#[test]
fn a_click_that_changes_nothing_has_no_end() {
    let mut rig = rig(App::default());
    let knob = at(&mut rig, 40.0);
    rig.click(knob);
    assert_eq!((rig.app.changes.len(), rig.app.ends), (0, 0));
    let far = at(&mut rig, 71.0);
    rig.click(far);
    assert_eq!((rig.app.value, rig.app.ends), (70.0, 1));
}

#[test]
fn a_drag_with_shift_is_finer_and_makes_no_leap() {
    let mut rig = rig(App::default());
    let start = at(&mut rig, 40.0);
    rig.hold(start, Button::Left);
    rig.point(start + Vector::new(40.0, 0.0));
    assert_eq!(rig.app.value, 60.0);
    shift(&mut rig, true);
    assert_eq!(rig.app.value, 60.0);
    rig.point(start + Vector::new(70.0, 0.0));
    assert_eq!(rig.app.value, 61.5);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.ends, 1);
}

#[test]
fn a_double_click_brings_the_usual_value() {
    let mut rig = rig(App::default());
    let knob = at(&mut rig, 40.0);
    rig.click(knob);
    rig.click(knob);
    assert_eq!((&*rig.app.changes, rig.app.ends), (&[80.0][..], 1));
}

#[test]
fn a_finger_drags_it_too() {
    let mut rig = rig(App::default());
    let start = at(&mut rig, 40.0);
    let id = touch::Finger(1);
    rig.point(start);
    rig.send(Event::Touch(touch::Event::FingerPressed {
        id,
        position: start,
    }));
    let position = start + Vector::new(20.0, 0.0);
    rig.point(position);
    rig.send(Event::Touch(touch::Event::FingerMoved { id, position }));
    rig.send(Event::Touch(touch::Event::FingerLost { id, position }));
    assert_eq!((rig.app.value, rig.app.ends), (50.0, 1));
}

#[test]
fn the_keys_move_it_and_end_once() {
    let mut rig = rig(App::default());
    rig.named(Named::ArrowRight);
    assert!(rig.app.changes.is_empty(), "it has no focus");
    rig.press(Key::Character("v".into()), Modifiers::ALT);
    assert!(volume(&mut rig).focused);
    for (key, wanted) in [
        (Named::ArrowUp, 45.0),
        (Named::ArrowRight, 50.0),
        (Named::ArrowDown, 45.0),
        (Named::ArrowLeft, 40.0),
        (Named::PageUp, 50.0),
        (Named::PageDown, 40.0),
        (Named::End, 100.0),
        (Named::ArrowUp, 100.0),
        (Named::Home, 0.0),
        (Named::Delete, 80.0),
    ] {
        rig.named(key);
        assert_eq!(rig.app.value, wanted, "{key:?}");
    }
    rig.press(Key::Named(Named::ArrowUp), Modifiers::SHIFT);
    assert_eq!((rig.app.value, rig.app.ends), (80.5, 0));
    rest(&mut rig);
    rest(&mut rig);
    assert_eq!(rig.app.ends, 1);
    assert_eq!(rig.restless(), None);

    rig.press(Key::Named(Named::ArrowUp), Modifiers::CTRL);
    assert_eq!(rig.app.value, 80.5);
    // Another key does not wait.
    rig.named(Named::ArrowUp);
    rig.named(Named::Tab);
    assert_eq!((rig.app.value, rig.app.ends), (85.5, 2));
}

#[test]
fn the_wheel_moves_it_and_not_the_page() {
    let mut rig = rig(App::default());
    let before = volume(&mut rig).bounds;
    let middle = before.center();
    rig.wheel(middle, 1.0);
    rig.wheel(middle, 2.0);
    assert_eq!((rig.app.value, rig.app.ends), (55.0, 0));
    rig.wheel(middle, -99.0);
    rig.wheel(middle, -1.0);
    assert_eq!(rig.app.value, 0.0);
    assert_eq!(
        volume(&mut rig).bounds,
        before,
        "the page stays at the end, too"
    );
    // A click after it is a thing of its own.
    let far = at(&mut rig, 50.0);
    rig.hold(far, Button::Left);
    assert_eq!((rig.app.value, rig.app.ends), (50.0, 1));
    rig.wheel(far, 1.0);
    assert_eq!(rig.app.value, 50.0, "the hand holds it");
    rig.let_go(Button::Left);
    assert_eq!(rig.app.ends, 2);
}

/// Who scrolls a page must not change what comes under the pointer on the way.
#[test]
fn a_page_that_is_scrolled_goes_on_over_it() {
    let mut rig = rig(App::default());
    let middle = volume(&mut rig).bounds.center();
    rig.wheel(Point::new(middle.x, 150.0), -5.0);
    assert!(volume(&mut rig).bounds.y < 0.0, "the page is scrolled");
    for _ in 0..12 {
        rig.wheel(middle, 1.0);
    }
    assert!(volume(&mut rig).bounds.contains(middle), "it came back");
    assert_eq!((rig.app.value, rig.app.ends), (40.0, 0));
}

/// A program that does not take a value over keeps its own one.
#[test]
fn the_program_decides_the_value() {
    let refuse = |app: &mut App, message| {
        if let Message::Change(value) = message {
            app.changes.push(value);
        }
        Task::none()
    };
    let mut rig = Rig::new(App::default(), view, refuse, (300.0, 200.0));
    rig.press(Key::Character("v".into()), Modifiers::ALT);
    rig.named(Named::ArrowUp);
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.changes, [45.0, 45.0]);
}

#[test]
fn a_disabled_one_does_nothing() {
    for (disabled, range) in [
        (true, (0.0, 100.0)),
        (false, (0.0, 0.0)),
        (false, (0.0, f64::INFINITY)),
        (false, (f64::NAN, 1.0)),
    ] {
        let mut rig = rig(App {
            disabled,
            range,
            ..App::default()
        });
        let node = volume(&mut rig);
        assert!(node.info.state.disabled, "{range:?}");
        rig.click(node.bounds.center());
        rig.named(Named::Tab);
        assert!(!volume(&mut rig).focused);
        rest(&mut rig);
        assert_eq!((rig.app.changes.len(), rig.app.ends), (0, 0));
        let _ = rig.picture(&Theme::Light, 1.0);
    }
}

/// The program may lock it in the middle of a drag. What was changed still gets its end.
#[test]
fn a_drag_ends_when_it_is_disabled() {
    let mut rig = rig(App::default());
    let start = at(&mut rig, 40.0);
    rig.hold(start, Button::Left);
    rig.point(start + Vector::new(20.0, 0.0));
    rig.app.disabled = true;
    rig.point(start + Vector::new(40.0, 0.0));
    rig.let_go(Button::Left);
    rig.app.disabled = false;
    rig.point(start);
    assert_eq!((&*rig.app.changes, rig.app.ends), (&[50.0][..], 1));
}

#[test]
fn a_value_that_is_no_number_is_drawn_and_can_be_put_right() {
    for (value, wanted) in [(f64::NAN, 5.0), (f64::INFINITY, 95.0), (-7.0, 5.0)] {
        let mut rig = rig(App {
            value,
            ..App::default()
        });
        let _ = rig.picture(&Theme::Light, 1.0);
        rig.press(Key::Character("v".into()), Modifiers::ALT);
        let key = if value > 0.0 {
            Named::ArrowDown
        } else {
            Named::ArrowUp
        };
        rig.named(key);
        assert_eq!(rig.app.value, wanted);
    }
}

#[test]
fn the_pointer_shows_that_it_can_be_taken() {
    let mut rig = rig(App::default());
    let place: Rectangle = volume(&mut rig).bounds;
    rig.point(place.center());
    let shown = rig.picture(&Theme::Light, 1.0).1;
    rig.point(Point::new(290.0, 190.0));
    assert_ne!(rig.picture(&Theme::Light, 1.0).1, shown);
    rig.send(Event::Mouse(mouse::Event::CursorLeft));
}
