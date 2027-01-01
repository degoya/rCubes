//! What a menu does with a way that the program says, while its entries change.

use iced_widget::column;

use super::*;
use crate::focus::PAUSE;
use crate::input::{self, edit_menu::english};

#[derive(Clone, Default)]
struct Row {
    label: String,
    detail: &'static str,
    disabled: bool,
    inside: Vec<Row>,
    heading: bool,
}

struct App {
    rows: Vec<Row>,
    way: Vec<usize>,
    field: bool,
    closed: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Close,
    Other,
}

fn row(label: impl Into<String>) -> Row {
    Row {
        label: label.into(),
        ..Row::default()
    }
}

fn many(count: usize) -> Vec<Row> {
    (0..count).map(|at| row(format!("Entry {at}"))).collect()
}

fn item(row: &Row) -> Item<Message> {
    if row.heading {
        return Item::Heading(row.label.clone());
    }
    let entry = if row.inside.is_empty() {
        Entry::new(&*row.label, (!row.disabled).then_some(Message::Other))
    } else {
        Entry::submenu(&*row.label, row.inside.iter().map(item).collect())
    };
    entry.detail(row.detail).into()
}

fn view(app: &App) -> Element<'_, Message> {
    let items = (!app.closed).then(|| app.rows.iter().map(item).collect());
    let control: Element<'_, Message> = if app.field {
        let field = input::field("Size", "12").on_input(|_| Message::Other);
        field.menu(&english()).into()
    } else {
        space().width(60).height(20).into()
    };
    let menu = Menu::new(control, "Menu", items, Message::Close).lit(app.way.iter().copied());
    Window::new(column![menu, space().height(300)]).into()
}

fn rig(rows: Vec<Row>, way: &[usize], field: bool) -> Rig<App, Message> {
    load_icons();
    let app = App {
        rows,
        way: way.to_vec(),
        field,
        closed: false,
    };
    let update = |app: &mut App, message| {
        app.closed |= matches!(message, Message::Close);
        Task::none()
    };
    let mut rig = Rig::new(app, view, update, (500.0, 260.0));
    rig.frame();
    rig
}

fn go(rig: &mut Rig<App, Message>, way: &[usize]) {
    rig.app.way = way.to_vec();
    rig.frame();
}

fn menus(rig: &mut Rig<App, Message>) -> usize {
    of_role(rig, Role::Menu).len()
}

/// Whether all of an entry of the first menu shows.
fn shows(rig: &mut Rig<App, Message>, label: &str) -> bool {
    let menu = of_role(rig, Role::Menu)[0].bounds;
    node(rig, label).bounds.is_within(&menu)
}

fn with_submenu() -> Vec<Row> {
    let heading = Row {
        heading: true,
        ..row("To")
    };
    let disabled = Row {
        disabled: true,
        ..row("Sideways")
    };
    let inside = vec![heading, row("Up"), disabled];
    vec![
        row("Copy"),
        Row {
            inside,
            ..row("Move")
        },
    ]
}

/// The dots of the entry that opens the submenu.
fn face(rig: &mut Rig<App, Message>) -> Vec<[u8; 4]> {
    let place = node(rig, "Move").bounds;
    let (size, dots) = rig.picture(&Theme::Light, 1.0);
    let dots = dots.as_chunks::<4>().0;
    let lines = place.y as usize..(place.y + place.height) as usize;
    let of = |y: usize| {
        let line = y * size.width as usize;
        // What the submenu does not cover.
        &dots[line + place.x as usize..line + (place.x + place.width) as usize - 8]
    };
    lines.flat_map(of).copied().collect()
}

#[test]
fn a_submenu_stays_open_where_nothing_in_it_can_be_chosen() {
    let mut rig = rig(with_submenu(), &[1, 1], false);
    assert_eq!((menus(&mut rig), &*focused(&mut rig)), (2, "Up"));
    let without_ring = face(&mut rig);
    for last in [0, 2, 7] {
        go(&mut rig, &[1, 1]);
        go(&mut rig, &[1, last]);
        assert_eq!(menus(&mut rig), 2, "{last}");
        assert_eq!(
            focused(&mut rig),
            "",
            "{last}: nothing, also not its parent"
        );
        assert!(face(&mut rig) == without_ring, "{last}: no ring there");
    }
    go(&mut rig, &[1]);
    assert_eq!((menus(&mut rig), &*focused(&mut rig)), (1, "Move"));
    assert!(face(&mut rig) != without_ring);
}

#[test]
fn a_submenu_opens_where_nothing_in_it_can_be_chosen() {
    for last in [0, 2] {
        let mut rig = rig(with_submenu(), &[], false);
        go(&mut rig, &[1, last]);
        assert_eq!((menus(&mut rig), &*focused(&mut rig)), (2, ""), "{last}");
        go(&mut rig, &[1, 1]);
        assert_eq!((menus(&mut rig), &*focused(&mut rig)), (2, "Up"));
    }
}

#[test]
fn a_way_through_an_entry_without_a_submenu_lights_nothing() {
    let mut rig = rig(with_submenu(), &[0, 1], false);
    assert_eq!((menus(&mut rig), &*focused(&mut rig)), (1, ""));
}

#[test]
fn a_menu_that_somebody_scrolled_stays_while_its_entries_change() {
    let mut rig = rig(many(60), &[2], false);
    let at = node(&mut rig, "Entry 2").bounds.center();
    rig.wheel(at, -5.0);
    let before = node(&mut rig, "Entry 9").bounds;
    let changes: [fn(&mut Vec<Row>); 5] = [
        |rows| rows[1].label = "Another".to_owned(),
        |rows| rows[1].detail = "3 of 9",
        |rows| rows[1].disabled = true,
        |rows| rows[2].disabled = true,
        |rows| rows[2].disabled = false,
    ];
    for (nth, change) in changes.into_iter().enumerate() {
        change(&mut rig.app.rows);
        rig.frame();
        assert_eq!(node(&mut rig, "Entry 9").bounds, before, "change {nth}");
    }
    assert!(!shows(&mut rig, "Entry 2"));
    assert_eq!(focused(&mut rig), "Entry 2");
    // Another one stands in its place.
    rig.app.rows[2].label = "New".to_owned();
    rig.frame();
    assert!(shows(&mut rig, "New"));
    rig.wheel(at, -5.0);
    assert!(!shows(&mut rig, "New"));
    rig.app.rows.push(row("One more"));
    rig.frame();
    assert!(shows(&mut rig, "New"), "there are more of them");
}

#[test]
fn an_entry_far_away_comes_into_sight_with_its_submenu() {
    let mut rows = many(60);
    rows[40].inside = vec![row("Inside")];
    let mut rig = rig(rows, &[0], false);
    go(&mut rig, &[40, 0]);
    assert_eq!(focused(&mut rig), "Inside");
    assert!(shows(&mut rig, "Entry 40"));
    let (entry, inside) = (node(&mut rig, "Entry 40"), node(&mut rig, "Inside"));
    assert!((entry.bounds.y - inside.bounds.y).abs() < 1.0, "beside it");
    // Back on the entry itself, also when somebody scrolled in between.
    let at = of_role(&mut rig, Role::Menu)[0].bounds.center();
    rig.wheel(at, 9.0);
    assert!(!shows(&mut rig, "Entry 40"));
    go(&mut rig, &[40]);
    assert!(shows(&mut rig, "Entry 40"));
}

#[test]
fn it_waits_while_the_menu_of_its_field_is_open() {
    let mut rig = rig(many(3), &[1], true);
    let field = node(&mut rig, "Size").bounds.center();
    rig.click(field);
    assert_eq!(focused(&mut rig), "Entry 1");
    rig.hold(field, Button::Right);
    rig.let_go(Button::Right);
    wait(&mut rig, 0);
    wait(&mut rig, PAUSE.as_millis() as u64);
    let labels = |rig: &mut Rig<App, Message>| {
        let entries = of_role(rig, Role::MenuItem).into_iter();
        entries.map(|node| node.info.label).collect::<Vec<_>>()
    };
    let shown = labels(&mut rig);
    assert!(shown.contains(&"Paste".to_owned()), "{shown:?}");
    assert!(!shown.contains(&"Entry 1".to_owned()), "{shown:?}");
    rig.named(Named::Escape);
    rig.frame();
    assert_eq!(labels(&mut rig), ["Entry 0", "Entry 1", "Entry 2"]);
    assert_eq!(focused(&mut rig), "Entry 1");
    assert!(!rig.app.closed);
}
