//! The band in one row, and the lists in a band.

use std::time::Duration;

use iced_core::keyboard::key::Named;
use iced_core::widget::{Id, Operation};
use iced_core::{Event, Point, Rectangle, mouse, touch};
use iced_widget::scrollable;
use iced_widget::scrollable::{Direction, Scrollbar};
use rcubes_test::Element;

use super::small::{Small, SmallRig, below, click, labels, open};
use super::{Message, Page, command, home, words};
use crate::access::{self, Node, Role};
use crate::float::TOOLTIP;
use crate::icon::Icon;
use crate::ribbon::{Command, Group, Ribbon, Tab, Typing};

fn in_one_row(app: &Small) -> Element<'_, Message> {
    let tabs = vec![Tab::new(Page::Home, "Home")];
    let ribbon = Ribbon::new(words(), &app.state, tabs, home(), Message::Ribbon);
    below(ribbon.one_row(true))
}

#[test]
fn one_row_has_the_rest_in_its_list() {
    let mut rig = open(500.0, in_one_row);
    assert!(!labels(&mut rig).contains(&"Search".to_owned()));
    click(&mut rig, "More commands", 0);
    assert!(rig.app.state.is_list_open());
    click(&mut rig, "Search", 0);
    assert_eq!(rig.app.log, ["Search"]);
    assert!(!rig.app.state.is_list_open());
}

fn with_steps(app: &Small) -> Element<'_, Message> {
    let steps = ["One", "Two & a half"].map(|name| command(name, Icon::Info));
    let all = Command::new("steps", "Steps", Icon::Info, None);
    let groups = vec![Group::new("Steps").gallery(all, steps)];
    let tabs = vec![Tab::new(Page::Home, "Home")];
    let ribbon = Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon);
    below(ribbon)
}

#[test]
fn the_button_of_a_list_has_all_its_rows() {
    let mut rig = open(500.0, with_steps);
    rig.app.state.open("steps");
    rig.frame();
    // The row in the band has the same name.
    click(&mut rig, "Two & a half", 1);
    assert_eq!(rig.app.log, ["Two & a half"]);
}

/// What does not go in the row: launchers, and what goes first where not all have room. Quiet ones and
/// rows have no words there, and neither the focus nor an open menu is lost on the way.
#[test]
fn the_band_changes_to_one_row_and_back() {
    let mut rig = open(1300.0, |app| {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let ribbon = Ribbon::new(words(), &app.state, tabs, home(), Message::Ribbon);
        below(ribbon.one_row(app.text == "one"))
    });
    let height = |rig: &mut SmallRig, label: &str| node(rig, label).bounds.height;
    let small = height(&mut rig, "Cut");
    assert!(height(&mut rig, "New folder") > small);
    click(&mut rig, "New folder", 0);
    // Tab to the tabs, then to the first command, and on to the large one.
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    walk(&mut rig, "New folder", Named::ArrowRight);
    rig.app.text = "one".into();
    rig.frame();
    assert_eq!(height(&mut rig, "New folder"), small);
    assert_eq!(focused(&mut rig), "New folder");
    assert!(!labels(&mut rig).contains(&"Clipboard settings".to_owned()));
    rig.app.state.open("Sort");
    rig.frame();
    assert_eq!(node(&mut rig, "Sort").info.state.expanded, Some(true));
    rig.app.state.close();
    rig.app.text.clear();
    rig.frame();
    assert!(height(&mut rig, "New folder") > small);
    assert_eq!(focused(&mut rig), "New folder");
}

/// In something that scrolls to the side the row is as long as it needs.
#[test]
fn one_row_without_an_end_gives_nothing_up() {
    let mut rig = open(300.0, |app| {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let ribbon = Ribbon::new(words(), &app.state, tabs, home(), Message::Ribbon);
        let aside = Direction::Horizontal(Scrollbar::new());
        scrollable(ribbon.one_row(true)).direction(aside).into()
    });
    let labels = labels(&mut rig);
    assert!(labels.contains(&"First".to_owned()), "{labels:?}");
    assert!(!labels.contains(&"More commands".to_owned()));
}

const ROWS: [&str; 9] = [
    "Row 1", "Row 2", "Row 3", "Row 4", "Row 5", "Row 6", "Row 7", "Row 8", "Row 9",
];

/// Before the list a group, and after it another one. `count` rows, of which the fifth is disabled.
fn listed(app: &Small, count: usize) -> Ribbon<'_, Page, Message> {
    let rows = (0..count).map(|at| {
        let press = (at != 4).then(|| Message::Do(ROWS[at % 9]));
        Command::new(
            format!("row {at}"),
            format!("Row {}", at + 1),
            Icon::Info,
            press,
        )
        .reason("Not now")
    });
    let all = Command::new("steps", "Steps", Icon::Info, None).letters("Q");
    let groups = if *app.state.tab() == Page::Home {
        vec![
            Group::new("Before").large(command("Paste", Icon::Paste)),
            Group::new("Steps").gallery(all, rows),
            Group::new("After").large(command("Print", Icon::Print)),
        ]
    } else {
        vec![Group::new("View").large(command("Zoom", Icon::Search))]
    };
    let tabs = vec![
        Tab::new(Page::Home, "Home").letters("H"),
        Tab::new(Page::View, "View").letters("W"),
    ];
    let words = words().scroll("Rows above", "Rows below");
    Ribbon::new(words, &app.state, tabs, groups, Message::Ribbon)
}

fn nine(app: &Small) -> Element<'_, Message> {
    below(listed(app, 9))
}

fn node(rig: &mut SmallRig, label: &str) -> Node {
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let mut found = nodes.iter().filter(|node| node.info.label == label);
    let found = found.find(|node| node.info.role == Role::Button);
    found
        .cloned()
        .unwrap_or_else(|| panic!("no {label}: {nodes:?}"))
}

/// Presses the key until the keyboard is there.
fn walk(rig: &mut SmallRig, to: &str, key: Named) {
    let mut way = Vec::new();
    while way.len() < 40 {
        way.push(focused(rig));
        if way.last().is_some_and(|there| there == to) {
            return;
        }
        rig.named(key);
    }
    panic!("no way to {to}: {way:?}");
}

fn focused(rig: &mut SmallRig) -> String {
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let focused = nodes.into_iter().find(|node| node.focused);
    focused.map_or_else(String::new, |node| node.info.label)
}

/// The rows that show, from the top.
fn shown(rig: &mut SmallRig) -> Vec<String> {
    let texts = rig.texts().into_iter().map(|(text, _)| text);
    texts.filter(|text| text.starts_with("Row ")).collect()
}

fn rows(numbers: [usize; 3]) -> [String; 3] {
    numbers.map(|number| format!("Row {number}"))
}

#[test]
fn its_buttons_scroll_it_row_by_row_to_its_ends() {
    let mut rig = open(900.0, nine);
    assert_eq!(shown(&mut rig), rows([1, 2, 3]));
    assert!(node(&mut rig, "Rows above").info.state.disabled);
    click(&mut rig, "Rows below", 0);
    assert_eq!(shown(&mut rig), rows([2, 3, 4]));
    assert!(!node(&mut rig, "Rows above").info.state.disabled);
    for _ in 0..9 {
        click(&mut rig, "Rows below", 0);
    }
    assert_eq!(shown(&mut rig), rows([7, 8, 9]));
    assert!(node(&mut rig, "Rows below").info.state.disabled);
    // What shows is what a click hits.
    click(&mut rig, "Row 9", 0);
    assert_eq!(rig.app.log, ["Row 9"]);
    click(&mut rig, "Rows above", 0);
    assert_eq!(shown(&mut rig), rows([6, 7, 8]));
}

#[test]
fn it_stays_where_it_was() {
    let mut rig = open(900.0, nine);
    click(&mut rig, "Rows below", 0);
    click(&mut rig, "Rows below", 0);
    let is_there = |rig: &mut SmallRig| assert_eq!(shown(rig), rows([3, 4, 5]));
    is_there(&mut rig);
    click(&mut rig, "View", 0);
    assert!(shown(&mut rig).is_empty());
    click(&mut rig, "Home", 0);
    is_there(&mut rig);
    rig.resize((300.0, 500.0));
    rig.frame();
    assert!(shown(&mut rig).is_empty());
    rig.resize((900.0, 500.0));
    rig.frame();
    is_there(&mut rig);
    rig.app.state.fold(true);
    rig.frame();
    rig.app.state.fold(false);
    rig.frame();
    is_there(&mut rig);
}

/// With fewer rows it goes back as far as it has to.
#[test]
fn it_never_stands_behind_its_end() {
    let mut rig = open(900.0, |app| {
        below(listed(app, if app.text.is_empty() { 9 } else { 4 }))
    });
    for _ in 0..6 {
        click(&mut rig, "Rows below", 0);
    }
    rig.app.text = "less".into();
    rig.frame();
    assert_eq!(shown(&mut rig), rows([2, 3, 4]));
    click(&mut rig, "Rows above", 0);
    assert_eq!(shown(&mut rig), rows([1, 2, 3]));
}

#[test]
fn the_wheel_scrolls_it_only_under_the_pointer() {
    let mut rig = open(900.0, nine);
    let at = node(&mut rig, "Row 2").bounds.center();
    rig.wheel(at, -1.0);
    assert_eq!(shown(&mut rig), rows([2, 3, 4]));
    rig.wheel(at, 1.0);
    rig.wheel(at, 1.0);
    assert_eq!(shown(&mut rig), rows([1, 2, 3]));
    // A touchpad sends parts of a row.
    for _ in 0..4 {
        let delta = mouse::ScrollDelta::Pixels { x: 0.0, y: -7.0 };
        rig.send(Event::Mouse(mouse::Event::WheelScrolled { delta }));
    }
    assert_eq!(shown(&mut rig), rows([2, 3, 4]));
    let beside = node(&mut rig, "Print").bounds.center();
    rig.wheel(beside, -1.0);
    assert_eq!(shown(&mut rig), rows([2, 3, 4]));
}

#[test]
fn a_finger_scrolls_it_and_then_presses_nothing() {
    let mut rig = open(900.0, nine);
    let row = node(&mut rig, "Row 3").bounds;
    let (from, high) = (row.center(), row.height);
    let id = touch::Finger(1);
    let at = |up: f32| Point::new(from.x, from.y - up);
    let down = |id, position| Event::Touch(touch::Event::FingerPressed { id, position });
    let to = |id, position| Event::Touch(touch::Event::FingerMoved { id, position });
    let up = |id, position| Event::Touch(touch::Event::FingerLifted { id, position });
    // A tap may tremble.
    rig.send(down(id, from));
    rig.send(to(id, at(4.0)));
    rig.send(up(id, at(4.0)));
    assert_eq!(rig.app.log, ["Row 3"]);
    rig.app.log.clear();
    rig.send(down(id, from));
    rig.send(to(id, at(15.0)));
    rig.send(to(id, at(2.0 * high + 2.0)));
    assert_eq!(shown(&mut rig), rows([3, 4, 5]));
    // Another one changes nothing.
    let other = touch::Finger(2);
    rig.send(down(other, from));
    rig.send(to(other, at(-90.0)));
    rig.send(up(other, at(-90.0)));
    assert_eq!(shown(&mut rig), rows([3, 4, 5]));
    rig.send(to(id, at(high - 2.0)));
    rig.send(up(id, at(high - 2.0)));
    assert_eq!(shown(&mut rig), rows([2, 3, 4]));
    assert!(rig.app.log.is_empty(), "{:?}", rig.app.log);
}

/// The arrows go through all rows, past the disabled one, and what has the keyboard is in sight.
#[test]
fn the_keyboard_goes_through_all_rows() {
    let mut rig = open(900.0, nine);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Paste");
    rig.named(Named::ArrowRight);
    for row in [1, 2, 3] {
        assert_eq!(focused(&mut rig), format!("Row {row}"));
        rig.named(Named::ArrowDown);
    }
    assert_eq!(focused(&mut rig), "Row 4");
    assert_eq!(shown(&mut rig), rows([2, 3, 4]));
    rig.named(Named::ArrowDown);
    assert_eq!(focused(&mut rig), "Row 6");
    rig.named(Named::End);
    assert_eq!(focused(&mut rig), "Row 9");
    assert_eq!(shown(&mut rig), rows([7, 8, 9]));
    rig.named(Named::Enter);
    assert_eq!(rig.app.log, ["Row 9"]);
    rig.named(Named::PageUp);
    assert_eq!(focused(&mut rig), "Row 6");
    rig.named(Named::PageDown);
    assert_eq!(focused(&mut rig), "Row 9");
    rig.named(Named::Home);
    assert_eq!(shown(&mut rig), rows([1, 2, 3]));
    // The wheel leads away from it, and nothing leads back until a key does.
    let at = node(&mut rig, "Row 1").bounds.center();
    rig.wheel(at, -2.0);
    rig.frame();
    assert_eq!(shown(&mut rig), rows([3, 4, 5]));
    assert_eq!(focused(&mut rig), "Row 1");
    rig.named(Named::ArrowDown);
    assert_eq!(shown(&mut rig), rows([2, 3, 4]));
    rig.named(Named::End);
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig), "Rows above");
}

/// From another command the arrows never lead to a row that nobody sees.
#[test]
fn the_arrows_find_only_rows_in_sight_from_outside() {
    let mut rig = open(900.0, nine);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    // What is below that is a button in the corner.
    rig.named(Named::ArrowDown);
    assert_eq!(focused(&mut rig), "Hide the commands");
    click(&mut rig, "Rows below", 0);
    click(&mut rig, "Rows below", 0);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    walk(&mut rig, "Paste", Named::ArrowLeft);
    rig.named(Named::ArrowUp);
    assert_eq!(focused(&mut rig), "Paste");
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig), "Row 3");
}

/// The button that scrolls is disabled at the end. The keyboard goes to the last row then.
#[test]
fn the_keyboard_is_not_lost_at_the_end() {
    let mut rig = open(900.0, |app| below(listed(app, 4)));
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    // The other way: through the rows it would be at its end already.
    walk(&mut rig, "Rows below", Named::ArrowLeft);
    rig.named(Named::Enter);
    assert_eq!(shown(&mut rig), rows([2, 3, 4]));
    assert_eq!(focused(&mut rig), "Row 4");
    // Where the rows have no room their button has it.
    rig.resize((300.0, 500.0));
    rig.frame();
    assert_eq!(focused(&mut rig), "Steps");
}

#[test]
fn whoever_cannot_see_it_hears_of_all_rows() {
    let mut rig = open(900.0, nine);
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let list = nodes.iter().find(|node| node.info.role == Role::List);
    assert_eq!(list.expect("a list").info.label, "Steps");
    for number in 1..=9 {
        let row = node(&mut rig, &format!("Row {number}"));
        assert_eq!(row.info.state.position, Some((number, 9)));
        assert_eq!(row.info.state.disabled, number == 5);
        let why = (number == 5).then_some("Not now");
        assert_eq!(row.info.description.as_deref(), why);
    }
}

/// The letters open the whole list at its button, in both bands and in a narrow one.
#[test]
fn letters_open_the_whole_list() {
    for (width, one) in [(900.0, ""), (300.0, ""), (900.0, "one"), (300.0, "one")] {
        let mut rig = open(width, |app| {
            below(listed(app, 9).one_row(app.text == "one"))
        });
        rig.app.text = one.into();
        rig.frame();
        rig.named(Named::F10);
        rig.write("hq");
        assert_eq!(rig.app.state.opened(), Some("steps"), "{width} {one}");
        rig.named(Named::ArrowDown);
        rig.named(Named::Enter);
        assert_eq!(rig.app.log.len(), 1, "{width} {one}");
    }
}

#[test]
fn a_long_name_is_cut_and_the_hint_has_all_of_it() {
    const LONG: &str = "Forward to the archive of the whole department";
    let mut rig = open(900.0, |app| {
        let row = Command::new("long", LONG, Icon::Info, Some(Message::Do("Long")));
        let all = Command::new("steps", "Steps", Icon::Info, None);
        let groups = vec![Group::new("Steps").gallery(all, [row.hint("Forwards it")])];
        let tabs = vec![Tab::new(Page::Home, "Home")];
        below(Ribbon::new(
            words(),
            &app.state,
            tabs,
            groups,
            Message::Ribbon,
        ))
    });
    let row = node(&mut rig, LONG);
    assert!(row.bounds.width < 180.0);
    rig.point(row.bounds.center());
    rig.frame();
    let mut hint = Hint::default();
    rig.now += Duration::from_secs(2);
    rig.frame();
    rig.operate(&mut hint);
    assert!(hint.0, "a hint shows");
}

/// Whether a hint shows.
#[derive(Default)]
struct Hint(bool);

impl Operation for Hint {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn container(&mut self, id: Option<&Id>, _: Rectangle) {
        self.0 |= id == Some(&TOOLTIP);
    }
}

/// None at all, one and two leave the band as it is, and nothing can be opened without a row.
#[test]
fn few_rows_leave_the_band_as_it_is() {
    let mut last = None;
    for count in [0, 1, 2, 3, 9, 200] {
        let mut rig = open(900.0, |app| {
            below(listed(app, app.text.parse().unwrap_or(0)))
        });
        rig.app.text = count.to_string();
        rig.frame();
        assert_eq!(shown(&mut rig).len(), count.min(3));
        let print = node(&mut rig, "Print").bounds;
        assert_eq!(*last.get_or_insert(print), print, "{count}");
        for button in ["Rows above", "Rows below"] {
            let disabled = button == "Rows above" || count <= 3;
            assert_eq!(node(&mut rig, button).info.state.disabled, disabled);
        }
        assert_eq!(node(&mut rig, "Steps").info.state.disabled, count == 0);
    }
}

/// Everything can be hit, also in large letters.
#[test]
fn nothing_is_too_small() {
    let mut rig = open(900.0, nine);
    let nodes = rig.result(access::tree()).unwrap_or_default();
    for node in nodes.iter().filter(|node| node.info.role == Role::Button) {
        let Rectangle { width, height, .. } = node.bounds;
        assert!(width >= 24.0 && height >= 24.0, "{node:?}");
    }
}

/// The program says how high the row is, and in every width all of it can be hit.
#[test]
fn one_row_has_its_height_and_room_for_a_finger() {
    for height in [32.0, 36.0, 40.0] {
        let mut rig = open(200.0, |app| {
            let look = crate::look::Ribbon::usual().one_row(app.text.parse().unwrap_or(0.0));
            let tabs = vec![Tab::new(Page::Home, "Home")];
            let ribbon = Ribbon::new(words(), &app.state, tabs, home(), Message::Ribbon);
            let ribbon: Element<'_, Message> = ribbon.one_row(true).look(look).into();
            iced_widget::column![
                ribbon,
                iced_widget::button("Below").on_press(Message::Do("Below"))
            ]
            .into()
        });
        rig.app.text = height.to_string();
        rig.frame();
        let tab = node_of(&mut rig, "Home", Role::Tab).bounds;
        let below = |rig: &mut SmallRig| rig.find("Below").y;
        let first = below(&mut rig);
        for width in (200..1400).step_by(9) {
            rig.resize((width as f32, 500.0));
            rig.frame();
            assert!((below(&mut rig) - first).abs() < 0.01, "{height} {width}");
            let nodes = rig.result(access::tree()).unwrap_or_default();
            let in_band = |node: &&Node| {
                node.info.role != Role::Heading && node.bounds.y > tab.y + tab.height
            };
            for node in nodes.iter().filter(in_band) {
                let at = node.bounds;
                assert!(at.width >= 24.0 && at.height >= 24.0, "{width} {node:?}");
                assert!(at.x + at.width <= width as f32, "{width} {node:?}");
            }
        }
    }
}

fn node_of(rig: &mut SmallRig, label: &str, role: Role) -> Node {
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let mut found = nodes.into_iter();
    let found = found.find(|node| node.info.label == label && node.info.role == role);
    found.unwrap_or_else(|| panic!("no {label}"))
}

/// Two hundred rows are walked through and scrolled, and the last one is as near as the first.
#[test]
fn two_hundred_rows() {
    let mut rig = open(900.0, |app| below(listed(app, 200)));
    let at = node(&mut rig, "Row 2").bounds.center();
    rig.wheel(at, -500.0);
    assert_eq!(shown(&mut rig), rows([198, 199, 200]));
    rig.wheel(at, 500.0);
    assert_eq!(shown(&mut rig), rows([1, 2, 3]));
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    walk(&mut rig, "Row 1", Named::ArrowRight);
    rig.named(Named::End);
    assert_eq!(focused(&mut rig), "Row 200");
    assert_eq!(shown(&mut rig), rows([198, 199, 200]));
}

/// Prints what one view costs. To see whether a list of any length may stand in the band.
#[test]
#[ignore = "it measures the time"]
fn what_long_lists_cost() {
    type View = fn(&Small) -> Element<'_, Message>;
    let views: [(usize, View); 4] = [
        (9, nine),
        (100, |app| below(listed(app, 100))),
        (600, |app| below(listed(app, 600))),
        (3000, |app| below(listed(app, 3000))),
    ];
    for (count, view) in views {
        let mut rig = open(900.0, view);
        rig.frame();
        let best = (0..20).map(|_| {
            let from = std::time::Instant::now();
            rig.frame();
            from.elapsed().as_secs_f64() * 1000.0
        });
        let best = best.fold(f64::INFINITY, f64::min);
        println!("cost {count}: {best:.2} ms a view");
    }
}

/// A field that can only be typed in would be nothing as an icon. It stays a field in one row.
#[test]
fn a_field_without_a_menu_is_typed_in_in_one_row() {
    let mut rig = open(600.0, |app| {
        let find = Command::new("find", "Find", Icon::Search, None)
            .field(120.0, "")
            .typing(Typing::new(app.text.clone(), Message::Typed));
        let groups = vec![Group::new("Find").rows([[find]])];
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let ribbon = Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon);
        below(ribbon.one_row(true))
    });
    // The first one is the name of the group.
    click(&mut rig, "Find", 1);
    rig.write("ab");
    assert_eq!(rig.app.text, "ab");
}
