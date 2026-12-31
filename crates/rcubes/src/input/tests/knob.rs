use std::time::Duration;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button, ScrollDelta};
use iced_core::{Event, Point, Theme, Vector, touch};
use iced_runtime::Task;
use iced_widget::{Space, column, scrollable};
use rcubes_test::{Element, Rig};

use super::super::edit_menu::{english, kept_down};
use super::super::{Numbers, Separators, knob, knobs, slider};
use super::nodes;
use crate::access::{Node, Role};
use crate::focus::{HELD, Marked, Window};
use crate::look::{self, Focus, KnobStyle};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Message {
    Change(f64),
    End,
}
use Message::{Change, End};

struct App {
    value: f64,
    range: (f64, f64),
    sent: Vec<Message>,
    disabled: bool,
    /// The program has the keyboard, and wants each end.
    program: bool,
    /// Its fields have a menu.
    menu: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            value: 70.0,
            range: (0.0, 100.0),
            sent: Vec::new(),
            disabled: false,
            program: false,
            menu: false,
        }
    }
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    app.sent.push(message);
    if let Change(value) = message {
        app.value = value;
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let numbers = Numbers::new(Separators::GERMAN).units(&["%"]);
    let mut depth = knob(
        Marked::parse("&Depth"),
        app.value,
        app.range.0..=app.range.1,
        format!("{} %", app.value),
    )
    .usual(20.0)
    .on_end(End);
    if !app.disabled {
        depth = depth.on_change(Change);
    }
    let depth = if app.program {
        let look = look::Knob::new(KnobStyle::of);
        depth.bare().look(look.always_ends().focus(Focus::Program))
    } else {
        depth.fine(0.1).typed("Depth in percent", numbers)
    };
    let page = column![depth, Space::new().height(900)].padding(8);
    let window = Window::new(scrollable(page));
    if app.menu {
        window.field_menu(&english()).into()
    } else {
        window.into()
    }
}

fn rig(app: App) -> Rig<App, Message> {
    Rig::new(app, view, update, (300.0, 300.0))
}

fn program() -> Rig<App, Message> {
    rig(App {
        program: true,
        ..App::default()
    })
}

fn both() -> [Rig<App, Message>; 2] {
    [rig(App::default()), program()]
}

fn depth(rig: &mut Rig<App, Message>) -> Node {
    let mut nodes = nodes(rig).into_iter();
    let found = nodes.find(|node| node.info.role == Role::Slider);
    found.expect("a knob")
}

fn middle(rig: &mut Rig<App, Message>) -> Point {
    depth(rig).bounds.center()
}

fn field(rig: &mut Rig<App, Message>) -> Node {
    let mut nodes = nodes(rig).into_iter();
    let found = nodes.find(|node| node.info.role == Role::Field);
    found.expect("a field")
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

/// What was sent since the last look.
fn sent(rig: &mut Rig<App, Message>) -> Vec<Message> {
    std::mem::take(&mut rig.app.sent)
}

#[test]
fn it_says_what_it_is() {
    let mut rig = rig(App::default());
    let node = depth(&mut rig);
    assert_eq!(&*node.info.label, "Depth");
    assert_eq!(node.info.state.value.as_deref(), Some("70 %"));
    let field = field(&mut rig);
    assert_eq!(&*field.info.label, "Depth in percent");
    assert_eq!(field.info.state.value.as_deref(), Some("70 %"));
}

#[test]
fn it_turns_with_the_mouse() {
    for mut rig in both() {
        let at = middle(&mut rig);
        let drag = |rig: &mut Rig<App, Message>, way: Vector| {
            rig.hold(at, Button::Left);
            rig.point(at + way);
            rig.let_go(Button::Left);
            sent(rig)
        };
        // 200 points are the whole way. A hand that drifts aside changes nothing.
        assert_eq!(drag(&mut rig, Vector::new(0.0, 80.0)), [Change(30.0), End]);
        let aside = Vector::new(90.0, -40.0);
        assert_eq!(drag(&mut rig, aside), [Change(50.0), End]);
        // With Shift it needs ten times the way.
        shift(&mut rig, true);
        let up = Vector::new(0.0, -100.0);
        assert_eq!(drag(&mut rig, up), [Change(55.0), End]);
        shift(&mut rig, false);
        // At the end it turns back at once.
        rig.hold(at, Button::Left);
        rig.point(at + Vector::new(0.0, -700.0));
        assert_eq!(rig.app.value, 100.0);
        rig.point(at + Vector::new(0.0, -680.0));
        assert_eq!(rig.app.value, 90.0);
        rig.let_go(Button::Left);
        // Whoever lets go moves nothing any more.
        rig.point(at);
        rest(&mut rig);
        assert_eq!(sent(&mut rig), [Change(100.0), Change(90.0), End]);
    }
}

#[test]
fn small_ways_add_up() {
    let mut rig = rig(App::default());
    let at = middle(&mut rig);
    rig.hold(at, Button::Left);
    for way in 1_u8..=6 {
        rig.point(at - Vector::new(0.0, f32::from(way) * 0.5));
    }
    assert_eq!(rig.app.value, 72.0, "1.5 and up");
}

#[test]
fn a_click_ends_only_where_the_program_wants_it() {
    for (mut rig, wanted) in both().into_iter().zip([&[][..], &[End]]) {
        let at = middle(&mut rig);
        rig.click(at);
        assert_eq!(sent(&mut rig), wanted);
    }
}

#[test]
fn a_double_click_brings_the_usual_value() {
    for mut rig in both() {
        let at = middle(&mut rig);
        rig.click(at);
        assert_eq!(rig.app.value, 70.0);
        let _ = sent(&mut rig);
        rig.click(at);
        assert_eq!(sent(&mut rig), [Change(20.0), End]);
    }
}

#[test]
fn after_a_drag_a_click_is_no_double_click() {
    let mut rig = rig(App::default());
    let at = middle(&mut rig);
    rig.hold(at, Button::Left);
    rig.point(at + Vector::new(0.0, 2.0));
    rig.let_go(Button::Left);
    rig.click(at + Vector::new(0.0, 2.0));
    assert_eq!(rig.app.value, 69.0);
}

#[test]
fn the_wheel_turns_it_and_scrolls_nothing() {
    for mut rig in both() {
        let at = middle(&mut rig);
        let before = depth(&mut rig).bounds;
        for _ in 0..3 {
            rig.wheel(at, -1.0);
        }
        assert_eq!(rig.app.value, 67.0);
        rest(&mut rig);
        rest(&mut rig);
        assert_eq!(rig.app.sent.last(), Some(&End));
        assert_eq!(rig.app.sent.len(), 4);
        let _ = sent(&mut rig);
        // A drag right after it is another thing.
        rig.wheel(at, 2.0);
        rig.hold(at, Button::Left);
        rig.wheel(at, 5.0);
        rig.point(at - Vector::new(0.0, 20.0));
        rig.let_go(Button::Left);
        assert_eq!(sent(&mut rig), [Change(69.0), End, Change(79.0), End]);
        // Nor does it scroll at the end.
        rig.wheel(at, 99.0);
        rig.wheel(at, 1.0);
        assert_eq!(rig.app.value, 100.0);
        assert_eq!(depth(&mut rig).bounds, before);
    }
}

/// A window may draw nothing for a while. The pause counts from the turn, not from the next frame.
#[test]
fn the_first_frame_after_the_pause_ends_a_turn() {
    for mut rig in both() {
        let at = middle(&mut rig);
        rig.point(at);
        // Without the frame that `send` lets follow.
        let delta = ScrollDelta::Lines { x: 0.0, y: 1.0 };
        let messages = rig.ask(Event::Mouse(mouse::Event::WheelScrolled { delta }));
        rig.carry_out(messages);
        rig.now = crate::clock::now() + Duration::from_secs(1);
        rig.frame();
        assert_eq!(sent(&mut rig), [Change(71.0), End]);
    }
}

/// A double click after the wheel is one thing with it, however long the hand stays.
#[test]
fn a_double_click_goes_on_with_the_wheel_where_the_program_has_the_keys() {
    let mut rig = program();
    let at = middle(&mut rig);
    rig.click(at);
    rig.wheel(at, 1.0);
    let _ = sent(&mut rig);
    rig.hold(at, Button::Left);
    rest(&mut rig);
    rest(&mut rig);
    assert_eq!(sent(&mut rig), [Change(20.0)]);
    rig.let_go(Button::Left);
    assert_eq!(sent(&mut rig), [End]);
}

/// The pause has its length also when the next frame is late, or the clock of the frames is ahead.
#[test]
fn the_pause_is_as_long_as_it_should_be() {
    for mut rig in both() {
        let at = middle(&mut rig);
        rig.point(at);
        let delta = ScrollDelta::Lines { x: 0.0, y: 1.0 };
        let turn = Event::Mouse(mouse::Event::WheelScrolled { delta });
        let messages = rig.ask(turn.clone());
        rig.carry_out(messages);
        let turned = rig.now.max(crate::clock::now());
        for (after, wanted) in [(300, &[Change(71.0)][..]), (490, &[]), (510, &[End])] {
            rig.now = turned + Duration::from_millis(after);
            rig.frame();
            assert_eq!(sent(&mut rig), wanted, "{after}");
        }
        rig.now += Duration::from_secs(60);
        rig.frame();
        rig.send(turn);
        assert_eq!(sent(&mut rig), [Change(72.0)]);
        rest(&mut rig);
        assert_eq!(sent(&mut rig), [End]);
    }
}

#[test]
fn a_touchpad_adds_up_and_only_a_finer_one_goes_aside() {
    for (mut rig, aside) in both().into_iter().zip([70.2, 70.0]) {
        let at = middle(&mut rig);
        rig.point(at);
        let turn = |rig: &mut Rig<App, Message>, delta| {
            rig.send(Event::Mouse(mouse::Event::WheelScrolled { delta }));
        };
        shift(&mut rig, true);
        turn(&mut rig, ScrollDelta::Lines { x: 2.0, y: 0.0 });
        assert_eq!(rig.app.value, aside);
        shift(&mut rig, false);
        for _ in 0..3 {
            turn(&mut rig, ScrollDelta::Pixels { x: 0.0, y: 8.0 });
        }
        assert_eq!(rig.app.value, aside + 1.0);
    }
}

#[test]
fn the_keys_turn_it_and_end_once() {
    let mut rig = rig(App::default());
    let at = middle(&mut rig);
    rig.point(at);
    rig.named(Named::ArrowUp);
    assert_eq!(sent(&mut rig), [], "it has no focus");
    rig.press(Key::Character("d".into()), HELD);
    assert!(depth(&mut rig).focused);
    for (key, wanted) in [
        (Named::ArrowUp, 71.0),
        (Named::ArrowRight, 72.0),
        (Named::ArrowDown, 71.0),
        (Named::ArrowLeft, 70.0),
        (Named::PageUp, 80.0),
        (Named::PageDown, 70.0),
        (Named::End, 100.0),
        (Named::Home, 0.0),
        (Named::Delete, 20.0),
    ] {
        rig.named(key);
        assert_eq!(rig.app.value, wanted, "{key:?}");
    }
    rig.press(Key::Named(Named::ArrowUp), Modifiers::SHIFT);
    assert_eq!(rig.app.value, 20.1);
    rest(&mut rig);
    rest(&mut rig);
    let ends = rig.app.sent.iter().filter(|sent| **sent == End);
    assert_eq!(ends.count(), 1);
    assert_eq!(rig.restless(), None);
    rig.press(Key::Named(Named::ArrowUp), Modifiers::CTRL);
    assert_eq!(rig.app.value, 20.1);
}

#[test]
fn where_the_program_has_the_keys_they_turn_what_the_pointer_is_over() {
    let mut rig = program();
    rig.named(Named::Tab);
    assert!(!depth(&mut rig).focused);
    rig.named(Named::ArrowUp);
    assert_eq!(sent(&mut rig), []);
    let at = middle(&mut rig);
    rig.point(at);
    for key in [Named::ArrowUp, Named::ArrowUp, Named::ArrowDown] {
        rig.named(key);
    }
    // They are not for it, and do not end anything.
    for key in [Named::ArrowLeft, Named::Home, Named::Space] {
        rig.named(key);
    }
    let turned = [Change(71.0), Change(72.0), Change(71.0)];
    assert_eq!(sent(&mut rig), turned);
    rest(&mut rig);
    rest(&mut rig);
    assert_eq!(sent(&mut rig), [End]);
    assert_eq!(rig.restless(), None);
}

#[test]
fn a_finger_turns_it_and_a_second_one_does_not() {
    let mut rig = rig(App::default());
    let at = middle(&mut rig);
    let finger = |rig: &mut Rig<App, Message>, id, what: &str, position| {
        let id = touch::Finger(id);
        rig.point(position);
        rig.send(Event::Touch(match what {
            "down" => touch::Event::FingerPressed { id, position },
            "moves" => touch::Event::FingerMoved { id, position },
            _ => touch::Event::FingerLifted { id, position },
        }));
    };
    finger(&mut rig, 1, "down", at);
    finger(&mut rig, 1, "moves", at + Vector::new(0.0, 20.0));
    finger(&mut rig, 2, "down", at);
    finger(&mut rig, 2, "moves", at + Vector::new(0.0, 90.0));
    finger(&mut rig, 2, "up", at + Vector::new(0.0, 90.0));
    assert_eq!(sent(&mut rig), [Change(60.0)]);
    finger(&mut rig, 1, "moves", at + Vector::new(0.0, 40.0));
    finger(&mut rig, 1, "up", at);
    assert_eq!(sent(&mut rig), [Change(50.0), End]);
}

#[test]
fn a_number_can_be_typed() {
    let mut rig = rig(App::default());
    let at = field(&mut rig).bounds.center();
    rig.click(at);
    rig.write("42,5 %");
    assert_eq!(sent(&mut rig), [], "not before Enter");
    rig.named(Named::Enter);
    assert_eq!(sent(&mut rig), [Change(42.5), End]);
    // Outside of the ends it is the end, and it counts when the focus goes on, too.
    rig.press(Key::Character("d".into()), HELD);
    rig.named(Named::Tab);
    assert!(field(&mut rig).focused);
    rig.write("300");
    rig.named(Named::Tab);
    rig.frame();
    assert_eq!(sent(&mut rig), [Change(100.0), End]);
    for nothing in ["", "x", "1.0.0"] {
        rig.click(at);
        rig.write(nothing);
        rig.named(Named::Enter);
        rig.named(Named::Escape);
    }
    rig.click(at);
    rig.write("7");
    rig.named(Named::Escape);
    rig.frame();
    assert_eq!(sent(&mut rig), []);
}

#[test]
fn what_is_typed_for_a_number_is_taken_back() {
    let mut rig = rig(App::default());
    let at = field(&mut rig).bounds.center();
    rig.click(at);
    rig.write("42,5");
    rig.press(Key::Character("z".into()), Modifiers::COMMAND);
    rig.named(Named::Enter);
    assert_eq!(sent(&mut rig), [], "it is the number of before");
    rig.press(Key::Character("y".into()), Modifiers::COMMAND);
    rig.named(Named::Enter);
    assert_eq!(sent(&mut rig), [Change(42.5), End]);
    // Who comes back finds no steps of the last time.
    rig.named(Named::Tab);
    rig.click(at);
    rig.press(Key::Character("z".into()), Modifiers::COMMAND);
    rig.named(Named::Enter);
    assert_eq!(sent(&mut rig), []);
}

fn entries(rig: &mut Rig<App, Message>) -> Vec<Node> {
    let nodes = nodes(rig).into_iter();
    nodes
        .filter(|node| node.info.role == Role::MenuItem)
        .collect()
}

fn choose(rig: &mut Rig<App, Message>, name: &str) {
    let entries = entries(rig);
    let entry = entries.iter().find(|entry| entry.info.label == name);
    let entry = entry.expect("an entry");
    assert!(!entry.info.state.disabled, "{name}");
    rig.click(entry.bounds.center());
}

#[test]
fn the_field_of_a_knob_has_the_menu() {
    let mut rig = rig(App {
        menu: true,
        ..App::default()
    });
    let at = field(&mut rig).bounds.center();
    let right = |rig: &mut Rig<App, Message>| {
        rig.hold(at, Button::Right);
        rig.let_go(Button::Right);
        assert_eq!(entries(rig).len(), 7);
    };
    // The number stands there at once, and all of it is marked, as after a click.
    right(&mut rig);
    choose(&mut rig, "Copy");
    assert_eq!(rig.copied(), Some("70"));
    assert!(field(&mut rig).focused);
    rig.write("5");
    rig.named(Named::ContextMenu);
    kept_down(Named::Escape)
        .into_iter()
        .for_each(|event| rig.send(event));
    rig.write("5");
    rig.named(Named::Enter);
    assert_eq!(sent(&mut rig), [Change(55.0), End]);
    rig.copy("30");
    rig.named(Named::ContextMenu);
    // The last entry is Select all. The window is too low to show it at once.
    rig.named(Named::End);
    rig.named(Named::Enter);
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Paste");
    rig.named(Named::Enter);
    assert_eq!(sent(&mut rig), [Change(30.0), End]);
    rig.app.disabled = true;
    rig.frame();
    rig.hold(at, Button::Right);
    assert!(entries(&mut rig).is_empty());
}

/// The press that ends the typing also begins the drag.
#[test]
fn a_drag_goes_on_from_the_typed_number() {
    let mut rig = rig(App::default());
    let (knob, field) = (middle(&mut rig), field(&mut rig).bounds.center());
    rig.click(field);
    rig.write("40");
    rig.hold(knob, Button::Left);
    rig.point(knob - Vector::new(0.0, 20.0));
    rig.let_go(Button::Left);
    assert_eq!(sent(&mut rig), [Change(40.0), End, Change(50.0), End]);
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
        assert!(depth(&mut rig).info.state.disabled, "{range:?}");
        assert!(field(&mut rig).info.state.disabled);
        let at = middle(&mut rig);
        rig.click(at);
        rig.click(at);
        rig.wheel(at, -1.0);
        rig.named(Named::Tab);
        rest(&mut rig);
        assert_eq!(sent(&mut rig), []);
        let _ = rig.picture(&Theme::Light, 1.0);
    }
}

/// Nobody holds the mouse still while clicking.
#[test]
fn a_click_that_trembles_chooses_the_whole_number() {
    let mut rig = rig(App::default());
    let at = field(&mut rig).bounds.center();
    rig.hold(at, Button::Left);
    rig.point(at + Vector::new(1.0, 0.0));
    rig.let_go(Button::Left);
    rig.write("40");
    rig.named(Named::Enter);
    assert_eq!(sent(&mut rig), [Change(40.0), End]);
}

#[test]
fn a_half_typed_number_does_not_go_to_another_knob() {
    let view = |(label, _): &(&'static str, Vec<Message>)| {
        let numbers = Numbers::new(Separators::ENGLISH);
        let knob = knob(*label, 70.0, 0.0..=100.0, "70");
        let knob = knob.typed(format!("{label}: number"), numbers);
        Window::new(column![knob.on_change(Change)]).into()
    };
    let update = |(_, sent): &mut (&'static str, Vec<Message>), message| {
        sent.push(message);
        Task::none()
    };
    let mut rig = Rig::new(("Speed", Vec::new()), view, update, (300.0, 200.0));
    let nodes = nodes(&mut rig);
    let field = nodes.iter().find(|node| node.info.role == Role::Field);
    rig.click(field.expect("a field").bounds.center());
    rig.write("12");
    rig.app.0 = "Depth";
    rig.frame();
    rig.named(Named::Enter);
    rig.click(Point::new(290.0, 190.0));
    assert_eq!(rig.app.1, []);
}

/// The value of a disabled one can be read, but nobody gets into the field.
#[test]
fn a_click_on_a_disabled_field_changes_nothing() {
    let mut rig = rig(App {
        disabled: true,
        ..App::default()
    });
    let at = field(&mut rig).bounds.center();
    rig.point(at);
    let before = rig.picture(&Theme::Light, 1.0);
    rig.click(at);
    assert!(rig.picture(&Theme::Light, 1.0) == before);
}

/// The arrows go nowhere else while a hand holds it. Where the program has the keys, they turn it.
#[test]
fn an_arrow_while_it_is_held_is_for_it() {
    for (rig, wanted) in both().into_iter().zip([&[][..], &[Change(71.0)]]) {
        let mut rig = rig.unused(|event| {
            let pressed = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
            pressed.then_some(Change(-1.0))
        });
        let at = middle(&mut rig);
        rig.hold(at, Button::Left);
        let _ = sent(&mut rig);
        rig.named(Named::ArrowUp);
        assert_eq!(sent(&mut rig), wanted);
        rig.point(at - Vector::new(0.0, 20.0));
        assert_eq!(rig.app.value, 80.0, "the hand goes on from its own value");
    }
}

/// What another control has used counts, too, where the program has the keys.
#[test]
fn a_key_that_was_used_turns_it_only_where_the_program_has_the_keys() {
    let view = |(program, _): &(bool, Vec<Message>)| {
        let other = slider("Other", 3.0, 0.0..=9.0, "").on_change(Change);
        let mut knob = knob("Depth", 70.0, 0.0..=100.0, "").bare();
        if *program {
            knob = knob.look(look::Knob::new(KnobStyle::of).focus(Focus::Program));
        }
        Window::new(column![other, knob.on_change(Change)]).into()
    };
    let update = |(_, sent): &mut (bool, Vec<Message>), message| {
        sent.push(message);
        Task::none()
    };
    for (program, wanted) in [(false, 1), (true, 2)] {
        let mut rig = Rig::new((program, Vec::new()), view, update, (300.0, 200.0));
        rig.named(Named::Tab);
        let at = nodes(&mut rig)[1].bounds.center();
        rig.point(at);
        rig.named(Named::ArrowUp);
        assert_eq!(rig.app.1.len(), wanted, "{:?}", rig.app.1);
    }
}

/// Half a step goes up, whatever a part of the way makes of it.
#[test]
fn halves_go_up() {
    for value in [14.0, 28.0, 56.0, 57.0] {
        let mut rig = rig(App {
            value,
            ..App::default()
        });
        let at = middle(&mut rig);
        rig.hold(at, Button::Left);
        rig.point(at - Vector::new(0.0, 1.0));
        assert_eq!(rig.app.value, value + 1.0);
    }
}

#[test]
fn a_small_way_on_a_touchpad_sends_nothing() {
    for mut rig in both() {
        rig.app.value = 100.0 / 3.0;
        let at = middle(&mut rig);
        rig.point(at);
        let delta = ScrollDelta::Pixels { x: 0.0, y: 3.0 };
        rig.send(Event::Mouse(mouse::Event::WheelScrolled { delta }));
        assert_eq!(sent(&mut rig), []);
    }
}

/// As with a slider. A program that has the keys hears of it only after the pause.
#[test]
fn a_press_elsewhere_ends_a_turn() {
    let ends = [&[Change(71.0), End][..], &[Change(71.0)]];
    for (mut rig, wanted) in both().into_iter().zip(ends) {
        let at = middle(&mut rig);
        rig.wheel(at, 1.0);
        rig.click(Point::new(280.0, 280.0));
        assert_eq!(sent(&mut rig), wanted);
    }
}

#[test]
fn a_drag_with_shift_goes_in_fine_steps() {
    let mut rig = rig(App::default());
    let at = middle(&mut rig);
    shift(&mut rig, true);
    rig.hold(at, Button::Left);
    rig.point(at - Vector::new(0.0, 6.0));
    assert_eq!(rig.app.value, 70.3);
}

/// A program that types beside it takes a number over with the same press.
#[test]
fn where_the_program_has_the_keys_a_drag_begins_at_the_press() {
    for (mut rig, wanted) in both().into_iter().zip([50.0, 80.0]) {
        let at = middle(&mut rig);
        rig.hold(at, Button::Left);
        rig.app.value = 40.0;
        rig.point(at - Vector::new(0.0, 20.0));
        assert_eq!(rig.app.value, wanted);
    }
}

/// The program may lock it in the middle of a drag. What was changed still gets its end.
#[test]
fn a_drag_ends_when_it_is_disabled() {
    let mut rig = rig(App::default());
    let at = middle(&mut rig);
    rig.hold(at, Button::Left);
    rig.point(at + Vector::new(0.0, 20.0));
    rig.app.disabled = true;
    rig.point(at + Vector::new(0.0, 40.0));
    rig.let_go(Button::Left);
    rig.app.disabled = false;
    rig.point(at);
    assert_eq!(sent(&mut rig), [Change(60.0), End]);
}

#[test]
fn a_value_that_is_no_number_is_drawn_and_can_be_put_right() {
    for (value, wanted) in [(f64::NAN, 10.0), (f64::INFINITY, 100.0), (-7.0, 10.0)] {
        let mut rig = rig(App {
            value,
            ..App::default()
        });
        let _ = rig.picture(&Theme::Light, 1.0);
        let at = middle(&mut rig);
        rig.hold(at, Button::Left);
        rig.point(at - Vector::new(0.0, 20.0));
        assert_eq!(rig.app.value, wanted);
    }
}

/// One with a field and one without it stand on one line, and the ring touches nothing.
#[test]
fn both_kinds_are_as_high_as_each_other() {
    let view = |(): &()| {
        let numbers = Numbers::new(Separators::ENGLISH);
        let typed = knob("One", 0.0, 0.0..=1.0, "0").typed("One: number", numbers);
        let plain = knob("Two", 0.0, 0.0..=1.0, "0");
        let both = [
            typed.on_change(Change).into(),
            plain.on_change(Change).into(),
        ];
        Window::new(knobs(both, 100.0)).into()
    };
    let update = |(): &mut (), _: Message| Task::none();
    let mut rig: Rig<(), Message> = Rig::new((), view, update, (300.0, 200.0));
    let places: Vec<_> = nodes(&mut rig).iter().map(|node| node.bounds).collect();
    let [one, field, two] = places[..] else {
        panic!("{places:?}");
    };
    assert!((one.y - two.y).abs() < 0.01);
    assert!(field.y - (one.y + one.height) >= 2.0 * crate::theme::RING_GAP + 2.0);
}

/// Four that need 100 each: beside each other, two and two, and below each other.
#[test]
fn a_grid_takes_the_room_there_is() {
    let places = |width: f32| {
        let view = |(): &()| {
            let one = |name| {
                let knob = knob(name, 0.0, 0.0..=1.0, "0").on_change(Change);
                knob.into()
            };
            let names = ["Mix", "A name that takes two lines", "Speed", "Depth"];
            Window::new(knobs(names.map(one), 100.0)).into()
        };
        let update = |(): &mut (), _: Message| Task::none();
        let mut rig: Rig<(), Message> = Rig::new((), view, update, (width, 600.0));
        let nodes = nodes(&mut rig).into_iter();
        nodes.map(|node| node.bounds).collect::<Vec<_>>()
    };
    for (width, columns) in [(420.0, 4), (320.0, 2), (150.0, 1)] {
        let places = places(width);
        assert_eq!(places.len(), 4);
        for (at, place) in places.iter().enumerate() {
            let first = places[at - at % columns];
            assert!((place.y - first.y).abs() < 0.01, "{width}: one line");
            assert!(place.x >= 0.0 && place.x + place.width <= width);
        }
        assert_eq!((places[0].y - places[3].y).abs() < 0.01, columns == 4);
    }
}
