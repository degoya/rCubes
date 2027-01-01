use iced_core::keyboard::key::Named;
use iced_core::mouse::Button;
use iced_core::{Event as Input, Point, Theme, touch, window};
use iced_runtime::Task;
use iced_widget::{container, row};
use rcubes_test::{Element, Rig};

use super::{Turn, Zone, disc};
use crate::access;
use crate::focus::Window;
use crate::input::{Grip, Hand, button};
use crate::look::{self, DiscStyle};
use crate::theme::{Colors, Rgb, Role};

#[derive(Default)]
struct App {
    angle: f64,
    turns: Vec<Turn>,
    pushed: u32,
    locked: bool,
    mark: Option<f64>,
    button: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Turn(Turn),
    Push,
}

type Tested = Rig<App, Message>;

/// 200 wide, so its middle is at 100, 100.
fn view(app: &App) -> Element<'_, Message> {
    let mut disc = disc("Record", app.angle).words("Here").mark(app.mark);
    if app.button {
        disc = disc.middle(button("P", Some(Message::Push)));
    }
    if !app.locked {
        disc = disc.on_turn(Message::Turn);
    }
    Window::new(container(row![disc])).into()
}

fn rig(app: App) -> Tested {
    let update = |app: &mut App, message| {
        match message {
            Message::Turn(turn) => {
                if let Turn::By { degrees, .. } | Turn::Step(degrees) = turn {
                    app.angle += degrees;
                }
                app.turns.push(turn);
            }
            Message::Push => app.pushed += 1,
        }
        Task::none()
    };
    Rig::new(app, view, update, (240.0, 220.0))
}

/// So far from the middle, at so many degrees from the top.
fn at(degrees: f32, far: f32) -> Point {
    let round = degrees.to_radians();
    Point::new(100.0 + round.sin() * far, 100.0 - round.cos() * far)
}

fn ways(rig: &Tested) -> Vec<f64> {
    let by = |turn: &Turn| match turn {
        Turn::By { degrees, .. } | Turn::Step(degrees) => Some(degrees.round()),
        _ => None,
    };
    rig.app.turns.iter().filter_map(by).collect()
}

#[test]
fn a_drag_goes_on_over_the_top_and_the_bottom() {
    let mut rig = rig(App::default());
    rig.hold(at(350.0, 60.0), Button::Left);
    for to in [5.0, 15.0, 170.0, 190.0, 175.0, 20.0, 340.0] {
        rig.point(at(to, 60.0));
    }
    rig.let_go(Button::Left);
    rig.point(at(90.0, 60.0));
    let wanted = [15.0, 10.0, 155.0, 20.0, -15.0, -155.0, -40.0];
    assert_eq!(ways(&rig), wanted);
    let turns = &rig.app.turns;
    let start = matches!(
        turns[0],
        Turn::Start {
            zone: Zone::Face,
            ..
        }
    );
    assert!(start && matches!(turns[turns.len() - 1], Turn::End { .. }));
}

#[test]
fn the_rim_is_a_zone_of_its_own_and_the_corners_are_none() {
    let mut rig = rig(App::default());
    rig.hold(at(90.0, 92.0), Button::Left);
    // It stays the rim, also far away.
    rig.point(at(100.0, 400.0));
    rig.let_go(Button::Left);
    let rim = |turn: &Turn| {
        matches!(
            turn,
            Turn::Start {
                zone: Zone::Rim,
                ..
            }
        )
    };
    assert!(rim(&rig.app.turns[0]));
    assert_eq!(ways(&rig), [10.0]);
    rig.app.turns.clear();
    rig.click(Point::new(4.0, 4.0));
    assert!(rig.app.turns.is_empty());
}

#[test]
fn through_the_middle_it_does_not_leap() {
    let mut rig = rig(App::default());
    rig.hold(at(90.0, 50.0), Button::Left);
    rig.point(at(90.0, 2.0));
    rig.point(at(270.0, 3.0));
    rig.point(at(270.0, 50.0));
    rig.point(at(280.0, 50.0));
    assert_eq!(ways(&rig), [10.0]);
}

#[test]
fn a_finger_turns_it_and_a_lost_window_lets_go() {
    let mut rig = rig(App::default());
    let id = touch::Finger(3);
    rig.point(at(0.0, 60.0));
    let (from, to) = (at(0.0, 60.0), at(30.0, 60.0));
    rig.send(Input::Touch(touch::Event::FingerPressed {
        id,
        position: from,
    }));
    rig.send(Input::Touch(touch::Event::FingerMoved { id, position: to }));
    assert_eq!(ways(&rig), [30.0]);
    rig.send(Input::Window(window::Event::Unfocused));
    rig.send(Input::Touch(touch::Event::FingerLifted {
        id,
        position: to,
    }));
    let ends = |turn: &&Turn| matches!(turn, Turn::End { .. });
    assert_eq!(rig.app.turns.iter().filter(ends).count(), 1);
}

#[test]
fn the_wheel_over_the_rim_and_the_arrows_go_in_steps() {
    let mut rig = rig(App::default());
    rig.wheel(at(45.0, 92.0), 2.0);
    rig.wheel(at(45.0, 60.0), 2.0);
    assert_eq!(rig.app.turns, [Turn::Step(10.0)]);
    rig.app.turns.clear();
    rig.named(Named::Tab);
    for key in [
        Named::ArrowRight,
        Named::ArrowUp,
        Named::ArrowLeft,
        Named::ArrowDown,
    ] {
        rig.named(key);
    }
    let wanted = [5.0, 5.0, -5.0, -5.0].map(Turn::Step);
    assert_eq!(rig.app.turns, wanted);
}

#[test]
fn a_button_in_the_middle_gets_its_press() {
    let mut rig = rig(App {
        button: true,
        ..App::default()
    });
    rig.click(Point::new(100.0, 100.0));
    assert_eq!(rig.app.pushed, 1);
    assert!(rig.app.turns.is_empty());
}

#[test]
fn a_disabled_one_does_nothing_and_says_so() {
    let mut rig = rig(App {
        locked: true,
        ..App::default()
    });
    rig.click(at(90.0, 60.0));
    rig.wheel(at(90.0, 92.0), 1.0);
    rig.named(Named::Tab);
    rig.named(Named::ArrowUp);
    assert!(rig.app.turns.is_empty());
    let all = rig.result(access::tree()).expect("one");
    assert!(all[0].info.state.disabled);
    assert_eq!(all[0].info.label, "Record");
}

#[test]
fn the_pointer_and_the_mark_stand_where_they_should() {
    let colors = Colors::of(&Theme::Dark);
    let dot = |rig: &mut Tested, at: Point| {
        let (size, dots) = rig.picture(&Theme::Dark, 1.0);
        let place = (at.y as usize * size.width as usize + at.x as usize) * 4;
        [dots[place], dots[place + 1], dots[place + 2]]
    };
    for angle in [0.0, 90.0, 180.0, 270.0, 720.0 * 1e6 + 90.0] {
        let mut rig = rig(App {
            angle,
            mark: Some(angle + 180.0),
            ..App::default()
        });
        let here = (angle % 360.0) as f32;
        let ground = colors.get(Role::Background).0;
        assert_ne!(dot(&mut rig, at(here, 63.0)), ground, "{angle}");
        assert_eq!(dot(&mut rig, at(here + 45.0, 63.0)), ground, "{angle}");
        let text = colors.get(Role::Text).0;
        assert_eq!(dot(&mut rig, at(here + 180.0, 91.0)), text, "{angle}");
    }
}

#[test]
fn at_rest_nothing_is_painted() {
    assert_eq!(rig(App::default()).restless(), None);
}

#[test]
fn a_look_of_the_program_has_grooves_and_light() {
    const FACE: Rgb = Rgb([20, 20, 20]);
    const GROOVE: Rgb = Rgb([90, 90, 90]);
    fn view(shines: &bool) -> Element<'_, Turn> {
        let shines = *shines;
        let look = look::Disc::new(move |theme, status| DiscStyle {
            face: FACE.into(),
            grooves: Some(GROOVE.into()),
            shine: shines.then_some(iced_core::Color::WHITE),
            ..DiscStyle::of(theme, status)
        });
        container(disc("Record", 0.0).look(look).on_turn(|turn| turn)).into()
    }
    let along = |shines, degrees: f32| -> Vec<Rgb> {
        let mut rig = Rig::new(shines, view, |_, _| Task::none(), (200.0, 200.0));
        let (size, dots) = rig.picture(&Theme::Dark, 1.0);
        let dot = |far: u8| {
            let at = at(degrees, f32::from(far));
            let at = (at.y as usize * size.width as usize + at.x as usize) * 4;
            Rgb([dots[at], dots[at + 1], dots[at + 2]])
        };
        (10..80).map(dot).collect()
    };
    let right = along(false, 90.0);
    assert!(right.contains(&FACE));
    let changes = right.windows(2).filter(|two| two[0] != two[1]).count();
    assert!(changes >= 20, "{changes}");
    // The light is at the upper left and at the lower right, and nowhere else.
    assert_eq!(along(true, 90.0), right);
    let bright = |all: Vec<Rgb>| all.iter().all(|dot| dot.0[0] > 200);
    assert!(bright(along(true, -45.0)) && bright(along(true, 135.0)));
}

#[test]
fn without_a_rim_all_of_it_is_the_face() {
    fn view(_: &Vec<Turn>) -> Element<'_, Turn> {
        let look = look::Disc::new(|theme, status| DiscStyle {
            face: Rgb([20, 20, 20]).into(),
            ..DiscStyle::of(theme, status)
        });
        let look = look.outline(|_, status| {
            let wide = if status.held.is_some() { 6.0 } else { 2.0 };
            (iced_core::Color::WHITE, wide)
        });
        let disc = disc("Record", 0.0).look(look).no_rim();
        container(disc.on_turn(|turn| turn)).into()
    }
    let update = |app: &mut Vec<Turn>, turn| {
        app.push(turn);
        Task::none()
    };
    let mut rig = Rig::new(Vec::new(), view, update, (200.0, 200.0));
    // From the left edge to the middle.
    let mut white = || {
        let (size, dots) = rig.picture(&Theme::Dark, 1.0);
        let line = 100 * size.width as usize * 4;
        let dots = dots[line..line + 60 * 4].chunks(4);
        let dots: Vec<_> = dots.map(|dot| Rgb([dot[0], dot[1], dot[2]])).collect();
        let white = dots.iter().filter(|dot| dot.0[0] > 200).count();
        let face = dots.iter().filter(|dot| **dot == Rgb([20, 20, 20])).count();
        assert!(white + face >= 58, "nothing else is there");
        white
    };
    assert!((1..=2).contains(&white()));
    rig.wheel(at(90.0, 40.0), 1.0);
    rig.hold(at(270.0, 95.0), Button::Left);
    let zone = |turn: &Turn| matches!(turn, Turn::Start { zone, .. } if *zone == Zone::Face);
    assert_eq!(rig.app[0], Turn::Step(5.0));
    assert!(zone(&rig.app[1]));
    let (size, dots) = rig.picture(&Theme::Dark, 1.0);
    let line = 100 * size.width as usize * 4;
    assert_eq!(dots[line + 4 * 4], 255, "thicker while it is held");
}

#[test]
fn it_says_whose_hand_it_is_and_ends_with_another_disc() {
    #[derive(Default)]
    struct Decks {
        key: u64,
        heard: Vec<(Option<Grip>, Turn)>,
    }
    let view = |app: &Decks| -> Element<'_, (Option<Grip>, Turn)> {
        let disc = disc("Record", 0.0).key(app.key);
        let disc = disc.on_hand(|grip, turn| (Some(grip), turn));
        container(disc.on_turn(|turn| (None, turn))).into()
    };
    let update = |app: &mut Decks, heard| {
        app.heard.push(heard);
        Task::none()
    };
    let mut rig = Rig::new(Decks::default(), view, update, (200.0, 200.0));
    rig.app.key = 3;
    rig.frame();
    rig.wheel(at(90.0, 92.0), 1.0);
    rig.hold(at(90.0, 60.0), Button::Left);
    rig.app.key = 4;
    rig.frame();
    rig.point(at(120.0, 60.0));
    rig.let_go(Button::Left);
    let grip = Grip {
        hand: Hand::Mouse,
        key: 3,
    };
    let heard = &rig.app.heard;
    assert_eq!(heard[0], (None, Turn::Step(5.0)));
    assert!(matches!(heard[1], (Some(own), Turn::Start { .. }) if own == grip));
    assert!(matches!(heard[2], (Some(own), Turn::End { .. }) if own == grip));
    assert_eq!(heard.len(), 3, "the new one is not held");
}

/// A program that plays keeps its own keys then.
#[test]
fn without_steps_the_arrows_are_left_to_the_program() {
    let view = |steps: &bool| {
        let disc = disc("Record", 0.0).on_hand(|_, _| ());
        let disc = if *steps { disc.on_turn(|_| ()) } else { disc };
        Window::new(container(row![disc])).into()
    };
    for (steps, used) in [(true, true), (false, false)] {
        let rig = Rig::new(steps, view, |_, ()| Task::none(), (240.0, 220.0));
        let mut rig = rig.unused(|event| {
            use iced_core::keyboard::Event::KeyPressed;
            let Input::Keyboard(KeyPressed { key, .. }) = event else {
                return None;
            };
            (*key == iced_core::keyboard::Key::Named(Named::ArrowRight)).then(|| UNUSED.set(true))
        });
        thread_local!(static UNUSED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
        UNUSED.set(false);
        rig.named(Named::Tab);
        rig.named(Named::ArrowRight);
        assert_eq!(UNUSED.get(), !used, "{steps}");
    }
}
