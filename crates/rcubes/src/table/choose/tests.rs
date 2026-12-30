use iced_core::Point;
use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::touch::{self, Finger};
use iced_core::widget::operation;
use iced_runtime::Task;
use rcubes_test::Rig;

use super::*;
use crate::access::{self, Node, Role as Part};
use crate::focus::Window;

struct App {
    chooser: Chooser<&'static str>,
}

fn choices(shown: &[&'static str]) -> Vec<Choice<&'static str>> {
    let all = ["Name", "Size", "Date", "Owner"];
    let one = |id: &&'static str| Choice::new(*id, *id, shown.contains(id));
    all.iter().map(one).collect()
}

fn rig(choices: Vec<Choice<&'static str>>) -> Rig<App, ChooserEvent> {
    let usual = [
        Choice::new("Date", "Date", true),
        Choice::new("Name", "Name", true),
        // One that this version does not have any more.
        Choice::new("Gone", "Gone", true),
    ];
    let app = App {
        chooser: Chooser::new(choices).usual(usual),
    };
    let update = |app: &mut App, event| {
        app.chooser.update(event);
        Task::none()
    };
    Rig::new(app, view, update, (300.0, 300.0))
}

fn view(app: &App) -> Element<'_, ChooserEvent> {
    let words = ChooserWords::new("Columns", "Move up", "Move down").usual("Usual");
    Window::new(choose_columns(words, &app.chooser, |event| event)).into()
}

fn order(rig: &Rig<App, ChooserEvent>) -> Vec<&'static str> {
    rig.app.chooser.choices().map(|one| one.id).collect()
}

fn nodes(rig: &mut Rig<App, ChooserEvent>) -> Vec<Node> {
    rig.result(access::tree()).expect("a tree")
}

fn named(rig: &mut Rig<App, ChooserEvent>, role: Part, name: &str) -> Node {
    let mut nodes = nodes(rig).into_iter();
    let found = nodes.find(|node| node.info.role == role && node.info.label == name);
    found.unwrap_or_else(|| panic!("no {name}"))
}

fn alt(rig: &mut Rig<App, ChooserEvent>, key: Named) {
    rig.press(Key::Named(key), Modifiers::ALT);
}

#[test]
fn the_menu_turns_each_column_but_a_fixed_one_and_the_last() {
    let entry = |items: &[Item<(&'static str, bool)>], at: usize| {
        let Item::Entry(entry) = &items[at] else {
            panic!("no entry");
        };
        format!("{entry:?}")
    };
    let all = choices(&["Name", "Size"]);
    let items = column_items(&all, |id, shown| (id, shown));
    assert_eq!(items.len(), 4);
    assert!(entry(&items, 0).contains("(\"Name\", false)"));
    assert!(entry(&items, 2).contains("(\"Date\", true)"));

    let last = column_items(&choices(&["Size"]), |id, shown| (id, shown));
    assert!(!entry(&last, 1).contains("(\"Size\""), "it is the last one");
    assert!(entry(&last, 0).contains("(\"Name\", true)"));

    let mut fixed = choices(&["Name", "Size"]);
    fixed[0] = Choice::new("Name", "Name", false).fixed();
    assert!(fixed[0].shown);
    let items = column_items(&fixed, |id, shown| (id, shown));
    assert!(!entry(&items, 0).contains("(\"Name\""));
}

#[test]
fn the_keyboard_turns_and_moves_the_columns() {
    let mut rig = rig(choices(&["Name", "Size"]));
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.chooser.cursor(), Some(&"Date"));
    rig.press(Key::Named(Named::Space), Modifiers::empty());
    assert_eq!(rig.app.chooser.shown(), ["Name", "Size", "Date"]);
    alt(&mut rig, Named::ArrowUp);
    assert_eq!(rig.app.chooser.shown(), ["Name", "Date", "Size"]);
    assert_eq!(rig.app.chooser.cursor(), Some(&"Date"), "it goes along");
    alt(&mut rig, Named::End);
    assert_eq!(order(&rig), ["Name", "Size", "Owner", "Date"]);
    rig.named(Named::Enter);
    assert_eq!(rig.app.chooser.shown(), ["Name", "Size"]);
}

#[test]
fn the_last_column_stays_whatever_is_tried() {
    let mut rig = rig(choices(&["Name", "Size"]));
    rig.named(Named::Tab);
    for key in [Named::Space, Named::ArrowDown, Named::Space, Named::Enter] {
        rig.named(key);
    }
    assert_eq!(rig.app.chooser.shown(), ["Size"]);
    let tick = named(&mut rig, Part::Checkbox, "Size");
    assert!(tick.info.state.disabled, "and it shows it");
    rig.click(tick.bounds.center());
    assert_eq!(rig.app.chooser.shown(), ["Size"]);
}

#[test]
fn the_pointer_a_finger_and_the_buttons_do_the_same() {
    let mut rig = rig(choices(&["Name", "Size"]));
    let tick = named(&mut rig, Part::Checkbox, "Owner").bounds.center();
    rig.click(tick);
    assert_eq!(rig.app.chooser.shown(), ["Name", "Size", "Owner"]);
    assert_eq!(rig.app.chooser.cursor(), Some(&"Owner"));

    let up = named(&mut rig, Part::Button, "Move up");
    let down = named(&mut rig, Part::Button, "Move down");
    assert!(down.info.state.disabled, "it is at the end");
    for node in [&up, &down] {
        assert!(node.bounds.width >= 24.0 && node.bounds.height >= 24.0);
    }
    rig.click(up.bounds.center());
    assert_eq!(order(&rig), ["Name", "Size", "Owner", "Date"]);

    // By its name, not by its box.
    let row = |rig: &mut Rig<App, ChooserEvent>, name| {
        let row = named(rig, Part::Row, name).bounds;
        Point::new(row.x + row.width - 60.0, row.center_y())
    };
    let (from, to) = (row(&mut rig, "Owner"), row(&mut rig, "Name"));
    rig.hold(from, Button::Left);
    rig.point(Point::new(from.x, to.y));
    rig.point(Point::new(from.x, to.y - 10.0));
    rig.let_go(Button::Left);
    assert_eq!(order(&rig), ["Owner", "Name", "Size", "Date"]);

    let position = named(&mut rig, Part::Checkbox, "Date").bounds.center();
    let id = Finger(1);
    for event in [
        touch::Event::FingerPressed { id, position },
        touch::Event::FingerLifted { id, position },
    ] {
        rig.send(iced_core::Event::Touch(event));
    }
    assert_eq!(rig.app.chooser.shown(), ["Owner", "Name", "Size", "Date"]);
}

#[test]
fn the_usual_columns_come_back_and_none_gets_lost() {
    let mut rig = rig(choices(&["Owner"]));
    let usual = named(&mut rig, Part::Button, "Usual").bounds.center();
    rig.click(usual);
    assert_eq!(rig.app.chooser.shown(), ["Date", "Name", "Owner"]);
    assert_eq!(order(&rig), ["Date", "Name", "Size", "Owner"]);
}

#[test]
fn one_thing_has_the_keyboard_and_a_table_without_columns_is_no_fault() {
    let mut empty = rig(Vec::new());
    empty.named(Named::Tab);
    alt(&mut empty, Named::ArrowUp);
    assert_eq!(empty.app.chooser.cursor(), None);

    let mut rig = rig(choices(&["Name"]));
    for _ in 0..6 {
        rig.named(Named::Tab);
        let count = rig.result(operation::focusable::count()).expect("a count");
        assert!(count.focused.is_some());
        let focused = nodes(&mut rig).into_iter();
        let focused = focused.filter(|node| node.focused && node.info.role != Part::Row);
        assert_eq!(focused.count(), 1);
    }
}
