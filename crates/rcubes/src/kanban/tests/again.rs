//! What was found when somebody else read it.

use super::*;

fn touch_at(id: u64, position: Point, kind: u8) -> Input {
    let id = touch::Finger(id);
    Input::Touch(match kind {
        0 => touch::Event::FingerPressed { id, position },
        1 => touch::Event::FingerMoved { id, position },
        _ => touch::Event::FingerLifted { id, position },
    })
}
fn command(rig: &mut Rig<App, Message>, key: &str) {
    rig.press(Key::Character(key.into()), Modifiers::COMMAND);
}
fn in_sight(rig: &mut Rig<App, Message>, card: &str) -> bool {
    nodes(rig).iter().any(|n| {
        n.info.role == Role::Row
            && n.info.label == card
            && n.bounds.y > 0.0
            && n.bounds.y + n.bounds.height < SIZE.1 + 10.0
    })
}

#[test]
fn a_card_taken_along_is_in_sight() {
    let (a, b): (Vec<u32>, Vec<u32>) = ((0..60).collect(), (100..160).collect());
    let mut rig = rig(&[&a, &b]);
    let at = rig.find("Card 0");
    rig.click(at);
    rig.named(Named::End);
    assert_eq!(rig.app.state.chosen(), Some(&59));
    assert!(in_sight(&mut rig, "Card 59"), "before");
    alt(&mut rig, Named::ArrowRight);
    frames(&mut rig, 3);
    assert_eq!(rig.app.lanes[1].1.iter().position(|c| *c == 59), Some(59));
    assert!(has_keys(&mut rig, 1));
    assert!(in_sight(&mut rig, "Card 59"), "after");
}

#[test]
fn one_that_was_cut_and_then_taken_along_is_cut_no_more() {
    let mut rig = rig(&[&[1, 2], &[3], &[4]]);
    let at = rig.find("Card 1");
    rig.click(at);
    command(&mut rig, "x");
    alt(&mut rig, Named::ArrowRight);
    assert_eq!(cards(&rig), [vec![2], vec![1, 3], vec![4]]);
    let held = rig.app.state.held().copied();
    rig.named(Named::ArrowRight);
    command(&mut rig, "v");
    let told = nodes(&mut rig)
        .into_iter()
        .find(|n| n.info.role == Role::Status);
    let told = told.map(|n| n.info.label);
    assert_eq!(
        cards(&rig),
        [vec![2], vec![1, 3], vec![4]],
        "{held:?} {told:?} {:?}",
        rig.app.changes
    );
    assert_eq!(rig.app.changes.len(), 1, "and nothing is told as done");
}

#[test]
fn after_a_refusal_the_keyboard_is_with_the_card() {
    let mut rig = rig(&[&[1], &[2]]);
    rig.app.refuses = true;
    let at = rig.find("Card 1");
    rig.click(at);
    alt(&mut rig, Named::ArrowRight);
    assert!(has_keys(&mut rig, 0), "in 1: {}", has_keys(&mut rig, 1));
}

#[test]
fn a_column_goes_before_the_one_with_the_keyboard() {
    let mut rig = rig(&[&[1], &[10, 11], &[2]]);
    let at = rig.find("Card 10");
    rig.click(at);
    assert!(has_keys(&mut rig, 1));
    rig.app.lanes.remove(0);
    rig.frame();
    assert!(has_keys(&mut rig, 1));
}

#[test]
fn a_swipe_that_begins_on_a_head() {
    let mut rig = sized(&[&[1], &[2], &[3]], (400.0, 400.0));
    let from = rig.find("Open");
    let before = left(&mut rig);
    rig.send(touch_at(1, from, 0));
    for step in 1..=20 {
        rig.send(touch_at(
            1,
            Point::new(from.x - 4.0 * step as f32, from.y),
            1,
        ));
    }
    let moved = before - left(&mut rig);
    assert!((moved - 80.0).abs() < 1.5, "{moved}");
}

#[test]
fn a_card_goes_while_it_is_held() {
    let mut rig = rig(&[&[1, 2], &[3], &[4]]);
    let from = rig.find("Card 1");
    let to = rig.find("Card 4");
    rig.hold(from, Button::Left);
    rig.point(Point::new(from.x + 20.0, from.y));
    assert_eq!(rig.app.state.held(), Some(&1));
    rig.app.lanes[0].1.remove(0);
    frames(&mut rig, 2);
    rig.point(to);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.state.held(), None);
    assert_eq!(cards(&rig), [vec![2], vec![3], vec![4]]);
}

#[test]
fn a_column_goes_while_its_card_is_held() {
    let mut rig = rig(&[&[1, 2], &[3], &[4]]);
    let from = rig.find("Card 1");
    rig.hold(from, Button::Left);
    rig.point(Point::new(from.x + 20.0, from.y));
    rig.app.lanes.remove(0);
    frames(&mut rig, 2);
    rig.point(Point::new(700.0, 200.0));
    rig.let_go(Button::Left);
    rig.frame();
    assert_eq!(rig.app.state.held(), None);
}

#[test]
fn a_cut_card_that_is_gone_is_not_moved() {
    let mut rig = rig(&[&[1, 2], &[3]]);
    let at = rig.find("Card 1");
    rig.click(at);
    command(&mut rig, "x");
    rig.app.lanes[0].1.remove(0);
    rig.frame();
    let at = rig.find("Card 3");
    rig.click(at);
    command(&mut rig, "v");
    assert_eq!(cards(&rig), [vec![2], vec![3]]);
    let told = nodes(&mut rig).into_iter();
    assert_eq!(told.filter(|one| one.info.role == Role::Status).count(), 0);
}

#[test]
fn a_mouse_drop_after_scrolling_without_a_move() {
    let mut rig = sized(&[&[1], &[2], &[3], &[4]], (500.0, 400.0));
    let from = rig.find("Card 1");
    rig.hold(from, Button::Left);
    rig.point(Point::new(250.0, from.y));
    rig.point(Point::new(480.0, from.y));
    frames(&mut rig, 60);
    rig.let_go(Button::Left);
    assert_eq!(cards(&rig)[3].len(), 2, "{:?}", cards(&rig));
}

#[test]
fn a_finger_drop_after_scrolling_with_a_second_finger() {
    let mut rig = sized(&[&[1], &[2], &[3], &[4]], (500.0, 400.0));
    let from = rig.find("Card 1");
    rig.send(touch_at(1, from, 0));
    frames(&mut rig, 12);
    assert_eq!(rig.app.state.held(), Some(&1));
    rig.send(touch_at(1, Point::new(250.0, from.y), 1));
    rig.send(touch_at(1, Point::new(480.0, from.y), 1));
    frames(&mut rig, 60);
    rig.send(touch_at(2, Point::new(100.0, 200.0), 0));
    rig.send(touch_at(2, Point::new(100.0, 200.0), 2));
    assert_eq!(rig.app.state.held(), Some(&1));
    rig.send(touch_at(1, Point::new(480.0, from.y), 2));
    assert_eq!(cards(&rig)[3].len(), 2, "{:?}", cards(&rig));
    assert_eq!(rig.app.state.held(), None);
}

#[test]
fn another_state_takes_the_keyboard() {
    let mut rig = rig(&[&[1], &[2]]);
    let other = rig.app.state.clone();
    let at = rig.find("Card 1");
    rig.click(at);
    rig.named(Named::ArrowRight);
    let one = std::mem::replace(&mut rig.app.state, other);
    rig.frame();
    rig.click(at);
    assert!(has_keys(&mut rig, 0));
    rig.app.state = one;
    rig.frame();
    assert!(has_keys(&mut rig, 0));
}

#[test]
fn very_narrow() {
    for width in [0.0, 1.0, 20.0, 60.0, 100.0] {
        let mut rig = sized(&[&[1, 2], &[3]], (width, 200.0));
        rig.app.limit = Some(1);
        rig.app.lanes[1].2 = false;
        frames(&mut rig, 2);
    }
}

#[test]
fn into_an_empty_column_with_the_pointer_then_keys() {
    let mut rig = rig(&[&[1, 2], &[], &[4]]);
    let to = list(&mut rig, 1).center();
    rig.click(to);
    rig.named(Named::ArrowRight);
    assert!(has_keys(&mut rig, 2));
}
