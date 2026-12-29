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
use crate::focus::{HELD, Marked, Window};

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
    rig.press(Key::Character("v".into()), HELD);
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
    rig.press(Key::Character("v".into()), HELD);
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
        rig.press(Key::Character("v".into()), HELD);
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

/// A slider with a look, 200 long and with a knob of 14.
mod own {
    use iced_widget::column;

    use super::*;
    use crate::look::{self, Focus};

    #[derive(Default)]
    struct Own {
        app: App,
        upright: bool,
        reached: bool,
        fine: Option<f64>,
        usual: Option<f64>,
    }

    fn view(own: &Own) -> Element<'_, Message> {
        let mut look = look::Slider::new(iced_widget::slider::default);
        if own.upright {
            look = look.thick(30.0).upright(200);
        }
        if !own.reached {
            look = look.focus(Focus::Program);
        }
        let (app, words) = (&own.app, format!("{} %", own.app.value));
        let mut volume = slider("Volume", app.value, 0.0..=100.0, words)
            .step(5.0)
            .fine(own.fine.unwrap_or(1.0))
            .usual(own.usual.unwrap_or(80.0))
            .on_end(Message::End)
            .width(200)
            .look(look);
        if !app.disabled {
            volume = volume.on_change(Message::Change);
        }
        let page = column![volume, iced_widget::Space::new().height(900)].padding(10);
        Window::new(scrollable(page)).into()
    }

    fn rig(own: Own) -> Rig<Own, Message> {
        Rig::new(
            own,
            view,
            |own, message| update(&mut own.app, message),
            (300.0, 300.0),
        )
    }

    fn held(rig: &mut Rig<Own, Message>, keys: Modifiers) {
        rig.send(Event::Keyboard(keyboard::Event::ModifiersChanged(keys)));
    }

    fn told(rig: &Rig<Own, Message>) -> (&[f64], usize) {
        (&rig.app.app.changes, rig.app.app.ends)
    }

    #[test]
    fn it_is_only_the_line_and_still_says_what_it_is() {
        for (upright, size) in [(false, (200.0, 16.0)), (true, (30.0, 200.0))] {
            let mut rig = rig(Own {
                upright,
                ..Own::default()
            });
            assert!(rig.texts().is_empty(), "{:?}", rig.texts());
            let node = nodes(&mut rig).swap_remove(0);
            let info = node.info;
            assert_eq!((info.role, &*info.label), (Role::Slider, "Volume"));
            assert_eq!(info.state.value.as_deref(), Some("40 %"));
            assert_eq!((node.bounds.width, node.bounds.height), size);
        }
    }

    #[test]
    fn it_does_what_the_slider_of_iced_does() {
        let mut rig = rig(Own::default());
        let at = |part: f32| Point::new(10.0 + 200.0 * part, 18.0);
        // A click on the value itself: nothing changes, and the hand lets go all the same.
        rig.click(at(0.4));
        assert_eq!(told(&rig), (&[][..], 1));
        rig.click(at(0.71));
        rig.click(at(0.71));
        assert_eq!(told(&rig), (&[70.0][..], 3), "no double click");
        held(&mut rig, Modifiers::COMMAND);
        rig.click(at(0.2));
        assert_eq!(told(&rig), (&[70.0, 80.0][..], 3));
        held(&mut rig, Modifiers::empty());

        // The arrows are for the one under the pointer.
        rig.named(Named::ArrowUp);
        assert_eq!(rig.app.app.value, 85.0);
        rig.point(Point::new(150.0, 200.0));
        rig.named(Named::ArrowUp);
        assert_eq!(rig.app.app.value, 85.0);
        rig.now += Duration::from_secs(2);
        rig.frame();
        assert_eq!(rig.app.app.ends, 3, "no end after a key");
    }

    #[test]
    fn the_wheel_moves_it_only_with_ctrl() {
        let mut rig = rig(Own::default());
        held(&mut rig, Modifiers::CTRL);
        rig.wheel(Point::new(100.0, 18.0), 1.0);
        assert_eq!(told(&rig), (&[45.0][..], 0));
        held(&mut rig, Modifiers::empty());
        rig.wheel(Point::new(100.0, 18.0), -1.0);
        assert_eq!(told(&rig), (&[45.0][..], 0));
        let place = nodes(&mut rig).swap_remove(0).bounds;
        assert!(place.y < 0.0, "the page scrolls: {place:?}");
    }

    #[test]
    fn upright_the_highest_value_is_on_top() {
        let mut rig = rig(Own {
            upright: true,
            ..Own::default()
        });
        rig.click(Point::new(20.0, 11.0));
        rig.click(Point::new(20.0, 209.0));
        rig.click(Point::new(20.0, 110.0));
        assert_eq!(told(&rig), (&[100.0, 0.0, 50.0][..], 3));
    }

    #[test]
    fn the_keyboard_reaches_it_only_if_the_program_wants_it() {
        for reached in [true, false] {
            let mut rig = rig(Own {
                reached,
                ..Own::default()
            });
            rig.named(Named::Tab);
            for key in [
                Named::ArrowUp,
                Named::ArrowRight,
                Named::ArrowDown,
                Named::ArrowLeft,
            ] {
                rig.named(key);
            }
            let wanted: &[f64] = if reached {
                &[45.0, 50.0, 45.0, 40.0]
            } else {
                &[]
            };
            assert_eq!(told(&rig), (wanted, 0));
        }
    }

    #[test]
    fn a_disabled_one_hears_of_nothing() {
        let mut rig = rig(Own {
            app: App {
                disabled: true,
                ..App::default()
            },
            ..Own::default()
        });
        rig.click(Point::new(150.0, 18.0));
        rig.named(Named::ArrowUp);
        assert_eq!(told(&rig), (&[][..], 0));
        assert!(nodes(&mut rig)[0].info.state.disabled);
    }

    #[test]
    fn a_step_that_is_none_and_a_usual_value_outside_do_no_harm() {
        for fine in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let mut rig = rig(Own {
                fine: Some(fine),
                usual: Some(150.0),
                ..Own::default()
            });
            held(&mut rig, Modifiers::SHIFT);
            rig.click(Point::new(152.0, 18.0));
            assert_eq!(told(&rig).0, [70.0], "{fine}");
            held(&mut rig, Modifiers::COMMAND);
            rig.click(Point::new(20.0, 18.0));
            assert_eq!(told(&rig).0, [70.0, 100.0], "{fine}");
        }
    }

    #[test]
    fn all_the_keys_of_a_slider_move_the_one_with_the_focus() {
        let mut rig = rig(Own {
            reached: true,
            ..Own::default()
        });
        rig.named(Named::Tab);
        for (key, wanted) in [
            (Named::PageUp, 50.0),
            (Named::PageDown, 40.0),
            (Named::End, 100.0),
            (Named::Home, 0.0),
            (Named::Delete, 80.0),
        ] {
            rig.named(key);
            assert_eq!(rig.app.app.value, wanted, "{key:?}");
        }
        rig.press(Key::Named(Named::ArrowUp), Modifiers::SHIFT);
        assert_eq!(rig.app.app.value, 81.0);
    }

    /// The focus is on one, the pointer over the other.
    #[test]
    fn a_key_moves_one_slider() {
        type Two = [f64; 2];
        fn view(values: &Two) -> Element<'_, (usize, f64)> {
            let one = |at: usize| {
                let look = look::Slider::new(iced_widget::slider::default);
                slider(["Left", "Right"][at], values[at], 0.0..=100.0, "")
                    .on_change(move |value| (at, value))
                    .look(look)
            };
            Window::new(column![one(0), one(1)]).into()
        }
        for focused in [0, 1] {
            let update = |values: &mut Two, (at, value): (usize, f64)| {
                values[at] = value;
                Task::none()
            };
            let mut rig = Rig::new([40.0; 2], view, update, (200.0, 32.0));
            for _ in 0..=focused {
                rig.named(Named::Tab);
            }
            for over in [0, 1] {
                rig.app = [40.0; 2];
                rig.point(Point::new(50.0, if over == 0 { 8.0 } else { 24.0 }));
                rig.named(Named::ArrowUp);
                let mut wanted = [40.0; 2];
                wanted[focused] = 41.0;
                assert_eq!(rig.app, wanted, "focus {focused}, pointer {over}");
            }
        }
    }
}

#[test]
fn only_the_finger_that_took_it_moves_it() {
    let mut rig = rig(App::default());
    let start = at(&mut rig, 40.0);
    let (one, two) = (touch::Finger(1), touch::Finger(2));
    let there = start + Vector::new(20.0, 0.0);
    let away = start + Vector::new(60.0, 0.0);
    rig.send(Event::Touch(touch::Event::FingerPressed {
        id: one,
        position: start,
    }));
    // Both in one frame, and the pointer is at the last of them.
    let both = [(one, there), (two, away)];
    rig.together(
        &both.map(|(id, position)| Event::Touch(touch::Event::FingerMoved { id, position })),
    );
    assert_eq!((rig.app.value, rig.app.ends), (50.0, 0));
    for event in [
        touch::Event::FingerPressed {
            id: two,
            position: away,
        },
        touch::Event::FingerMoved {
            id: two,
            position: start,
        },
        touch::Event::FingerLifted {
            id: two,
            position: start,
        },
    ] {
        rig.send(Event::Touch(event));
    }
    assert_eq!((rig.app.value, rig.app.ends), (50.0, 0));
    rig.send(Event::Touch(touch::Event::FingerMoved {
        id: one,
        position: start,
    }));
    rig.send(Event::Touch(touch::Event::FingerLifted {
        id: one,
        position: start,
    }));
    assert_eq!((rig.app.value, rig.app.ends), (40.0, 1));
}

/// Some systems move the pointer along with the first finger.
#[test]
fn the_pointer_does_not_move_what_a_finger_holds() {
    let mut rig = rig(App::default());
    let start = at(&mut rig, 40.0);
    let away = start + Vector::new(60.0, 0.0);
    let id = touch::Finger(2);
    rig.send(Event::Touch(touch::Event::FingerPressed {
        id,
        position: start,
    }));
    rig.point(away);
    rig.let_go(Button::Left);
    assert_eq!((rig.app.value, rig.app.ends), (40.0, 0));
    let position = start + Vector::new(20.0, 0.0);
    rig.send(Event::Touch(touch::Event::FingerMoved { id, position }));
    assert_eq!(rig.app.value, 50.0);
}
