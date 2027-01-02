use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::{Event as Input, Point, Theme, touch, window};
use iced_runtime::Task;
use iced_widget::{Row, column, text};
use rcubes_test::{Element, Rig};

use super::super::{Arrows, Chosen, Event, Group, Hand, Keys, List, Place};
use crate::focus::Window;
use crate::look;

mod more;

const ROW: f32 = 20.0;
/// Two lists beside each other, each 200 wide. Ten rows are in sight.
const SIZE: (f32, f32) = (400.0, 200.0);

#[derive(Default)]
struct One {
    rows: Vec<u32>,
    chosen: Chosen<u32>,
}

#[derive(Default)]
struct App {
    lists: [One; 2],
    /// Rows that are not shown.
    hidden: Vec<u32>,
    groups: Vec<Group>,
    /// Only the dragged row goes along.
    alone: bool,
    /// A click counts when the button comes up.
    on_release: bool,
    /// So far below the list a drop counts, and there is so much room there.
    below: f32,
    /// The lists exchange rows.
    exchange: bool,
    hand: Option<Hand>,
    away: Vec<u32>,
    heard: Vec<Event<u32>>,
}

type Message = (usize, Event<u32>);

fn update(app: &mut App, (at, event): Message) -> Task<Message> {
    let keys = shown(app, at);
    let keys = Keys::from(&keys[..]);
    app.lists[at].chosen.follow(&event, Arrows::Choose, &keys);
    match event.clone() {
        Event::Move { keys, place } => {
            place.bring(&mut app.lists[at].rows, &keys, |row| *row);
            app.hand = None;
        }
        Event::Take { keys, hand } => (app.away, app.hand) = (keys, Some(hand)),
        Event::Put(place) => {
            for list in &mut app.lists {
                list.rows.retain(|row| !app.away.contains(row));
            }
            let to = place.index(&app.lists[at].rows, |row| *row);
            let away = std::mem::take(&mut app.away);
            app.lists[at].rows.splice(to..to, away);
            app.hand = None;
        }
        Event::LetGo => app.hand = None,
        _ => {}
    }
    app.heard.push(event);
    Task::none()
}

fn shown(app: &App, at: usize) -> Vec<u32> {
    let rows = app.lists[at].rows.iter();
    rows.filter(|row| !app.hidden.contains(row))
        .copied()
        .collect()
}

fn view(app: &App) -> Element<'_, Message> {
    let list = |at: usize| -> Element<'_, Message> {
        let rows = shown(app, at);
        let keys = Keys::new(rows.len(), {
            let rows = rows.clone();
            move |row| rows[row]
        });
        let of = rows.clone();
        let row = move |row: usize| text(format!("Row {}", of[row])).size(12).into();
        let look = look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0);
        let mut drag = look::Drag::default().below(app.below / 2.0);
        if app.alone {
            drag = drag.alone();
        }
        let mut look = look.drag(drag);
        if app.on_release {
            look = look.on_release();
        }
        let name = move |row: usize| format!("Row {}", rows[row]);
        let label = ["Left", "Right"][at];
        let mut list = List::new(label, keys, &app.lists[at].chosen, name, row)
            .look(look.heading(ROW))
            .on_event(move |event| (at, event))
            .height(SIZE.1 - app.below)
            .sortable();
        if app.exchange {
            list = list.gives(app.hand.as_ref()).takes(app.hand.as_ref());
        }
        if !app.groups.is_empty() && at == 0 {
            list = list.groups(&app.groups[..], |_| text("Group").into());
        }
        list.into()
    };
    Window::new(column![Row::with_children([list(0), list(1)])]).into()
}

fn rig(count: u32) -> Rig<App, Message> {
    let mut app = App::default();
    app.lists[0].rows = (0..count).collect();
    Rig::new(app, view, update, SIZE)
}

/// So far down in the row of this place, as a part of its height.
fn at(place: u16, part: f32) -> Point {
    Point::new(50.0, (f32::from(place) + part) * ROW)
}

fn drag(rig: &mut Rig<App, Message>, way: &[Point]) {
    rig.hold(way[0], Button::Left);
    for to in &way[1..] {
        rig.point(*to);
    }
}

fn moved(rig: &Rig<App, Message>) -> Vec<&Event<u32>> {
    let is_choice = |event: &&Event<u32>| {
        matches!(
            event,
            Event::Click { .. } | Event::Go { .. } | Event::Open(_)
        )
    };
    let all = rig.app.heard.iter();
    all.filter(|event| !is_choice(event)).collect()
}

fn alt(rig: &mut Rig<App, Message>, key: Named) {
    rig.press(Key::Named(key), Modifiers::ALT);
}

/// Before the fourth one, back up to the front, and behind the last one.
#[test]
fn a_row_lands_where_the_line_is() {
    let mut rig = rig(5);
    drag(&mut rig, &[at(0, 0.5), at(1, 0.5), at(3, 0.2)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [1, 2, 0, 3, 4]);
    drag(&mut rig, &[at(2, 0.5), at(1, 0.5), at(0, 0.2)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [0, 1, 2, 3, 4]);
    // Far below the last one is behind it, too.
    drag(&mut rig, &[at(1, 0.5), at(4, 0.5), at(8, 0.0)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [0, 2, 3, 4, 1]);
}

/// Beside the list, at the own place, with Escape and in a lost window.
#[test]
fn a_click_or_a_drop_elsewhere_moves_nothing() {
    let mut rig = rig(5);
    let slip = iced_core::Vector::new(2.0, 2.0);
    drag(&mut rig, &[at(1, 0.5), at(1, 0.5) + slip]);
    rig.let_go(Button::Left);
    // Beside the list, and back to the own place, above and below its middle.
    drag(&mut rig, &[at(1, 0.5), at(3, 0.5), Point::new(300.0, 50.0)]);
    rig.let_go(Button::Left);
    for back in [at(0, 0.8), at(1, 0.2), at(1, 0.8), at(2, 0.2)] {
        drag(&mut rig, &[at(1, 0.5), at(3, 0.5), back]);
        rig.let_go(Button::Left);
    }
    drag(&mut rig, &[at(1, 0.5), at(3, 0.5)]);
    rig.named(Named::Escape);
    rig.let_go(Button::Left);
    drag(&mut rig, &[at(1, 0.5), at(3, 0.5)]);
    rig.send(Input::Window(window::Event::Unfocused));
    rig.let_go(Button::Left);
    assert!(moved(&rig).is_empty(), "{:?}", rig.app.heard);
    // Ctrl and Shift only choose.
    rig.send(Input::Keyboard(
        iced_core::keyboard::Event::ModifiersChanged(Modifiers::SHIFT),
    ));
    drag(&mut rig, &[at(1, 0.5), at(3, 0.8)]);
    rig.let_go(Button::Left);
    assert!(moved(&rig).is_empty(), "{:?}", rig.app.heard);
}

#[test]
fn the_own_place_is_the_own_place_with_a_filter_too() {
    let mut rig = rig(8);
    rig.app.hidden = vec![1, 2, 5];
    rig.frame();
    // 0, 3, 4, 6 and 7 are shown.
    for back in [at(0, 0.8), at(1, 0.2), at(1, 0.8), at(2, 0.2)] {
        drag(&mut rig, &[at(1, 0.5), at(4, 0.5), back]);
        rig.let_go(Button::Left);
    }
    assert!(moved(&rig).is_empty(), "{:?}", rig.app.heard);
    drag(&mut rig, &[at(1, 0.5), at(3, 0.8)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [0, 1, 2, 4, 5, 6, 3, 7]);
}

#[test]
fn all_chosen_rows_go_together() {
    let mut rig = rig(6);
    rig.app.lists[0].chosen.all(&Keys::from(&[1, 3][..]));
    rig.frame();
    drag(&mut rig, &[at(3, 0.5), at(5, 0.2)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [0, 2, 4, 1, 3, 5]);
    assert_eq!(rig.app.lists[0].chosen.len(), 2, "they stay chosen");
    // Between themselves nothing changes, now that they stand together.
    drag(&mut rig, &[at(3, 0.5), at(5, 0.5), at(4, 0.2)]);
    rig.let_go(Button::Left);
    assert_eq!(moved(&rig).len(), 1);
    // One that is not chosen goes alone.
    drag(&mut rig, &[at(0, 0.5), at(1, 0.8)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [2, 0, 4, 1, 3, 5]);
}

#[test]
fn a_long_list_scrolls_at_its_edge_and_comes_to_rest_at_its_end() {
    let mut rig = rig(200);
    drag(&mut rig, &[at(1, 0.5), at(5, 0.5)]);
    assert_eq!(rig.frame(), window::RedrawRequest::Wait, "in the middle");
    rig.point(at(9, 0.8));
    for _ in 0..60 {
        rig.now += std::time::Duration::from_millis(20);
        rig.frame();
    }
    rig.let_go(Button::Left);
    let to = rig.app.lists[0].rows.iter().position(|row| *row == 1);
    assert!(to.is_some_and(|to| (30..80).contains(&to)), "{to:?}");

    drag(&mut rig, &[at(5, 0.5), at(9, 0.8)]);
    for _ in 0..600 {
        rig.now += std::time::Duration::from_millis(20);
        rig.frame();
    }
    assert_eq!(rig.frame(), window::RedrawRequest::Wait, "at the end");
}

#[test]
fn the_row_at_the_top_does_not_take_the_list_along() {
    let mut rig = rig(100);
    rig.wheel(at(1, 0.5), -10.0);
    let top = |rig: &mut Rig<App, Message>| {
        let mut all = rig.texts().into_iter();
        all.find(|(_, bounds)| bounds.y >= 0.0).expect("a row").0
    };
    assert_eq!(top(&mut rig), "Row 30");
    drag(&mut rig, &[at(0, 0.5), at(5, 0.8)]);
    rig.let_go(Button::Left);
    assert_eq!(top(&mut rig), "Row 31");
}

#[test]
fn a_finger_that_rests_takes_the_row_and_one_that_moves_scrolls() {
    let mut rig = rig(100);
    let id = touch::Finger(1);
    let press = |position| Input::Touch(touch::Event::FingerPressed { id, position });
    let go = |position| Input::Touch(touch::Event::FingerMoved { id, position });
    let lift = |position| Input::Touch(touch::Event::FingerLifted { id, position });
    let rest = |rig: &mut Rig<App, Message>| {
        for _ in 0..2 {
            rig.now += std::time::Duration::from_millis(300);
            rig.frame();
        }
    };
    rig.send(press(at(1, 0.5)));
    rest(&mut rig);
    rig.send(go(at(4, 0.8)));
    rig.send(lift(at(4, 0.8)));
    assert_eq!(rig.app.lists[0].rows[..6], [0, 2, 3, 4, 1, 5]);
    assert_eq!(rig.app.lists[0].chosen, Chosen::one(1));

    rig.app.heard.clear();
    rig.send(press(at(6, 0.5)));
    rig.send(go(at(3, 0.5)));
    rest(&mut rig);
    rig.send(lift(at(3, 0.5)));
    assert!(rig.app.heard.is_empty(), "it scrolls: {:?}", rig.app.heard);

    // A second finger, or a lost one, and nothing is moved.
    rig.send(press(at(6, 0.5)));
    rest(&mut rig);
    rig.send(go(at(2, 0.2)));
    rig.send(Input::Touch(touch::Event::FingerLost {
        id,
        position: at(2, 0.2),
    }));
    assert!(moved(&rig).is_empty(), "{:?}", rig.app.heard);
}

#[test]
fn alt_and_an_arrow_move_what_is_chosen() {
    let mut rig = rig(30);
    rig.named(Named::Tab);
    rig.app.lists[0].chosen = Chosen::one(1);
    rig.frame();
    alt(&mut rig, Named::ArrowDown);
    assert_eq!(rig.app.lists[0].rows[..4], [0, 2, 1, 3]);
    alt(&mut rig, Named::ArrowUp);
    alt(&mut rig, Named::ArrowUp);
    assert_eq!(rig.app.lists[0].rows[..4], [1, 0, 2, 3]);
    rig.app.heard.clear();
    alt(&mut rig, Named::ArrowUp);
    alt(&mut rig, Named::Home);
    assert!(rig.app.heard.is_empty(), "it is there: {:?}", rig.app.heard);
    alt(&mut rig, Named::End);
    assert_eq!(rig.app.lists[0].rows[28..], [29, 1]);
    let all = rig.texts();
    let row = all.iter().find(|(words, _)| words == "Row 1");
    assert!(row.expect("it is in sight").1.y < SIZE.1);

    // Several gather at the first of them.
    rig.app.lists[0].chosen.all(&Keys::from(&[4, 6][..]));
    alt(&mut rig, Named::ArrowUp);
    assert_eq!(rig.app.lists[0].rows[..6], [0, 2, 4, 6, 3, 5]);
}

#[test]
fn groups_say_where_a_row_belongs() {
    let mut rig = rig(5);
    let group = |start, len| Group { start, len };
    rig.app.groups = vec![group(0, 2), group(2, 3)];
    rig.frame();
    // Heading, 0, 1, heading, 2, 3, 4.
    drag(&mut rig, &[at(1, 0.5), at(4, 0.2)]);
    rig.let_go(Button::Left);
    drag(&mut rig, &[at(5, 0.5), at(2, 0.8)]);
    rig.let_go(Button::Left);
    let places: Vec<_> = moved(&rig)
        .into_iter()
        .map(|event| match event {
            Event::Move { place, .. } => *place,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(places, [Place::Before(2), Place::After(0)]);
}

fn two(count: u32) -> Rig<App, Message> {
    let mut rig = rig(count);
    rig.app.exchange = true;
    rig.app.lists[1].rows = vec![10, 11];
    rig.frame();
    rig
}

#[test]
fn rows_go_to_another_list_and_back() {
    let mut rig = two(4);
    let right = |place, part| at(place, part) + iced_core::Vector::new(200.0, 0.0);
    drag(&mut rig, &[at(1, 0.5), at(2, 0.5), right(1, 0.2)]);
    assert!(rig.app.hand.is_some());
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [0, 2, 3]);
    assert_eq!(rig.app.lists[1].rows, [10, 1, 11]);
    assert_eq!(rig.app.hand, None);
    assert!(!rig.app.heard.contains(&Event::LetGo), "it was put");
    // From the right, whose list hears of the release last, behind the last row.
    drag(&mut rig, &[right(0, 0.5), right(1, 0.5), at(7, 0.5)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [0, 2, 3, 10]);
    assert_eq!(rig.app.lists[1].rows, [1, 11]);
    // Within its own list it is moved as ever.
    drag(&mut rig, &[at(0, 0.5), at(2, 0.2)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [2, 0, 3, 10]);
    assert_eq!(rig.app.hand, None);

    // Into a list without rows.
    rig.app.lists[1].rows.clear();
    rig.frame();
    drag(&mut rig, &[at(0, 0.5), at(2, 0.2), right(4, 0.0)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[1].rows, [2]);
}

#[test]
fn a_drag_that_ends_elsewhere_empties_the_hand() {
    let mut rig = two(4);
    drag(&mut rig, &[at(1, 0.5), at(2, 0.5), Point::new(50.0, -9.0)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.heard.last(), Some(&Event::LetGo));
    assert_eq!(rig.app.hand, None);
    rig.app.heard.clear();
    drag(&mut rig, &[at(1, 0.5), at(2, 0.5)]);
    rig.named(Named::Escape);
    assert_eq!(rig.app.heard.last(), Some(&Event::LetGo));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [0, 1, 2, 3]);
}

#[test]
fn the_keyboard_brings_rows_to_another_list() {
    let mut rig = two(4);
    let ctrl = |rig: &mut Rig<App, Message>, letter: &str| {
        rig.press(Key::Character(letter.into()), Modifiers::COMMAND);
    };
    rig.named(Named::Tab);
    rig.app.lists[0].chosen.all(&Keys::from(&[1, 2][..]));
    ctrl(&mut rig, "x");
    assert!(rig.app.hand.is_some());
    // A click elsewhere puts nothing.
    rig.click(at(9, 0.5) + iced_core::Vector::new(200.0, 0.0));
    assert_eq!(rig.app.lists[1].rows, [10, 11]);
    rig.app.lists[1].chosen = Chosen::one(10);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    ctrl(&mut rig, "v");
    assert_eq!(rig.app.lists[0].rows, [0, 3], "{:?}", rig.app.heard);
    assert_eq!(rig.app.lists[1].rows, [10, 1, 2, 11]);
    assert_eq!(rig.app.hand, None);

    ctrl(&mut rig, "x");
    rig.named(Named::Escape);
    assert_eq!(rig.app.hand, None);
    rig.app.heard.clear();
    ctrl(&mut rig, "v");
    assert!(rig.app.heard.is_empty(), "the hand is empty");
}

#[test]
fn cut_rows_can_go_to_another_place_in_their_own_list() {
    let mut rig = two(5);
    rig.named(Named::Tab);
    rig.app.lists[0].chosen = Chosen::one(0);
    rig.press(Key::Character("x".into()), Modifiers::COMMAND);
    rig.named(Named::End);
    rig.press(Key::Character("v".into()), Modifiers::COMMAND);
    assert_eq!(rig.app.lists[0].rows, [1, 2, 3, 4, 0]);
    assert_eq!(rig.app.hand, None);
}

#[test]
fn something_else_can_be_dragged_into_a_list() {
    let mut rig = two(2);
    rig.app.away = vec![77];
    rig.point(Point::new(300.0, 190.0));
    rig.app.hand = Some(Hand::new("A song from the library"));
    rig.point(at(1, 0.2));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [0, 77, 1]);
}

#[test]
fn only_what_is_dragged_is_drawn_otherwise() {
    let mut rig = rig(5);
    let still = rig.picture(&Theme::Light, 1.0);
    drag(&mut rig, &[at(1, 0.5), at(3, 0.5)]);
    assert!(rig.picture(&Theme::Light, 1.0) != still, "line and words");
    rig.named(Named::Escape);
    assert!(rig.picture(&Theme::Light, 1.0) == still);
}

fn right(place: u16, part: f32) -> Point {
    at(place, part) + iced_core::Vector::new(200.0, 0.0)
}

#[test]
fn a_finger_brings_a_row_to_another_list_too() {
    for (from, to) in [(at(0, 0.5), right(1, 0.2)), (right(0, 0.5), at(1, 0.2))] {
        let mut rig = two(4);
        let id = touch::Finger(1);
        rig.send(Input::Touch(touch::Event::FingerPressed {
            id,
            position: from,
        }));
        for _ in 0..2 {
            rig.now += std::time::Duration::from_millis(300);
            rig.frame();
        }
        rig.send(Input::Touch(touch::Event::FingerMoved { id, position: to }));
        rig.send(Input::Touch(touch::Event::FingerLifted {
            id,
            position: to,
        }));
        let puts = moved(&rig)
            .into_iter()
            .filter(|event| matches!(event, Event::Put(_)));
        assert_eq!(puts.count(), 1, "{:?}", rig.app.heard);
        assert_eq!(rig.app.hand, None);
    }
}

#[test]
fn a_hand_that_nobody_holds_any_more_is_emptied() {
    // What does not come from a list, let go beside them all, with Escape and in a lost window.
    let release = Input::Mouse(iced_core::mouse::Event::ButtonReleased(Button::Left));
    let lost = Input::Window(window::Event::Unfocused);
    for end in [Some(release), Some(lost), None] {
        let mut rig = two(4);
        rig.app.hand = Some(Hand::new("Something"));
        rig.point(Point::new(50.0, -9.0));
        match end {
            Some(event) => rig.send(event),
            None => rig.named(Named::Escape),
        }
        rig.frame();
        assert_eq!(rig.app.hand, None);
    }
    // The list it came from forgot it, and its release was never heard.
    let mut rig = two(4);
    drag(&mut rig, &[at(1, 0.5), at(2, 0.5)]);
    let hand = rig.app.hand.clone();
    rig.named(Named::Escape);
    rig.let_go(Button::Left);
    rig.app.hand = hand;
    rig.app.heard.clear();
    rig.click(right(0, 0.5));
    assert_eq!(rig.app.hand, None);
    let puts = |event: &Event<u32>| matches!(event, Event::Put(_));
    assert!(!rig.app.heard.iter().any(puts), "{:?}", rig.app.heard);
}

#[test]
fn what_is_put_before_the_row_at_the_top_is_in_sight() {
    let mut rig = two(100);
    rig.app.lists[1].rows = vec![500, 501];
    rig.frame();
    rig.wheel(at(1, 0.5), -10.0);
    drag(&mut rig, &[right(0, 0.5), right(1, 0.5), at(0, 0.2)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows[29..32], [29, 500, 30]);
    let mut texts = rig.texts().into_iter();
    let (_, bounds) = texts.find(|(words, _)| words == "Row 500").expect("a row");
    assert!(bounds.y >= 0.0, "{bounds:?}");
}

#[test]
fn another_button_does_nothing_while_a_row_is_dragged() {
    let mut rig = rig(5);
    drag(&mut rig, &[at(1, 0.5), at(3, 0.8)]);
    rig.app.heard.clear();
    rig.hold(at(3, 0.8), Button::Right);
    rig.let_go(Button::Right);
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [0, 2, 3, 1, 4]);
}

#[test]
fn rows_that_go_away_while_they_are_dragged_are_not_moved() {
    let mut rig = rig(6);
    drag(&mut rig, &[at(1, 0.5), at(3, 0.8)]);
    rig.app.lists[0].rows.retain(|row| *row != 1);
    rig.let_go(Button::Left);
    assert!(moved(&rig).is_empty(), "{:?}", rig.app.heard);

    // One of two goes. The other one is dropped at its own place.
    rig.app.lists[0].chosen.all(&Keys::from(&[2, 3][..]));
    rig.frame();
    drag(&mut rig, &[at(1, 0.5), at(4, 0.5)]);
    rig.app.lists[0].rows.retain(|row| *row != 3);
    rig.point(at(1, 0.8));
    rig.let_go(Button::Left);
    assert!(moved(&rig).is_empty(), "{:?}", rig.app.heard);
}

#[test]
fn the_pointer_over_another_list_does_not_scroll_this_one() {
    let mut rig = two(100);
    drag(&mut rig, &[at(1, 0.5), at(2, 0.5), right(9, 0.8)]);
    for _ in 0..20 {
        rig.now += std::time::Duration::from_millis(20);
        rig.frame();
    }
    let texts = rig.texts();
    let first = texts.iter().find(|(words, _)| words == "Row 0");
    assert_eq!(first.expect("still at its top").1.y.floor(), 2.0);
}

#[test]
fn a_folded_group_takes_nothing_and_the_keyboard_passes_it() {
    let mut rig = rig(3);
    let group = |start, len| Group { start, len };
    rig.app.groups = vec![group(0, 2), group(2, 0), group(2, 1)];
    rig.named(Named::Tab);
    rig.app.lists[0].chosen = Chosen::one(1);
    rig.frame();
    alt(&mut rig, Named::ArrowDown);
    let place = Place::Before(2);
    assert_eq!(
        moved(&rig),
        [&Event::Move {
            keys: vec![1],
            place
        }]
    );

    let mut rig = two(0);
    rig.app.groups = vec![group(0, 0)];
    rig.frame();
    drag(&mut rig, &[right(0, 0.5), right(1, 0.5), at(0, 0.5)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[1].rows, [10, 11]);
}

#[test]
fn the_keyboard_can_put_before_the_first_row() {
    let mut rig = two(4);
    rig.named(Named::Tab);
    rig.app.lists[0].chosen = Chosen::one(1);
    rig.press(Key::Character("x".into()), Modifiers::COMMAND);
    rig.app.lists[1].chosen = Chosen::one(10);
    rig.named(Named::Tab);
    let shift = Modifiers::COMMAND.union(Modifiers::SHIFT);
    rig.press(Key::Character("V".into()), shift);
    assert_eq!(rig.app.lists[1].rows, [1, 10, 11]);
}

#[test]
fn a_program_can_let_only_the_dragged_row_go() {
    let mut rig = rig(6);
    rig.app.alone = true;
    rig.app.lists[0].chosen.all(&Keys::from(&[1, 2, 4][..]));
    rig.frame();
    drag(&mut rig, &[at(1, 0.5), at(3, 0.8)]);
    rig.let_go(Button::Left);
    let place = Place::Before(4);
    assert_eq!(
        moved(&rig),
        [&Event::Move {
            keys: vec![1],
            place
        }]
    );
    // The press alone has chosen it, as there is nothing to wait for.
    assert_eq!(rig.app.lists[0].chosen, Chosen::one(1));

    // The keyboard takes the row of the cursor.
    rig.app.heard.clear();
    rig.app.lists[0].chosen.all(&Keys::from(&[1, 5][..]));
    rig.frame();
    alt(&mut rig, Named::Home);
    let place = Place::Before(0);
    assert_eq!(
        moved(&rig),
        [&Event::Move {
            keys: vec![1],
            place
        }]
    );
}

#[test]
fn below_the_list_is_its_last_place_as_far_as_the_program_says() {
    let drop_at = |below: f32, y: f32| {
        let mut rig = rig(3);
        rig.app.below = below;
        rig.frame();
        drag(&mut rig, &[at(0, 0.5), at(1, 0.5), Point::new(50.0, y)]);
        rig.let_go(Button::Left);
        rig.app.lists[0].rows.clone()
    };
    // The list ends at 160, and 20 dots more count.
    assert_eq!(drop_at(40.0, 170.0), [1, 2, 0]);
    assert_eq!(drop_at(40.0, 190.0), [0, 1, 2]);

    // From another list, too, and only between the left and the right edge.
    let mut rig = two(3);
    rig.app.below = 40.0;
    rig.frame();
    let under = |x: f32| Point::new(x, 170.0);
    drag(&mut rig, &[at(0, 0.5), at(1, 0.5), under(250.0)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[1].rows, [10, 11, 0]);
    drag(&mut rig, &[at(0, 0.5), at(1, 0.5), under(500.0)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [1, 2]);
}

/// Where a drop counts below the list nothing of its rows is drawn.
#[test]
fn a_cover_ends_with_the_list() {
    const RED: iced_core::Color = iced_core::Color::from_rgb(1.0, 0.0, 0.0);
    fn view(app: &App) -> Element<'_, Message> {
        let clear = iced_core::Color::TRANSPARENT;
        let style = move |_: &iced_core::Theme| look::DragStyle {
            cover: RED,
            line: clear,
            words: iced_widget::container::Style::default(),
        };
        let look = look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0);
        let look = look.drag(look::Drag::new(style).below(40.0));
        let row = |row: usize| text(format!("Row {row}")).size(12).into();
        let keys = Keys::from(&app.lists[0].rows[..]);
        let list = List::new("Rows", keys, &app.lists[0].chosen, |_| String::new(), row)
            .on_event(|event| (0, event))
            .look(look)
            .height(5.0 * ROW)
            .sortable();
        Window::new(column![list]).into()
    }
    let mut app = App::default();
    app.lists[0].rows = (0..20).collect();
    app.lists[0].chosen = Chosen::one(4);
    for row in [5, 6, 0] {
        app.lists[0].chosen.toggle(row);
    }
    let mut rig = Rig::new(app, view, update, SIZE);
    drag(&mut rig, &[at(0, 0.5), at(1, 0.5), at(2, 0.5)]);
    let (size, dots) = rig.picture(&iced_core::Theme::Light, 1.0);
    let red = |y: f32| {
        let at = (y as usize * size.width as usize + 150) * 4;
        dots[at] > 200 && dots[at + 1] < 50
    };
    assert!(red(4.5 * ROW), "the fifth one is covered");
    assert!(!red(5.5 * ROW), "beyond the list");
}

#[test]
fn where_a_click_counts_on_release_a_drag_is_no_click() {
    let mut rig = rig(4);
    rig.app.on_release = true;
    rig.frame();
    drag(&mut rig, &[at(0, 0.5), at(2, 0.8)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [1, 2, 0, 3]);
    let clicks = |rig: &Rig<App, Message>| {
        let mut all = rig.app.heard.iter();
        all.any(|event| matches!(event, Event::Click { .. }))
    };
    assert!(!clicks(&rig), "{:?}", rig.app.heard);
    rig.click(at(1, 0.5));
    assert!(clicks(&rig));
}

fn touched(rig: &mut Rig<App, Message>, events: &[touch::Event]) {
    rig.together(
        &events
            .iter()
            .map(|event| Input::Touch(*event))
            .collect::<Vec<_>>(),
    );
}

/// A finger that rests until it has the row.
fn held(rig: &mut Rig<App, Message>, position: Point) -> touch::Finger {
    let id = touch::Finger(1);
    touched(rig, &[touch::Event::FingerPressed { id, position }]);
    for _ in 0..2 {
        rig.now += std::time::Duration::from_millis(300);
        rig.frame();
    }
    id
}

#[test]
fn only_the_finger_that_took_the_row_moves_it() {
    let mut rig = rig(8);
    let one = held(&mut rig, at(1, 0.5));
    let two = touch::Finger(2);
    let there = at(4, 0.8);
    let other = |part| at(7, part);
    touched(
        &mut rig,
        &[touch::Event::FingerPressed {
            id: two,
            position: other(0.5),
        }],
    );
    // Both in one frame, and the pointer is at the last of them.
    touched(
        &mut rig,
        &[
            touch::Event::FingerMoved {
                id: one,
                position: there,
            },
            touch::Event::FingerMoved {
                id: two,
                position: other(0.6),
            },
        ],
    );
    touched(
        &mut rig,
        &[touch::Event::FingerLifted {
            id: two,
            position: other(0.6),
        }],
    );
    assert!(moved(&rig).is_empty(), "{:?}", rig.app.heard);
    touched(
        &mut rig,
        &[
            touch::Event::FingerLifted {
                id: one,
                position: there,
            },
            touch::Event::FingerPressed {
                id: two,
                position: other(0.5),
            },
        ],
    );
    assert_eq!(rig.app.lists[0].rows[..6], [0, 2, 3, 4, 1, 5]);
}

#[test]
fn another_finger_puts_nothing_into_another_list() {
    let mut rig = two(4);
    let one = held(&mut rig, at(0, 0.5));
    let id = touch::Finger(2);
    let position = right(1, 0.2);
    touched(&mut rig, &[touch::Event::FingerPressed { id, position }]);
    touched(&mut rig, &[touch::Event::FingerLifted { id, position }]);
    assert!(rig.app.hand.is_some(), "{:?}", rig.app.heard);
    assert_eq!(rig.app.lists[0].rows.len(), 4);
    let to = [touch::Event::FingerMoved { id: one, position }];
    touched(&mut rig, &to);
    touched(
        &mut rig,
        &[touch::Event::FingerLifted { id: one, position }],
    );
    assert_eq!(rig.app.lists[0].rows.len(), 3);
    assert_eq!(rig.app.hand, None);
}

#[test]
fn escape_drops_a_row_in_a_dialog_and_leaves_it_open() {
    #[derive(Debug, Clone)]
    enum Sent {
        List(Message),
        Close,
    }
    fn inside(app: &App) -> Element<'_, Sent> {
        let lists = iced_widget::container(view(app).map(Sent::List));
        let open = crate::layout::dialog("Order", lists.width(400).height(200));
        let open = open.close("Close", Sent::Close);
        Window::new(crate::layout::over("A page", [open])).into()
    }
    fn follow(app: &mut App, sent: Sent) -> Task<Sent> {
        match sent {
            Sent::List(message) => _ = update(app, message),
            Sent::Close => app.hidden.push(99),
        }
        Task::none()
    }
    let mut rig = Rig::new(rig(6).app, inside, follow, (700.0, 500.0));
    crate::clock::pass(crate::focus::PAUSE);
    let row = rig.find("Row 1");
    rig.hold(row, Button::Left);
    rig.point(row + iced_core::Vector::new(0.0, 3.0 * ROW));
    rig.named(Named::Escape);
    assert!(rig.app.hidden.is_empty(), "it is still open");
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [0, 1, 2, 3, 4, 5]);
    rig.named(Named::Escape);
    assert_eq!(rig.app.hidden, [99], "nothing is held any more");
}

#[test]
fn what_is_out_of_sight_takes_no_row_from_a_finger() {
    fn view(app: &App) -> Element<'_, Message> {
        let page = iced_widget::scrollable(super_view(app)).height(60);
        column![page].into()
    }
    use self::view as super_view;
    let mut rig = Rig::new(rig(8).app, view, update, SIZE);
    let one = held(&mut rig, at(1, 0.5));
    let there = at(5, 0.5);
    touched(
        &mut rig,
        &[touch::Event::FingerMoved {
            id: one,
            position: there,
        }],
    );
    touched(
        &mut rig,
        &[touch::Event::FingerLifted {
            id: one,
            position: there,
        }],
    );
    let moves = moved(&rig).into_iter();
    assert_eq!(
        moves
            .filter(|event| matches!(event, Event::Move { .. }))
            .count(),
        0
    );
}

#[test]
fn a_finger_that_was_there_before_takes_no_row_of_another() {
    let mut rig = two(4);
    let id = touch::Finger(2);
    let position = right(1, 0.2);
    touched(&mut rig, &[touch::Event::FingerPressed { id, position }]);
    let position = right(2, 0.2);
    touched(&mut rig, &[touch::Event::FingerMoved { id, position }]);
    let one = held(&mut rig, at(0, 0.5));
    assert!(rig.app.hand.is_some());
    let beside = Point::new(50.0, 500.0);
    for event in [
        touch::Event::FingerMoved {
            id: one,
            position: beside,
        },
        touch::Event::FingerLifted {
            id: one,
            position: beside,
        },
    ] {
        touched(&mut rig, &[event]);
    }
    let rows = |rig: &Rig<App, Message>| [0, 1].map(|at| rig.app.lists[at].rows.len());
    assert_eq!(rows(&rig), [4, 2], "{:?}", rig.app.heard);
}

#[test]
fn the_mouse_clicks_where_it_is_while_a_finger_is_down() {
    let mut rig = rig(8);
    let one = touch::Finger(1);
    touched(
        &mut rig,
        &[touch::Event::FingerPressed {
            id: one,
            position: at(1, 0.5),
        }],
    );
    rig.click(at(5, 0.5));
    let clicks = rig.app.heard.iter().filter_map(|event| match event {
        Event::Click { key, .. } => Some(*key),
        _ => None,
    });
    assert_eq!(clicks.collect::<Vec<_>>(), [5]);
}

#[test]
fn a_press_of_the_mouse_ends_what_a_finger_holds() {
    let mut rig = two(8);
    held(&mut rig, at(1, 0.5));
    rig.hold(Point::new(50.0, 500.0), Button::Left);
    rig.frame();
    rig.frame();
    let takes = rig.app.heard.iter();
    let takes = takes.filter(|event| matches!(event, Event::Take { .. }));
    assert_eq!(takes.count(), 1, "{:?}", rig.app.heard);
}

#[test]
fn a_click_whose_end_was_not_heard_takes_no_row_after_a_finger_has() {
    let mut rig = two(8);
    // A page around the list may keep the release for itself while another finger is on it.
    rig.hold(at(5, 0.5), Button::Left);
    held(&mut rig, at(1, 0.5));
    rig.named(Named::Escape);
    rig.hold(at(3, 0.5), Button::Right);
    let heard = rig.app.heard.iter();
    let takes = heard.filter(|event| matches!(event, Event::Take { .. }));
    assert_eq!(takes.count(), 1, "{:?}", rig.app.heard);
    assert!(matches!(
        rig.app.heard.last(),
        Some(Event::Menu { key: 3, .. })
    ));
}

#[test]
fn the_place_is_right_when_the_page_was_scrolled_meanwhile() {
    fn page(app: &App) -> Element<'_, Message> {
        let below = iced_widget::space().height(400);
        iced_widget::scrollable(column![view(app), below])
            .height(300)
            .into()
    }
    let mut rig = Rig::new(rig(8).app, page, update, (400.0, 300.0));
    let one = held(&mut rig, at(5, 0.5));
    // The wheel below the list scrolls the page by two rows.
    rig.wheel(Point::new(50.0, 280.0), -2.0 * ROW / 60.0);
    let position = at(1, 0.2);
    touched(&mut rig, &[touch::Event::FingerMoved { id: one, position }]);
    touched(
        &mut rig,
        &[touch::Event::FingerLifted { id: one, position }],
    );
    assert_eq!(rig.app.lists[0].rows, [0, 1, 2, 5, 3, 4, 6, 7]);
}

/// A list with blue lines and red words at the pointer, a part of a dot below the top. The height is
/// in tenths.
fn between_dots<const WIDTH: u16, const TENTHS: u16>() -> Rig<App, Message> {
    fn view<const WIDTH: u16, const TENTHS: u16>(app: &App) -> Element<'_, Message> {
        let line = look::Line {
            above: 0.0,
            height: 1.0,
            below: 0.0,
        };
        let look = look::List::new(|_, _| look::RowStyle::default())
            .row(ROW, 4.0)
            .line(line, |_| iced_core::Color::from_rgb8(0, 0, 255));
        let look = look.drag(look::Drag::new(|theme| {
            let mut style = look::Drag::default().paint.style(theme, ());
            style.words.text_color = Some(iced_core::Color::from_rgb8(255, 0, 0));
            style.words.background = Some(iced_core::Color::WHITE.into());
            style
        }));
        let name = |_| "A song with a name that is much too long".to_owned();
        let row = |_| iced_widget::space().height(ROW).into();
        let list = List::new(
            "Rows",
            Keys::from(&app.lists[0].rows[..]),
            &app.lists[0].chosen,
            name,
            row,
        )
        .look(look)
        .on_event(|event| (0, event))
        .height(f32::from(TENTHS) / 10.0)
        .sortable();
        let above = iced_widget::space().height(0.4);
        // The card of the list, which shows without the sign of the window.
        let content = column![above, list].width(f32::from(WIDTH));
        Window::new(content).drag_sign(false).into()
    }
    Rig::new(rig(20).app, view::<WIDTH, TENTHS>, update, SIZE)
}

/// The dots with such a colour.
fn dots(
    rig: &mut Rig<App, Message>,
    of: fn([u8; 3]) -> bool,
) -> std::collections::BTreeSet<(usize, usize)> {
    let (size, bytes) = rig.picture(&Theme::Light, 1.0);
    let width = size.width as usize;
    let all = bytes.as_chunks::<4>().0.iter().enumerate();
    let all = all.filter(|(_, dot)| of([dot[0], dot[1], dot[2]]));
    all.map(|(at, _)| (at % width, at / width)).collect()
}

#[test]
fn the_line_below_a_row_and_the_end_lie_on_dots() {
    let mut rig = between_dots::<200, 907>();
    let blue: fn([u8; 3]) -> bool = |[red, _, blue]| blue > 200 && red < 250;
    let lines = |rig: &mut Rig<App, Message>| -> Vec<usize> {
        let dots = dots(rig, blue).into_iter();
        dots.filter(|(x, _)| *x == 100).map(|(_, y)| y).collect()
    };
    let rows = lines(&mut rig);
    assert!(rows.len() >= 4, "{rows:?}");
    assert!(rows.windows(2).all(|two| two[1] - two[0] == 20), "{rows:?}");
    // The end lies between two dots.
    rig.wheel(at(1, 0.5), -100.0);
    let node = |rig: &mut Rig<App, Message>| {
        let tree = rig.result(crate::access::tree()).expect("a tree");
        let is_row = |node: &crate::access::Node| node.info.role == crate::access::Role::Row;
        tree.into_iter().rfind(is_row).expect("a row").bounds.y
    };
    let y = node(&mut rig);
    assert!(((y - 0.4) - (y - 0.4).round()).abs() < 0.01, "{y}");
}

#[test]
fn the_words_at_the_pointer_stay_in_their_card() {
    let mut rig = between_dots::<100, 1800>();
    drag(&mut rig, &[at(1, 0.5), at(3, 0.5)]);
    let red: fn([u8; 3]) -> bool = |[red, green, blue]| red > 200 && green < 160 && blue < 160;
    let red = dots(&mut rig, red);
    assert!(!red.is_empty());
    let most = red.iter().map(|(x, _)| *x).max();
    assert!(most < Some(96), "{most:?}");
}

#[test]
fn a_row_is_dragged_from_the_second_press_of_a_double_click_too() {
    let mut rig = rig(6);
    rig.click(at(1, 0.5));
    drag(&mut rig, &[at(1, 0.5), at(3, 0.8)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [0, 2, 3, 1, 4, 5]);
}

#[test]
fn room_around_the_rows_scrolls_along_and_takes_a_drop() {
    fn view(app: &App) -> Element<'_, Message> {
        let look = look::List::new(|_, _| look::RowStyle::default())
            .row(ROW, 4.0)
            .around(10.0, 14.0);
        let name = |row| format!("Row {row}");
        let row = |_| iced_widget::space().height(ROW).into();
        let rows = Keys::from(&app.lists[0].rows[..]);
        let list = List::new("Rows", rows, &app.lists[0].chosen, name, row)
            .look(look)
            .on_event(|event| (0, event))
            .sortable();
        Window::new(column![list]).into()
    }
    let place = |rig: &mut Rig<App, Message>, row: usize| {
        let tree = rig.result(crate::access::tree()).expect("a tree");
        let is_row = |node: &crate::access::Node| node.info.role == crate::access::Role::Row;
        let mut rows = tree.into_iter().filter(is_row);
        rows.nth(row).expect("a row").bounds.y
    };
    let mut rig = Rig::new(rig(4).app, view, update, SIZE);
    assert_eq!(place(&mut rig, 0), 10.0);
    // Beside the rows nothing is chosen.
    rig.click(Point::new(50.0, 5.0));
    rig.click(Point::new(50.0, 95.0));
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
    let middle = |row: f32| Point::new(50.0, 10.0 + (row + 0.5) * ROW);
    drag(
        &mut rig,
        &[middle(0.0), middle(2.0), Point::new(50.0, 100.0)],
    );
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [1, 2, 3, 0]);
    // Above the rows there is no place, it stays where it was.
    drag(&mut rig, &[middle(3.0), middle(1.0), Point::new(50.0, 3.0)]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lists[0].rows, [1, 2, 3, 0]);

    // Both ends can be reached, with the keyboard as well.
    let mut rig = Rig::new(self::rig(20).app, view, update, SIZE);
    rig.click(middle(0.0));
    rig.named(Named::End);
    rig.frame();
    let tree = rig.result(crate::access::tree()).expect("a tree");
    let is_last = |node: &&crate::access::Node| node.info.label == "Row 19";
    let last = tree.iter().find(is_last).expect("the last row").bounds;
    assert_eq!(last.y + last.height, SIZE.1 - 14.0);
    rig.named(Named::Home);
    rig.frame();
    assert_eq!(place(&mut rig, 0), 10.0);
}

#[test]
fn a_list_may_rest_where_it_is_and_end_without_the_last_gap() {
    fn view(app: &App) -> Element<'_, Message> {
        let look = look::List::new(|_, _| look::RowStyle::default())
            .row(ROW, 4.0)
            .around(0.0, -3.0);
        let row = |_| iced_widget::space().height(ROW).into();
        let rows = Keys::from(&app.lists[0].rows[..]);
        let name = |row| format!("Row {row}");
        let list = List::new("Rows", rows, &app.lists[0].chosen, name, row)
            .look(look)
            .stays()
            .on_event(|event| (0, event));
        Window::new(column![list]).into()
    }
    let mut rig = Rig::new(rig(50).app, view, update, SIZE);
    let top = |rig: &mut Rig<App, Message>, name: &str| {
        let tree = rig.result(crate::access::tree()).expect("a tree");
        let row = tree.iter().find(|node| node.info.label == name);
        row.map(|row| row.bounds.y)
    };
    rig.click(Point::new(50.0, 5.0));
    rig.named(Named::End);
    rig.frame();
    assert_eq!(rig.app.lists[0].chosen.cursor(), Some(&49));
    assert_eq!(top(&mut rig, "Row 0"), Some(0.0), "it did not follow");
    rig.wheel(Point::new(50.0, 50.0), -999.0);
    rig.frame();
    let last = top(&mut rig, "Row 49").expect("the last row");
    assert_eq!(last + ROW, SIZE.1 + 3.0);
}

#[test]
fn a_row_under_a_resting_finger_scrolls_nothing_away() {
    let top = |rig: &mut Rig<App, Message>| rig.texts()[0].clone();
    let wait = |rig: &mut Rig<App, Message>| {
        for _ in 0..60 {
            rig.now += std::time::Duration::from_millis(16);
            rig.frame();
        }
    };
    for exchange in [false, true] {
        let mut rig = rig(100);
        rig.app.exchange = exchange;
        rig.frame();
        let place = Point::new(50.0, SIZE.1 - 10.0);
        let before = top(&mut rig);
        let id = held(&mut rig, place);
        wait(&mut rig);
        assert_eq!(top(&mut rig), before, "{exchange}");
        let position = place - iced_core::Vector::new(10.0, 0.0);
        touched(&mut rig, &[touch::Event::FingerMoved { id, position }]);
        wait(&mut rig);
        assert_ne!(top(&mut rig), before, "{exchange}");
    }
}
