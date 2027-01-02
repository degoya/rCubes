use std::cell::Cell;
use std::collections::BTreeSet;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::{Event as Input, Point, Rectangle, Theme, touch};
use iced_runtime::Task;
use iced_widget::text;
use rcubes_test::{Element, Rig};

use super::{Change, Event, Kanban, Lane, Move, State, Words};
use crate::access::{self, Node, Role};
use crate::focus::Window;
use crate::list::{Keys, Place};

mod again;

/// Three columns fit beside each other.
const SIZE: (f32, f32) = (800.0, 400.0);
const NAMES: [&str; 5] = ["Open", "Doing", "Done", "Later", "Never"];

struct App {
    /// The number of a column, its cards and whether it is open.
    lanes: Vec<(usize, Vec<u32>, bool)>,
    state: State<usize, u32>,
    limit: Option<usize>,
    /// This column takes nothing.
    closed_to: Option<usize>,
    /// The program does not do it.
    refuses: bool,
    changes: Vec<Change<usize, u32>>,
    built: Cell<usize>,
}

type Message = Event<usize, u32>;

fn words() -> Words {
    Words {
        fold: ["Fold".to_owned(), "Unfold".to_owned()],
        over: "More than planned".to_owned(),
        empty: "No cards".to_owned(),
    }
}

fn stack(lane: &mut (usize, Vec<u32>, bool)) -> &mut Vec<u32> {
    &mut lane.1
}

fn update(app: &mut App, event: Message) -> Task<Message> {
    let Some(change) = app.state.update(event) else {
        return Task::none();
    };
    match &change {
        Change::Move(to) if !app.refuses => {
            if to.bring(&mut app.lanes, |lane| lane.0, stack, |card| *card) {
                app.state
                    .tell(format!("Card {} is in {} now", to.card, NAMES[to.to]));
            }
        }
        Change::Fold { lane, open } => app.lanes[*lane].2 = *open,
        _ => {}
    }
    app.changes.push(change);
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let lanes = app.lanes.iter().map(|(at, cards, open)| {
        let lane = Lane::new(*at, NAMES[*at], Keys::from(&cards[..])).open(*open);
        lane.limit(app.limit)
    });
    let board = Kanban::new(
        "Tasks",
        words(),
        lanes,
        &app.state,
        |card| format!("Card {card}"),
        |card| {
            app.built.set(app.built.get() + 1);
            text(format!("Card {card}")).into()
        },
        |event| event,
    )
    .may(|_, lane| app.closed_to != Some(*lane));
    Window::new(board).into()
}

fn rig(lanes: &[&[u32]]) -> Rig<App, Message> {
    sized(lanes, SIZE)
}

fn sized(lanes: &[&[u32]], size: (f32, f32)) -> Rig<App, Message> {
    let lanes = lanes.iter().enumerate();
    let app = App {
        lanes: lanes
            .map(|(at, cards)| (at, cards.to_vec(), true))
            .collect(),
        state: State::default(),
        limit: None,
        closed_to: None,
        refuses: false,
        changes: Vec::new(),
        built: Cell::new(0),
    };
    Rig::new(app, view, update, size)
}

fn cards(rig: &Rig<App, Message>) -> Vec<Vec<u32>> {
    rig.app.lanes.iter().map(|lane| lane.1.clone()).collect()
}

fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(access::tree()).expect("at once")
}

fn node(rig: &mut Rig<App, Message>, role: Role, label: &str) -> Node {
    let all = nodes(rig);
    let mut found = all.iter();
    let found = found.find(|node| node.info.role == role && node.info.label == label);
    found
        .unwrap_or_else(|| panic!("{label} in {all:#?}"))
        .clone()
}

/// Where the list of a column is.
fn list(rig: &mut Rig<App, Message>, lane: usize) -> Rectangle {
    node(rig, Role::List, NAMES[lane]).bounds
}

fn has_keys(rig: &mut Rig<App, Message>, lane: usize) -> bool {
    node(rig, Role::List, NAMES[lane]).focused
}

fn alt(rig: &mut Rig<App, Message>, key: Named) {
    rig.press(Key::Named(key), Modifiers::ALT);
}

fn frames(rig: &mut Rig<App, Message>, count: usize) {
    for _ in 0..count {
        rig.now += std::time::Duration::from_millis(50);
        rig.frame();
    }
}

#[test]
fn a_card_is_dragged_within_its_column_and_to_another_one() {
    let mut rig = rig(&[&[1, 2, 3], &[4], &[]]);
    let from = rig.find("Card 1");
    rig.hold(from, Button::Left);
    let to = rig.find("Card 3");
    rig.point(Point::new(to.x, to.y + 25.0));
    rig.let_go(Button::Left);
    assert_eq!(cards(&rig), [vec![2, 3, 1], vec![4], vec![]]);

    let from = rig.find("Card 3");
    rig.hold(from, Button::Left);
    let to = rig.find("Card 4");
    rig.point(Point::new(to.x, to.y - 25.0));
    rig.let_go(Button::Left);
    assert_eq!(cards(&rig), [vec![2, 1], vec![3, 4], vec![]]);
    assert!(has_keys(&mut rig, 1), "the keyboard goes along");
    assert_eq!(rig.app.state.chosen(), Some(&3));

    // Into an empty column.
    let from = rig.find("Card 2");
    rig.hold(from, Button::Left);
    let to = list(&mut rig, 2).center();
    rig.point(to);
    rig.let_go(Button::Left);
    assert_eq!(cards(&rig), [vec![1], vec![3, 4], vec![2]]);
    assert_eq!(rig.app.state.held(), None);
}

#[test]
fn a_finger_brings_a_card_to_another_column() {
    let mut rig = rig(&[&[1, 2], &[3]]);
    let id = touch::Finger(1);
    let position = rig.find("Card 1");
    rig.send(Input::Touch(touch::Event::FingerPressed { id, position }));
    for _ in 0..2 {
        rig.now += std::time::Duration::from_millis(300);
        rig.frame();
    }
    let to = rig.find("Card 3");
    let position = Point::new(to.x, to.y + 25.0);
    rig.send(Input::Touch(touch::Event::FingerMoved { id, position }));
    rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(cards(&rig), [vec![2], vec![3, 1]]);
}

#[test]
fn the_keyboard_goes_to_the_next_column_and_takes_the_card_along() {
    let mut rig = rig(&[&[1, 2, 3], &[4, 5], &[]]);
    let at = rig.find("Card 2");
    rig.click(at);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.state.chosen(), Some(&5), "the same row");
    assert!(has_keys(&mut rig, 1));
    rig.named(Named::ArrowLeft);
    assert_eq!(rig.app.state.chosen(), Some(&2));

    alt(&mut rig, Named::ArrowRight);
    assert_eq!(cards(&rig), [vec![1, 3], vec![4, 2, 5], vec![]]);
    assert!(has_keys(&mut rig, 1));
    alt(&mut rig, Named::ArrowRight);
    assert_eq!(cards(&rig), [vec![1, 3], vec![4, 5], vec![2]]);
    assert!(has_keys(&mut rig, 2));
    alt(&mut rig, Named::ArrowRight);
    assert_eq!(cards(&rig)[2], [2], "there is no further one");
    // Within the column the list does it.
    rig.named(Named::ArrowLeft);
    alt(&mut rig, Named::ArrowDown);
    assert_eq!(cards(&rig)[1], [5, 4]);
    // Into an empty column without a card, and back.
    rig.app.lanes[2].1.clear();
    rig.frame();
    rig.named(Named::ArrowRight);
    assert!(has_keys(&mut rig, 2));
    assert_eq!(rig.app.state.chosen(), None);
    rig.named(Named::ArrowLeft);
    assert!(has_keys(&mut rig, 1));
}

#[test]
fn a_card_is_cut_in_one_column_and_put_into_another_one() {
    let mut rig = rig(&[&[1, 2], &[3]]);
    let at = rig.find("Card 1");
    rig.click(at);
    let press = |rig: &mut Rig<App, Message>, key: &str| {
        rig.press(Key::Character(key.into()), Modifiers::COMMAND);
    };
    press(&mut rig, "x");
    assert_eq!(rig.app.state.held(), Some(&1));
    rig.named(Named::ArrowRight);
    press(&mut rig, "v");
    assert_eq!(cards(&rig), [vec![2], vec![3, 1]]);
    assert_eq!(rig.app.state.held(), None);
}

#[test]
fn a_column_that_does_not_take_a_card_does_not_get_it() {
    let mut rig = rig(&[&[1, 2], &[3], &[4]]);
    rig.app.closed_to = Some(1);
    rig.frame();
    let from = rig.find("Card 1");
    rig.hold(from, Button::Left);
    let to = rig.find("Card 3");
    rig.point(to);
    rig.let_go(Button::Left);
    assert_eq!(cards(&rig), [vec![1, 2], vec![3], vec![4]]);
    // The keyboard passes it.
    let at = rig.find("Card 1");
    rig.click(at);
    alt(&mut rig, Named::ArrowRight);
    assert_eq!(cards(&rig), [vec![2], vec![3], vec![1, 4]]);
    // What it has can be moved in it, and away.
    rig.app.lanes[1].1.push(9);
    rig.frame();
    let at = rig.find("Card 3");
    rig.click(at);
    alt(&mut rig, Named::ArrowDown);
    assert_eq!(cards(&rig)[1], [9, 3]);
}

#[test]
fn a_program_can_leave_a_card_where_it_is() {
    let mut rig = rig(&[&[1], &[2]]);
    rig.app.refuses = true;
    let at = rig.find("Card 1");
    rig.click(at);
    alt(&mut rig, Named::ArrowRight);
    let expected = Move {
        card: 1,
        from: 0,
        to: 1,
        place: Place::Before(2),
    };
    assert_eq!(rig.app.changes, [Change::Move(expected)]);
    assert_eq!(cards(&rig), [vec![1], vec![2]]);
}

#[test]
fn a_folded_column_shows_its_head_and_takes_cards_from_the_pointer() {
    let mut rig = rig(&[&[1, 2], &[3], &[4]]);
    let wide = list(&mut rig, 0).width;
    let fold = node(&mut rig, Role::Button, "Doing, Fold").bounds.center();
    rig.click(fold);
    assert!(!rig.app.lanes[1].2);
    let texts = rig.texts();
    assert!(texts.iter().all(|(text, _)| text != "Card 3"), "{texts:?}");
    assert!(list(&mut rig, 0).width > wide, "the others get its room");
    let head = node(&mut rig, Role::Group, "Doing");
    assert_eq!(head.info.state.expanded, Some(false));
    assert_eq!(head.info.state.value.as_deref(), Some("1"));

    let from = rig.find("Card 1");
    rig.hold(from, Button::Left);
    rig.point(head.bounds.center());
    rig.frame();
    let sign = crate::carry::told(&mut rig).expect("a sign");
    assert!(sign.ends_with("Doing"), "{sign}");
    rig.let_go(Button::Left);
    assert_eq!(cards(&rig), [vec![2], vec![3, 1], vec![4]]);

    // The keyboard goes past it, and opens it with its button.
    let at = rig.find("Card 2");
    rig.click(at);
    alt(&mut rig, Named::ArrowRight);
    assert_eq!(cards(&rig), [vec![], vec![3, 1], vec![2, 4]]);
    let unfold = node(&mut rig, Role::Button, "Doing, Unfold").bounds;
    rig.click(unfold.center());
    assert!(rig.app.lanes[1].2);
    // The button stays the same one while its words change.
    let mut rig = self::rig(&[&[1], &[2]]);
    rig.named(Named::Tab);
    for is_open in [false, true] {
        rig.named(Named::Enter);
        assert_eq!(rig.app.lanes[0].2, is_open);
    }
}

#[test]
fn what_is_in_a_column_and_what_was_done_is_told() {
    let mut rig = rig(&[&[1, 2, 3], &[4]]);
    rig.app.limit = Some(2);
    rig.frame();
    node(&mut rig, Role::Group, "Tasks");
    let full = node(&mut rig, Role::Group, "Open").info;
    assert_eq!(full.state.value.as_deref(), Some("3 / 2"));
    assert_eq!(full.description.as_deref(), Some("More than planned"));
    let other = node(&mut rig, Role::Group, "Doing").info;
    assert_eq!(other.description, None);
    let texts = rig.texts();
    assert!(texts.iter().any(|(text, _)| text == "1 / 2"), "{texts:?}");

    let at = rig.find("Card 1");
    rig.click(at);
    alt(&mut rig, Named::ArrowRight);
    assert_eq!(cards(&rig)[1], [1, 4], "a limit only shows");
    node(&mut rig, Role::Status, "Card 1 is in Doing now");
    rig.named(Named::ArrowDown);
    let is_told = nodes(&mut rig)
        .iter()
        .any(|node| node.info.role == Role::Status);
    assert!(!is_told, "it holds until something else is done");
}

#[test]
fn a_limit_that_is_passed_has_a_sign() {
    let mut rig = rig(&[&[1, 2, 3]]);
    rig.app.limit = Some(3);
    rig.frame();
    let within = rig.texts().len();
    rig.app.limit = Some(2);
    rig.frame();
    assert_eq!(rig.texts().len(), within + 1, "not only another colour");
}

#[test]
fn only_the_cards_in_sight_are_built() {
    let many: Vec<u32> = (0..100_000).collect();
    let mut rig = rig(&[&many, &[]]);
    rig.app.built.set(0);
    rig.frame();
    rig.resize((SIZE.0, SIZE.1 + 1.0));
    let built = rig.app.built.get();
    assert!((1..200).contains(&built), "{built}");
}

/// Where the first column begins.
fn left(rig: &mut Rig<App, Message>) -> f32 {
    node(rig, Role::Group, NAMES[0]).bounds.x
}

#[test]
fn a_card_at_the_side_brings_the_next_columns() {
    let mut rig = sized(&[&[1], &[2], &[3], &[4]], (500.0, 400.0));
    let before = left(&mut rig);
    let from = rig.find("Card 2");
    rig.hold(from, Button::Left);
    // It lies near the side, and somebody only holds it.
    frames(&mut rig, 5);
    assert_eq!(left(&mut rig), before);
    rig.point(Point::new(250.0, from.y));
    rig.point(Point::new(498.0, from.y));
    frames(&mut rig, 60);
    let last = node(&mut rig, Role::Group, "Later").bounds;
    assert!(last.x + last.width <= 501.0, "{last:?}");
    assert_eq!(rig.restless(), None, "at the end it rests");
    let to = rig.find("Card 4");
    rig.point(to);
    rig.let_go(Button::Left);
    assert_eq!(cards(&rig)[3].len(), 2);
    let after = left(&mut rig);
    rig.point(Point::new(2.0, 200.0));
    frames(&mut rig, 5);
    assert_eq!(left(&mut rig), after, "only while a card is held");
}

#[test]
fn a_finger_that_swipes_moves_the_columns_and_no_card() {
    let many: Vec<u32> = (1..30).collect();
    let mut rig = sized(&[&many, &[33], &[44]], (400.0, 400.0));
    let id = touch::Finger(1);
    let from = rig.find("Card 1");
    let card = node(&mut rig, Role::Row, "Card 1").bounds;
    let before = left(&mut rig);
    let go = |x: f32, y: f32| {
        let position = Point::new(from.x + x, from.y + y);
        Input::Touch(touch::Event::FingerMoved { id, position })
    };
    let press = Input::Touch(touch::Event::FingerPressed { id, position: from });
    rig.send(press.clone());
    rig.send(go(-20.0, 0.0));
    rig.send(go(-80.0, -40.0));
    assert!((left(&mut rig) - before + 80.0).abs() < 1.0);
    let now = node(&mut rig, Role::Row, "Card 1").bounds;
    assert_eq!(now.y, card.y, "the cards stay where they are");
    let position = Point::new(from.x - 80.0, from.y);
    rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(rig.app.state.chosen(), None, "it is no tap");
    assert!(rig.app.changes.is_empty());
    // Up and down is for the cards.
    let after = left(&mut rig);
    rig.send(press);
    rig.send(go(-3.0, -40.0));
    rig.send(go(-30.0, -60.0));
    assert_eq!(left(&mut rig), after);
}

#[test]
fn it_stays_usable_with_little_room_and_large_text() {
    for (size, scale) in [((300.0, 300.0), 1.0), ((320.0, 400.0), 2.0)] {
        let mut rig = sized(&[&[1, 2], &[3], &[4]], size);
        let lane = node(&mut rig, Role::Group, "Open").bounds;
        assert!(lane.width <= size.0, "a column has its room: {lane:?}");
        let at = rig.find("Card 1");
        rig.click(at);
        alt(&mut rig, Named::ArrowRight);
        assert_eq!(cards(&rig), [vec![2], vec![1, 3], vec![4]]);
        let to = node(&mut rig, Role::Group, "Doing").bounds;
        assert!(to.x < size.0 && to.x + to.width > 0.0, "in sight: {to:?}");
        rig.picture(&Theme::Light, scale);
    }
}

#[test]
fn an_empty_board_and_a_column_that_is_gone_do_no_harm() {
    let mut rig = rig(&[]);
    rig.named(Named::ArrowRight);
    rig.app.lanes = vec![(0, vec![1], true), (1, vec![], true)];
    rig.frame();
    let at = rig.find("Card 1");
    rig.click(at);
    let mut lanes = rig.app.lanes.clone();
    lanes.remove(1);
    let gone = Move {
        card: 1,
        from: 0,
        to: 1,
        place: Place::Alone,
    };
    let is_done = gone.bring(&mut lanes, |lane| lane.0, |lane| &mut lane.1, |card| *card);
    assert!(!is_done);
    assert_eq!(lanes[0].1, [1], "the card is not lost");
}

#[test]
fn a_double_click_opens_and_a_right_click_asks_for_a_menu() {
    let mut rig = rig(&[&[1, 2]]);
    let at = rig.find("Card 2");
    rig.click(at);
    rig.click(at);
    assert_eq!(rig.app.changes, [Change::Open(2)]);
    let at = rig.find("Card 1");
    for _ in 0..2 {
        rig.hold(at, Button::Right);
        rig.let_go(Button::Right);
    }
    let menus = rig.app.changes[1..].iter();
    let menus: Vec<_> = menus
        .map(|change| matches!(change, Change::Menu { card: 1, .. }))
        .collect();
    assert_eq!(menus, [true, true]);
    let once: BTreeSet<_> = rig.app.state.chosen().into_iter().collect();
    assert_eq!(once, BTreeSet::from([&1]));
}
