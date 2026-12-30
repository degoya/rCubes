use std::time::Duration;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::{Event, Point, Vector, touch};
use iced_runtime::Task;
use iced_widget::{Space, column, scrollable};
use rcubes_test::{Element, Rig};

use super::super::range;
use super::nodes;
use crate::access::Role;
use crate::focus::{HELD, Marked, Window};
use crate::look;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Message {
    Change([f64; 2]),
    End,
}

#[derive(Default)]
struct App {
    value: [f64; 2],
    sent: usize,
    ends: usize,
    crossing: bool,
    disabled: bool,
    /// As in a program that takes the closer end everywhere.
    closer: bool,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Change(value) => (app.value, app.sent) = (value, app.sent + 1),
        Message::End => app.ends += 1,
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let mut price = range(
        Marked::parse("&Price"),
        ["Lowest price", "Highest price"],
        app.value,
        0.0..=100.0,
        |value| format!("{value} €"),
    )
    .step(5.0)
    .fine(0.5)
    .usual([10.0, 90.0])
    .on_end(Message::End)
    // The knobs go over 200 points.
    .width(216);
    if app.crossing {
        price = price.crossing();
    }
    if app.closer {
        price = price.look(look::Range::new(look::RangeStyle::of).closer());
    }
    if !app.disabled {
        price = price.on_change(Message::Change);
    }
    let page = column![price, Space::new().height(900)];
    Window::new(scrollable(page.padding(8))).into()
}

fn rig(from: f64, to: f64) -> Rig<App, Message> {
    of(App {
        value: [from, to],
        ..App::default()
    })
}

fn of(app: App) -> Rig<App, Message> {
    Rig::new(app, view, update, (300.0, 200.0))
}

/// The place on the line for a value from 0 to 100.
fn at(rig: &mut Rig<App, Message>, value: f32) -> Point {
    let here = rig.app.value[0] as f32;
    let knob = nodes(rig)[0].bounds.center();
    knob + Vector::new((value - here) * 2.0, 0.0)
}

fn drag(rig: &mut Rig<App, Message>, from: f32, to: f32) {
    let (from, to) = (at(rig, from), at(rig, to));
    rig.hold(from, Button::Left);
    rig.point(to);
    rig.let_go(Button::Left);
}

fn ctrl(rig: &mut Rig<App, Message>, key: Named) {
    rig.press(Key::Named(key), Modifiers::COMMAND);
}

#[test]
fn each_end_says_what_it_is() {
    let mut rig = rig(20.0, 80.0);
    let nodes = nodes(&mut rig);
    let said: Vec<_> = nodes
        .iter()
        .map(|node| {
            let info = &node.info;
            assert_eq!(info.role, Role::Slider);
            assert_eq!(info.description.as_deref(), Some("Price"));
            (&*info.label, info.state.value.as_deref().unwrap_or(""))
        })
        .collect();
    assert_eq!(said, [("Lowest price", "20 €"), ("Highest price", "80 €")]);
    let texts: Vec<_> = rig.texts().into_iter().map(|(text, _)| text).collect();
    assert!(texts.contains(&"20 €\u{a0}– 80 €".to_owned()), "{texts:?}");
}

#[test]
fn the_keys_move_the_end_with_the_focus() {
    let mut rig = rig(20.0, 30.0);
    rig.press(Key::Character("p".into()), HELD);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.value, [25.0, 30.0]);
    rig.named(Named::End);
    assert_eq!(rig.app.value, [30.0, 30.0], "it does not pass the other");
    rig.named(Named::Tab);
    rig.named(Named::Home);
    assert_eq!(rig.app.value, [30.0, 30.0]);
    rig.named(Named::PageUp);
    rig.press(Key::Named(Named::ArrowLeft), Modifiers::SHIFT);
    assert_eq!(rig.app.value, [30.0, 39.5]);
    rig.named(Named::Delete);
    assert_eq!(rig.app.value, [30.0, 90.0]);
    assert_eq!(rig.app.ends, 1, "with Tab the first one was done");
    rig.now += Duration::from_millis(600);
    rig.frame();
    assert_eq!(rig.app.ends, 2, "and the rest is one thing to undo");
}

#[test]
fn with_ctrl_a_key_moves_both() {
    let mut rig = rig(20.0, 60.0);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    ctrl(&mut rig, Named::ArrowRight);
    assert_eq!(rig.app.value, [25.0, 65.0]);
    ctrl(&mut rig, Named::End);
    assert_eq!(rig.app.value, [60.0, 100.0]);
    ctrl(&mut rig, Named::ArrowRight);
    assert_eq!(
        rig.app.value,
        [60.0, 100.0],
        "the first to arrive stops both"
    );
    ctrl(&mut rig, Named::Delete);
    assert_eq!(rig.app.value, [10.0, 90.0]);
}

#[test]
fn a_drag_takes_one_end_and_stops_at_the_other() {
    let mut rig = rig(20.0, 80.0);
    drag(&mut rig, 21.0, 41.0);
    assert_eq!((rig.app.value, rig.app.ends), ([40.0, 80.0], 1));
    drag(&mut rig, 80.0, 10.0);
    assert_eq!(rig.app.value, [40.0, 40.0]);
}

/// Both lie at one place, also at the end of the line. Either can be taken away from there.
#[test]
fn ends_at_one_place_come_apart_again() {
    for value in [0.0, 50.0, 100.0] {
        for to in [0.0_f32, 100.0] {
            let mut rig = rig(value, value);
            drag(&mut rig, value as f32, to);
            let (value, to) = (value, f64::from(to));
            assert_eq!(rig.app.value, [value.min(to), value.max(to)]);
        }
    }
}

#[test]
fn the_part_between_takes_both_and_a_click_there_the_closer_end() {
    let mut rig = rig(20.0, 60.0);
    drag(&mut rig, 40.0, 61.0);
    assert_eq!((rig.app.value, rig.app.ends), ([40.0, 80.0], 1));
    drag(&mut rig, 60.0, 100.0);
    assert_eq!(rig.app.value, [60.0, 100.0]);
    let near = at(&mut rig, 90.0);
    rig.hold(near, Button::Left);
    assert_eq!(rig.app.value, [60.0, 100.0]);
    rig.let_go(Button::Left);
    assert_eq!((rig.app.value, rig.app.ends), ([60.0, 90.0], 3));
}

#[test]
fn a_program_can_take_the_closer_end_there() {
    let mut rig = of(App {
        value: [20.0, 60.0],
        closer: true,
        ..App::default()
    });
    drag(&mut rig, 45.0, 50.0);
    assert_eq!(rig.app.value, [20.0, 50.0]);
}

#[test]
fn the_wheel_moves_both_and_a_double_click_brings_the_usual() {
    let mut rig = rig(20.0, 60.0);
    let line = at(&mut rig, 90.0);
    rig.wheel(line, 2.0);
    assert_eq!(rig.app.value, [30.0, 70.0]);
    rig.click(line);
    rig.click(line);
    assert_eq!(rig.app.value, [10.0, 90.0]);
}

#[test]
fn crossing_ends_keep_their_direction() {
    let mut rig = of(App {
        value: [80.0, 20.0],
        crossing: true,
        ..App::default()
    });
    let line = at(&mut rig, 50.0);
    rig.wheel(line, 10.0);
    assert_eq!(rig.app.value, [100.0, 40.0]);
    rig.named(Named::Tab);
    rig.named(Named::Home);
    assert_eq!(rig.app.value, [0.0, 40.0]);
    drag(&mut rig, 0.0, 100.0);
    assert_eq!(rig.app.value, [100.0, 40.0]);
}

#[test]
fn one_finger_moves_an_end() {
    let mut rig = rig(20.0, 80.0);
    let (from, to) = (at(&mut rig, 20.0), at(&mut rig, 40.0));
    let (id, other) = (touch::Finger(1), touch::Finger(2));
    rig.point(from);
    rig.send(Event::Touch(touch::Event::FingerPressed {
        id,
        position: from,
    }));
    rig.send(Event::Touch(touch::Event::FingerMoved {
        id: other,
        position: to + Vector::new(60.0, 0.0),
    }));
    rig.send(Event::Touch(touch::Event::FingerMoved { id, position: to }));
    rig.send(Event::Touch(touch::Event::FingerLifted {
        id,
        position: to,
    }));
    assert_eq!((rig.app.value, rig.app.ends), ([40.0, 80.0], 1));
}

#[test]
fn a_disabled_one_stays() {
    let mut rig = of(App {
        value: [20.0, 80.0],
        disabled: true,
        ..App::default()
    });
    let far = at(&mut rig, 5.0);
    rig.click(far);
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    assert_eq!((rig.app.sent, rig.app.ends), (0, 0));
    assert!(nodes(&mut rig).iter().all(|node| node.info.state.disabled));
    assert_eq!(rig.interaction(), mouse::Interaction::default());
}

#[test]
fn ends_in_the_wrong_order_are_put_right() {
    let mut rig = rig(80.0, 20.0);
    let values = nodes(&mut rig)
        .into_iter()
        .map(|node| node.info.state.value);
    let values: Vec<_> = values.flatten().collect();
    assert_eq!(values, ["20 €", "80 €"]);
}

/// Shift in the middle of a drag is finer and makes no leap.
#[test]
fn shift_is_finer() {
    let mut rig = rig(20.0, 80.0);
    let from = at(&mut rig, 20.0);
    rig.hold(from, Button::Left);
    let shift = keyboard::Event::ModifiersChanged(Modifiers::SHIFT);
    rig.send(Event::Keyboard(shift));
    rig.point(from + Vector::new(30.0, 0.0));
    assert_eq!(rig.app.value, [21.5, 80.0]);
}
