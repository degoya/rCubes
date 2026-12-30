use iced_core::keyboard::{self, Modifiers, key::Named};
use iced_core::mouse::{self, Button, Interaction, ScrollDelta};
use iced_core::touch::{self, Finger};
use iced_core::{Event, Point, Size, Theme};
use iced_runtime::Task;
use iced_widget::{button, column, container};
use rcubes_test::{Element, Rig};

use super::{FilterMethod, Handle, View, viewer};
use crate::access::{self, Role};
use crate::focus::{Stop, Window};
use crate::look;

/// 400 by 200 dots, each with a colour of its own: red says how far right it is, green how far down.
const SIDES: (u32, u32) = (400, 200);

struct App {
    picture: Handle,
    view: View,
    told: Vec<View>,
    look: Option<look::Viewer>,
}

fn picture((width, height): (u32, u32)) -> Handle {
    let dot = |at: u32, all: u32| u8::try_from(at * 250 / all).expect("a small number");
    let dots = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    let dots = dots.flat_map(|(x, y)| [dot(x, width), dot(y, height), 0, 255]);
    Handle::from_rgba(width, height, dots.collect::<Vec<u8>>())
}

fn view(app: &App) -> Element<'_, View> {
    let mut picture =
        viewer("Garden", app.picture.clone(), app.view, |view| view).filter(FilterMethod::Nearest);
    if let Some(look) = &app.look {
        picture = picture.look(look.clone());
    }
    let first = Stop::button(button("First").on_press(View::default()), "First", None);
    Window::new(column![first, container(picture)]).into()
}

fn rig(view_of: View, size: (f32, f32)) -> Rig<App, View> {
    shown(view_of, size, None)
}

fn shown(view_of: View, size: (f32, f32), look: Option<look::Viewer>) -> Rig<App, View> {
    let app = App {
        picture: picture(SIDES),
        view: view_of,
        told: Vec::new(),
        look,
    };
    let update = |app: &mut App, view| {
        app.view = view;
        app.told.push(view);
        Task::none()
    };
    let mut rig = Rig::new(app, view, update, size);
    rig.frame();
    rig
}

fn at(scale: f32) -> View {
    View::default().at(scale)
}

/// The colour in the window, as the part of the picture that is there.
fn seen(rig: &mut Rig<App, View>, at: Point) -> Option<(f32, f32)> {
    let (size, dots) = rig.picture(&Theme::Light, 1.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a place in the window"
    )]
    let index = (at.y as usize * size.width as usize + at.x as usize) * 4;
    let [red, green, blue] = [0, 1, 2].map(|part| dots[index + part]);
    (blue == 0).then(|| (f32::from(red) / 250.0, f32::from(green) / 250.0))
}

fn is_near(one: Option<(f32, f32)>, two: Option<(f32, f32)>) -> bool {
    let (Some(one), Some(two)) = (one, two) else {
        return false;
    };
    (one.0 - two.0).abs() < 0.015 && (one.1 - two.1).abs() < 0.015
}

fn wheel(rig: &mut Rig<App, View>, y: f32, command: bool) {
    let held = |held| Event::Keyboard(keyboard::Event::ModifiersChanged(held));
    if command {
        rig.send(held(Modifiers::COMMAND));
    }
    let delta = ScrollDelta::Lines { x: 0.0, y };
    rig.send(Event::Mouse(mouse::Event::WheelScrolled { delta }));
    rig.send(held(Modifiers::empty()));
}

fn go(rig: &mut Rig<App, View>) {
    rig.named(Named::Tab);
    rig.named(Named::Tab);
}

#[test]
fn steps_stay_within_the_limits_and_stand_once_at_a_hundred() {
    let mut now = at(View::LEAST);
    let mut percents = vec![now.percent()];
    while now.can_nearer() {
        let next = now.nearer();
        assert!(next.scale > now.scale);
        now = next;
        percents.push(now.percent());
    }
    assert_eq!((percents[0], percents.last()), (5, Some(&1600)));
    assert!(percents.contains(&100));
    assert_eq!(at(1.0).nearer().percent(), 125);
    assert_eq!(at(1.0).farther().percent(), 80);
    while now.can_farther() {
        now = now.farther();
    }
    assert_eq!(now.percent(), 5);
    assert_eq!(at(f32::NAN).percent(), 100);
    // A very large one that fits is smaller than anybody can choose, and never grows on the way down.
    let tiny = View {
        scale: 0.01,
        ..View::default()
    };
    assert!(tiny.farther().scale <= 0.01 && tiny.nearer().scale > 0.01);
}

#[test]
fn turning_comes_round() {
    let mut now = View::default();
    for turns in [1, 2, 3, 0] {
        now = now.turned(true);
        assert_eq!(now.turns, turns);
    }
    assert_eq!(now.turned(false).turns, 3);
}

#[test]
fn it_fits_and_is_never_larger_than_it_is() {
    let small = rig(View::default(), (240.0, 400.0));
    let told = small.app.told.last().expect("how large it is").scale;
    assert!(told > 0.5 && told < 0.6, "{told}");
    assert_eq!(small.app.told.len(), 1, "it says so once");
    let mut large = rig(View::default(), (900.0, 700.0));
    assert!(large.app.told.is_empty(), "100 percent, as the view says");
    // It stands in the middle, with room round it.
    assert!(seen(&mut large, Point::new(100.0, 360.0)).is_none());
    assert!(is_near(
        seen(&mut large, Point::new(451.0, 365.0)),
        Some((0.5, 0.5))
    ));
}

#[test]
fn every_turn_shows_all_of_it() {
    let corner = |turns: u8| {
        let turned = View {
            turns,
            ..View::default()
        };
        let mut rig = rig(turned, (300.0, 330.0));
        let (_, dots) = rig.picture(&Theme::Light, 1.0);
        // The first dot of the picture, from the top.
        let first = dots
            .as_chunks::<4>()
            .0
            .iter()
            .position(|dot| dot[2] == 0 && dot[3] == 255 && dot[0] < 251);
        let first = first.expect("a picture");
        let dot = &dots[first * 4..first * 4 + 3];
        (dot[0] > 125, dot[1] > 125)
    };
    assert_eq!(
        [0, 1, 2, 3].map(corner),
        [(false, false), (false, true), (true, true), (true, false)],
        "upper left, lower left, lower right, upper right"
    );
}

#[test]
fn the_wheel_enlarges_it_below_the_pointer() {
    for point in [(100.0, 100.0), (30.0, 60.0), (270.0, 250.0)].map(Point::from) {
        let mut rig = rig(at(4.0), (300.0, 300.0));
        rig.point(point);
        // Not in a corner, where there is nowhere to go to.
        wheel(&mut rig, -3.0, false);
        let before = seen(&mut rig, point);
        for (steps, percent) in [(1.0, 500), (2.0, 781), (-3.0, 400)] {
            wheel(&mut rig, steps, true);
            assert_eq!(rig.app.view.percent(), percent);
            let now = seen(&mut rig, point);
            assert!(
                is_near(now, before),
                "{point:?}, {percent}: {before:?} {now:?}"
            );
        }
    }
}

#[test]
fn from_a_picture_that_fits_the_wheel_goes_on_from_what_is_seen() {
    let mut rig = rig(View::default(), (240.0, 400.0));
    let fitted = rig.app.view.scale;
    let point = Point::new(60.0, 210.0);
    rig.point(point);
    wheel(&mut rig, 1.0, true);
    assert!(!rig.app.view.fit);
    assert!((rig.app.view.scale / fitted - 1.25).abs() < 0.01);
}

#[test]
fn from_a_picture_that_fits_the_middle_stays() {
    let mut rig = rig(View::default(), (240.0, 400.0));
    let place = rig.find("First").y;
    let middle = Point::new(120.0, f32::midpoint(400.0, 2.0 * place));
    let before = seen(&mut rig, middle);
    assert!(is_near(before, Some((0.5, 0.5))), "{before:?}");
    go(&mut rig);
    for _ in 0..5 {
        rig.write("+");
        let now = seen(&mut rig, middle);
        assert!(is_near(now, before), "{:?}: {now:?}", rig.app.view);
    }
}

#[test]
fn without_ctrl_the_wheel_moves_it() {
    let mut rig = rig(at(4.0), (300.0, 300.0));
    let point = Point::new(150.0, 150.0);
    rig.point(point);
    let before = seen(&mut rig, point).expect("the picture");
    wheel(&mut rig, -1.0, false);
    let now = seen(&mut rig, point).expect("the picture");
    assert!(now.1 > before.1 && rig.app.told.is_empty());
}

#[test]
fn the_mouse_moves_it() {
    let mut rig = rig(at(4.0), (300.0, 300.0));
    let from = Point::new(200.0, 200.0);
    rig.point(from);
    assert_eq!(rig.interaction(), Interaction::Grab);
    let before = seen(&mut rig, from);
    rig.hold(from, Button::Left);
    let to = Point::new(120.0, 90.0);
    rig.point(to);
    assert_eq!(rig.interaction(), Interaction::Grabbing);
    assert!(is_near(seen(&mut rig, to), before), "it goes with the hand");
    rig.let_go(Button::Left);
    rig.point(Point::new(200.0, 100.0));
    assert!(is_near(seen(&mut rig, to), before), "and stays then");
    // One that shows all of itself cannot be moved.
    let mut whole = self::rig(View::default(), (300.0, 300.0));
    whole.point(Point::new(150.0, 150.0));
    assert_eq!(whole.interaction(), Interaction::default());
}

#[test]
fn two_fingers_enlarge_it_and_one_moves_it() {
    let mut rig = rig(at(2.0), (300.0, 300.0));
    let finger = |rig: &mut Rig<App, View>, make: fn(Finger, Point) -> touch::Event, id, x, y| {
        rig.send(Event::Touch(make(Finger(id), Point::new(x, y))));
    };
    let down = |id, position| touch::Event::FingerPressed { id, position };
    let to = |id, position| touch::Event::FingerMoved { id, position };
    let up = |id, position| touch::Event::FingerLifted { id, position };

    let middle = Point::new(150.0, 150.0);
    let still = seen(&mut rig, middle);
    finger(&mut rig, down, 1, 200.0, 150.0);
    finger(&mut rig, to, 1, 100.0, 150.0);
    let moved = seen(&mut rig, middle);
    assert!(!is_near(moved, still), "one finger moves it");
    assert!(rig.app.told.is_empty());

    finger(&mut rig, down, 2, 200.0, 150.0);
    let before = seen(&mut rig, middle);
    finger(&mut rig, to, 1, 50.0, 150.0);
    finger(&mut rig, to, 2, 250.0, 150.0);
    assert_eq!(rig.app.view.percent(), 400, "twice as far apart");
    assert!(is_near(seen(&mut rig, middle), before), "the middle stays");
    // Both go down together: it goes with them.
    let below = Point::new(150.0, 190.0);
    finger(&mut rig, to, 1, 50.0, 190.0);
    finger(&mut rig, to, 2, 250.0, 190.0);
    assert_eq!(rig.app.view.percent(), 400);
    let now = seen(&mut rig, below);
    assert!(is_near(now, before), "{now:?} {before:?}");
    // The one that is left does nothing.
    finger(&mut rig, up, 2, 250.0, 190.0);
    let left = seen(&mut rig, below);
    finger(&mut rig, to, 1, 150.0, 60.0);
    assert!(is_near(seen(&mut rig, below), left));
    finger(&mut rig, up, 1, 150.0, 60.0);
    finger(&mut rig, down, 3, 200.0, 150.0);
    finger(&mut rig, to, 3, 120.0, 150.0);
    assert!(
        !is_near(seen(&mut rig, below), left),
        "a new one moves it again"
    );
}

#[test]
fn keys_work_only_with_the_keyboard_on_it() {
    let mut rig = rig(at(4.0), (300.0, 330.0));
    let place = rig.find("First").y;
    let point = Point::new(150.0, f32::midpoint(330.0, 2.0 * place));
    // Away from the corner, where there is nowhere to go to.
    rig.point(point);
    rig.hold(point, Button::Left);
    rig.point(Point::new(20.0, 20.0));
    rig.let_go(Button::Left);
    let start = seen(&mut rig, point);
    for key in ["+", "-", "f"] {
        rig.write(key);
    }
    rig.named(Named::ArrowRight);
    assert!(rig.app.told.is_empty() && is_near(seen(&mut rig, point), start));

    go(&mut rig);
    for (key, percent) in [("+", 500), ("-", 400), ("-", 320)] {
        rig.write(key);
        assert_eq!(rig.app.view.percent(), percent);
        assert!(is_near(seen(&mut rig, point), start), "the middle stays");
    }
    rig.named(Named::ArrowRight);
    rig.named(Named::ArrowDown);
    let (x, y) = start.expect("the picture");
    let (right, down) = seen(&mut rig, point).expect("the picture");
    assert!(right > x && down > y);
    rig.named(Named::ArrowLeft);
    rig.named(Named::ArrowUp);
    assert!(is_near(seen(&mut rig, point), start));
    rig.named(Named::PageDown);
    assert!(seen(&mut rig, point).expect("the picture").1 > down);
    rig.write("f");
    assert!(rig.app.view.fit);
    rig.write("f");
    assert_eq!((rig.app.view.fit, rig.app.view.percent()), (false, 100));
}

#[test]
fn the_middle_stays_when_the_program_changes_it() {
    let mut rig = rig(at(4.0), (300.0, 330.0));
    rig.point(Point::new(150.0, 150.0));
    wheel(&mut rig, -2.0, false);
    let place = rig.find("First").y;
    // The middle of what lies below the button.
    let middle = Point::new(150.0, f32::midpoint(330.0, 2.0 * place));
    let before = seen(&mut rig, middle);
    for scale in [8.0, 5.0] {
        rig.app.view = at(scale);
        rig.frame();
        let now = seen(&mut rig, middle);
        assert!(is_near(now, before), "{scale}: {before:?} {now:?}");
    }
}

#[test]
fn a_program_can_have_it_in_the_corner() {
    let plain = look::Viewer::new(iced_widget::scrollable::default, |_| {
        iced_widget::container::Style::default()
    });
    let corner = plain.clone().from_corner();
    let below = Point::new(3.0, 60.0);
    let mut middle = shown(at(0.25), (300.0, 300.0), Some(plain));
    assert!(seen(&mut middle, below).is_none());
    let mut corner = shown(at(0.25), (300.0, 300.0), Some(corner));
    assert!(seen(&mut corner, below).is_some());
}

#[test]
fn whoever_cannot_see_it_hears_what_it_is() {
    let mut rig = rig(at(2.0), (300.0, 300.0));
    go(&mut rig);
    let nodes = rig.result(access::tree()).expect("the controls");
    let node = nodes.iter().find(|node| node.info.role == Role::Image);
    let node = node.expect("the picture");
    assert!(node.focused);
    assert_eq!(node.info.label, "Garden");
    assert_eq!(node.info.state.value.as_deref(), Some("200\u{a0}%"));
}

#[test]
fn a_picture_without_dots_and_a_window_without_room_do_no_harm() {
    let nothing = Handle::from_rgba(0, 0, Vec::new());
    for size in [(300.0, 300.0), (1.0, 1.0), (40.0, 30.0)] {
        for view_of in [View::default(), at(16.0), at(0.05)] {
            let mut rig = rig(view_of, size);
            wheel(&mut rig, 1.0, true);
            rig.app.picture = nothing.clone();
            rig.frame();
            go(&mut rig);
            rig.write("+");
            rig.named(Named::ArrowDown);
        }
    }
    assert_eq!(View::default().shown(Size::ZERO, Size::ZERO), 1.0);
}
