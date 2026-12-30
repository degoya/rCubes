//! Rows of a list that are put onto the places beside it.

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::{Button, Interaction};
use iced_core::{Event as Input, Point, Theme, touch, window};
use iced_runtime::Task;
use iced_widget::{Row, text};
use rcubes_test::{Element, Rig};

use crate::access::Node;
use crate::focus::Window;
use crate::icon::Icon;
use crate::list::{Arrows, Chosen, Event, Hand, Keys, List};
use crate::rail::{Place, rail};

const ROWS: [&str; 4] = ["Report", "Plan", "Letter", "Bill"];
const PLACES: [&str; 4] = ["Mail", "Calendar", "Tasks", "Away"];

#[derive(Default)]
struct App {
    chosen: Chosen<&'static str>,
    hand: Option<Hand>,
    away: Vec<&'static str>,
    /// The places stand at the right of the list.
    after: bool,
    /// There is no list.
    alone: bool,
    /// The program forgets to empty the hand.
    forgets: bool,
    heard: Vec<String>,
}

#[derive(Debug, Clone)]
enum Message {
    List(Event<&'static str>),
    Go(&'static str),
    Over(&'static str),
    Left(&'static str),
    Put(&'static str),
    LetGo,
}

type Tested = Rig<App, Message>;

fn view(app: &App) -> Element<'_, Message> {
    let hand = app.hand.as_ref();
    let places = PLACES.map(|name| {
        let press = (name != "Away").then_some(Message::Go(name));
        let place = Place::new(Icon::Folder, name, press).chosen(name == "Mail");
        if name == "Mail" {
            return place;
        }
        let aim = (Message::Over(name), Message::Left(name));
        place.on_put(Message::Put(name)).on_aim(aim.0, aim.1)
    });
    let places = rail("Places", "More places", places).takes(hand, Message::LetGo);
    let mut parts: Vec<Element<'_, Message>> = vec![places.into()];
    if !app.alone {
        let name = |row: usize| ROWS[row].to_owned();
        let row = |row: usize| text(ROWS[row]).into();
        let list = List::new("Letters", Keys::from(&ROWS[..]), &app.chosen, name, row);
        parts.push(list.on_event(Message::List).gives(hand).into());
    }
    if app.after {
        parts.reverse();
    }
    Window::new(Row::with_children(parts)).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::List(event) => {
            app.chosen
                .follow(&event, Arrows::Choose, &Keys::from(&ROWS[..]));
            match event {
                Event::Take { keys, hand } => (app.away, app.hand) = (keys, Some(hand)),
                Event::LetGo => {
                    app.hand = None;
                    app.heard.push("the list lets go".into());
                }
                _ => {}
            }
        }
        Message::Go(name) => app.heard.push(format!("go {name}")),
        Message::Over(name) => app.heard.push(format!("over {name}")),
        Message::Left(name) => app.heard.push(format!("left {name}")),
        Message::Put(name) => {
            app.heard.push(format!("{} to {name}", app.away.join("+")));
            if !app.forgets {
                app.hand = None;
            }
        }
        Message::LetGo => {
            app.hand = None;
            app.heard.push("let go".into());
        }
    }
    Task::none()
}

fn rig(app: App) -> Tested {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new(app, view, update, (400.0, 300.0))
}

fn at(rig: &mut Tested, label: &str) -> Point {
    let nodes: Vec<Node> = rig.result(crate::access::tree()).expect("at once");
    let found = nodes.into_iter().find(|node| node.info.label == label);
    let bounds = found.unwrap_or_else(|| panic!("no {label}")).bounds;
    bounds.center()
}

fn touched(rig: &mut Tested, event: touch::Event) {
    rig.send(Input::Touch(event));
}

/// All that was heard since the last time.
fn heard(rig: &mut Tested) -> Vec<String> {
    rig.frame();
    std::mem::take(&mut rig.app.heard)
}

#[test]
fn a_row_is_put_onto_a_place_at_either_side_of_the_list() {
    for after in [false, true] {
        let mut rig = rig(App {
            after,
            ..App::default()
        });
        let [mail, calendar, tasks] = PLACES[..3] else {
            unreachable!()
        };
        let [mail, calendar, tasks] = [mail, calendar, tasks].map(|name| at(&mut rig, name));
        let row = rig.find("Plan");
        rig.hold(row, Button::Left);
        rig.point(mail);
        assert_eq!(rig.interaction(), Interaction::NotAllowed);
        assert!(heard(&mut rig).is_empty());
        let before = rig.picture(&Theme::Light, 1.0);
        rig.point(calendar);
        assert_eq!(rig.interaction(), Interaction::Grabbing);
        assert_eq!(heard(&mut rig), ["over Calendar"]);
        assert!(rig.picture(&Theme::Light, 1.0) != before, "it shows it");
        rig.point(tasks);
        assert_eq!(heard(&mut rig), ["left Calendar", "over Tasks"]);
        rig.let_go(Button::Left);
        assert_eq!(heard(&mut rig), ["Plan to Tasks"], "and nothing lets go");
        // All is as before.
        rig.point(calendar);
        assert_eq!(rig.interaction(), Interaction::Pointer);
        rig.click(calendar);
        assert_eq!(heard(&mut rig), ["go Calendar"]);
    }
}

#[test]
fn elsewhere_it_goes_nowhere() {
    for to in ["Mail", "Away"] {
        let mut rig = rig(App::default());
        let to = at(&mut rig, to);
        let row = rig.find("Plan");
        rig.hold(row, Button::Left);
        rig.point(to);
        assert_eq!(rig.interaction(), Interaction::NotAllowed);
        rig.let_go(Button::Left);
        let heard = heard(&mut rig);
        assert!(
            !heard.is_empty()
                && heard
                    .iter()
                    .all(|one| one.ends_with("let go") || one.ends_with("lets go")),
            "{heard:?}"
        );
        assert!(rig.app.hand.is_none());
    }
}

#[test]
fn escape_and_another_window_take_it_back() {
    for escape in [true, false] {
        let mut rig = rig(App::default());
        let to = at(&mut rig, "Tasks");
        let row = rig.find("Plan");
        rig.hold(row, Button::Left);
        rig.point(to);
        assert_eq!(heard(&mut rig), ["over Tasks"]);
        if escape {
            rig.named(Named::Escape);
        } else {
            rig.send(Input::Window(window::Event::Unfocused));
        }
        let first = heard(&mut rig);
        assert_eq!(first[0], "left Tasks");
        assert!(rig.app.hand.is_none(), "{first:?}");
        rig.let_go(Button::Left);
        assert!(heard(&mut rig).is_empty());
    }
}

#[test]
fn one_finger_does_it_and_another_one_does_not() {
    for after in [false, true] {
        let mut rig = rig(App {
            after,
            ..App::default()
        });
        let to = at(&mut rig, "Tasks");
        let other = at(&mut rig, "Calendar");
        let (one, two) = (touch::Finger(1), touch::Finger(2));
        let position = rig.find("Bill");
        touched(&mut rig, touch::Event::FingerPressed { id: one, position });
        rig.frame();
        rig.now += std::time::Duration::from_millis(600);
        rig.frame();
        assert!(rig.app.hand.is_some());
        touched(
            &mut rig,
            touch::Event::FingerMoved {
                id: one,
                position: to,
            },
        );
        assert_eq!(heard(&mut rig), ["over Tasks"]);
        let position = other;
        touched(&mut rig, touch::Event::FingerPressed { id: two, position });
        touched(&mut rig, touch::Event::FingerLifted { id: two, position });
        let of_other = heard(&mut rig);
        assert!(
            of_other.iter().all(|one| one == "go Calendar"),
            "{of_other:?}"
        );
        touched(
            &mut rig,
            touch::Event::FingerLifted {
                id: one,
                position: to,
            },
        );
        assert_eq!(heard(&mut rig), ["Bill to Tasks"]);
    }
}

#[test]
fn the_keyboard_cuts_a_row_and_puts_it_onto_a_place() {
    let key = |rig: &mut Tested, letter: &str| {
        rig.press(Key::Character(letter.into()), Modifiers::COMMAND);
    };
    let mut rig = rig(App::default());
    let row = rig.find("Letter");
    rig.click(row);
    key(&mut rig, "x");
    assert!(rig.app.hand.is_some());
    // The mouse has nothing to do with it.
    let to = at(&mut rig, "Tasks");
    rig.point(to);
    assert_eq!(rig.interaction(), Interaction::Pointer);
    rig.named(Named::Tab);
    key(&mut rig, "v");
    assert!(heard(&mut rig).is_empty(), "the first place takes nothing");
    rig.named(Named::ArrowDown);
    key(&mut rig, "v");
    assert_eq!(heard(&mut rig), ["Letter to Calendar"]);
    key(&mut rig, "v");
    assert!(heard(&mut rig).is_empty(), "the hand is empty");
    rig.click(row);
    key(&mut rig, "x");
    rig.named(Named::Tab);
    rig.named(Named::Escape);
    assert_eq!(heard(&mut rig), ["let go"]);
    assert!(rig.app.hand.is_none());
}

/// Without a list the places say themselves when a hand is empty, also when the program forgot.
#[test]
fn something_that_comes_from_no_list() {
    let mut rig = rig(App {
        alone: true,
        forgets: true,
        away: vec!["A task"],
        hand: Some(Hand::new("A task")),
        ..App::default()
    });
    let (mail, tasks) = (at(&mut rig, "Mail"), at(&mut rig, "Tasks"));
    rig.point(tasks);
    rig.let_go(Button::Left);
    assert_eq!(heard(&mut rig), ["over Tasks", "A task to Tasks", "let go"]);
    rig.app.hand = Some(Hand::new("A task"));
    rig.point(mail);
    rig.let_go(Button::Left);
    assert_eq!(heard(&mut rig), ["let go"]);
}

/// A place that goes into the menu while something is over it takes it no longer.
#[test]
fn what_has_no_room_takes_nothing() {
    let mut rig = rig(App::default());
    let to = at(&mut rig, "Tasks");
    let row = rig.find("Plan");
    rig.hold(row, Button::Left);
    rig.point(to);
    rig.resize((400.0, 100.0));
    rig.point(Point::new(to.x, 70.0));
    assert_eq!(rig.interaction(), Interaction::NotAllowed);
    rig.let_go(Button::Left);
    let heard = heard(&mut rig);
    assert!(heard.iter().all(|one| !one.contains(" to ")), "{heard:?}");
    assert!(rig.app.hand.is_none());
}
