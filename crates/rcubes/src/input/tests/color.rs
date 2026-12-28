use std::time::Duration;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::{Event, Point, Theme, Vector, touch};
use iced_runtime::Task;
use iced_widget::{Column, column, scrollable};
use rcubes_test::{Element, Rig};

use super::super::{ColorWords, PickedColor, color_button, color_picker, remember_color};
use super::nodes;
use crate::access::{Node, Role};
use crate::float::Popover;
use crate::focus::{Marked, Window};
use crate::theme::Rgb;

mod drawn;

struct App {
    picked: PickedColor,
    /// The colours that came, without those that only changed the text or the hue of a grey.
    changes: Vec<String>,
    ends: usize,
    used: Vec<Rgb>,
    disabled: bool,
    /// In a popover, and whether that is open.
    popover: Option<bool>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            picked: rgb("#336699").into(),
            changes: Vec::new(),
            ends: 0,
            used: vec![rgb("#1db954")],
            disabled: false,
            popover: None,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Change(PickedColor),
    End,
    Open(bool),
}

fn rgb(text: &str) -> Rgb {
    text.parse().expect("a colour")
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Change(picked) => {
            if picked.rgb() != app.picked.rgb() {
                app.changes.push(picked.rgb().to_string());
            }
            app.picked = picked;
        }
        Message::End => app.ends += 1,
        Message::Open(open) => app.popover = Some(open),
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let words = ColorWords {
        shade: "Saturation and brightness".to_owned(),
        hue: "Hue".to_owned(),
        hex: Marked::parse("He&x value"),
        wrong: "Please a colour such as #1db954.".to_owned(),
    };
    let mut picker = color_picker(words, &app.picked)
        .swatches(
            "Colours",
            [("#ff0000", "Red"), ("#000000", "Black")].map(|(color, name)| (rgb(color), name)),
        )
        .swatches(
            "Used last",
            app.used.iter().map(|color| (*color, color.to_string())),
        )
        .swatches("Nothing", [(); 0].map(|()| (rgb("#000000"), "")))
        .on_end(Message::End);
    if !app.disabled {
        picker = picker.on_change(Message::Change);
    }
    let Some(open) = app.popover else {
        let page = Column::new()
            .push(picker)
            .push(iced_widget::Space::new().height(900));
        return Window::new(scrollable(page.padding(8))).into();
    };
    let value = app.picked.rgb();
    let face = color_button("Line", value, value.to_string(), Some(Message::Open(true)));
    let picker = open.then(|| scrollable(column![picker].padding(4)).into());
    let face = face.stop().expanded(open);
    Window::new(column![Popover::new(
        face,
        "Line",
        picker,
        Message::Open(false)
    )])
    .into()
}

fn rig(app: App) -> Rig<App, Message> {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new(app, view, update, (300.0, 420.0))
}

fn node(rig: &mut Rig<App, Message>, label: &str) -> Node {
    let mut nodes = nodes(rig).into_iter();
    let found = nodes.find(|node| node.info.label == label);
    found.unwrap_or_else(|| panic!("no {label}"))
}

const AREA: &str = "Saturation and brightness";
const HEX: &str = "Hex value";

fn value(rig: &mut Rig<App, Message>, label: &str) -> String {
    node(rig, label).info.state.value.expect("a value")
}

/// The place for saturation and brightness from 0 to 1. The knob keeps 8 away from the edge.
fn shade(rig: &mut Rig<App, Message>, x: f32, y: f32) -> Point {
    let area = node(rig, AREA).bounds.shrink(8);
    Point::new(area.x + x * area.width, area.y + (1.0 - y) * area.height)
}

fn hue(rig: &mut Rig<App, Message>, degrees: f32) -> Point {
    let line = node(rig, "Hue").bounds.shrink([0, 8]);
    Point::new(line.x + degrees / 360.0 * line.width, line.center_y())
}

fn rest(rig: &mut Rig<App, Message>) {
    rig.now += Duration::from_millis(600);
    rig.frame();
}

/// Goes to a part with Tab and empties the field when it is that.
fn walk(rig: &mut Rig<App, Message>, label: &str) {
    for _ in 0..12 {
        if node(rig, label).focused {
            return;
        }
        rig.named(Named::Tab);
    }
    panic!("{label} cannot be reached");
}

fn empty_field(rig: &mut Rig<App, Message>) {
    walk(rig, HEX);
    rig.press(Key::Character("a".into()), Modifiers::COMMAND);
    rig.named(Named::Backspace);
}

#[test]
fn every_part_says_what_it_is() {
    let mut rig = rig(App::default());
    let all = nodes(&mut rig).into_iter().map(|node| node.info);
    let all: Vec<_> = all
        .map(|info| (info.role, info.label, info.state.value, info.state.checked))
        .collect();
    let some = |text: &str| Some(text.to_owned());
    let wanted = [
        (Role::Slider, AREA, some("67\u{a0}%, 60\u{a0}%"), None),
        (Role::Slider, "Hue", some("210°"), None),
        (Role::Field, HEX, some("#336699"), None),
        (Role::Button, "Red", None, Some(false)),
        (Role::Button, "Black", None, Some(false)),
        (Role::Button, "#1db954", None, Some(false)),
    ]
    .map(|(role, label, value, checked)| (role, label.to_owned(), value, checked));
    assert_eq!(all, wanted);
    let texts: Vec<_> = rig.texts().into_iter().map(|(text, _)| text).collect();
    assert!(!texts.contains(&"Nothing".to_owned()), "{texts:?}");
    let red = node(&mut rig, "Red").bounds.center();
    rig.click(red);
    assert_eq!(node(&mut rig, "Red").info.state.checked, Some(true));
}

#[test]
fn a_drag_in_the_area_is_one_thing_to_undo() {
    let mut rig = rig(App::default());
    let way = [(0.1, 0.1), (0.5, 0.5), (1.0, 1.0)].map(|(x, y)| shade(&mut rig, x, y));
    rig.hold(way[0], Button::Left);
    rig.point(way[1]);
    rig.point(way[2]);
    // Far outside it stays at the edge, and comes back at once.
    rig.point(way[2] + Vector::new(90.0, -90.0));
    rest(&mut rig);
    assert_eq!(
        (rig.app.picked.rgb().to_string(), rig.app.ends),
        ("#0080ff".into(), 0)
    );
    rig.point(way[1]);
    rig.let_go(Button::Left);
    assert_eq!(
        rig.app.changes,
        ["#17181a", "#406080", "#0080ff", "#406080"]
    );
    assert_eq!((value(&mut rig, HEX), rig.app.ends), ("#406080".into(), 1));
    assert_eq!(value(&mut rig, AREA), "50\u{a0}%, 50\u{a0}%");
    rig.point(way[0]);
    rest(&mut rig);
    assert_eq!((rig.app.changes.len(), rig.app.ends), (4, 1));
}

#[test]
fn the_line_changes_only_the_hue() {
    let mut rig = rig(App::default());
    let green = hue(&mut rig, 120.0);
    rig.click(green);
    assert_eq!(value(&mut rig, "Hue"), "120°");
    assert_eq!(value(&mut rig, AREA), "67\u{a0}%, 60\u{a0}%");
    assert_eq!((value(&mut rig, HEX), rig.app.ends), ("#339933".into(), 1));
}

/// Through black and grey and back again.
#[test]
fn the_hue_stays_where_there_is_none() {
    let mut rig = rig(App::default());
    let way = [(0.0, 0.0), (0.0, 0.5), (1.0, 1.0)].map(|(x, y)| shade(&mut rig, x, y));
    rig.click(way[0]);
    assert_eq!(rig.app.picked.rgb(), rgb("#000000"));
    assert_eq!(value(&mut rig, "Hue"), "210°");
    rig.click(way[1]);
    let green = hue(&mut rig, 120.0);
    let ends = rig.app.ends;
    rig.click(green);
    assert_eq!(value(&mut rig, "Hue"), "120°");
    assert_eq!(rig.app.picked.rgb(), rgb("#808080"));
    assert_eq!(rig.app.ends, ends, "the grey is the same, nothing to undo");
    rig.click(way[2]);
    assert_eq!(rig.app.picked.rgb(), rgb("#00ff00"));
    // Typed, and given in by the program.
    empty_field(&mut rig);
    rig.write("000");
    rig.app.picked.set(rgb("#ffffff"));
    rig.frame();
    assert_eq!(value(&mut rig, "Hue"), "120°");
}

#[test]
fn the_keys_reach_every_colour() {
    let mut rig = rig(App::default());
    rig.app.picked.set(rgb("#808080"));
    walk(&mut rig, AREA);
    for (key, wanted) in [
        (Named::Home, "0, 50"),
        (Named::ArrowRight, "1, 50"),
        (Named::ArrowUp, "1, 51"),
        (Named::ArrowLeft, "0, 51"),
        (Named::ArrowDown, "0, 50"),
        (Named::PageUp, "0, 60"),
        (Named::PageDown, "0, 50"),
        (Named::End, "100, 50"),
        (Named::ArrowRight, "100, 50"),
    ] {
        rig.named(key);
        let now = value(&mut rig, AREA).replace("\u{a0}%", "");
        assert_eq!(now, wanted, "{key:?}");
    }
    assert_eq!(rig.app.ends, 0);
    rest(&mut rig);
    rest(&mut rig);
    assert_eq!(rig.app.ends, 1);
    assert_eq!(rig.restless(), None);
    // Half a step, seen in the colour.
    rig.press(Key::Named(Named::ArrowUp), Modifiers::SHIFT);
    assert_eq!(rig.app.picked.rgb(), rgb("#004181"));
    // The next part ends what the area did.
    rig.named(Named::Tab);
    assert_eq!(rig.app.ends, 2);
    for (key, wanted) in [
        (Named::ArrowRight, "211°"),
        (Named::ArrowUp, "212°"),
        (Named::PageUp, "248°"),
        (Named::End, "360°"),
        (Named::Home, "0°"),
    ] {
        rig.named(key);
        assert_eq!(value(&mut rig, "Hue"), wanted, "{key:?}");
    }
}

#[test]
fn a_drag_with_shift_is_finer() {
    let mut rig = rig(App::default());
    let middle = shade(&mut rig, 0.5, 0.5);
    rig.hold(middle, Button::Left);
    let held = |keys| Event::Keyboard(keyboard::Event::ModifiersChanged(keys));
    rig.send(held(Modifiers::SHIFT));
    let far = shade(&mut rig, 1.0, 0.5);
    rig.point(far);
    rig.let_go(Button::Left);
    assert_eq!(value(&mut rig, AREA), "55\u{a0}%, 50\u{a0}%");
}

#[test]
fn a_finger_drags_without_scrolling() {
    let mut rig = rig(App::default());
    let way = [(0.5, 0.9), (0.5, 0.2)].map(|(x, y)| shade(&mut rig, x, y));
    let before = node(&mut rig, AREA).bounds;
    let id = touch::Finger(1);
    rig.point(way[0]);
    let position = way[0];
    rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
    let position = way[1];
    rig.point(position);
    rig.send(Event::Touch(touch::Event::FingerMoved { id, position }));
    rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(value(&mut rig, AREA), "50\u{a0}%, 20\u{a0}%");
    assert_eq!((node(&mut rig, AREA).bounds, rig.app.ends), (before, 1));
}

/// Nobody could say which way it goes in an area, so it stays with the page.
#[test]
fn the_wheel_over_the_area_scrolls_the_page() {
    let mut rig = rig(App::default());
    let line = hue(&mut rig, 10.0);
    rig.wheel(line, 1.0);
    assert_eq!(value(&mut rig, "Hue"), "211°");
    let before = node(&mut rig, AREA).bounds;
    rig.wheel(before.center(), -1.0);
    assert!(node(&mut rig, AREA).bounds.y < before.y);
    assert_eq!(value(&mut rig, AREA), "67\u{a0}%, 60\u{a0}%");
}

#[test]
fn a_typed_colour_counts_when_it_is_one() {
    let mut rig = rig(App::default());
    empty_field(&mut rig);
    for (letters, text, color) in [
        ("#1d", "#1d", "#336699"),
        ("b", "#1db", "#11ddbb"),
        ("95", "#1db95", "#11ddbb"),
        ("4", "#1db954", "#1db954"),
    ] {
        rig.write(letters);
        assert_eq!(value(&mut rig, HEX), text);
        assert_eq!(rig.app.picked.rgb(), rgb(color));
        assert!(!node(&mut rig, HEX).info.state.invalid, "{text}");
    }
    assert_eq!(value(&mut rig, "Hue"), "141°");
    assert_eq!(rig.app.ends, 0, "typed without a pause is one thing");
    rig.named(Named::Enter);
    assert_eq!(rig.app.ends, 1);
    rest(&mut rig);
    assert_eq!(rig.app.ends, 1);
    // One letter too many is told, the text and the colour stay.
    rig.write("z");
    let hex = node(&mut rig, HEX).info;
    assert_eq!(hex.state.value.as_deref(), Some("#1db954z"));
    assert!(hex.state.invalid);
    assert_eq!(
        hex.description.as_deref(),
        Some("Please a colour such as #1db954.")
    );
    assert!(node(&mut rig, HEX).focused);
    rig.named(Named::Backspace);
    assert!(!node(&mut rig, HEX).info.state.invalid);
    // Half a colour is wrong only when somebody says that it is done.
    rig.named(Named::Backspace);
    assert!(!node(&mut rig, HEX).info.state.invalid);
    rig.named(Named::Enter);
    assert!(node(&mut rig, HEX).info.state.invalid);
    assert_eq!((value(&mut rig, HEX), rig.app.ends), ("#1db95".into(), 1));
    // The area writes a whole one again.
    let middle = shade(&mut rig, 0.0, 1.0);
    rig.click(middle);
    assert_eq!(value(&mut rig, HEX), "#ffffff");
    assert!(!node(&mut rig, HEX).info.state.invalid);
}

#[test]
fn typing_ends_when_it_rests_or_the_hand_goes_on() {
    let mut rig = rig(App::default());
    empty_field(&mut rig);
    rig.write("abc");
    rest(&mut rig);
    rest(&mut rig);
    assert_eq!(rig.app.ends, 1);
    rig.write("def");
    let red = node(&mut rig, "Red").bounds.center();
    rig.click(red);
    assert_eq!((rig.app.picked.rgb(), rig.app.ends), (rgb("#ff0000"), 3));
}

#[test]
fn a_swatch_is_one_change_with_its_end() {
    let mut rig = rig(App::default());
    let used = node(&mut rig, "#1db954").bounds.center();
    rig.click(used);
    rig.click(used);
    assert_eq!(
        (&*rig.app.changes, rig.app.ends),
        (&["#1db954".to_owned()][..], 1)
    );
    walk(&mut rig, "Black");
    rig.named(Named::Space);
    assert_eq!((rig.app.picked.rgb(), rig.app.ends), (rgb("#000000"), 2));
    // The hue of the one before.
    assert_eq!(value(&mut rig, "Hue"), "141°");
}

#[test]
fn a_disabled_one_does_nothing() {
    let mut rig = rig(App {
        disabled: true,
        ..App::default()
    });
    assert!(nodes(&mut rig).iter().all(|node| node.info.state.disabled));
    let all = [AREA, "Hue", HEX, "Red"].map(|label| node(&mut rig, label).bounds.center());
    for at in all {
        rig.click(at);
    }
    rig.named(Named::Tab);
    assert!(nodes(&mut rig).iter().all(|node| !node.focused));
    assert_eq!((rig.app.changes.len(), rig.app.ends), (0, 0));
    let _ = rig.picture(&Theme::Light, 1.0);
}

#[test]
fn the_button_opens_it_in_a_popover_also_in_a_small_window() {
    let mut rig = rig(App {
        popover: Some(false),
        ..App::default()
    });
    rig.resize((240.0, 200.0));
    let button = node(&mut rig, "Line");
    assert_eq!(button.info.role, Role::Button);
    assert_eq!(button.info.state.value.as_deref(), Some("#336699"));
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(node(&mut rig, AREA).focused);
    for label in ["Hue", HEX, "Red", "Black", "#1db954"] {
        rig.named(Named::Tab);
        let node = node(&mut rig, label);
        assert!(node.focused, "{label}");
        let bounds = node.bounds;
        assert!(
            bounds.y >= 0.0 && bounds.y + bounds.height <= 200.0,
            "{label} {bounds:?}"
        );
    }
    rig.named(Named::Enter);
    rig.named(Named::Escape);
    assert_eq!(rig.app.popover, Some(false));
    let button = node(&mut rig, "Line");
    assert_eq!(button.info.state.value.as_deref(), Some("#1db954"));
    assert!(button.focused);
}

/// No room is no reason to fall over.
#[test]
fn it_can_be_drawn_in_any_window() {
    for size in [(1.0, 1.0), (20.0, 300.0), (31.0, 300.0), (60.0, 400.0)] {
        let mut rig = rig(App::default());
        rig.resize(size);
        let middle = node(&mut rig, AREA).bounds.center();
        rig.click(middle);
        let _ = rig.picture(&Theme::Light, 1.5);
    }
}

#[test]
fn the_last_ones_are_remembered_once() {
    let mut used = Vec::new();
    for color in ["#000001", "#000002", "#000001"] {
        remember_color(&mut used, rgb(color));
    }
    assert_eq!(used, [rgb("#000001"), rgb("#000002")]);
    for part in 0..20 {
        // fixed-colour: any
        remember_color(&mut used, Rgb([part; 3]));
    }
    // fixed-colour: the newest
    assert_eq!((used.len(), used[0]), (8, Rgb([19; 3])));
}
