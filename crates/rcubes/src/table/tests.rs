use std::time::Duration;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::{Point, Rectangle, Theme};
use iced_runtime::Task;
use iced_widget::text;
use rcubes_test::{Element, Rig};

use super::{Column, Event, Table, Width};
use crate::access::{self, Node, Role};
use crate::focus::Window;
use crate::list::{Arrows, Chosen, Event as RowEvent, Keys, Place, Sight};
use crate::look;
use crate::theme::Density;

struct App {
    columns: Vec<(&'static str, f32)>,
    sorted: (&'static str, bool),
    chosen: Chosen<usize>,
    rows: usize,
    heard: Vec<Event<&'static str>>,
    moved: Vec<RowEvent<usize>>,
    /// The columns can not be changed now.
    fixed: bool,
    /// The program has the keys, and wants to hear more.
    more: bool,
    /// The order stays, and the width of one.
    stays: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Columns(Event<&'static str>),
    Rows(RowEvent<usize>),
}

fn usual(id: &str) -> f32 {
    if id == "Name" { 0.0 } else { 80.0 }
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Rows(event) => {
            let keys = Keys::new(app.rows, |row| row);
            app.chosen.follow(&event, Arrows::Choose, &keys);
            if matches!(event, RowEvent::Move { .. }) {
                app.moved.push(event);
            }
        }
        Message::Columns(event) => {
            match event.clone() {
                Event::Sort(id) => app.sorted = (id, app.sorted.0 != id || !app.sorted.1),
                Event::Width(id, width) => {
                    let mut columns = app.columns.iter_mut();
                    let one = columns.find(|one| one.0 == id).expect("a column");
                    one.1 = width.unwrap_or(usual(id));
                }
                Event::Move { id, before } => {
                    let from = app.columns.iter().position(|one| one.0 == id);
                    let one = app.columns.remove(from.expect("a column"));
                    let to = before.and_then(|id| app.columns.iter().position(|one| one.0 == id));
                    app.columns.insert(to.unwrap_or(app.columns.len()), one);
                }
                Event::Menu { .. } | Event::Held(_) | Event::Beside { .. } => {}
            }
            app.heard.push(event);
        }
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    Window::new(table(app)).into()
}

fn table(app: &App) -> Element<'_, Message> {
    let columns = app.columns.iter().map(|(id, width)| match *id {
        "Name" => Column::new(*id, *id, Width::REST),
        "Size" => Column::new(*id, *id, Width::fixed(*width)).right(),
        "Kind" if app.stays => Column::new(*id, *id, Width::fixed(*width))
            .fixed_width()
            .tip("It takes a plugin"),
        _ => Column::new(*id, *id, Width::fixed(*width)),
    });
    let name = |row| format!("File {row}");
    let cell = |row: usize, id: &&'static str| -> Element<'_, Message> {
        text(format!("{id} {row} and a text that is much too long")).into()
    };
    let keys = Keys::new(app.rows, |row| row);
    let table = Table::new("Files", keys, &app.chosen, columns.collect(), name, cell)
        .sorted(app.sorted.0, app.sorted.1)
        .on_event(Message::Rows)
        .sortable();
    let table = if app.more {
        let head = look::Head::usual(Density::default()).keyless();
        table.tells_more().head(head)
    } else {
        table
    };
    let table = if app.stays {
        table.fixed_order()
    } else {
        table
    };
    if app.fixed {
        table.into()
    } else {
        table.on_columns(Message::Columns).into()
    }
}

fn rig(size: (f32, f32)) -> Rig<App, Message> {
    let app = App {
        columns: vec![
            ("Name", 0.0),
            ("Kind", 80.0),
            ("Size", 80.0),
            ("Date", 80.0),
        ],
        sorted: ("Name", true),
        chosen: Chosen::default(),
        rows: 1_000,
        heard: Vec::new(),
        moved: Vec::new(),
        fixed: false,
        more: false,
        stays: false,
    };
    Rig::new(app, view, update, size)
}

const WIDE: (f32, f32) = (600.0, 300.0);

fn titles(rig: &mut Rig<App, Message>) -> Vec<Node> {
    let all = rig.result(access::tree()).expect("a tree").into_iter();
    all.filter(|node| node.info.role == Role::Column).collect()
}

fn names(rig: &mut Rig<App, Message>) -> Vec<String> {
    titles(rig)
        .into_iter()
        .map(|node| node.info.label)
        .collect()
}

fn place(rig: &mut Rig<App, Message>, name: &str) -> Rectangle {
    let mut all = titles(rig).into_iter();
    let one = all.find(|node| node.info.label == name);
    one.expect("a title").bounds
}

fn drag(rig: &mut Rig<App, Message>, from: Point, to: Point) {
    rig.hold(from, Button::Left);
    rig.point(Point::new(f32::midpoint(from.x, to.x), from.y));
    rig.point(to);
    rig.let_go(Button::Left);
}

#[test]
fn a_click_on_a_title_sorts_and_the_table_says_how() {
    let mut rig = rig(WIDE);
    let date = place(&mut rig, "Date").center();
    rig.click(date);
    rig.click(date);
    assert_eq!(rig.app.heard, [Event::Sort("Date"), Event::Sort("Date")]);
    let sorted = titles(&mut rig)
        .into_iter()
        .map(|node| node.info.state.ascending);
    assert_eq!(sorted.collect::<Vec<_>>(), [None, None, None, Some(false)]);
}

#[test]
fn a_border_follows_the_pointer_and_a_double_click_puts_it_back() {
    let mut rig = rig(WIDE);
    let kind = place(&mut rig, "Kind");
    let border = Point::new(kind.x - 4.0, kind.center_y());
    drag(&mut rig, border, border - iced_core::Vector::new(40.0, 0.0));
    let wide = place(&mut rig, "Kind");
    assert_eq!((wide.width, wide.x), (120.0, kind.x - 40.0));
    assert_eq!(rig.app.sorted, ("Name", true), "that is no click");
    let border = Point::new(wide.x - 4.0, wide.center_y());
    rig.click(border);
    crate::clock::pass(Duration::from_millis(301));
    rig.click(border);
    assert_eq!(place(&mut rig, "Kind"), wide, "too late for a double click");
    crate::clock::pass(Duration::from_millis(300));
    rig.click(border);
    assert_eq!(place(&mut rig, "Kind"), kind);
}

#[test]
fn a_width_that_is_let_go_and_a_click_beside_the_titles_are_told_on_wish() {
    for more in [false, true] {
        let mut rig = rig(WIDE);
        rig.app.more = more;
        rig.carry_out(Vec::new());
        let kind = place(&mut rig, "Kind");
        let border = Point::new(kind.x - 4.0, kind.center_y());
        rig.click(border);
        assert!(rig.app.heard.is_empty(), "nothing was dragged");
        crate::clock::pass(Duration::from_secs(1));
        drag(&mut rig, border, border - iced_core::Vector::new(40.0, 0.0));
        let last = rig.app.heard.last().cloned();
        assert_eq!(
            last == Some(Event::Held("Kind")),
            more,
            "{:?}",
            rig.app.heard
        );
        rig.app.heard.clear();
        let at = Point::new(599.0, kind.center_y());
        rig.hold(at, Button::Right);
        rig.let_go(Button::Right);
        let beside = Event::Beside { at };
        assert_eq!(rig.app.heard, if more { vec![beside] } else { vec![] });
        // Tab leads to the head only where it has keys.
        let mut rig = self::rig(WIDE);
        rig.app.more = more;
        rig.carry_out(Vec::new());
        rig.named(Named::Tab);
        let has_it = titles(&mut rig).into_iter().any(|node| node.focused);
        assert_eq!(has_it, !more);
    }
}

#[test]
fn columns_that_stay_are_not_moved_but_still_sort() {
    let mut rig = rig(WIDE);
    rig.app.stays = true;
    rig.carry_out(Vec::new());
    let (date, kind) = (place(&mut rig, "Date"), place(&mut rig, "Kind"));
    let far = Point::new(date.x + date.width - 2.0, date.center_y());
    drag(&mut rig, Point::new(date.x + 2.0, date.center_y()), far);
    assert_eq!(
        rig.app.heard,
        [Event::Sort("Date")],
        "let go on the same one"
    );
    rig.app.heard.clear();
    drag(&mut rig, date.center(), kind.center());
    // The width of Kind is fixed, that of Size is not.
    let grip = |place: Rectangle| Point::new(place.x - 4.0, place.center_y());
    rig.point(grip(kind));
    assert_ne!(rig.interaction(), mouse::Interaction::ResizingHorizontally);
    drag(
        &mut rig,
        grip(kind),
        Point::new(kind.x - 60.0, kind.center_y()),
    );
    rig.named(Named::Tab);
    for (key, held) in [
        (Named::ArrowRight, Modifiers::empty()),
        (Named::ArrowRight, Modifiers::SHIFT),
        (Named::Delete, Modifiers::empty()),
        (Named::ArrowRight, Modifiers::COMMAND),
    ] {
        rig.press(Key::Named(key), held);
    }
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
    let size = place(&mut rig, "Size");
    rig.point(grip(size));
    assert_eq!(rig.interaction(), mouse::Interaction::ResizingHorizontally);
}

#[test]
fn a_title_has_a_hint_of_its_own() {
    let mut rig = rig(WIDE);
    rig.app.stays = true;
    rig.carry_out(Vec::new());
    let nodes = titles(&mut rig);
    let kind = nodes.iter().find(|node| node.info.label == "Kind");
    let kind = kind.expect("a title");
    assert_eq!(kind.info.description.as_deref(), Some("It takes a plugin"));
    let at = Point::new(kind.bounds.x + 4.0, kind.bounds.center_y());
    rig.point(at);
    rig.frame();
    rig.now += Duration::from_secs(2);
    rig.frame();
    let nodes = rig.result(access::tree()).expect("a tree");
    let is_hint = |node: &Node| node.info.role == Role::Tooltip;
    let shown = nodes
        .iter()
        .any(|node| is_hint(node) && node.info.label == "It takes a plugin");
    assert!(shown);
}

#[test]
fn escape_takes_a_drag_back() {
    let mut rig = rig(WIDE);
    let kind = place(&mut rig, "Kind");
    rig.hold(Point::new(kind.x - 4.0, kind.center_y()), Button::Left);
    rig.point(Point::new(kind.x - 60.0, kind.center_y()));
    assert_ne!(place(&mut rig, "Kind"), kind);
    rig.named(Named::Escape);
    assert_eq!(place(&mut rig, "Kind"), kind);
}

#[test]
fn a_title_is_dragged_to_another_place() {
    let mut rig = rig(WIDE);
    let (date, kind) = (place(&mut rig, "Date"), place(&mut rig, "Kind"));
    drag(
        &mut rig,
        date.center(),
        Point::new(kind.x + 5.0, kind.center_y()),
    );
    assert_eq!(names(&mut rig), ["Name", "Date", "Kind", "Size"]);
    let name = place(&mut rig, "Name").center();
    drag(&mut rig, name, Point::new(599.0, name.y));
    assert_eq!(names(&mut rig), ["Date", "Kind", "Size", "Name"]);
    assert_eq!(rig.app.sorted, ("Name", true), "that sorts nothing");
}

#[test]
fn the_keyboard_does_all_that_the_mouse_does_with_the_columns() {
    let mut rig = rig(WIDE);
    let press = |rig: &mut Rig<App, Message>, key, modifiers| rig.press(Key::Named(key), modifiers);
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    let mut focused = titles(&mut rig).into_iter().filter(|node| node.focused);
    assert_eq!(focused.next().expect("one").info.label, "Kind");
    rig.named(Named::Enter);
    assert_eq!(rig.app.sorted, ("Kind", true));
    press(&mut rig, Named::ArrowRight, Modifiers::SHIFT);
    assert_eq!(place(&mut rig, "Kind").width, 88.0);
    rig.named(Named::Delete);
    assert_eq!(place(&mut rig, "Kind").width, 80.0);
    press(&mut rig, Named::ArrowRight, Modifiers::COMMAND);
    assert_eq!(names(&mut rig), ["Name", "Size", "Kind", "Date"]);
    press(&mut rig, Named::ArrowLeft, Modifiers::COMMAND);
    press(&mut rig, Named::ArrowLeft, Modifiers::COMMAND);
    assert_eq!(names(&mut rig), ["Kind", "Name", "Size", "Date"]);
    press(&mut rig, Named::F10, Modifiers::SHIFT);
    assert!(matches!(
        rig.app.heard.last(),
        Some(Event::Menu { id: "Kind", .. })
    ));
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.chosen, Chosen::one(0), "one Tab leads to the rows");
}

#[test]
fn head_and_cells_stand_below_each_other_in_every_width() {
    for width in [180.0, 260.0, 331.0, 420.5, 600.0] {
        let mut rig = rig((width, 300.0));
        let titles = titles(&mut rig);
        let cells = rig.texts();
        for title in &titles {
            let start = format!("{} 3 ", title.info.label);
            let cell = cells.iter().find(|(text, _)| text.starts_with(&start));
            let (_, cell) = cell.expect("a cell of this column");
            let edge = |place: &Rectangle| place.x.round();
            if title.info.label != "Size" {
                assert_eq!(edge(cell), edge(&title.bounds), "{start} in {width}");
            }
            assert!(cell.width <= title.bounds.width + 1.0, "{start} in {width}");
        }
        let last = titles.last().expect("a column").bounds;
        assert!(last.x + last.width <= width, "{width}");
    }
}

#[test]
fn where_it_is_narrow_the_sorted_column_stays() {
    let mut rig = rig((200.0, 300.0));
    rig.app.sorted = ("Date", true);
    let names = names(&mut rig);
    assert!(
        names.contains(&"Date".to_owned()) && !names.contains(&"Size".to_owned()),
        "{names:?}"
    );
}

#[test]
fn a_table_at_rest_draws_nothing() {
    let mut rig = rig(WIDE);
    rig.click(Point::new(50.0, 100.0));
    rig.frame();
    assert_eq!(rig.restless(), None);
}

/// `cargo test --release -p rcubes table::tests::measure -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn measure() {
    for rows in [100, 100_000, 1_000_000] {
        let mut rig = rig(WIDE);
        rig.app.rows = rows;
        rig.picture(&Theme::Light, 1.0);
        let start = std::time::Instant::now();
        for _ in 0..200 {
            rig.wheel(Point::new(50.0, 100.0), -1.0);
        }
        println!("{rows:>9} rows: {:?} a turn", start.elapsed() / 200);
    }
}

#[test]
fn a_program_arranges_rows_and_columns_as_it_did_before() {
    fn own(app: &App) -> Element<'_, Message> {
        let columns = vec![
            Column::new("Name", "Name", Width::REST),
            Column::new("Flag", "Flag", Width::fixed(20.0)).sign(crate::icon::Icon::Success, 14.0),
            Column::new("Date", "Date", Width::fixed(80.0)),
        ];
        let cell = |row: usize, id: &&'static str| text(format!("{id} {row}")).into();
        let keys = Keys::new(app.rows, |row| row);
        let name = |row| format!("File {row}");
        let table = Table::new("Files", keys, &app.chosen, columns, name, cell)
            .on_event(Message::Rows)
            .on_columns(Message::Columns)
            .around((30.0, 10.0), |row, cells| {
                iced_widget::row![text(format!("*{row}")).width(30), cells].into()
            })
            // Another order, and one column less than there are.
            .widths(|room| vec![("Flag", 20.0), ("Name", room - 20.0 - 8.0)]);
        Window::new(table).into()
    }
    let app = rig((300.0, 200.0)).app;
    let mut rig = Rig::new(app, own, update, (300.0, 200.0));
    assert_eq!(names(&mut rig), ["Flag", "Name"]);
    let title = place(&mut rig, "Name");
    let words = |rig: &mut Rig<App, Message>, words: &str| {
        let found = rig.texts().into_iter().find(|(text, _)| text == words);
        found.expect("it is in sight").1
    };
    assert_eq!(words(&mut rig, "Name 0").x, title.x, "below its title");
    assert_eq!(words(&mut rig, "*0").x + 30.0 + 28.0, title.x);
    // The sign says its title to the pointer.
    let flag = place(&mut rig, "Flag");
    rig.point(flag.center());
    rig.frame();
    rig.now += std::time::Duration::from_secs(2);
    rig.frame();
    let said = rig.texts().into_iter().filter(|(text, _)| text == "Flag");
    assert_eq!(said.count(), 1);
}

#[test]
fn wider_is_wider_and_escape_gives_back_what_was_also_where_it_is_narrow() {
    // All columns are there, and narrower than they would like to be.
    let mut rig = rig((330.0, 200.0));
    rig.app.columns[1].1 = 150.0;
    rig.frame();
    let kind = place(&mut rig, "Kind");
    assert!(kind.width < 150.0, "{kind:?}");
    let border = Point::new(kind.x - 4.0, kind.center_y());
    rig.hold(border, Button::Left);
    rig.named(Named::Escape);
    rig.let_go(Button::Left);
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
    // At the same place it would be a double click.
    let border = Point::new(border.x, border.y - 8.0);
    rig.hold(border, Button::Left);
    rig.point(Point::new(border.x - 20.0, border.y));
    assert_eq!(rig.app.columns[1].1, 170.0);
    rig.named(Named::Escape);
    assert_eq!(rig.app.columns[1].1, 150.0);
    rig.let_go(Button::Left);

    let mut rig = self::rig((330.0, 200.0));
    rig.app.columns[1].1 = 150.0;
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::SHIFT);
    assert_eq!(rig.app.columns[1].1, 158.0);
    assert!(place(&mut rig, "Kind").width > kind.width);
}

#[test]
fn the_head_gives_the_focus_away_and_outlives_its_columns() {
    fn below_a_button(app: &App) -> Element<'_, Message> {
        let button = crate::input::button("Before", Some(Message::Rows(RowEvent::All)));
        Window::new(iced_widget::column![button, table(app)]).into()
    }
    let app = rig(WIDE).app;
    let mut rig = Rig::new(app, below_a_button, update, WIDE);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert!(titles(&mut rig).iter().any(|node| node.focused));
    let button = rig.find("Before");
    rig.click(button);
    assert!(!titles(&mut rig).iter().any(|node| node.focused));

    let date = place(&mut rig, "Date").center();
    rig.hold(date, Button::Left);
    rig.point(Point::new(date.x - 100.0, date.y));
    rig.app.columns.clear();
    rig.frame();
    let _ = rig.picture(&Theme::Light, 1.0);
}

#[test]
fn a_second_finger_moves_no_border() {
    use iced_core::{Event as Input, touch};
    let mut rig = rig(WIDE);
    let kind = place(&mut rig, "Kind");
    let border = Point::new(kind.x - 4.0, kind.center_y());
    let (one, two) = (touch::Finger(1), touch::Finger(2));
    let mut send = |event| rig.send(Input::Touch(event));
    send(touch::Event::FingerPressed {
        id: one,
        position: border,
    });
    send(touch::Event::FingerMoved {
        id: two,
        position: Point::new(100.0, 150.0),
    });
    send(touch::Event::FingerLifted {
        id: two,
        position: Point::new(100.0, 150.0),
    });
    let position = Point::new(border.x - 20.0, border.y);
    send(touch::Event::FingerMoved { id: one, position });
    send(touch::Event::FingerLifted { id: one, position });
    let widths = rig.app.heard.iter().map(|event| match event {
        Event::Width(_, width) => *width,
        _ => None,
    });
    assert_eq!(widths.collect::<Vec<_>>(), [Some(100.0)]);
}

#[test]
fn rows_of_a_table_are_moved_like_those_of_a_list() {
    let mut rig = rig(WIDE);
    let height = Density::default().row();
    let at = |row: f32| Point::new(100.0, 1.0 + (1.0 + row) * height);
    drag(&mut rig, at(0.5), at(2.2));
    let (keys, place) = (vec![0], Place::Before(2));
    assert_eq!(rig.app.moved, [RowEvent::Move { keys, place }]);
}

#[test]
fn of_two_fingers_in_one_frame_the_one_on_the_border_counts() {
    use iced_core::{Event as Input, touch};
    let mut rig = rig(WIDE);
    let kind = place(&mut rig, "Kind");
    let border = Point::new(kind.x - 4.0, kind.center_y());
    let (one, two) = (touch::Finger(1), touch::Finger(2));
    rig.send(Input::Touch(touch::Event::FingerPressed {
        id: one,
        position: border,
    }));
    let position = Point::new(border.x - 20.0, border.y);
    let other = Point::new(border.x - 50.0, 150.0);
    rig.together(&[
        Input::Touch(touch::Event::FingerMoved { id: one, position }),
        Input::Touch(touch::Event::FingerMoved {
            id: two,
            position: other,
        }),
    ]);
    let widths = rig.app.heard.iter().map(|event| match event {
        Event::Width(_, width) => *width,
        _ => None,
    });
    assert_eq!(widths.collect::<Vec<_>>(), [Some(100.0)]);
}

#[test]
fn escape_undoes_a_drag_in_a_dialog_and_leaves_it_open() {
    // Nothing means that it is closed.
    fn inside(app: &(App, bool)) -> Element<'_, Option<Message>> {
        let inside = table(&app.0).map(Some);
        let inside = iced_widget::container(inside).width(480).height(200);
        let open = crate::layout::dialog("Files", inside).close("Close", None);
        Window::new(crate::layout::over("A page", [open])).into()
    }
    fn follow(app: &mut (App, bool), message: Option<Message>) -> Task<Option<Message>> {
        match message {
            Some(message) => _ = update(&mut app.0, message),
            None => app.1 = true,
        }
        Task::none()
    }
    fn place(rig: &mut Rig<(App, bool), Option<Message>>, name: &str) -> Rectangle {
        let nodes = rig.result(access::tree()).unwrap_or_default();
        let is = |node: &&Node| node.info.role == Role::Column && node.info.label == name;
        nodes.iter().find(is).expect("the title").bounds
    }
    let mut rig = Rig::new((rig(WIDE).app, false), inside, follow, (700.0, 500.0));
    crate::clock::pass(crate::focus::PAUSE);
    let kind = place(&mut rig, "Kind");
    rig.hold(Point::new(kind.x - 4.0, kind.center_y()), Button::Left);
    rig.point(Point::new(kind.x - 30.0, kind.center_y()));
    assert_ne!(place(&mut rig, "Kind"), kind);
    rig.named(Named::Escape);
    assert_eq!(place(&mut rig, "Kind"), kind);
    assert!(!rig.app.1);
    rig.let_go(Button::Left);
    rig.named(Named::Escape);
    assert!(rig.app.1, "nothing is held any more");
}

#[test]
fn the_pointer_does_not_move_a_border_that_a_finger_holds() {
    use iced_core::{Event as Input, touch};
    let mut rig = rig(WIDE);
    let kind = place(&mut rig, "Kind");
    let position = Point::new(kind.x - 4.0, kind.center_y());
    let id = touch::Finger(2);
    rig.send(Input::Touch(touch::Event::FingerPressed { id, position }));
    rig.point(position - iced_core::Vector::new(40.0, 0.0));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.heard, []);
    let position = position - iced_core::Vector::new(20.0, 0.0);
    rig.send(Input::Touch(touch::Event::FingerMoved { id, position }));
    assert_eq!(place(&mut rig, "Kind").width, 100.0);
}

#[test]
fn a_head_that_is_disabled_holds_nothing() {
    let mut rig = rig(WIDE);
    let kind = place(&mut rig, "Kind");
    rig.hold(Point::new(kind.x - 4.0, kind.center_y()), Button::Left);
    assert!(wants_escape(&mut rig));
    rig.app.fixed = true;
    rig.frame();
    assert!(!wants_escape(&mut rig), "a dialog could never be closed");
}

/// Whether a dialog would leave Escape to it.
fn wants_escape(rig: &mut Rig<App, Message>) -> bool {
    let mut wants = crate::focus::Wants::default();
    rig.operate(&mut wants);
    wants.escape
}

mod nested;

#[test]
fn it_tells_which_rows_are_in_sight() {
    struct Many {
        chosen: Chosen<usize>,
        sight: Vec<Sight>,
    }
    fn view(app: &Many) -> Element<'_, Sight> {
        let columns = vec![Column::new("Name", "Name", Width::REST)];
        let name = |row: usize| row.to_string();
        let cell = |row: usize, _: &&str| text(row.to_string()).into();
        let keys = Keys::new(1000, |row| row);
        let table = Table::new("Songs", keys, &app.chosen, columns, name, cell);
        table.heights(20.0).on_sight(|sight| sight).into()
    }
    let update = |app: &mut Many, sight| {
        app.sight.push(sight);
        Task::none()
    };
    let app = Many {
        chosen: Chosen::default(),
        sight: Vec::new(),
    };
    let mut rig = Rig::new(app, view, update, (200.0, 200.0));
    rig.frame();
    assert!(!rig.app.sight.is_empty());
    let before = rig.app.sight.len();
    rig.wheel(Point::new(50.0, 100.0), -30.0);
    rig.frame();
    assert!(rig.app.sight.len() > before);
}

#[test]
fn the_comma_of_the_keypad_leaves_a_column_as_wide_as_it_is() {
    let mut rig = rig(WIDE);
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::SHIFT);
    for event in crate::focus::keypad::num_lock(Named::Delete, ",") {
        rig.send(event);
    }
    assert_eq!(place(&mut rig, "Kind").width, 88.0);
}

#[test]
fn a_dragged_title_goes_along_with_the_pointer() {
    let mut rig = rig(WIDE);
    let date = place(&mut rig, "Date").center();
    drag_only(&mut rig, date, Point::new(200.0, date.y));
    assert_eq!(crate::carry::told(&mut rig).as_deref(), Some("Date"));
    rig.named(Named::Escape);
    rig.frame();
    assert_eq!(crate::carry::told(&mut rig), None);
}

fn drag_only(rig: &mut Rig<App, Message>, from: Point, to: Point) {
    rig.hold(from, Button::Left);
    rig.point(to);
}
