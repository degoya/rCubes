use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::*;
use crate::access::{self, Role};
use crate::focus::Window;
use crate::input::{ColorWords, Numbers, Separators};
use crate::theme::{Density, Rgb};

struct Shape {
    values: Vec<(&'static str, Value)>,
    folded: bool,
    shown: bool,
    state: State<&'static str>,
    heard: Vec<Change<&'static str>>,
    density: Density,
}

pub(super) fn words() -> Words {
    Words {
        name: "Property".into(),
        value: "Value".into(),
        reset: "Reset".into(),
        changed: "changed".into(),
        folded: "folded".into(),
        on: "Yes".into(),
        off: "No".into(),
        secret: ["Show", "hidden", "Hide"].map(str::to_owned),
        wrong: "A number, please".into(),
        color: ColorWords {
            shade: "Shade".into(),
            hue: "Hue".into(),
            hex: "Hex value".into(),
            wrong: "No colour".into(),
        },
    }
}

fn first() -> Vec<(&'static str, Value)> {
    let numbers = Numbers::new(Separators::ENGLISH).between(1.0..=100.0);
    let lines = ["Solid", "Dotted", "Dashed"].map(str::to_owned).to_vec();
    vec![
        ("name", Value::Text("Circle".into())),
        ("width", Value::Number(12.0, numbers)),
        ("filled", Value::Tick(true)),
        ("line", Value::Choice(lines, Some(0))),
        ("colour", Value::Color(Rgb([31, 95, 191]))),
        ("token", Value::Text("pass-word".into())),
        ("size", Value::Text("fixed".into())),
    ]
}

fn view(shape: &Shape) -> Element<'_, Event<&'static str>> {
    let usual = first();
    let mut all = shape.values.iter().zip(usual).map(|((key, value), usual)| {
        let one = Property::new(*key, *key, value.clone()).changed(*value != usual.1);
        match *key {
            "token" => one.secret(shape.shown),
            "size" => one.enabled(false),
            "width" => one.help("From edge to edge.").wrong("From 1 to 100"),
            _ => one,
        }
    });
    let look: Vec<_> = all.by_ref().take(5).collect();
    let groups = [
        Group::new("look", "Look", look).open(!shape.folded),
        Group::new("more", "More", all),
    ];
    let table = Properties::new("Shape", words(), groups, &shape.state, |event| event);
    Window::new(table.density(shape.density)).into()
}

fn update(shape: &mut Shape, event: Event<&'static str>) -> Task<Event<&'static str>> {
    let Some(change) = shape.state.update(event) else {
        return Task::none();
    };
    match &change {
        Change::Set(values) => {
            for (key, value) in values {
                if *value == Value::Text("taken".into()) {
                    shape.state.refuse("Is there already");
                    return Task::none();
                }
                let one = shape.values.iter_mut().find(|one| one.0 == *key).unwrap();
                one.1 = value.clone();
            }
        }
        Change::Reset(key) => {
            let usual = first().into_iter().find(|one| one.0 == *key).unwrap();
            let one = shape.values.iter_mut().find(|one| one.0 == *key).unwrap();
            *one = usual;
        }
        Change::Fold { open, .. } => shape.folded = !open,
        Change::Show { shown, .. } => shape.shown = *shown,
    }
    shape.heard.push(change);
    Task::none()
}

type ShapeRig = Rig<Shape, Event<&'static str>>;

fn rig(at: &'static str) -> ShapeRig {
    let shape = Shape {
        values: first(),
        folded: false,
        shown: false,
        state: State::at(at),
        heard: Vec::new(),
        density: Density::Normal,
    };
    let mut rig = Rig::new(shape, view, update, (400.0, 460.0));
    rig.named(Named::Tab);
    rig
}

fn value(rig: &ShapeRig, key: &str) -> Value {
    let values = &rig.app.values;
    values.iter().find(|one| one.0 == key).unwrap().1.clone()
}

fn nodes(rig: &mut ShapeRig) -> Vec<access::Node> {
    rig.result(access::tree()).unwrap()
}

/// Whether a cell has the keyboard.
fn has_grid(rig: &mut ShapeRig) -> bool {
    let mut nodes = nodes(rig).into_iter();
    nodes.any(|node| node.info.role == Role::GridCell && node.focused)
}

fn shows(rig: &mut ShapeRig, words: &str) -> bool {
    rig.texts().iter().any(|(text, _)| text == words)
}

fn letter(rig: &mut ShapeRig, letter: &str) {
    rig.press(Key::Character(letter.into()), Modifiers::COMMAND);
}

#[test]
fn a_text_and_a_number_are_typed() {
    let mut rig = rig("name");
    assert!(has_grid(&mut rig));
    rig.write("Ring");
    rig.named(Named::Enter);
    assert_eq!(value(&rig, "name"), Value::Text("Ring".into()));
    assert_eq!(rig.app.state.cursor(), Some(&"width"));
    assert!(has_grid(&mut rig));
    rig.write("250");
    rig.named(Named::Enter);
    rig.frame();
    assert!(shows(&mut rig, "From 1 to 100"), "it says what is wrong");
    assert!(matches!(value(&rig, "width"), Value::Number(12.0, _)));
    rig.named(Named::Backspace);
    rig.named(Named::Enter);
    assert!(matches!(value(&rig, "width"), Value::Number(25.0, _)));
    // The arrows step, as in every field for a number.
    rig.named(Named::ArrowUp);
    rig.named(Named::F2);
    rig.named(Named::ArrowUp);
    rig.named(Named::Enter);
    assert!(matches!(value(&rig, "width"), Value::Number(26.0, _)));
}

#[test]
fn a_text_that_the_program_refuses_stays() {
    let mut rig = rig("name");
    rig.write("taken");
    let elsewhere = rig.find("12");
    rig.click(elsewhere);
    rig.frame();
    assert!(shows(&mut rig, "Is there already"));
    assert_eq!(rig.app.state.cursor(), Some(&"name"));
    rig.write("!");
    rig.click(elsewhere);
    assert_eq!(value(&rig, "name"), Value::Text("taken!".into()));
    assert_eq!(rig.app.state.cursor(), Some(&"width"));
}

#[test]
fn a_tick_turns_with_space_enter_and_a_click() {
    let mut rig = rig("filled");
    rig.write(" ");
    assert_eq!(value(&rig, "filled"), Value::Tick(false));
    rig.named(Named::Enter);
    assert_eq!(value(&rig, "filled"), Value::Tick(true));
    rig.write("x");
    assert_eq!(value(&rig, "filled"), Value::Tick(true));
    assert!(has_grid(&mut rig));
}

#[test]
fn a_choice_opens_with_enter_and_goes_on_with_letters() {
    let mut rig = rig("line");
    let chosen = |rig: &ShapeRig| match value(rig, "line") {
        Value::Choice(_, chosen) => chosen,
        _ => None,
    };
    rig.write("d");
    assert_eq!(chosen(&rig), Some(1));
    rig.write("d");
    assert_eq!(chosen(&rig), Some(2));
    rig.named(Named::Enter);
    rig.frame();
    rig.named(Named::ArrowUp);
    rig.named(Named::Enter);
    rig.frame();
    assert_eq!(chosen(&rig), Some(1));
    assert!(has_grid(&mut rig), "the keyboard is in the table again");
    // Escape leaves it as it was.
    rig.named(Named::Enter);
    rig.named(Named::ArrowUp);
    rig.named(Named::Escape);
    rig.frame();
    rig.frame();
    assert_eq!(chosen(&rig), Some(1));
    assert!(has_grid(&mut rig));
    // With the mouse one click opens it.
    let at = rig.find("Dotted");
    rig.click(at);
    let at = rig.find("Solid");
    rig.click(at);
    assert_eq!(chosen(&rig), Some(0));
}

#[test]
fn a_colour_is_picked_and_the_keyboard_comes_back() {
    let mut rig = rig("colour");
    rig.named(Named::Enter);
    rig.frame();
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    for _ in 0..7 {
        rig.named(Named::Backspace);
    }
    rig.write("1db954");
    rig.named(Named::Escape);
    rig.frame();
    let picked = Value::Color(Rgb([29, 185, 84]));
    assert_eq!(value(&rig, "colour"), picked);
    assert_eq!(rig.app.heard.len(), 1, "one change to undo");
    assert!(has_grid(&mut rig));
}

#[test]
fn what_was_changed_is_seen_told_and_reset() {
    let mut rig = rig("filled");
    let row = |rig: &mut ShapeRig, begins: &str| {
        let mut rows = nodes(rig).into_iter().map(|node| node.info);
        rows.any(|info| info.role == Role::Row && info.label == begins)
    };
    assert!(row(&mut rig, "filled"));
    rig.write(" ");
    assert!(row(&mut rig, "filled, changed"));
    rig.named(Named::ArrowRight);
    rig.named(Named::Enter);
    assert_eq!(value(&rig, "filled"), Value::Tick(true));
    assert_eq!(rig.app.heard.last(), Some(&Change::Reset("filled")));
    // Without a change there is nothing to reset.
    rig.named(Named::ArrowRight);
    rig.named(Named::Enter);
    assert_eq!(rig.app.heard.len(), 2);
}

#[test]
fn a_group_folds_with_the_keyboard_and_the_mouse() {
    let mut rig = rig("name");
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.state.cursor(), None);
    rig.named(Named::Enter);
    assert!(!shows(&mut rig, "Circle"));
    let folded = |node: access::Node| node.info.label == "Look, folded";
    assert!(nodes(&mut rig).into_iter().any(folded));
    rig.write(" ");
    assert!(shows(&mut rig, "Circle"));
    let at = rig.find("Look");
    rig.click(at);
    assert!(!shows(&mut rig, "Circle"));
}

#[test]
fn the_chosen_property_is_explained() {
    let mut rig = rig("name");
    assert!(!shows(&mut rig, "From edge to edge."));
    rig.named(Named::ArrowDown);
    assert!(shows(&mut rig, "From edge to edge."));
}

#[test]
fn a_hidden_value_is_neither_copied_nor_told_nor_emptied() {
    let mut rig = rig("token");
    let tells = |rig: &mut ShapeRig| {
        let told = nodes(rig).into_iter().any(|node| {
            let words = format!("{:?}", node.info);
            words.contains("pass-word")
        });
        let seen = rig
            .texts()
            .iter()
            .any(|(text, _)| text.contains("pass-word"));
        told || seen
    };
    assert!(!tells(&mut rig));
    letter(&mut rig, "a");
    letter(&mut rig, "c");
    let copied = rig.copied().unwrap().to_owned();
    assert!(copied.contains("Circle") && !copied.contains("pass-word"));
    rig.app.state = State::at("token");
    letter(&mut rig, "x");
    rig.named(Named::Delete);
    assert_eq!(value(&rig, "token"), Value::Text("pass-word".into()));
    // Not in its field either.
    rig.named(Named::F2);
    rig.frame();
    assert!(!tells(&mut rig));
    letter(&mut rig, "c");
    assert_ne!(rig.copied(), Some("pass-word"));
    rig.named(Named::Escape);
    rig.app.shown = true;
    rig.frame();
    assert!(tells(&mut rig));
    letter(&mut rig, "c");
    assert_eq!(rig.copied(), Some("pass-word"));
}

#[test]
fn values_come_from_the_clipboard_where_they_fit() {
    let mut rig = rig("name");
    rig.copy("Ring\n7\nNo\nDashed\n#000000\nnew\nother");
    letter(&mut rig, "v");
    let [name, width, filled, line, colour] =
        ["name", "width", "filled", "line", "colour"].map(|key| value(&rig, key));
    assert_eq!(name, Value::Text("Ring".into()));
    assert!(matches!(width, Value::Number(7.0, _)));
    assert_eq!(filled, Value::Tick(false));
    assert!(matches!(line, Value::Choice(_, Some(2))));
    assert_eq!(colour, Value::Color(Rgb([0, 0, 0])));
    // The next line of the table is a heading, and a value that is only shown stays.
    assert_eq!(value(&rig, "size"), Value::Text("fixed".into()));
    rig.app.state = State::at("size");
    rig.write("x");
    assert_eq!(value(&rig, "size"), Value::Text("fixed".into()));
}

#[test]
fn nothing_jumps_while_a_value_is_edited() {
    for density in Density::ALL {
        for key in ["name", "width", "line"] {
            let mut rig = rig(key);
            rig.app.density = density;
            rig.frame();
            let before = rig.find("More");
            rig.named(Named::Enter);
            rig.frame();
            assert_eq!(rig.find("More"), before, "{density:?}, {key}");
        }
    }
}
