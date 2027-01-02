//! The pointer and a finger.

use std::time::Duration;

use iced_core::keyboard::Event as KeyEvent;
use iced_core::mouse::Interaction;
use iced_core::{Event as Input, Vector, touch, window};

use super::*;

fn slot(of: u32, from: u32, to: u32) -> Event<u32> {
    Event::Choose(Chosen::Slot(Slot::hours(day(of), from * 30, to * 30)))
}

fn moved(key: u32, from: Moment, to: Moment, copy: bool) -> Event<u32> {
    Event::Move {
        key,
        from,
        to,
        calendar: None,
        copy,
    }
}

#[test]
fn a_press_chooses_and_a_second_one_writes_the_title() {
    let mut rig = rig(App::new(View::Week));
    let plan = place(&mut rig, "Plan").center();
    rig.click(plan);
    assert_eq!(said(&mut rig), [Event::Choose(Chosen::Events(vec![1]))]);
    // A little beside it, or it would be a double click.
    rig.click(plan + Vector::new(20.0, 20.0));
    assert!(said(&mut rig).is_empty());
    rig.write("s!");
    rig.named(Named::Backspace);
    rig.named(Named::Enter);
    let title = "Plans".to_owned();
    assert_eq!(said(&mut rig), [Event::Rename { key: 1, title }]);
    // Escape leaves it as it is, and so does the same title.
    for end in [Named::Escape, Named::Enter] {
        rig.named(Named::F2);
        rig.named(Named::Backspace);
        rig.write("s");
        rig.named(end);
        assert!(said(&mut rig).is_empty(), "{end:?}");
    }
}

#[test]
fn a_double_click_opens_what_is_there_or_something_new() {
    let mut rig = rig(App::new(View::Week));
    let plan = place(&mut rig, "Plan").center();
    rig.click(plan);
    rig.click(plan);
    assert_eq!(said(&mut rig).last(), Some(&Event::Open(1)));
    crate::clock::pass(Duration::from_secs(1));
    let free = hour(&mut rig, 0, 9.2);
    rig.click(free);
    rig.click(free);
    let slot = Slot::hours(day(22), 540, 570);
    let title = String::new();
    assert_eq!(said(&mut rig).last(), Some(&Event::New { slot, title }));
}

#[test]
fn an_event_is_dragged_in_quarters_of_an_hour_to_another_day() {
    let mut rig = rig(App::new(View::Week));
    let from = hour(&mut rig, 2, 10.5);
    let to = hour(&mut rig, 4, 12.3);
    rig.hold(from, Button::Left);
    rig.point(to);
    // Only the picture changes until the button is up.
    assert_eq!(said(&mut rig), [Event::Choose(Chosen::Events(vec![1]))]);
    rig.let_go(Button::Left);
    let there = moved(1, at(26, 11, 45), at(26, 13, 45), false);
    assert_eq!(said(&mut rig), [there]);
    // Escape puts it back.
    let here = place(&mut rig, "Plan").center();
    rig.hold(here, Button::Left);
    rig.point(here + Vector::new(-98.0, 0.0));
    rig.named(Named::Escape);
    rig.let_go(Button::Left);
    assert!(said(&mut rig).is_empty());
    assert_eq!(place(&mut rig, "Plan").center(), here);
}

#[test]
fn an_edge_changes_the_begin_or_the_end_and_leaves_a_quarter() {
    let mut rig = rig(App::new(View::Week));
    let plan = place(&mut rig, "Plan");
    let quarter = plan.height / 8.0;
    let end = Point::new(plan.center_x(), plan.y + plan.height - 2.0);
    rig.hold(end, Button::Left);
    rig.point(end + Vector::new(0.0, 2.0 * quarter));
    rig.let_go(Button::Left);
    let later = moved(1, at(24, 10, 0), at(24, 12, 30), false);
    assert_eq!(said(&mut rig).last(), Some(&later));
    let plan = place(&mut rig, "Plan");
    let begin = Point::new(plan.center_x(), plan.y + 2.0);
    rig.hold(begin, Button::Left);
    rig.point(begin + Vector::new(0.0, 20.0 * quarter));
    rig.let_go(Button::Left);
    let short = moved(1, at(24, 12, 15), at(24, 12, 30), false);
    assert_eq!(said(&mut rig).last(), Some(&short));
}

#[test]
fn a_locked_event_stays_and_says_so_once() {
    let mut rig = rig(App::new(View::Week));
    let here = place(&mut rig, "Fixed").center();
    rig.hold(here, Button::Left);
    rig.point(here + Vector::new(0.0, 40.0));
    rig.point(here + Vector::new(0.0, 80.0));
    rig.let_go(Button::Left);
    let chosen = Event::Choose(Chosen::Events(vec![3]));
    assert_eq!(said(&mut rig), [chosen, Event::Locked(3)]);
    assert_eq!(place(&mut rig, "Fixed").center(), here);
}

#[test]
fn a_drag_over_free_hours_takes_them_and_letters_make_an_event() {
    let mut rig = rig(App::new(View::Week));
    let (from, to) = (hour(&mut rig, 0, 9.2), hour(&mut rig, 0, 10.7));
    rig.hold(from, Button::Left);
    rig.point(to);
    // Hours stay in their day.
    rig.let_go(Button::Left);
    assert_eq!(said(&mut rig), [slot(22, 18, 19), slot(22, 18, 22)]);
    rig.write("Lunch at 1");
    rig.named(Named::Enter);
    let hours = Slot::hours(day(22), 540, 660);
    let title = "Lunch at 1".to_owned();
    assert_eq!(said(&mut rig), [Event::Create { slot: hours, title }]);
    // A press beside it ends the title as well, and one with nothing written makes nothing.
    rig.write("Tea");
    let beside = hour(&mut rig, 1, 9.2);
    rig.click(beside);
    let title = "Tea".to_owned();
    let made = Event::Create { slot: hours, title };
    assert_eq!(said(&mut rig), [made, slot(23, 18, 19)]);
    rig.write("T");
    rig.named(Named::Backspace);
    rig.click(from);
    assert_eq!(said(&mut rig), [slot(22, 18, 19)]);
    // A press into what is chosen is told with its place.
    rig.click(from + Vector::new(20.0, 0.0));
    match &said(&mut rig)[..] {
        [Event::Again { slot, at }] => {
            assert_eq!(*slot, Slot::hours(day(22), 540, 570));
            assert!(at.contains(from), "{at:?}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn ctrl_chooses_several_and_copies_what_is_dragged() {
    let mut rig = rig(App::new(View::Week));
    let modifiers = |to| Input::Keyboard(iced_core::keyboard::Event::ModifiersChanged(to));
    let (plan, call) = (place(&mut rig, "Plan"), place(&mut rig, "Call"));
    rig.click(plan.center());
    rig.send(modifiers(Modifiers::COMMAND));
    rig.click(call.center());
    assert_eq!(rig.app.chosen, Chosen::Events(vec![2, 1]));
    rig.click(plan.center());
    assert_eq!(rig.app.chosen, Chosen::Events(vec![2]));
    said(&mut rig);
    let copies = if crate::MAC {
        Modifiers::ALT
    } else {
        Modifiers::CTRL
    };
    rig.send(modifiers(copies));
    let from = plan.center() + Vector::new(20.0, 20.0);
    rig.hold(from, Button::Left);
    rig.point(from + Vector::new(98.0, 0.0));
    rig.let_go(Button::Left);
    let copy = moved(1, at(25, 10, 0), at(25, 12, 0), true);
    assert_eq!(said(&mut rig).last(), Some(&copy));
}

#[test]
fn the_days_turn_below_an_event_held_beside_them() {
    let mut rig = rig(App::new(View::Week));
    let here = hour(&mut rig, 2, 10.5);
    let last = hour(&mut rig, 6, 10.5);
    rig.hold(here, Button::Left);
    rig.point(last);
    rig.point(Point::new(784.0, last.y));
    said(&mut rig);
    rig.now += Duration::from_millis(500);
    rig.frame();
    assert!(said(&mut rig).is_empty());
    rig.now += Duration::from_millis(400);
    rig.frame();
    let next = Event::Show {
        view: View::Week,
        day: day(31),
    };
    assert_eq!(said(&mut rig), [next]);
    rig.point(last);
    rig.let_go(Button::Left);
    let april = Day::new(2027, 4, 4).expect("a day");
    let there = moved(1, moment(april, 10, 0), moment(april, 12, 0), false);
    assert_eq!(said(&mut rig), [there]);
}

#[test]
fn names_lead_to_their_day_and_more_to_all_of_them() {
    let mut app = App::new(View::Month);
    for key in 10..20 {
        app.entries
            .push(entry(key, "Many", at(24, 15, 0), at(24, 16, 0)));
    }
    let mut rig = rig(app);
    // What has no room is told where it says how many they are.
    let more = place(&mut rig, "Many");
    let nodes = nodes(&mut rig);
    let many = nodes.iter().filter(|node| node.info.label.contains("Many"));
    let last = many.fold(more, |_, node| node.bounds);
    rig.click(last.center());
    assert!(matches!(said(&mut rig)[..], [Event::Rest { day: of, .. }] if of == day(24)));
    let cell = nodes.iter().find(|node| node.info.label == "2027-3-17");
    let cell = cell.expect("a day").bounds;
    rig.click(cell.position() + Vector::new(12.0, 12.0));
    let there = Event::Show {
        view: View::Days(1),
        day: day(17),
    };
    assert_eq!(said(&mut rig), [there]);
}

#[test]
fn the_menu_is_about_what_lies_below() {
    let mut rig = rig(App::new(View::Week));
    let plan = place(&mut rig, "Plan").center();
    rig.hold(plan, Button::Right);
    match &said(&mut rig)[..] {
        [Event::Choose(_), Event::Menu { on, at }] => {
            assert_eq!(*on, super::super::Target::Events(vec![1]));
            assert!(at.distance(plan) < 1.0, "{at:?} is not {plan:?}");
        }
        other => panic!("{other:?}"),
    }
}

fn finger(what: fn(touch::Finger, Point) -> touch::Event, at: Point) -> Input {
    Input::Touch(what(touch::Finger(1), at))
}

fn down(id: touch::Finger, position: Point) -> touch::Event {
    touch::Event::FingerPressed { id, position }
}

fn go(id: touch::Finger, position: Point) -> touch::Event {
    touch::Event::FingerMoved { id, position }
}

fn up(id: touch::Finger, position: Point) -> touch::Event {
    touch::Event::FingerLifted { id, position }
}

#[test]
fn a_finger_taps_scrolls_and_drags_after_a_rest() {
    let mut rig = rig(App::new(View::Week));
    let plan = place(&mut rig, "Plan").center();
    rig.point(plan);
    rig.send(finger(down, plan));
    assert!(said(&mut rig).is_empty(), "it may scroll yet");
    rig.send(finger(up, plan));
    assert_eq!(said(&mut rig), [Event::Choose(Chosen::Events(vec![1]))]);
    // It scrolls.
    let free = hour(&mut rig, 0, 12.0);
    let higher = free + Vector::new(0.0, -60.0);
    rig.point(free);
    rig.send(finger(down, free));
    rig.point(higher);
    rig.send(finger(go, higher));
    rig.send(finger(up, higher));
    assert!(said(&mut rig).is_empty());
    let now = place(&mut rig, "Plan").center();
    assert!((plan.y - now.y - 60.0).abs() < 1.0, "{plan:?} {now:?}");
    // After a rest it drags, and nothing scrolls.
    rig.point(now);
    rig.send(finger(down, now));
    rig.now += Duration::from_millis(700);
    rig.frame();
    let to = now + Vector::new(98.0, 0.0);
    rig.point(to);
    rig.send(finger(go, to));
    rig.send(finger(up, to));
    let there = moved(1, at(25, 10, 0), at(25, 12, 0), false);
    assert_eq!(said(&mut rig), [there]);
    // And without a drag it wants the menu.
    rig.send(finger(down, to));
    rig.now += Duration::from_millis(700);
    rig.frame();
    rig.send(finger(up, to));
    assert!(matches!(said(&mut rig)[..], [Event::Menu { .. }]));
}

#[test]
fn a_window_that_loses_the_keys_ends_a_drag() {
    let mut rig = rig(App::new(View::Week));
    let here = place(&mut rig, "Plan").center();
    rig.hold(here, Button::Left);
    rig.point(here + Vector::new(98.0, 0.0));
    rig.send(Input::Window(window::Event::Unfocused));
    rig.let_go(Button::Left);
    assert_eq!(place(&mut rig, "Plan").center(), here);
    assert_eq!(said(&mut rig).len(), 1);
}

/// So narrow that not even three dots have room: nothing is better than a part of them.
#[test]
fn an_event_without_room_for_a_letter_has_none() {
    let mut app = App::new(View::Week);
    for key in 10..13 {
        app.entries
            .push(entry(key, "Many", at(24, 10, 0), at(24, 12, 0)));
    }
    let mut rig = rig(app);
    for width in [786.0, 600.0, 480.0, 360.0, 200.0, 140.0] {
        rig.resize((width, 640.0));
        let faults = rig.misfits(&iced_core::Theme::Light);
        assert!(faults.is_empty(), "{width}: {faults:?}");
    }
}

#[test]
fn what_is_dragged_says_what_happens() {
    let mut rig = rig(App::new(View::Week));
    let plan = place(&mut rig, "Plan").center();
    rig.hold(plan, Button::Left);
    rig.point(plan + Vector::new(98.0, 0.0));
    assert_eq!(crate::carry::told(&mut rig).as_deref(), Some("Plan"));
    assert_eq!(rig.interaction(), Interaction::Grabbing);
    let copies = if crate::MAC {
        Modifiers::ALT
    } else {
        Modifiers::CTRL
    };
    for (held, looks) in [
        (copies, Interaction::Copy),
        (Modifiers::empty(), Interaction::Grabbing),
    ] {
        // Without a move.
        rig.send(Input::Keyboard(KeyEvent::ModifiersChanged(held)));
        assert_eq!(rig.interaction(), looks);
    }
    // Back where it was nothing happens, and so no copy is promised.
    rig.send(Input::Keyboard(KeyEvent::ModifiersChanged(copies)));
    rig.point(plan);
    assert_eq!(rig.interaction(), Interaction::Grabbing);
    rig.named(Named::Escape);
    rig.let_go(Button::Left);
    let fixed = place(&mut rig, "Fixed").center();
    rig.hold(fixed, Button::Left);
    rig.point(fixed + Vector::new(0.0, 40.0));
    assert_eq!(rig.interaction(), Interaction::NotAllowed, "it is locked");
}
