//! Places whose keyboard and whose dragging the program has.

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::{Color, Event, Point, Theme, touch};
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::super::{Place, rail};
use crate::access::Node;
use crate::focus::Window;
use crate::icon::Icon;
use crate::input;
use crate::look::{self, Ring};

const NAMES: [&str; 4] = ["Mail", "Calendar", "Tasks", "Notes"];
// fixed-colour: to find it in the picture
const RED: Color = Color::from_rgb8(255, 0, 0);

#[derive(Default)]
struct App {
    lit: Option<usize>,
    aimed: Option<usize>,
    /// It says nothing about the keyboard.
    silent: bool,
    own: bool,
    heard: Vec<String>,
}

fn view(app: &App) -> Element<'_, String> {
    let place = |(at, name): (usize, &str)| {
        let press = (name != "Notes").then(|| format!("go {name}"));
        let place = Place::new(Icon::Folder, name, press).aimed(app.aimed == Some(at));
        let place = place.on_hover(format!("over {name}"), format!("left {name}"));
        if app.silent {
            place
        } else {
            place.lit(app.lit == Some(at))
        }
    };
    let rail = rail(
        "Places",
        "More places",
        NAMES.into_iter().enumerate().map(place),
    );
    let rail = if app.own {
        // no-keyboard: only the look
        let paint = |theme: &Theme, status| iced_widget::button::text(theme, status);
        let button = look::Button::new(paint);
        let look = look::Rail::new(button.clone(), button, |_| {
            iced_widget::container::Style::default()
        });
        rail.look(look.ring(Ring {
            gap: -2.0,
            width: 2.0,
            radius: 0.0,
            color: Some(|_| RED),
        }))
    } else {
        rail
    };
    let page = input::button("Page", Some("page".to_owned()));
    Window::new(iced_widget::row![rail, page]).into()
}

fn rig(change: impl FnOnce(&mut App)) -> Rig<App, String> {
    rcubes_test::load_font(crate::icon::FONT);
    let mut app = App::default();
    change(&mut app);
    let update = |app: &mut App, message| {
        app.heard.push(message);
        Task::none()
    };
    Rig::new(app, view, update, (300.0, 400.0))
}

fn nodes(rig: &mut Rig<App, String>) -> Vec<Node> {
    rig.result(crate::access::tree()).expect("at once")
}

fn focused(rig: &mut Rig<App, String>) -> Vec<String> {
    let nodes = nodes(rig).into_iter().filter(|node| node.focused);
    nodes.map(|node| node.info.label).collect()
}

fn at(rig: &mut Rig<App, String>, label: &str) -> Point {
    let found = nodes(rig).into_iter().find(|node| node.info.label == label);
    found
        .unwrap_or_else(|| panic!("no {label}"))
        .bounds
        .center()
}

#[test]
fn the_place_that_the_program_lights_has_the_keyboard() {
    let mut rig = rig(|_| {});
    assert!(focused(&mut rig).is_empty());
    let none = rig.picture(&Theme::Light, 1.0);
    rig.app.lit = Some(1);
    rig.frame();
    assert_eq!(focused(&mut rig), ["Calendar"]);
    assert!(rig.picture(&Theme::Light, 1.0) != none, "it has a ring");
    for key in [Named::ArrowDown, Named::Enter] {
        rig.named(key);
    }
    assert!(rig.app.heard.is_empty());
    assert_eq!(focused(&mut rig), ["Calendar"]);
    rig.app.lit = None;
    rig.frame();
    assert!(rig.picture(&Theme::Light, 1.0) == none);
    // Tab passes it by.
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), ["Page"]);
}

#[test]
fn a_rail_of_which_nothing_is_said_keeps_its_keyboard() {
    let mut rig = rig(|app| app.silent = true);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), ["Mail"]);
}

#[test]
fn a_place_without_room_lights_the_last_button() {
    let mut rig = rig(|app| app.lit = Some(3));
    rig.resize((300.0, 100.0));
    assert_eq!(focused(&mut rig), ["More places"]);
    rig.app.lit = Some(0);
    rig.frame();
    assert_eq!(focused(&mut rig), ["Mail"]);
}

#[test]
fn the_ring_is_that_of_the_program() {
    let red = |rig: &mut Rig<App, String>| {
        let (_, dots) = rig.picture(&Theme::Light, 1.0);
        let red = RED.into_rgba8();
        dots.as_chunks::<4>().0.contains(&red)
    };
    let mut rig = rig(|app| app.own = true);
    assert!(!red(&mut rig));
    rig.app.lit = Some(2);
    rig.frame();
    assert!(red(&mut rig));
}

/// It looks as a place that takes what is in the hand of the rail.
#[test]
fn the_program_says_that_something_is_held_over_a_place() {
    let mut rig = rig(|_| {});
    let none = rig.picture(&Theme::Light, 1.0);
    rig.app.aimed = Some(2);
    rig.frame();
    assert!(rig.picture(&Theme::Light, 1.0) != none);
}

#[test]
fn a_place_says_when_the_pointer_comes_and_goes() {
    let mut rig = rig(|_| {});
    let (mail, tasks, notes) = (
        at(&mut rig, "Mail"),
        at(&mut rig, "Tasks"),
        at(&mut rig, "Notes"),
    );
    let heard = |rig: &mut Rig<App, String>| std::mem::take(&mut rig.app.heard);
    rig.point(mail);
    rig.point(mail + iced_core::Vector::new(2.0, 0.0));
    assert_eq!(heard(&mut rig), ["over Mail"], "once");
    rig.point(tasks);
    assert_eq!(heard(&mut rig), ["left Mail", "over Tasks"]);
    rig.point(notes);
    assert_eq!(
        heard(&mut rig),
        ["left Tasks", "over Notes"],
        "a disabled one"
    );
    rig.point(Point::new(290.0, 390.0));
    assert_eq!(heard(&mut rig), ["left Notes"]);
    let id = touch::Finger(1);
    rig.send(Event::Touch(touch::Event::FingerPressed {
        id,
        position: Point::new(290.0, 390.0),
    }));
    rig.send(Event::Touch(touch::Event::FingerMoved {
        id,
        position: tasks,
    }));
    assert_eq!(heard(&mut rig), ["over Tasks"]);
    rig.send(Event::Touch(touch::Event::FingerLifted {
        id,
        position: tasks,
    }));
    rig.frame();
    assert_eq!(heard(&mut rig), ["left Tasks"], "the finger is gone");
}

/// The one key that the rail still uses.
#[test]
fn the_menu_key_opens_the_menu_of_the_lit_place() {
    fn view(lit: &Option<usize>) -> Element<'_, String> {
        let place = |(at, name): (usize, &str)| {
            let place = Place::new(Icon::Folder, name, Some(format!("go {name}")));
            let place = place.lit(*lit == Some(at));
            place.menu("Menu", None, format!("menu {name}"), "close".to_owned())
        };
        let places = NAMES.into_iter().enumerate().map(place);
        Window::new(rail("Places", "More places", places)).into()
    }
    rcubes_test::load_font(crate::icon::FONT);
    thread_local!(static HEARD: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) });
    let update = |_: &mut Option<usize>, message| {
        HEARD.with_borrow_mut(|heard| heard.push(message));
        Task::none()
    };
    let mut rig = Rig::new(None, view, update, (300.0, 400.0));
    rig.press(Key::Named(Named::F10), Modifiers::SHIFT);
    assert!(HEARD.take().is_empty());
    rig.app = Some(1);
    rig.frame();
    rig.press(Key::Named(Named::F10), Modifiers::SHIFT);
    rig.named(Named::ContextMenu);
    rig.named(Named::Enter);
    assert_eq!(HEARD.take(), ["menu Calendar", "menu Calendar"]);
}
