use std::time::Duration;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::{Event, Point, Vector, touch, window};
use iced_runtime::Task;
use iced_widget::{column, container, scrollable};
use rcubes_test::{Element, Rig, load_font};

use super::super::{field, stars};
use super::nodes;
use crate::access::{Node, Role};
use crate::focus::{Marked, Window};
use crate::theme::{Colors, Density, EDGE, Rgb, Role as Color};

struct App {
    value: f64,
    changes: Vec<f64>,
    count: usize,
    halves: bool,
    can: Can,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Can {
    Change,
    Show,
    Nothing,
}

impl Default for App {
    fn default() -> Self {
        Self {
            value: 3.0,
            changes: Vec::new(),
            count: 5,
            halves: false,
            can: Can::Change,
        }
    }
}

fn update(app: &mut App, value: f64) -> Task<f64> {
    app.value = value;
    app.changes.push(value);
    Task::none()
}

fn view(app: &App) -> Element<'_, f64> {
    let words = format!("{} of {}", app.value, app.count);
    let mut rating = stars(Marked::parse("&Rating"), app.value, words).count(app.count);
    if app.halves {
        rating = rating.halves();
    }
    rating = match app.can {
        Can::Change => rating.on_change(|value| value),
        // Without the message it would be the same.
        Can::Show => rating.on_change(|value| value).read_only(),
        Can::Nothing => rating,
    };
    let name = field("Name", "").on_input(|_| f64::NAN);
    let page = column![rating, name, iced_widget::Space::new().height(900)];
    Window::new(scrollable(page.padding(8))).into()
}

fn rig(app: App) -> Rig<App, f64> {
    load_font(crate::icon::FONT);
    Rig::new(app, view, update, (300.0, 200.0))
}

fn half() -> Rig<App, f64> {
    rig(App {
        halves: true,
        ..App::default()
    })
}

fn rating(rig: &mut Rig<App, f64>) -> Node {
    nodes(rig).swap_remove(0)
}

/// So many stars from the left edge.
fn at(rig: &mut Rig<App, f64>, stars: f32) -> Point {
    let (place, count) = (rating(rig).bounds, rig.app.count as f32);
    Point::new(place.x + stars * place.width / count, place.center_y())
}

fn click(rig: &mut Rig<App, f64>, stars: f32) {
    let at = at(rig, stars);
    rig.click(at);
}

/// Full, half and empty ones, as they are drawn: whether there is colour left and right of the middle of each.
fn drawn(rig: &mut Rig<App, f64>) -> String {
    let (place, count) = (rating(rig).bounds, rig.app.count);
    let (size, dots) = rig.picture(&Colors::LIGHT.theme("light"), 1.0);
    let cell = place.width / count as f32;
    let ground = Colors::LIGHT.get(Color::Background);
    let is_full = |x: f32| {
        let from = (place.center_y() as usize * size.width as usize + x as usize) * 4;
        Rgb([dots[from], dots[from + 1], dots[from + 2]]).contrast(ground) > 2.0
    };
    let stars = (0..count).map(|nth| {
        let middle = place.x + (nth as f32 + 0.5) * cell;
        match [middle - 3.0, middle + 3.0].map(is_full) {
            [true, true] => '#',
            [true, false] => '/',
            [false, false] => '.',
            [false, true] => '?',
        }
    });
    stars.collect()
}

#[test]
fn they_say_what_they_are() {
    let mut rig = rig(App::default());
    let node = rating(&mut rig);
    assert_eq!(
        (node.info.role, &*node.info.label),
        (Role::Slider, "Rating")
    );
    assert_eq!(node.info.state.value.as_deref(), Some("3 of 5"));
    let texts = rig.texts();
    assert!(texts.iter().any(|(text, _)| text == "3 of 5"));
    assert!(texts.iter().any(|(text, _)| text == "Rating"));
}

#[test]
fn any_value_is_drawn_to_the_nearest_half() {
    for (value, wanted) in [
        (0.0, "....."),
        (0.2, "....."),
        (0.25, "/...."),
        (3.0, "###.."),
        (3.7, "###/."),
        (3.75, "####."),
        (5.0, "#####"),
        (9.0, "#####"),
        (-1.0, "....."),
        (f64::NAN, "....."),
    ] {
        let mut rig = rig(App {
            value,
            ..App::default()
        });
        assert_eq!(drawn(&mut rig), wanted, "{value}");
    }
}

#[test]
fn a_press_on_a_star_gives_so_many() {
    let mut rig = rig(App::default());
    let edge = rating(&mut rig).bounds;
    click(&mut rig, 4.2);
    click(&mut rig, 1.9);
    // To the very edge it is the first and the last star.
    rig.click(Point::new(edge.x, edge.y));
    rig.click(Point::new(
        edge.x + edge.width - 0.1,
        edge.y + edge.height - 0.1,
    ));
    assert_eq!(rig.app.changes, [5.0, 2.0, 1.0, 5.0]);
}

#[test]
fn half_of_a_star_can_be_given() {
    let mut rig = half();
    click(&mut rig, 3.4);
    assert_eq!(drawn(&mut rig), "###/.");
    click(&mut rig, 3.6);
    click(&mut rig, 0.1);
    assert_eq!(rig.app.changes, [3.5, 4.0, 0.5]);
}

#[test]
fn a_press_on_the_last_full_star_takes_all_back() {
    let mut rig = rig(App::default());
    click(&mut rig, 2.5);
    assert_eq!(rig.app.changes, [0.0]);
    assert_eq!(drawn(&mut rig), ".....", "also while the pointer is there");
    let near = at(&mut rig, 2.6);
    rig.point(near);
    assert_eq!(drawn(&mut rig), ".....", "and moves a little");
    let next = at(&mut rig, 3.5);
    rig.point(next);
    assert_eq!(drawn(&mut rig), "####.");
}

#[test]
fn a_double_click_gives_and_does_not_take_back() {
    let mut rig = rig(App::default());
    click(&mut rig, 3.5);
    click(&mut rig, 3.5);
    assert_eq!(rig.app.changes, [4.0]);
    crate::clock::pass(Duration::from_secs(1));
    click(&mut rig, 3.5);
    assert_eq!(rig.app.changes, [4.0, 0.0]);
}

/// The program may change the value while somebody holds them, such as with a song that begins.
#[test]
fn what_a_press_does_is_decided_when_it_is_made() {
    for (before, meanwhile, wanted) in [
        // On the last full one: it takes back, whatever is there by now.
        (4.0, 2.0, &[0.0][..]),
        // On an empty one: it gives, and four are there already.
        (2.0, 4.0, &[]),
        (2.0, 3.0, &[4.0]),
    ] {
        let mut rig = rig(App {
            value: before,
            ..App::default()
        });
        let four = at(&mut rig, 3.5);
        rig.hold(four, Button::Left);
        rig.app.value = meanwhile;
        rig.let_go(Button::Left);
        assert_eq!(rig.app.changes, wanted, "{before}, then {meanwhile}");
    }
}

/// The release went to another window.
#[test]
fn a_window_without_the_keyboard_holds_nothing() {
    let mut rig = rig(App::default());
    let [one, four] = [0.5, 3.5].map(|stars| at(&mut rig, stars));
    rig.hold(one, Button::Left);
    rig.send(Event::Window(window::Event::Unfocused));
    assert_eq!(drawn(&mut rig), "###..");
    // A little below them a hand that still held them would show four.
    rig.point(four + Vector::new(0.0, 40.0));
    assert_eq!(drawn(&mut rig), "###..");
    rig.let_go(Button::Left);
    assert!(rig.app.changes.is_empty());
    rig.point(four);
    assert_eq!(drawn(&mut rig), "####.");
}

#[test]
fn the_pointer_shows_what_a_press_would_give() {
    let mut rig = rig(App::default());
    let place = at(&mut rig, 4.5);
    rig.point(place);
    assert_eq!(drawn(&mut rig), "#####");
    assert_eq!(rig.interaction(), mouse::Interaction::Pointer);
    rig.point(Point::new(250.0, 190.0));
    assert_eq!(drawn(&mut rig), "###..");
    rig.point(place);
    rig.send(Event::Mouse(mouse::Event::CursorLeft));
    assert_eq!(drawn(&mut rig), "###..");
    assert!(rig.app.changes.is_empty());
}

#[test]
fn a_drag_gives_once_and_can_be_dropped() {
    let mut rig = rig(App::default());
    let [one, two, four] = [0.5, 1.5, 3.5].map(|stars| at(&mut rig, stars));
    rig.hold(one, Button::Left);
    rig.point(two);
    rig.point(four);
    assert_eq!(drawn(&mut rig), "####.");
    assert!(rig.app.changes.is_empty());
    rig.let_go(Button::Left);
    assert_eq!(rig.app.changes, [4.0]);

    // Far below nobody means the stars any more.
    rig.hold(one, Button::Left);
    rig.point(one + Vector::new(0.0, 100.0));
    assert_eq!(drawn(&mut rig), "####.");
    rig.let_go(Button::Left);
    assert_eq!(rig.app.changes, [4.0]);

    // Back to what was there changes nothing, and to the left of them all go.
    crate::clock::pass(Duration::from_secs(1));
    rig.hold(four, Button::Left);
    rig.point(two);
    rig.point(four);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.changes, [4.0]);
    rig.hold(two, Button::Left);
    rig.point(Point::new(1.0, two.y));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.changes, [4.0, 0.0]);
}

#[test]
fn a_finger_does_the_same() {
    let mut rig = rig(App::default());
    let [two, five] = [1.5, 4.5].map(|stars| at(&mut rig, stars));
    let (id, other) = (touch::Finger(1), touch::Finger(2));
    let press = |id, position| Event::Touch(touch::Event::FingerPressed { id, position });
    let lift = |id, position| Event::Touch(touch::Event::FingerLifted { id, position });
    let go = |id, position| Event::Touch(touch::Event::FingerMoved { id, position });
    rig.point(two);
    rig.send(press(id, two));
    rig.send(press(other, two));
    rig.send(go(other, two));
    rig.send(go(id, five));
    rig.send(lift(other, two));
    assert!(rig.app.changes.is_empty(), "it still holds them");
    rig.send(lift(id, five));
    assert_eq!(rig.app.changes, [5.0]);

    crate::clock::pass(Duration::from_secs(1));
    rig.send(press(id, two));
    rig.send(Event::Touch(touch::Event::FingerLost { id, position: two }));
    assert_eq!(rig.app.changes, [5.0], "the system took the finger");
    assert_eq!(drawn(&mut rig), "#####");
}

#[test]
fn keys_give_and_take_back() {
    let mut rig = rig(App::default());
    rig.named(Named::ArrowRight);
    assert!(rig.app.changes.is_empty(), "without the focus");
    rig.named(Named::Tab);
    for key in [
        Named::ArrowRight,
        Named::ArrowUp,
        // There are no more.
        Named::ArrowUp,
        Named::ArrowLeft,
        Named::ArrowDown,
        Named::End,
        Named::Home,
        Named::ArrowDown,
    ] {
        rig.named(key);
    }
    assert_eq!(rig.app.changes, [4.0, 5.0, 4.0, 3.0, 5.0, 0.0]);
    rig.app.changes.clear();
    for key in ["4", "0", "2", "6", "x"] {
        rig.press(Key::Character(key.into()), Modifiers::empty());
    }
    rig.press(Key::Character("5".into()), Modifiers::CTRL);
    rig.named(Named::Delete);
    rig.press(Key::Character("3".into()), Modifiers::empty());
    rig.named(Named::Backspace);
    assert_eq!(rig.app.changes, [4.0, 0.0, 2.0, 0.0, 3.0, 0.0]);
}

#[test]
fn a_digit_counts_as_it_is_typed() {
    let mut rig = rig(App::default());
    rig.named(Named::Tab);
    // On a French keyboard, where the digits are above.
    let key = Key::Character("&".into());
    rig.send(Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modified_key: Key::Character("1".into()),
        physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Digit1),
        location: keyboard::Location::Standard,
        modifiers: Modifiers::SHIFT,
        text: Some("1".into()),
        repeat: false,
    }));
    assert_eq!(rig.app.changes, [1.0]);
}

#[test]
fn from_an_average_the_arrows_go_to_the_next_step() {
    for (halves, wanted) in [(false, [4.0, 3.0]), (true, [4.0, 3.5])] {
        for (key, wanted) in [Named::ArrowRight, Named::ArrowLeft]
            .into_iter()
            .zip(wanted)
        {
            let mut rig = rig(App {
                value: 3.7,
                halves,
                ..App::default()
            });
            rig.named(Named::Tab);
            rig.named(key);
            assert_eq!(rig.app.changes, [wanted]);
        }
    }
}

#[test]
fn what_only_shows_is_a_picture() {
    let mut rig = rig(App {
        value: 3.5,
        can: Can::Show,
        ..App::default()
    });
    let node = rating(&mut rig);
    assert_eq!((node.info.role, &*node.info.label), (Role::Image, "Rating"));
    assert_eq!(node.info.state.value.as_deref(), Some("3.5 of 5"));
    assert!(!node.info.state.disabled);
    assert_eq!(drawn(&mut rig), "###/.");
    click(&mut rig, 0.5);
    rig.named(Named::Tab);
    assert!(rig.app.changes.is_empty());
    let focused = nodes(&mut rig).into_iter().find(|node| node.focused);
    assert_eq!(focused.map(|node| node.info.label), Some("Name".to_owned()));
}

#[test]
fn a_disabled_one_does_nothing_and_says_so() {
    let mut rig = rig(App {
        can: Can::Nothing,
        ..App::default()
    });
    assert!(rating(&mut rig).info.state.disabled);
    let place = at(&mut rig, 4.5);
    rig.click(place);
    assert_eq!(drawn(&mut rig), "###..");
    assert_eq!(rig.interaction(), mouse::Interaction::default());
    assert!(rig.app.changes.is_empty());
}

#[test]
fn in_a_narrow_room_all_get_smaller() {
    let mut rig = rig(App {
        count: 10,
        ..App::default()
    });
    let wide = rating(&mut rig).bounds.width;
    assert_eq!(wide, 280.0);
    rig.resize((150.0, 300.0));
    let narrow = rating(&mut rig).bounds;
    assert!(narrow.x + narrow.width <= 150.0, "{narrow:?}");
    click(&mut rig, 9.5);
    assert_eq!(rig.app.changes, [10.0]);
    let faults = rig.misfits(&Colors::LIGHT.theme("light"));
    assert_eq!(faults, Vec::<String>::new());
}

#[test]
fn they_are_as_large_as_somebody_wants() {
    let place = |size: Option<f32>, density| {
        type Sizes = (Option<f32>, Density);
        let view = |(size, density): &Sizes| -> Element<'_, f64> {
            let mut rating = stars("Rating", 2.0, "2 of 5").density(*density).bare();
            if let Some(size) = *size {
                rating = rating.size(size);
            }
            Window::new(container(rating.on_change(|value| value))).into()
        };
        let mut rig = Rig::new((size, density), view, |_, _| Task::none(), (400.0, 200.0));
        let node = nodes(&mut rig).swap_remove(0);
        assert!(rig.texts().is_empty(), "no label and no words");
        assert_eq!(node.info.label, "Rating");
        node.bounds.size()
    };
    assert_eq!(place(None, Density::Compact), (120.0, 24.0).into());
    assert_eq!(place(None, Density::Normal), (140.0, 28.0).into());
    assert_eq!(place(Some(36.0), Density::Normal), (225.0, 45.0).into());
}

/// Whatever colour a program wants, a full star can be told from the ground.
#[test]
fn full_stars_can_be_seen() {
    for colors in Colors::ALL {
        for tint in [None, Some([255, 200, 0]), Some([255; 3]), Some([0; 3])] {
            let view = |tint: &Option<[u8; 3]>| -> Element<'_, f64> {
                let rating = stars("Rating", 1.0, "1 of 5").size(40.0).read_only().bare();
                match tint {
                    Some(tint) => rating.tint(Rgb(*tint)).into(),
                    None => rating.into(),
                }
            };
            load_font(crate::icon::FONT);
            let mut rig = Rig::new(tint, view, |_, _| Task::none(), (200.0, 40.0));
            let (size, dots) = rig.picture(&colors.theme("any"), 1.0);
            let dot = |x: u32| {
                let from = ((20 * size.width + x) * 4) as usize;
                Rgb([dots[from], dots[from + 1], dots[from + 2]])
            };
            // The middle of the first star, and that of the second one, which is empty.
            let ground = colors.get(Color::Background);
            assert_eq!(dot(60), ground);
            assert!(dot(20).contrast(ground) >= EDGE, "{tint:?}");
        }
    }
}
