//! What is dragged out of a list and put onto something that is no list.

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::{Event as Input, Point, Theme, keyboard, mouse, touch};
use iced_runtime::Task;
use iced_widget::{Space, column, container, text};
use rcubes_test::{Element, Rig};

use crate::focus::Window;
use crate::input::button;
use crate::list::{Arrows, Chosen, Event, Hand, Keys, List, goal};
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

fn rig() -> Rig<App, Message> {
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
