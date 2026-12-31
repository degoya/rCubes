use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::touch::{Event as Touch, Finger};
use iced_core::{Event, Length, Point, Rectangle, Theme};
use iced_runtime::Task;
use iced_widget::{column, scrollable, space, text_input};
use rcubes_test::{Element, Rig};

use super::{Panel, PanelEvent, Panels, Place, Places, Words};
use crate::access::{self, Node, Role};
use crate::focus::{Stop, Window};
use crate::input::button;

type Id = &'static str;

struct App {
    places: Places<Id>,
    text: String,
    pressed: Vec<Id>,
    log: Vec<PanelEvent<Id>>,
    stored: usize,
    snap: f32,
}

#[derive(Debug, Clone)]
enum Message {
    Panel(PanelEvent<Id>),
    Text(String),
    Press(Id),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Panel(event) => {
            app.stored += usize::from(app.places.follow(&event));
            app.log.push(event);
        }
        Message::Text(text) => app.text = text,
        Message::Press(id) => app.pressed.push(id),
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let words = Words {
        grip: "The arrows move it".into(),
        fold: "Fold".into(),
        unfold: "Unfold".into(),
        close: "Close".into(),
    };
    // no-label: the stop has it
    let field = text_input("", &app.text).on_input(Message::Text);
    let content = column![
        Stop::field(field, "Work"),
        button("Below", Some(Message::Press("Below"))),
        space().height(Length::Fill),
    ];
    let panel = |id: &Id| {
        let id = *id;
        match id {
            "Tools" => Panel::new(id, button("Pen", Some(Message::Press("Pen")))),
            "Notes" => {
                let lines = (0..30).map(|line| Element::from(iced_widget::text!("Line {line}")));
                let lines = scrollable(iced_widget::Column::with_children(lines));
                Panel::new(id, lines.width(Length::Fill)).sizable(120.0, 90.0)
            }
            _ => Panel::new(id, "Fixed").fixed().unfolded(),
        }
    };
    let panels = Panels::new(content, &app.places, words, panel, Message::Panel).snap(app.snap);
    Window::new(panels).into()
}

type Tested = Rig<App, Message>;

/// The tools at the left, the notes at the right and above.
fn rig() -> Tested {
    let mut places = Places::new();
    places.open(Place::new("Tools", Point::new(40.0, 100.0)));
    places.open(Place::new("Notes", Point::new(300.0, 100.0)).size(200.0, 150.0));
    let app = App {
        places,
        text: String::new(),
        pressed: Vec::new(),
        log: Vec::new(),
        stored: 0,
        snap: 0.0,
    };
    Rig::new(app, view, update, (600.0, 400.0))
}

fn told(rig: &mut Tested) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn bounds(rig: &mut Tested, id: Id) -> Rectangle {
    let nodes = told(rig);
    let mut regions = nodes.iter().filter(|node| node.info.role == Role::Region);
    let region = regions.find(|node| node.info.label == id);
    region.expect("the panel").bounds
}

fn focused(rig: &mut Tested) -> String {
    let nodes = told(rig);
    let focused = nodes.iter().find(|node| node.focused);
    focused.map_or_else(String::new, |node| node.info.label.clone())
}

fn at(rig: &Tested, id: Id) -> Point {
    rig.app.places.get(&id).expect("an open panel").at
}

fn upper(rig: &Tested) -> Id {
    rig.app.places.all().last().expect("a panel").key
}

fn drag(rig: &mut Tested, from: Point, to: Point) {
    rig.hold(from, Button::Left);
    rig.point(from + (to - from) * 0.5);
    rig.point(to);
}

fn tab_to(rig: &mut Tested, label: &str) {
    for _ in 0..20 {
        if focused(rig) == label {
            return;
        }
        rig.named(Named::Tab);
    }
    panic!("Tab does not reach {label}");
}

#[test]
fn a_head_moves_its_panel_and_the_end_is_stored() {
    let mut rig = rig();
    let head = rig.find("Tools");
    drag(&mut rig, head, Point::new(head.x + 30.0, head.y + 50.0));
    assert_eq!(at(&rig, "Tools"), Point::new(70.0, 150.0));
    let stored = rig.app.stored;
    rig.let_go(Button::Left);
    assert_eq!(rig.app.stored, stored + 1);
    assert_eq!(rig.app.log.last(), Some(&PanelEvent::Settled("Tools")));
    assert_eq!(upper(&rig), "Tools");
    assert_eq!(rig.restless(), None);
    let misfits = rig.misfits(&Theme::Light);
    assert!(misfits.is_empty(), "{misfits:?}");
}

#[test]
fn a_panel_stays_in_the_window_and_escape_puts_it_back() {
    let mut rig = rig();
    let head = rig.find("Notes");
    drag(&mut rig, head, Point::new(900.0, 900.0));
    assert_eq!(at(&rig, "Notes"), Point::new(400.0, 250.0));
    rig.named(Named::Escape);
    assert_eq!(at(&rig, "Notes"), Point::new(300.0, 100.0));
    rig.point(Point::new(10.0, 10.0));
    rig.let_go(Button::Left);
    assert_eq!(at(&rig, "Notes"), Point::new(300.0, 100.0));
}

#[test]
fn near_an_edge_it_goes_to_the_edge() {
    let mut rig = rig();
    rig.app.snap = 12.0;
    rig.frame();
    let head = rig.find("Notes");
    drag(&mut rig, head, Point::new(head.x + 90.0, head.y - 95.0));
    assert_eq!(at(&rig, "Notes"), Point::new(400.0, 0.0));
    rig.point(Point::new(head.x + 80.0, head.y - 80.0));
    assert_eq!(at(&rig, "Notes"), Point::new(380.0, 20.0));
}

#[test]
fn a_finger_moves_it_too() {
    let mut rig = rig();
    let (id, from) = (Finger(3), rig.find("Tools"));
    let to = Point::new(from.x + 20.0, from.y + 10.0);
    rig.send(Event::Touch(Touch::FingerPressed { id, position: from }));
    rig.send(Event::Touch(Touch::FingerMoved { id, position: to }));
    rig.send(Event::Touch(Touch::FingerLifted { id, position: to }));
    assert_eq!(at(&rig, "Tools"), Point::new(60.0, 110.0));
    assert_eq!(rig.app.log.last(), Some(&PanelEvent::Settled("Tools")));
}

#[test]
fn edges_and_the_corner_change_the_size_down_to_the_least() {
    let mut rig = rig();
    let size = |rig: &Tested| {
        let place = rig.app.places.get(&"Notes").expect("the notes");
        (place.width, place.height)
    };
    drag(&mut rig, Point::new(501.0, 170.0), Point::new(521.0, 300.0));
    rig.let_go(Button::Left);
    assert_eq!(size(&rig), (Some(220.0), Some(150.0)));
    drag(&mut rig, Point::new(400.0, 251.0), Point::new(10.0, 261.0));
    rig.let_go(Button::Left);
    assert_eq!(size(&rig), (Some(220.0), Some(160.0)));
    drag(&mut rig, Point::new(515.0, 255.0), Point::new(0.0, 0.0));
    rig.let_go(Button::Left);
    assert_eq!(size(&rig), (Some(120.0), Some(90.0)));
    drag(&mut rig, Point::new(415.0, 185.0), Point::new(999.0, 999.0));
    rig.let_go(Button::Left);
    assert_eq!(size(&rig), (Some(300.0), Some(300.0)));
    // The tools have no size of their own to change.
    let tools = bounds(&mut rig, "Tools");
    let corner = Point::new(tools.x + tools.width - 1.0, tools.y + tools.height - 1.0);
    drag(&mut rig, corner, Point::new(300.0, 300.0));
    rig.let_go(Button::Left);
    assert_eq!(bounds(&mut rig, "Tools"), tools);
}

#[test]
fn the_keyboard_moves_sizes_and_folds() {
    let mut rig = rig();
    tab_to(&mut rig, "Notes");
    assert_eq!(upper(&rig), "Notes");
    rig.named(Named::ArrowLeft);
    rig.named(Named::ArrowDown);
    rig.press(Key::Named(Named::ArrowDown), Modifiers::COMMAND);
    assert_eq!(at(&rig, "Notes"), Point::new(290.0, 111.0));
    rig.press(Key::Named(Named::ArrowRight), Modifiers::SHIFT);
    rig.press(Key::Named(Named::ArrowUp), Modifiers::SHIFT);
    let place = *rig.app.places.get(&"Notes").expect("the notes");
    assert_eq!((place.width, place.height), (Some(210.0), Some(140.0)));
    rig.named(Named::Enter);
    assert!(rig.app.places.get(&"Notes").expect("the notes").folded);
    assert_eq!(focused(&mut rig), "Notes");
    assert!(bounds(&mut rig, "Notes").height < 50.0);
    assert_eq!(
        rig.app.places.get(&"Notes").and_then(|p| p.height),
        Some(140.0)
    );
    rig.named(Named::Enter);
    assert!((bounds(&mut rig, "Notes").height - 140.0).abs() < 0.1);
}

#[test]
fn keys_are_stored_once_when_they_rest() {
    let mut rig = rig();
    tab_to(&mut rig, "Tools");
    let settled = |rig: &Tested| {
        let settled = |event: &&PanelEvent<Id>| matches!(event, PanelEvent::Settled(_));
        rig.app.log.iter().filter(settled).count()
    };
    rig.named(Named::ArrowRight);
    rig.named(Named::ArrowRight);
    assert_eq!(settled(&rig), 0);
    rig.now += std::time::Duration::from_secs(1);
    rig.frame();
    rig.now += std::time::Duration::from_secs(1);
    rig.frame();
    assert_eq!(settled(&rig), 1);
    assert_eq!(rig.restless(), None);
}

#[test]
fn escape_leads_back_to_the_content_and_closes_nothing() {
    let mut rig = rig();
    tab_to(&mut rig, "Pen");
    assert_eq!(upper(&rig), "Tools", "the one with the keyboard comes up");
    rig.named(Named::Escape);
    assert_eq!(focused(&mut rig), "Below", "where Tab came from");
    assert_eq!(rig.app.places.all().len(), 2);
}

#[test]
fn a_double_click_and_the_buttons_do_the_same() {
    let mut rig = rig();
    let head = rig.find("Tools");
    rig.click(head);
    rig.click(head);
    assert!(rig.app.places.get(&"Tools").expect("the tools").folded);
    assert!(!rig.texts().iter().any(|(text, _)| text == "Pen"));
    // What is folded is not reached.
    let nodes = told(&mut rig);
    assert!(!nodes.iter().any(|node| node.info.label == "Pen"));
    let button = |rig: &mut Tested, label: &str| {
        let nodes = told(rig);
        let found = nodes.iter().find(|node| node.info.label == label);
        found.expect("a button").bounds.center()
    };
    let unfold = button(&mut rig, "Unfold");
    rig.click(unfold);
    assert!(!rig.app.places.get(&"Tools").expect("the tools").folded);
    let close = button(&mut rig, "Close");
    rig.click(close);
    assert!(rig.app.places.get(&"Tools").is_none());
}

#[test]
fn what_is_scrolled_stays_when_others_come_up_close_and_fold() {
    let mut rig = rig();
    rig.wheel(Point::new(380.0, 200.0), -3.0);
    let first = |rig: &mut Tested| {
        let texts = rig.texts();
        let line = texts.iter().find(|(text, _)| text == "Line 9");
        line.unwrap_or_else(|| panic!("{texts:?}")).1.y
    };
    let was = first(&mut rig);
    rig.app.places.raise(&"Tools");
    rig.frame();
    assert_eq!(first(&mut rig), was);
    rig.app.places.close(&"Tools");
    rig.frame();
    assert_eq!(first(&mut rig), was);
    for folded in [true, false] {
        rig.app.places.follow(&PanelEvent::Folded("Notes", folded));
        rig.frame();
    }
    assert_eq!(first(&mut rig), was);
}

#[test]
fn the_content_is_used_beside_the_panels_and_not_through_them() {
    let mut rig = rig();
    rig.click(Point::new(200.0, 10.0));
    rig.write("a");
    assert_eq!(rig.app.text, "a");
    let below = rig.find("Below");
    rig.click(below);
    assert_eq!(rig.app.pressed, ["Below"]);
    // Now the tools lie over it.
    rig.app.places.follow(&PanelEvent::Placed(Place::new(
        "Tools",
        Point::new(0.0, below.y - 60.0),
    )));
    rig.frame();
    rig.click(below);
    assert_eq!(
        rig.app.pressed.iter().filter(|id| **id == "Below").count(),
        1
    );
}

#[test]
fn the_uppermost_takes_the_press() {
    let mut rig = rig();
    rig.app.places.follow(&PanelEvent::Placed(Place::new(
        "Tools",
        Point::new(300.0, 100.0),
    )));
    rig.frame();
    let head = Point::new(330.0, 112.0);
    drag(&mut rig, head, Point::new(330.0, 142.0));
    rig.let_go(Button::Left);
    assert_eq!(at(&rig, "Notes"), Point::new(300.0, 130.0));
    assert_eq!(at(&rig, "Tools"), Point::new(300.0, 100.0));
}

#[test]
fn a_smaller_window_moves_panels_in_and_stores_nothing() {
    let mut rig = rig();
    let was = rig.app.places.clone();
    for (width, height) in [(320.0, 180.0), (150.0, 90.0), (60.0, 30.0)] {
        rig.resize((width, height));
        rig.frame();
        for id in ["Tools", "Notes"] {
            let seen = bounds(&mut rig, id);
            assert!(seen.x >= 0.0 && seen.y >= 0.0, "{id} {seen:?}");
            assert!(seen.x + seen.width <= width + 0.1, "{id} {seen:?}");
            assert!(seen.y < height, "{id} {seen:?}");
        }
        assert_eq!(rig.app.places, was);
    }
    rig.resize((600.0, 400.0));
    rig.frame();
    let seen = bounds(&mut rig, "Notes");
    assert_eq!(
        seen,
        Rectangle::new(Point::new(300.0, 100.0), (200.0, 150.0).into())
    );
    assert!(rig.app.log.is_empty());
}

#[test]
fn a_panel_that_closes_while_it_is_held_leaves_nothing() {
    let mut rig = rig();
    let head = rig.find("Tools");
    drag(&mut rig, head, Point::new(200.0, 200.0));
    rig.app.places.close(&"Tools");
    rig.frame();
    rig.app.log.clear();
    rig.point(Point::new(300.0, 300.0));
    rig.let_go(Button::Left);
    assert!(rig.app.log.is_empty(), "{:?}", rig.app.log);
}

#[test]
fn one_without_buttons_has_none() {
    let mut rig = rig();
    rig.app.places = Places::of([Place::new("Plain", Point::new(10.0, 90.0))]);
    rig.frame();
    let nodes = told(&mut rig);
    assert!(
        !nodes
            .iter()
            .any(|node| node.info.label == "Close" || node.info.label == "Fold")
    );
    let head = rig.find("Plain");
    rig.click(head);
    rig.click(head);
    assert!(!rig.app.places.all()[0].folded);
}

#[test]
fn places_come_back_as_they_were_stored() {
    let mut places = Places::new();
    for (id, x) in [("a", 1.0), ("b", 2.0), ("c", 3.0)] {
        places.open(Place::new(id, Point::new(x, x)));
    }
    places.raise(&"a");
    let order = |places: &Places<Id>| {
        places
            .all()
            .iter()
            .map(|place| place.key)
            .collect::<Vec<_>>()
    };
    assert_eq!(order(&places), ["b", "c", "a"]);
    let again = Places::of(places.all());
    assert_eq!(again.all(), places.all());
    assert!(!places.follow(&PanelEvent::Raised("a")));
    assert!(places.follow(&PanelEvent::Raised("b")));
    assert!(!places.follow(&PanelEvent::Closed("none")));
    // Nothing that was stored can break it.
    let odd = Place::new("a", Point::new(f32::NAN, f32::INFINITY)).size(-3.0, f32::NAN);
    let again = Places::of([odd, Place::new("a", Point::ORIGIN)]);
    assert_eq!(again.all(), [Place::new("a", Point::ORIGIN)]);
}
