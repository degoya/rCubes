//! What is dragged out of a list and put onto something that is no list.

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::widget::operation::{Operation as _, Outcome, black_box};
use iced_core::{Event as Input, Point, Theme, keyboard, mouse, touch};
use iced_runtime::Task;
use iced_widget::{Space, column, container, text};
use rcubes_test::{Element, Rig};

use crate::access;
use crate::focus::Window;
use crate::input::button;
use crate::list::{Arrows, Chosen, Event, Hand, Keys, List, goal};
use crate::tabs::{Tab, Tabs};
use crate::theme::Rgb;

const RED: Rgb = Rgb([240, 150, 150]);

#[derive(Default)]
struct App {
    chosen: Chosen<u32>,
    hand: Option<Hand>,
    away: Vec<u32>,
    put: Vec<(usize, Vec<u32>)>,
    let_go: usize,
    pressed: usize,
}

#[derive(Debug, Clone)]
enum Message {
    List(Event<u32>),
    Put(usize),
    Press,
}

const KEYS: [u32; 3] = [10, 11, 12];

/// Three rows of 20 above two goals of 60 with a gap of 20 before each.
fn view(app: &App) -> Element<'_, Message> {
    let hand = app.hand.as_ref();
    let row = |row: usize| text(KEYS[row]).into();
    let name = |row: usize| KEYS[row].to_string();
    let list = List::new("Songs", Keys::from(&KEYS[..]), &app.chosen, name, row)
        .heights(20.0)
        .gives(hand)
        .on_event(Message::List)
        .height(60);
    let place = |at, inside: Element<'static, Message>| {
        goal(
            container(inside).width(200).height(60),
            hand,
            Message::Put(at),
        )
        .tint(RED)
    };
    let gap = || Space::new().height(20);
    let first = button("Play", Some(Message::Press)).into();
    let second = text("Second").into();
    Window::new(column![list, gap(), place(0, first), gap(), place(1, second)].width(200)).into()
}

/// The same list above three tabs. The one in the middle takes nothing.
fn with_tabs(app: &App) -> Element<'_, Message> {
    let hand = app.hand.as_ref();
    let row = |row: usize| text(KEYS[row]).into();
    let name = |row: usize| KEYS[row].to_string();
    let list = List::new("Songs", Keys::from(&KEYS[..]), &app.chosen, name, row)
        .heights(20.0)
        .gives(hand)
        .on_event(Message::List)
        .height(60);
    let tabs = ["One", "Two", "Three"].into_iter().enumerate();
    let tabs = tabs.map(|(at, title)| Tab::new(at, title)).collect();
    let tabs = Tabs::new("Lists", tabs, 0, |_| Message::Press);
    let tabs = tabs.goals(hand, |at| *at != 1, Message::Put);
    Window::new(column![list, tabs].width(200)).into()
}

fn rig() -> Rig<App, Message> {
    rig_of(view)
}

fn rig_of(view: fn(&App) -> Element<'_, Message>) -> Rig<App, Message> {
    let update = |app: &mut App, message| {
        match message {
            Message::List(event) => {
                app.chosen
                    .follow(&event, Arrows::Choose, &Keys::from(&KEYS[..]));
                match event {
                    Event::Take { keys, hand } => (app.away, app.hand) = (keys, Some(hand)),
                    Event::LetGo => {
                        app.hand = None;
                        app.let_go += 1;
                    }
                    _ => {}
                }
            }
            Message::Put(at) => {
                app.put.push((at, std::mem::take(&mut app.away)));
                app.hand = None;
            }
            Message::Press => app.pressed += 1,
        }
        Task::none()
    };
    Rig::new(App::default(), view, update, (200.0, 240.0))
}

const ROW: Point = Point::new(100.0, 30.0);
const FIRST: Point = Point::new(150.0, 110.0);
const SECOND: Point = Point::new(150.0, 190.0);
const BESIDE: Point = Point::new(150.0, 150.0);

fn drag(rig: &mut Rig<App, Message>, way: &[Point]) {
    rig.hold(ROW, Button::Left);
    rig.point(ROW + iced_core::Vector::new(0.0, 12.0));
    for to in way {
        rig.point(*to);
    }
}

#[test]
fn it_takes_what_is_let_go_over_it() {
    let mut rig = rig();
    drag(&mut rig, &[FIRST, SECOND]);
    assert!(rig.app.hand.is_some());
    rig.let_go(Button::Left);
    rig.frame();
    assert_eq!(rig.app.put, [(1, vec![11])]);
    assert_eq!(rig.app.let_go, 0, "it went somewhere");
}

#[test]
fn beside_it_and_with_escape_it_goes_nowhere() {
    let mut rig = rig();
    drag(&mut rig, &[SECOND, BESIDE]);
    rig.let_go(Button::Left);
    rig.frame();
    assert!(rig.app.let_go > 0 && rig.app.hand.is_none());
    drag(&mut rig, &[SECOND]);
    rig.named(Named::Escape);
    rig.let_go(Button::Left);
    rig.frame();
    assert!(rig.app.put.is_empty() && rig.app.hand.is_none());
    // Both before the next picture.
    drag(&mut rig, &[SECOND]);
    let escape = keyboard::Event::KeyPressed {
        key: Key::Named(Named::Escape),
        modified_key: Key::Named(Named::Escape),
        physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Escape),
        location: keyboard::Location::Standard,
        modifiers: Modifiers::empty(),
        text: None,
        repeat: false,
    };
    rig.together(&[
        Input::Keyboard(escape),
        Input::Mouse(mouse::Event::ButtonReleased(Button::Left)),
    ]);
    assert!(rig.app.put.is_empty());
}

#[test]
fn only_the_one_below_has_an_edge() {
    let mut rig = rig();
    let edges = |rig: &mut Rig<App, Message>| {
        let (size, dots) = rig.picture(&Theme::Dark, 1.0);
        [110_usize, 190].map(|y| {
            let at = y * size.width as usize * 4;
            dots[at..at + 3] == RED.0
        })
    };
    // So fast that the row is taken with the last move.
    rig.hold(ROW, Button::Left);
    rig.point(FIRST);
    rig.frame();
    assert_eq!(edges(&mut rig), [true, false]);
    rig.point(SECOND);
    assert_eq!(edges(&mut rig), [false, true]);
    rig.point(BESIDE);
    assert_eq!(edges(&mut rig), [false, false]);
    rig.point(SECOND);
    rig.let_go(Button::Left);
    assert_eq!(edges(&mut rig), [false, false]);
}

#[test]
fn without_a_hand_it_changes_nothing() {
    let mut rig = rig();
    let play = rig.find("Play");
    rig.click(play);
    assert_eq!(rig.app.pressed, 1);
    assert!(rig.app.put.is_empty());
    assert_eq!(rig.restless(), None);
}

#[test]
fn a_finger_puts_a_row_there() {
    let mut rig = rig();
    let id = touch::Finger(1);
    let finger = |rig: &mut Rig<App, Message>, event| rig.send(Input::Touch(event));
    rig.point(ROW);
    finger(&mut rig, touch::Event::FingerPressed { id, position: ROW });
    for _ in 0..3 {
        rig.now += std::time::Duration::from_millis(300);
        rig.frame();
    }
    assert!(rig.app.hand.is_some());
    rig.point(SECOND);
    let position = SECOND;
    finger(&mut rig, touch::Event::FingerMoved { id, position });
    finger(&mut rig, touch::Event::FingerLifted { id, position });
    rig.frame();
    assert_eq!(rig.app.put, [(1, vec![11])]);
}

#[test]
fn what_was_cut_is_put_where_the_keyboard_is() {
    let mut rig = rig();
    rig.click(ROW);
    rig.press(Key::Character("x".into()), Modifiers::COMMAND);
    assert!(rig.app.hand.is_some());
    rig.named(Named::Tab);
    rig.press(Key::Character("v".into()), Modifiers::COMMAND);
    assert_eq!(rig.app.put, [(0, vec![11])]);
}

fn tab(rig: &mut Rig<App, Message>, title: &str) -> Point {
    let mut tree = access::tree();
    rig.operate(&mut black_box(&mut tree));
    let Outcome::Some(nodes) = tree.finish() else {
        panic!("no nodes");
    };
    let node = nodes.iter().find(|node| node.info.label == title);
    node.expect("the tab").bounds.center()
}

#[test]
fn a_tab_takes_it_if_the_program_says_so() {
    let mut rig = rig_of(with_tabs);
    let (one, two, three) = (
        tab(&mut rig, "One"),
        tab(&mut rig, "Two"),
        tab(&mut rig, "Three"),
    );
    drag(&mut rig, &[one, three]);
    let with_edge = rig.picture(&Theme::Dark, 1.0).1;
    rig.point(two);
    let without = rig.picture(&Theme::Dark, 1.0).1;
    assert_ne!(with_edge, without);
    rig.let_go(Button::Left);
    rig.frame();
    assert!(rig.app.put.is_empty(), "this one takes nothing");
    assert!(rig.app.let_go > 0 && rig.app.hand.is_none());
    rig.app.let_go = 0;
    drag(&mut rig, &[three]);
    rig.let_go(Button::Left);
    rig.frame();
    assert_eq!(rig.app.put, [(2, vec![11])]);
    assert_eq!((rig.app.let_go, rig.app.pressed), (0, 0), "nor chosen");
    // With an empty hand a click chooses, as ever.
    rig.click(three);
    assert_eq!(rig.app.pressed, 1);
}

#[test]
fn escape_over_a_tab_puts_it_back() {
    let mut rig = rig_of(with_tabs);
    let three = tab(&mut rig, "Three");
    drag(&mut rig, &[three]);
    rig.named(Named::Escape);
    rig.let_go(Button::Left);
    rig.frame();
    assert!(rig.app.put.is_empty() && rig.app.hand.is_none());
}
