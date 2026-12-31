use iced_core::keyboard::key::Named;
use iced_core::mouse::Button;
use iced_core::touch::{Event as Touch, Finger};
use iced_core::{Event, Point, Theme, window};
use iced_runtime::Task;
use iced_widget::{column, space, text_input};
use rcubes_test::{Element, Rig};

use super::{Control, Words, title_bar, window_frame};
use crate::access::{self, Role};
use crate::focus::{Stop, Window};
use crate::icon::Icon;

#[derive(Default)]
struct App {
    log: Vec<String>,
    maximized: bool,
    left: bool,
    field: bool,
    fixed: bool,
    high: bool,
    /// What a double click does, if the program says it.
    twice: Option<Option<Control>>,
}

#[derive(Debug, Clone)]
enum Message {
    Title(super::TitleEvent),
    Text,
}

fn view(app: &App) -> Element<'_, Message> {
    let words = Words {
        bar: "Window".into(),
        minimize: "Minimize".into(),
        maximize: "Maximize".into(),
        restore: "Restore".into(),
        close: "Close".into(),
    };
    let mut bar = title_bar("Letters to the garden", words, Message::Title)
        .icon(Icon::File)
        .maximized(app.maximized)
        .room(0.0)
        .controls(&[], &[Control::Minimize, Control::Maximize, Control::Close]);
    if app.left {
        bar = bar.controls(&[Control::Close], &[]);
    }
    if let Some(twice) = app.twice {
        bar = bar.double_click(twice);
    }
    if app.field {
        // no-label: the stop has it
        let field = text_input("Search", "").on_input(|_| Message::Text);
        bar = bar.middle(iced_widget::container(Stop::field(field, "Search")).width(120));
    }
    if app.high {
        bar = bar.part(space().width(20).height(60));
    }
    let page = column![bar, "Below", space().height(120)];
    let mut frame = window_frame(page, Message::Title).maximized(app.maximized);
    if app.fixed {
        frame = frame.fixed();
    }
    Window::new(frame).into()
}

type Tested = Rig<App, Message>;

fn rig(app: App) -> Tested {
    let update = |app: &mut App, message| {
        if let Message::Title(event) = message {
            app.log.push(format!("{event:?}"));
        }
        Task::none()
    };
    Rig::new(app, view, update, (500.0, 240.0))
}

fn log(rig: &mut Tested) -> Vec<String> {
    std::mem::take(&mut rig.app.log)
}

/// A free place in the bar.
const FREE: Point = Point::new(300.0, 18.0);

#[test]
fn the_buttons_say_what_they_are_for() {
    let mut rig = rig(App::default());
    for (icon, wanted) in [
        (Icon::Less, "Minimize"),
        (Icon::Maximize, "Maximize"),
        (Icon::Close, "Close"),
    ] {
        let at = rig.find(&icon.glyph().to_string());
        rig.click(at);
        assert_eq!(log(&mut rig), [wanted]);
    }
    // One stop for Tab, and the arrows lead through them.
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig.named(Named::End);
    rig.named(Named::Enter);
    let said = log(&mut rig);
    assert_eq!(said.len(), 2);
    assert_eq!(said[1], "Close");
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let buttons = nodes.iter().filter(|node| node.info.role == Role::Button);
    let names: Vec<_> = buttons.map(|node| node.info.label.as_str()).collect();
    assert_eq!(names, ["Minimize", "Maximize", "Close"]);
}

#[test]
fn a_maximized_window_goes_back() {
    let mut rig = rig(App {
        maximized: true,
        ..App::default()
    });
    let nodes = rig.result(access::tree()).unwrap_or_default();
    assert!(nodes.iter().any(|node| node.info.label == "Restore"));
    let at = rig.find(&Icon::Restore.glyph().to_string());
    rig.click(at);
    assert_eq!(log(&mut rig), ["Maximize"]);
    // It has no edges.
    rig.click(Point::new(499.0, 120.0));
    assert!(log(&mut rig).is_empty());
}

#[test]
fn a_free_place_moves_the_window() {
    let mut rig = rig(App::default());
    rig.hold(FREE, Button::Left);
    rig.point(Point::new(FREE.x + 2.0, FREE.y));
    assert!(log(&mut rig).is_empty(), "a hand is never quite still");
    rig.point(Point::new(FREE.x + 9.0, FREE.y));
    rig.point(Point::new(FREE.x + 30.0, FREE.y));
    assert_eq!(log(&mut rig), ["Drag"]);
    rig.let_go(Button::Left);
    // The title is no obstacle, a button is one.
    let title = rig.find("Letters to the garden");
    rig.hold(title, Button::Left);
    rig.point(Point::new(title.x + 9.0, title.y));
    rig.let_go(Button::Left);
    assert_eq!(log(&mut rig), ["Drag"]);
    let less = rig.find(&Icon::Less.glyph().to_string());
    rig.hold(less, Button::Left);
    rig.point(FREE);
    rig.let_go(Button::Left);
    assert!(log(&mut rig).is_empty());
    // A finger does it too.
    let (id, from) = (Finger(1), FREE);
    let to = Point::new(FREE.x, FREE.y + 20.0);
    rig.send(Event::Touch(Touch::FingerPressed { id, position: from }));
    rig.send(Event::Touch(Touch::FingerMoved { id, position: to }));
    rig.send(Event::Touch(Touch::FingerLifted { id, position: to }));
    assert_eq!(log(&mut rig), ["Drag"]);
}

#[test]
fn a_double_click_maximizes_and_a_right_click_asks_for_the_menu() {
    let mut rig = rig(App::default());
    rig.hold(FREE, Button::Right);
    rig.let_go(Button::Right);
    assert_eq!(log(&mut rig), ["Menu"]);
    rig.click(FREE);
    rig.click(FREE);
    assert_eq!(log(&mut rig), ["Maximize"]);
}

#[test]
fn the_program_says_what_a_double_click_does() {
    for (twice, wanted) in [(None, vec![]), (Some(Control::Minimize), vec!["Minimize"])] {
        let mut rig = rig(App {
            twice: Some(twice),
            ..App::default()
        });
        rig.click(FREE);
        rig.click(FREE);
        assert_eq!(log(&mut rig), wanted);
    }
}

#[test]
fn a_field_in_the_middle_is_a_field() {
    let mut rig = rig(App {
        field: true,
        ..App::default()
    });
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let place = nodes.iter().find(|node| node.info.label == "Search");
    let place = place.expect("the field").bounds;
    assert!((place.center_x() - 250.0).abs() < 1.0, "{place:?}");
    let field = place.center();
    rig.hold(field, Button::Left);
    rig.point(Point::new(field.x + 20.0, field.y));
    rig.let_go(Button::Left);
    assert!(log(&mut rig).is_empty());
    assert!(rig.misfits(&Theme::Light).is_empty());
}

#[test]
fn a_window_without_the_keyboard_looks_different() {
    let mut rig = rig(App::default());
    let active = rig.picture(&Theme::Light, 1.0);
    rig.send(Event::Window(window::Event::Unfocused));
    let other = rig.picture(&Theme::Light, 1.0);
    assert_ne!(active.1, other.1);
    assert!(rig.misfits(&Theme::Light).is_empty());
    rig.send(Event::Window(window::Event::Focused));
    assert_eq!(rig.picture(&Theme::Light, 1.0).1, active.1);
    assert_eq!(rig.restless(), None);
}

#[test]
fn the_buttons_stand_where_the_program_wants_them() {
    let mut rig = rig(App {
        left: true,
        ..App::default()
    });
    let close = rig.find(&Icon::Close.glyph().to_string());
    let title = rig.find("Letters to the garden");
    assert!(close.x < title.x);
    assert!(
        !rig.texts()
            .iter()
            .any(|(text, _)| *text == Icon::Less.glyph().to_string())
    );
}

#[test]
fn every_edge_and_corner_is_taken_before_what_is_there() {
    let mut rig = rig(App::default());
    let places = [
        ((250.0, 1.0), "Resize(North)"),
        ((250.0, 239.0), "Resize(South)"),
        ((1.0, 120.0), "Resize(West)"),
        ((499.0, 120.0), "Resize(East)"),
        ((1.0, 9.0), "Resize(NorthWest)"),
        ((490.0, 1.0), "Resize(NorthEast)"),
        ((9.0, 239.0), "Resize(SouthWest)"),
        ((499.0, 231.0), "Resize(SouthEast)"),
    ];
    for ((x, y), wanted) in places {
        rig.click(Point::new(x, y));
        let wanted: &[&str] = if crate::MAC { &[] } else { &[wanted] };
        assert_eq!(log(&mut rig), wanted);
    }
    rig.click(Point::new(20.0, 120.0));
    assert!(log(&mut rig).is_empty());
    rig.app.fixed = true;
    rig.click(Point::new(499.0, 120.0));
    assert!(log(&mut rig).is_empty());
}

#[test]
fn the_bar_grows_with_what_is_higher() {
    let mut rig = rig(App::default());
    let usual = rig.find("Below").y;
    rig.app.high = true;
    rig.frame();
    let high = rig.find("Below").y;
    assert!((high - usual - (60.0 - 34.0)).abs() < 0.1, "{usual} {high}");
}
