//! The slider that stands, has a middle and marks.

use std::time::Duration;

use iced_core::keyboard::{Modifiers, key::Named};
use iced_core::mouse::{Button, ScrollDelta};
use iced_core::{Event, Point, Rectangle, Theme, keyboard, mouse, touch};
use iced_runtime::Task;
use iced_widget::{container, row};
use rcubes_test::{Element, Rig};

use super::super::{segments, slider};
use super::nodes;
use crate::clock::pass;
use crate::focus::Window;
use crate::theme::Rgb;

#[derive(Default)]
struct App {
    value: f64,
    changes: Vec<f64>,
    ends: usize,
    lies: bool,
    bare: bool,
    reversed: bool,
    disabled: bool,
}

#[derive(Debug, Clone)]
enum Message {
    To(f64),
    End,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::To(value) => {
            app.value = value;
            app.changes.push(value);
        }
        Message::End => app.ends += 1,
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let words = format!("{} dB", app.value);
    let marks = [
        (10.0, "+10"),
        (-10.0, "-10"),
        (0.0, "0"),
        (0.4, "close"),
        (5.0, ""),
        (99.0, "outside"),
    ];
    let mut fader = slider("Gain", app.value, -10.0..=10.0, words)
        .step(0.1)
        .usual(0.0)
        .zero(0.0)
        .marks(marks)
        .on_end(Message::End);
    fader = if app.lies {
        fader.width(216)
    } else {
        // The knob goes over 200 points.
        fader.upright(216)
    };
    if app.reversed {
        fader = fader.reversed().page(4.0).thick(44.0);
    }
    if app.bare {
        fader = fader.bare();
    }
    if !app.disabled {
        fader = fader.on_change(Message::To);
    }
    Window::new(row![fader].padding(8)).into()
}

fn rig(app: App) -> Rig<App, Message> {
    Rig::new(app, view, update, (300.0, 320.0))
}

fn place(rig: &mut Rig<App, Message>) -> Rectangle {
    nodes(rig).swap_remove(0).bounds
}

/// The middle of the knob at a value.
fn at(rig: &mut Rig<App, Message>, value: f32) -> Point {
    let place = place(rig);
    let way = 8.0 + (value + 10.0) * 10.0;
    if rig.app.lies {
        Point::new(place.x + way, place.center_y())
    } else {
        Point::new(place.center_x(), place.y + place.height - way)
    }
}

#[test]
fn it_stands_and_up_is_more() {
    let mut rig = rig(App::default());
    let bounds = place(&mut rig);
    assert!(bounds.height == 216.0 && bounds.width < 50.0, "{bounds:?}");
    let to = at(&mut rig, 6.0);
    rig.click(to);
    assert_eq!((rig.app.value, rig.app.ends), (6.0, 1));
    // So long that the next click is no double one.
    pass(Duration::from_secs(1));
    // How far to the side the hand is does not matter.
    let from = at(&mut rig, 6.0);
    rig.hold(from, Button::Left);
    rig.point(Point::new(from.x + 80.0, from.y + 30.0));
    assert_eq!(rig.app.value, 3.0);
    rig.point(Point::new(from.x, from.y - 900.0));
    assert_eq!(rig.app.value, 10.0);
    rig.point(Point::new(from.x, 900.0));
    assert_eq!(rig.app.value, -10.0);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.ends, 2);
}

#[test]
fn the_keys_and_the_wheel_go_as_on_a_line() {
    let mut rig = rig(App::default());
    rig.named(Named::Tab);
    for (key, wanted) in [
        (Named::ArrowUp, 0.1),
        (Named::ArrowRight, 0.2),
        (Named::ArrowDown, 0.1),
        (Named::PageUp, 2.1),
        (Named::End, 10.0),
        (Named::Home, -10.0),
        (Named::Delete, 0.0),
    ] {
        rig.named(key);
        assert_eq!(rig.app.value, wanted, "{key:?}");
    }
    let over = at(&mut rig, 0.0);
    rig.point(over);
    rig.send(Event::Mouse(mouse::Event::WheelScrolled {
        delta: ScrollDelta::Lines { x: 0.0, y: 2.0 },
    }));
    assert_eq!(rig.app.value, 0.2);
}

#[test]
fn a_drag_stops_at_the_middle_but_not_with_shift() {
    for lies in [false, true] {
        let mut rig = rig(App {
            value: 5.0,
            lies,
            ..App::default()
        });
        let from = at(&mut rig, 5.0);
        rig.hold(from, Button::Left);
        let near = at(&mut rig, 0.3);
        rig.point(near);
        assert_eq!(rig.app.value, 0.0, "lies: {lies}");
        let beside = at(&mut rig, 0.6);
        rig.point(beside);
        assert_eq!(rig.app.value, 0.6);
        let held = keyboard::Event::ModifiersChanged(Modifiers::SHIFT);
        rig.send(Event::Keyboard(held));
        let near = at(&mut rig, -3.0);
        rig.point(near);
        assert_eq!(rig.app.value, 0.2, "a tenth of the way");
    }
}

#[test]
fn a_double_click_brings_the_usual_value_back() {
    let mut rig = rig(App {
        value: 7.0,
        ..App::default()
    });
    let knob = at(&mut rig, 7.0);
    rig.click(knob);
    rig.click(knob);
    assert_eq!(rig.app.changes, [0.0]);
}

#[test]
fn two_fingers_hold_two_of_them() {
    let view = |values: &[f64; 2]| -> Element<'_, (usize, f64)> {
        let one = |at: usize| {
            slider(format!("{at}"), values[at], 0.0..=100.0, "")
                .upright(216)
                .on_change(move |value| (at, value))
        };
        row![one(0), one(1)].spacing(20).into()
    };
    let update = |values: &mut [f64; 2], (at, value): (usize, f64)| {
        values[at] = value;
        Task::none()
    };
    let mut rig = Rig::new([0.0, 0.0], view, update, (300.0, 320.0));
    let places: Vec<_> = nodes(&mut rig)
        .into_iter()
        .map(|node| node.bounds)
        .collect();
    let at = |which: usize, value: f32| {
        let place = places[which];
        let y = place.y + place.height - 8.0 - value * 2.0;
        Point::new(place.center_x(), y)
    };
    for which in [0, 1] {
        rig.send(Event::Touch(touch::Event::FingerPressed {
            id: touch::Finger(which as u64),
            position: at(which, 0.0),
        }));
    }
    for (which, value) in [(0, 30.0), (1, 80.0), (0, 40.0)] {
        rig.send(Event::Touch(touch::Event::FingerMoved {
            id: touch::Finger(which as u64),
            position: at(which, value),
        }));
    }
    assert_eq!(rig.app, [40.0, 80.0]);
}

#[test]
fn marks_stand_at_their_values_and_the_first_ones_win() {
    for lies in [false, true] {
        let mut rig = rig(App {
            lies,
            ..App::default()
        });
        let line = place(&mut rig);
        let texts = rig.texts();
        let find = |words: &str| texts.iter().find(|(text, _)| text == words);
        let zero = find("0").expect("the middle").1;
        let (at, middle) = if lies {
            (zero.center_x(), line.center_x())
        } else {
            (zero.center_y(), line.center_y())
        };
        assert!((at - middle).abs() <= 1.0, "{zero:?} at {line:?}");
        assert!(find("+10").is_some() && find("-10").is_some());
        assert!(find("close").is_none() && find("outside").is_none());
        for (_, place) in &texts {
            assert!(place.y >= 0.0 && place.x >= 0.0, "{place:?}");
        }
    }
}

#[test]
fn a_bare_one_still_says_what_it_is() {
    let mut rig = rig(App {
        bare: true,
        ..App::default()
    });
    assert!(
        rig.texts()
            .iter()
            .all(|(text, _)| text != "Gain" && text != "0 dB")
    );
    let node = nodes(&mut rig).swap_remove(0);
    assert_eq!(&*node.info.label, "Gain");
    assert_eq!(node.info.state.value.as_deref(), Some("0 dB"));
}

#[test]
fn a_disabled_one_stays() {
    let mut rig = rig(App {
        disabled: true,
        ..App::default()
    });
    let to = at(&mut rig, 6.0);
    rig.click(to);
    assert!(rig.app.changes.is_empty());
}

#[test]
fn a_reversed_one_goes_where_the_keys_point() {
    for lies in [false, true] {
        let mut rig = rig(App {
            lies,
            reversed: true,
            ..App::default()
        });
        let bounds = place(&mut rig);
        assert_eq!(if lies { bounds.height } else { bounds.width }, 44.0);
        // Where 6 is on a usual one.
        let to = at(&mut rig, 6.0);
        rig.click(to);
        assert_eq!(rig.app.value, -6.0, "lies: {lies}");
        // So long that the next click is no double one.
        pass(Duration::from_secs(1));
        let (knob, on) = (at(&mut rig, 6.0), at(&mut rig, 7.0));
        rig.hold(knob, Button::Left);
        rig.point(on);
        rig.let_go(Button::Left);
        assert_eq!(rig.app.value, -7.0);
        rig.named(Named::Tab);
        for (key, wanted) in [
            (Named::ArrowUp, -7.1),
            (Named::ArrowLeft, -7.0),
            (Named::PageDown, -3.0),
            (Named::PageUp, -7.0),
        ] {
            rig.named(key);
            assert_eq!(rig.app.value, wanted, "{key:?}");
        }
        rig.wheel(knob, 1.0);
        assert_eq!(rig.app.value, -7.1);
        let texts = rig.texts();
        let find = |words| texts.iter().find(|(text, _)| text == words).expect(words).1;
        let (low, high) = (find("-10"), find("+10"));
        assert!(if lies { low.x > high.x } else { low.y < high.y });
    }
}

#[test]
fn it_can_have_the_colour_of_what_it_belongs_to() {
    let red = Rgb([190, 40, 40]);
    let view = |_: &()| -> Element<'_, ()> {
        let one = slider("Gain", 100.0, 0.0..=100.0, "").bare().width(100);
        row![one.tint(Rgb([190, 40, 40])).on_change(|_| ())].into()
    };
    let mut rig = Rig::new((), view, |(), ()| Task::none(), (100.0, 40.0));
    let (size, dots) = rig.picture(&Theme::Light, 1.0);
    let at = (14 * size.width as usize + 30) * 4;
    assert_eq!(Rgb([dots[at], dots[at + 1], dots[at + 2]]), red);
}

#[test]
fn equal_segments_share_a_narrow_width() {
    let view = |_: &()| -> Element<'_, u8> {
        let all = [(0, "A"), (1, "Wi"), (2, "B")];
        let one = segments("Side", all, Some(0)).equal().on_choose(|to| to);
        container(one).width(120).into()
    };
    let mut rig = Rig::new((), view, |(), _| Task::none(), (200.0, 90.0));
    let places: Vec<_> = rig.texts().into_iter().map(|(_, at)| at).collect();
    assert_eq!(places.len(), 3);
    for (nth, at) in places.iter().enumerate() {
        assert_eq!(at.center_y(), places[0].center_y());
        assert!(
            (at.center_x() - (20.0 + 40.0 * nth as f32)).abs() < 1.5,
            "{at:?}"
        );
    }
}
