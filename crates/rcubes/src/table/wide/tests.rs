//! A table of eight columns, each 100 wide, in a room for about three.

use std::rc::Rc;
use std::time::{Duration, Instant};

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button, ScrollDelta};
use iced_core::touch::{self, Finger};
use iced_core::widget::operation::scrollable::{AbsoluteOffset, scroll_to};
use iced_core::{Event as Input, Point, Rectangle, Size, Theme, keyboard};
use iced_runtime::Task;
use iced_widget::text;
use rcubes_test::{Element, Rig};

use super::super::{CellChoice, CellEvent, CellTyping, Cells, Column, Edit, Event, Table, Width};
use super::{Across, Lane, Layout, Limits, Shell, Tree, Widget};
use crate::access::{self, Node, Role};
use crate::focus::Window;
use crate::input;
use crate::list::{self, Arrows, Chosen, Keys, Rename};
use crate::tree::Level;

const SIZE: (f32, f32) = (420.0, 240.0);
const NAMES: [&str; 8] = ["A", "B", "C", "D", "E", "F", "G", "H"];

struct App {
    id: &'static str,
    order: Vec<&'static str>,
    widths: Vec<f32>,
    /// So many stay. `None` is a table as ever.
    wide: Option<usize>,
    rows: usize,
    chosen: Chosen<usize>,
    choice: CellChoice<usize, &'static str>,
    cells: bool,
    edit: Option<(usize, &'static str)>,
    rename: Option<&'static str>,
    tree: bool,
    /// The cells of this column are buttons.
    buttons: Option<&'static str>,
    pressed: Vec<(usize, &'static str)>,
    heard: Vec<Event<&'static str>>,
    rows_heard: Vec<list::Event<usize>>,
    swipes: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Columns(Event<&'static str>),
    Rows(list::Event<usize>),
    Cell(CellEvent<usize, &'static str>),
    Typing(CellTyping<usize, &'static str>),
    Pressed(usize, &'static str),
    Nothing,
}

fn app(wide: Option<usize>) -> App {
    App {
        id: "one",
        order: NAMES.to_vec(),
        widths: vec![100.0; 8],
        wide,
        rows: 100_000,
        chosen: Chosen::default(),
        choice: CellChoice::default(),
        cells: false,
        edit: None,
        rename: None,
        tree: false,
        buttons: None,
        pressed: Vec::new(),
        heard: Vec::new(),
        rows_heard: Vec::new(),
        swipes: false,
    }
}

fn number(of: &str) -> usize {
    NAMES.iter().position(|name| *name == of).expect("a column")
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Rows(event) => {
            let keys = Keys::new(app.rows, |row| row);
            app.chosen.follow(&event, Arrows::Choose, &keys);
            app.rows_heard.push(event);
        }
        Message::Columns(event) => {
            match event.clone() {
                Event::Width(id, Some(width)) => app.widths[number(id)] = width,
                Event::Move { id, before } => {
                    app.order.retain(|one| *one != id);
                    let to = before.and_then(|id| app.order.iter().position(|one| *one == id));
                    app.order.insert(to.unwrap_or(app.order.len()), id);
                }
                _ => {}
            }
            app.heard.push(event);
        }
        Message::Cell(event) => {
            app.choice.follow(&event);
            if let CellEvent::Edit { row, column, .. } = event {
                app.edit = Some((row, column));
            }
        }
        Message::Typing(typing) => match typing {
            CellTyping::Take { next: (row, of) } => {
                app.choice = CellChoice::one(row, of);
                app.edit = None;
            }
            CellTyping::Left | CellTyping::Drop => app.edit = None,
            _ => {}
        },
        Message::Pressed(row, of) => app.pressed.push((row, of)),
        Message::Nothing => {}
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let columns = app.order.iter();
    let columns = columns.map(|of| Column::new(*of, *of, Width::fixed(app.widths[number(of)])));
    let words = |row: usize, of: &&'static str| format!("{of}{row}");
    let cell = move |row: usize, of: &&'static str| -> Element<'_, Message> {
        if app.buttons == Some(*of) {
            input::button(words(row, of), Some(Message::Pressed(row, of))).into()
        } else {
            text(words(row, of)).into()
        }
    };
    let chosen = if app.cells {
        app.choice.rows()
    } else {
        &app.chosen
    };
    let keys = Keys::new(app.rows, |row| row);
    let name = |row| format!("Row {row}");
    let mut table = Table::new("Wide", keys, chosen, columns.collect(), name, cell)
        .on_event(Message::Rows)
        .on_columns(Message::Columns)
        .id(app.id);
    if let Some(stays) = app.wide {
        table = table.wide(stays);
    }
    if app.cells {
        let edit = app
            .edit
            .map(|(row, of)| Edit::new(row, of, "Cell", "text", Message::Typing));
        table = table.cells(Cells::new(&app.choice, words, Message::Cell).edit(edit));
    }
    if let Some(of) = app.rename {
        let rename = Rename::new(3, "New name", "old", |_| Message::Nothing);
        table = table.rename(of, Some(rename));
    }
    if app.tree {
        table = table.tree(|row| Level {
            depth: usize::from(row % 2 == 1),
            open: (row % 2 == 0).then_some(true),
        });
    }
    if app.swipes {
        table = table.swipes(|_, _| Some(list::Swipe::new(crate::icon::Icon::Delete, "Away")));
    }
    Window::new(table).into()
}

type Own = Rig<App, Message>;

fn rig(app: App) -> Own {
    Rig::new(app, view, update, SIZE)
}

fn nodes(rig: &mut Own, role: Role) -> Vec<Node> {
    let all = rig.result(access::tree()).expect("a tree").into_iter();
    all.filter(|node| node.info.role == role).collect()
}

/// Where a title stands, also when it is out of sight.
fn title(rig: &mut Own, of: &str) -> Rectangle {
    let mut all = nodes(rig, Role::Column).into_iter();
    let one = all.find(|node| node.info.label == of);
    one.expect("a title").bounds
}

/// The cells of the third row that can be seen, with their left edges.
fn third(rig: &mut Own) -> Vec<(String, f32)> {
    let texts = rig.texts().into_iter();
    let own = texts.filter(|(text, _)| NAMES.iter().any(|of| *text == format!("{of}2")));
    own.map(|(text, place)| (text, place.x)).collect()
}

fn third_names(rig: &mut Own) -> String {
    let own = third(rig).into_iter();
    own.map(|(text, _)| text.trim_end_matches('2').to_owned())
        .collect()
}

fn turn(rig: &mut Own, x: f32, y: f32) {
    rig.point(Point::new(200.0, 120.0));
    let delta = ScrollDelta::Lines { x, y };
    rig.send(Input::Mouse(mouse::Event::WheelScrolled { delta }));
}

fn shift(rig: &mut Own, held: Modifiers) {
    rig.send(Input::Keyboard(keyboard::Event::ModifiersChanged(held)));
}

/// How far the columns are moved, by where the last one stands.
fn moved(rig: &mut Own) -> f32 {
    let (first, last) = (title(rig, "B"), title(rig, "H"));
    let (a, all) = (title(rig, "A"), 6.0);
    let step = last.x - first.x;
    // Nothing else changes the way between two titles.
    a.x + a.width + (step / all - 100.0) - first.x
}

/// As far as the columns go.
fn to_end(rig: &mut Own) -> f32 {
    turn(rig, -99.0, 0.0);
    moved(rig)
}

fn focus_rows(rig: &mut Own) {
    let at = rig.find("A2");
    rig.click(at);
}

#[test]
fn without_the_setting_columns_give_way_and_a_table_leaves_columns_out_as_ever() {
    let mut rig = rig(app(None));
    assert!(title(&mut rig, "A").width < 100.0, "it gives way");
    rig.resize(Size::new(200.0, SIZE.1));
    let count = nodes(&mut rig, Role::Column).len();
    assert!(count < 8, "{count}");
    let sight = rig.texts();
    turn(&mut rig, -9.0, 0.0);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::empty());
    assert_eq!(rig.texts(), sight);
}

#[test]
fn all_columns_keep_their_width_and_the_wheel_brings_them_into_sight() {
    let mut rig = rig(app(Some(1)));
    for of in NAMES {
        assert_eq!(title(&mut rig, of).width, 100.0);
    }
    assert_eq!(third_names(&mut rig), "ABCD");
    let first = title(&mut rig, "A");
    let far = to_end(&mut rig);
    assert!(far > 400.0, "{far}");
    assert_eq!(title(&mut rig, "A"), first, "the first one stays");
    let last = title(&mut rig, "H");
    assert!(last.x + last.width <= SIZE.0, "{last:?}");
    assert!(third_names(&mut rig).ends_with('H'));
    assert!(third_names(&mut rig).starts_with('A'));
    // The cells stand below their titles.
    for (text, x) in third(&mut rig) {
        assert_eq!(x, title(&mut rig, text.trim_end_matches('2')).x, "{text}");
    }
    turn(&mut rig, 99.0, 0.0);
    assert_eq!(moved(&mut rig), 0.0);
}

#[test]
fn shift_turns_the_wheel_to_the_side_and_without_it_the_rows_scroll() {
    let mut rig = rig(app(Some(1)));
    turn(&mut rig, 0.0, -1.0);
    assert_eq!(moved(&mut rig), 0.0);
    assert!(third(&mut rig).is_empty(), "the rows went up");
    turn(&mut rig, 0.0, 1.0);
    let rows = third(&mut rig).len();
    shift(&mut rig, Modifiers::SHIFT);
    turn(
        &mut rig,
        if crate::MAC { -1.0 } else { 0.0 },
        if crate::MAC { 0.0 } else { -1.0 },
    );
    assert!(moved(&mut rig) > 0.0);
    assert!(rows > 0 && !third(&mut rig).is_empty(), "the rows stay");
    // With Ctrl it is for the program, such as for the size of the text.
    let before = moved(&mut rig);
    shift(&mut rig, Modifiers::COMMAND);
    turn(&mut rig, -1.0, 0.0);
    assert_eq!(moved(&mut rig), before);
}

#[test]
fn small_steps_of_a_touchpad_add_up() {
    let mut rig = rig(app(Some(1)));
    rig.point(Point::new(200.0, 120.0));
    for _ in 0..10 {
        let delta = ScrollDelta::Pixels { x: -0.4, y: 0.0 };
        rig.send(Input::Mouse(mouse::Event::WheelScrolled { delta }));
    }
    assert_eq!(moved(&mut rig), 4.0);
}

#[test]
fn the_bar_below_the_rows_is_dragged_and_its_track_goes_on() {
    let mut rig = rig(app(Some(1)));
    let begin = title(&mut rig, "B").x;
    let y = SIZE.1 - 5.0;
    rig.hold(Point::new(begin + 10.0, y), Button::Left);
    rig.point(Point::new(begin + 60.0, y));
    let some = moved(&mut rig);
    assert!(some > 60.0, "{some}");
    rig.point(Point::new(SIZE.0 + 300.0, y));
    let all = moved(&mut rig);
    rig.let_go(Button::Left);
    rig.point(Point::new(begin + 10.0, y));
    assert_eq!(moved(&mut rig), all, "it is let go");
    assert_eq!(to_end(&mut rig), all);
    // Before the thumb it goes back by what is in sight.
    rig.click(Point::new(begin + 10.0, y));
    let back = moved(&mut rig);
    assert!(back < all && back > 0.0, "{back}");
    assert!(rig.app.rows_heard.is_empty(), "no row is behind it");
}

fn finger(rig: &mut Own, id: u64, points: &[(f32, f32)]) {
    let id = Finger(id);
    let at = |(x, y): (f32, f32)| Point::new(x, y);
    let position = at(points[0]);
    rig.send(Input::Touch(touch::Event::FingerPressed { id, position }));
    for point in &points[1..] {
        let position = at(*point);
        rig.send(Input::Touch(touch::Event::FingerMoved { id, position }));
    }
    let position = at(points[points.len() - 1]);
    rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
}

#[test]
fn a_finger_moves_the_columns_or_the_rows_but_never_both() {
    let mut app = app(Some(1));
    app.swipes = true;
    let mut rig = rig(app);
    finger(
        &mut rig,
        1,
        &[(300.0, 120.0), (270.0, 118.0), (200.0, 60.0)],
    );
    assert_eq!(moved(&mut rig), 100.0);
    assert!(!third(&mut rig).is_empty(), "the rows stay");
    finger(
        &mut rig,
        1,
        &[(300.0, 180.0), (298.0, 150.0), (100.0, 40.0)],
    );
    assert_eq!(moved(&mut rig), 100.0);
    assert!(third(&mut rig).is_empty(), "the rows went up");
    assert!(rig.app.rows_heard.is_empty(), "no swipe and no click");
    // The bar, by the finger that has it.
    let begin = title(&mut rig, "A");
    let y = SIZE.1 - 5.0;
    finger(&mut rig, 1, &[(begin.x + begin.width + 80.0, y), (0.0, y)]);
    assert_eq!(moved(&mut rig), 0.0);
}

#[test]
fn left_and_right_move_the_columns_and_ctrl_as_far_as_they_go() {
    let mut rig = rig(app(Some(1)));
    focus_rows(&mut rig);
    let heard = rig.app.rows_heard.len();
    rig.named(Named::ArrowRight);
    let step = moved(&mut rig);
    assert!(step > 0.0);
    rig.named(Named::ArrowRight);
    assert_eq!(moved(&mut rig), 2.0 * step);
    rig.named(Named::ArrowLeft);
    assert_eq!(moved(&mut rig), step);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::COMMAND);
    let far = moved(&mut rig);
    assert_eq!(to_end(&mut rig), far);
    rig.press(Key::Named(Named::ArrowLeft), Modifiers::COMMAND);
    assert_eq!(moved(&mut rig), 0.0);
    assert_eq!(rig.app.rows_heard.len(), heard, "no row hears of it");
}

#[test]
fn in_a_tree_shift_goes_with_the_arrows_and_the_first_column_always_stays() {
    let mut own = app(Some(0));
    own.tree = true;
    let mut rig = rig(own);
    let first = title(&mut rig, "A");
    let at = rig.find("A2");
    rig.click(at);
    rig.named(Named::ArrowLeft);
    let last = rig.app.rows_heard.last().expect("something");
    assert!(
        matches!(
            last,
            list::Event::Turn {
                key: 2,
                open: false
            }
        ),
        "{last:?}"
    );
    assert_eq!(moved(&mut rig), 0.0);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::SHIFT);
    assert!(moved(&mut rig) > 0.0);
    assert_eq!(title(&mut rig, "A"), first);
    // Without a tree nothing has to stay.
    let mut rig = self::rig(app(Some(0)));
    turn(&mut rig, -1.0, 0.0);
    assert!(title(&mut rig, "A").x < first.x);
}

#[test]
fn a_press_finds_what_somebody_sees() {
    let mut own = app(Some(1));
    own.buttons = Some("C");
    let mut rig = rig(own);
    let button = rig.find("C2");
    // Now C lies behind A, and D or E where it was.
    turn(&mut rig, -2.0, 0.0);
    let by = moved(&mut rig);
    let hidden = Point::new(button.x - by, button.y);
    assert!(hidden.x < title(&mut rig, "A").x + 100.0, "{hidden:?}");
    rig.click(hidden);
    assert_eq!(rig.app.pressed, []);
    turn(&mut rig, 99.0, 0.0);
    rig.click(button);
    assert_eq!(rig.app.pressed, [(2, "C")]);
    // The titles, too.
    let behind = title(&mut rig, "A").center();
    turn(&mut rig, -2.0, 0.0);
    rig.click(behind);
    assert_eq!(rig.app.heard, [Event::Sort("A")]);
    let seen = rig.find("F");
    rig.click(seen);
    assert_eq!(rig.app.heard[1..], [Event::Sort("F")]);
}

#[test]
fn the_title_with_the_keyboard_comes_into_sight() {
    let mut rig = rig(app(Some(2)));
    rig.named(Named::Tab);
    rig.named(Named::End);
    let last = title(&mut rig, "H");
    assert!(last.x + last.width <= SIZE.0, "{last:?}");
    rig.named(Named::Home);
    for _ in 0..2 {
        rig.named(Named::ArrowRight);
    }
    let third = title(&mut rig, "C");
    let stays = title(&mut rig, "B");
    assert!(third.x >= stays.x + stays.width, "{third:?}");
    // Tab away and back, after somebody scrolled it out of sight.
    rig.named(Named::Tab);
    to_end(&mut rig);
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    rig.frame();
    let third = title(&mut rig, "C");
    assert!(third.x >= stays.x + stays.width, "{third:?}");
    // Its menu does not open behind the columns that stay.
    to_end(&mut rig);
    rig.named(Named::ContextMenu);
    let Some(Event::Menu { id: "C", at }) = rig.app.heard.last() else {
        panic!("{:?}", rig.app.heard);
    };
    assert!(at.x > stays.x + stays.width, "{at:?}");
}

fn drag(rig: &mut Own, from: Point, to: Point) {
    rig.hold(from, Button::Left);
    rig.point(Point::new(f32::midpoint(from.x, to.x), from.y));
    rig.point(to);
    rig.let_go(Button::Left);
}

#[test]
fn widths_are_dragged_where_the_borders_are_seen_and_need_no_room() {
    let mut rig = rig(app(Some(1)));
    turn(&mut rig, -1.0, 0.0);
    let seen = title(&mut rig, "D");
    let border = Point::new(seen.x + seen.width + 2.0, seen.center_y());
    drag(
        &mut rig,
        border,
        border + iced_core::Vector::new(-30.0, 0.0),
    );
    assert_eq!(rig.app.widths[3], 70.0);
    let others = rig.app.widths.iter().filter(|width| **width == 100.0);
    assert_eq!(others.count(), 7, "nobody gives way");
    // That of the last one, which only is in sight at the end.
    to_end(&mut rig);
    let last = title(&mut rig, "H");
    let border = Point::new(last.x + last.width + 2.0, last.center_y());
    drag(&mut rig, border, border - iced_core::Vector::new(20.0, 0.0));
    assert_eq!(rig.app.widths[7], 80.0);
}

#[test]
fn a_dragged_title_goes_where_it_is_seen_and_to_those_that_stay() {
    let mut rig = rig(app(Some(1)));
    turn(&mut rig, -2.0, 0.0);
    let (from, to) = (title(&mut rig, "E").center(), title(&mut rig, "D"));
    drag(&mut rig, from, Point::new(to.x + to.width * 0.4, from.y));
    let told = |id, before| Event::Move {
        id,
        before: Some(before),
    };
    assert_eq!(rig.app.heard, [told("E", "D")]);
    // Over the first one, which stays, whatever is hidden behind it.
    let (from, to) = (title(&mut rig, "D").center(), title(&mut rig, "A"));
    drag(&mut rig, from, Point::new(to.x + 10.0, from.y));
    assert_eq!(rig.app.heard[1..], [told("D", "A")]);
    let from = title(&mut rig, "E").center();
    drag(&mut rig, from, Point::new(to.x + 90.0, from.y));
    assert_eq!(rig.app.heard[2..], [told("E", "A")]);
}

#[test]
fn a_title_that_is_dragged_to_the_end_moves_the_others_along() {
    let mut rig = rig(app(Some(1)));
    let from = title(&mut rig, "B").center();
    rig.hold(from, Button::Left);
    rig.point(Point::new(300.0, from.y));
    rig.frame();
    assert_eq!(moved(&mut rig), 0.0);
    rig.point(Point::new(SIZE.0 - 20.0, from.y));
    for _ in 0..200 {
        rig.now += Duration::from_millis(16);
        rig.frame();
    }
    assert!(moved(&mut rig) > 400.0);
    let far = title(&mut rig, "H").x;
    rig.let_go(Button::Left);
    let end = Event::Move {
        id: "B",
        before: None,
    };
    assert_eq!(rig.app.heard, [end]);
    turn(&mut rig, -99.0, 0.0);
    let last = title(&mut rig, "B").x;
    assert_eq!(last, far, "it could go no farther");
}

#[test]
fn a_cell_that_the_keyboard_goes_to_comes_into_sight() {
    let mut own = app(Some(1));
    own.cells = true;
    let mut rig = rig(own);
    let at = rig.find("A2");
    rig.click(at);
    for (at, of) in NAMES.iter().enumerate().skip(1) {
        rig.named(Named::ArrowRight);
        assert_eq!(rig.app.choice, CellChoice::one(2, NAMES[at]));
        let (place, stays) = (title(&mut rig, of), title(&mut rig, "A"));
        assert!(place.x >= stays.x + stays.width, "{of} {place:?}");
        assert!(place.x + place.width <= SIZE.0, "{of} {place:?}");
    }
    let far = moved(&mut rig);
    // Somebody scrolls away, and it stays there until a key.
    turn(&mut rig, 99.0, 0.0);
    rig.frame();
    assert_eq!(moved(&mut rig), 0.0);
    rig.named(Named::ArrowRight);
    assert_eq!(
        moved(&mut rig),
        far,
        "also the last one, which it cannot leave"
    );
    rig.named(Named::Home);
    assert_eq!(moved(&mut rig), far, "the first one is there anyway");
    rig.named(Named::ArrowRight);
    assert_eq!(moved(&mut rig), 0.0);
}

#[test]
fn a_click_finds_the_cell_that_is_seen_and_it_is_told_where_it_is() {
    let mut own = app(Some(1));
    own.cells = true;
    let mut rig = rig(own);
    turn(&mut rig, -2.0, 0.0);
    let (seen, stays) = (rig.find("E2"), rig.find("A2"));
    rig.click(seen);
    assert_eq!(rig.app.choice, CellChoice::one(2, "E"));
    let cells = nodes(&mut rig, Role::GridCell);
    assert_eq!(cells.len(), 8, "all are told, also those out of sight");
    let own = cells.iter().find(|cell| cell.focused).expect("the cursor");
    assert_eq!(own.info.label, "E");
    assert_eq!(own.info.state.position, Some((5, 8)));
    let title = title(&mut rig, "E");
    assert!((own.bounds.center_x() - title.center_x()).abs() < 1.0);
    // With the button down to the first one, which lies above others. Not as a double click.
    crate::clock::pass(std::time::Duration::from_secs(1));
    rig.hold(seen, Button::Left);
    rig.point(stays);
    rig.let_go(Button::Left);
    let area = nodes(&mut rig, Role::GridCell).into_iter();
    let area = area.filter(|cell| cell.info.state.checked == Some(true));
    assert_eq!(area.count(), 5, "from A to E");
}

#[test]
fn the_field_of_an_edit_comes_into_sight_and_goes_along() {
    let mut own = app(Some(1));
    own.cells = true;
    let mut rig = rig(own);
    let at = rig.find("A2");
    rig.click(at);
    rig.app.choice = CellChoice::one(2, "G");
    rig.frame();
    rig.named(Named::F2);
    rig.frame();
    let field = |rig: &mut Own| {
        let fields = nodes(rig, Role::Field);
        assert_eq!(fields.len(), 1);
        fields[0].bounds
    };
    let (place, own) = (title(&mut rig, "G"), field(&mut rig));
    assert_eq!((own.x, own.width), (place.x, 100.0));
    assert!(own.x + own.width <= SIZE.0);
    turn(&mut rig, 1.0, 0.0);
    assert_eq!(field(&mut rig).x, title(&mut rig, "G").x, "with its column");
    // Tab leads to the next cell, which is brought into sight.
    rig.named(Named::Tab);
    assert_eq!(rig.app.choice, CellChoice::one(2, "H"));
    let last = title(&mut rig, "H");
    assert!(last.x + last.width <= SIZE.0, "{last:?}");
}

#[test]
fn a_new_name_is_typed_in_its_column() {
    let mut rig = rig(app(Some(1)));
    rig.app.rename = Some("F");
    rig.frame();
    rig.frame();
    let field = nodes(&mut rig, Role::Field);
    let title = title(&mut rig, "F");
    assert_eq!((field[0].bounds.x, field[0].bounds.width), (title.x, 100.0));
    assert!(title.x + title.width <= SIZE.0, "{title:?}");
}

#[test]
fn a_control_that_tab_leads_to_comes_into_sight() {
    let mut own = app(Some(1));
    own.buttons = Some("G");
    let mut rig = rig(own);
    focus_rows(&mut rig);
    rig.named(Named::Tab);
    rig.frame();
    let buttons = nodes(&mut rig, Role::Button);
    let own = buttons.iter().find(|node| node.focused).expect("focused");
    assert_eq!(own.info.label, "G2");
    assert!(own.bounds.x + own.bounds.width <= SIZE.0, "{own:?}");
    rig.named(Named::Enter);
    assert_eq!(rig.app.pressed, [(2, "G")]);
}

#[test]
fn an_operation_of_iced_scrolls_the_columns() {
    let mut rig = rig(app(Some(1)));
    let to = AbsoluteOffset {
        x: Some(150.0),
        y: None,
    };
    rig.operate(&mut scroll_to::<()>("one".into(), to));
    rig.frame();
    assert_eq!(moved(&mut rig), 150.0);
    assert!(!third(&mut rig).is_empty(), "and leaves the rows alone");
}

#[test]
fn with_room_for_all_nothing_scrolls_and_it_goes_on_where_it_was() {
    let mut rig = rig(app(Some(1)));
    turn(&mut rig, -1.0, 0.0);
    let before = moved(&mut rig);
    rig.resize(Size::new(1_200.0, SIZE.1));
    assert_eq!(moved(&mut rig), 0.0);
    turn(&mut rig, -9.0, 0.0);
    assert_eq!(moved(&mut rig), 0.0);
    let wide = nodes(&mut rig, Role::Column);
    rig.app.wide = None;
    rig.frame();
    let usual = nodes(&mut rig, Role::Column);
    let places = |nodes: Vec<Node>| {
        nodes
            .into_iter()
            .map(|node| node.bounds)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        places(wide),
        places(usual),
        "as a table without the setting"
    );
    let mut rig = self::rig(app(Some(1)));
    turn(&mut rig, -1.0, 0.0);
    rig.resize(Size::new(1_200.0, SIZE.1));
    rig.resize(Size::from(SIZE));
    assert_eq!(moved(&mut rig), before);
}

#[test]
fn where_the_columns_that_stay_leave_no_room_fewer_of_them_do() {
    let mut rig = rig(app(Some(5)));
    let first = title(&mut rig, "A");
    turn(&mut rig, -1.0, 0.0);
    let (b, c) = (title(&mut rig, "B"), title(&mut rig, "C"));
    assert_eq!(title(&mut rig, "A"), first);
    assert!(b.x > first.x + 100.0, "two stay");
    assert!(c.x < b.x + 100.0, "the third one goes");
    // As narrow as can be.
    for width in [200.0, 120.0, 60.0, 10.0, 0.0] {
        rig.resize(Size::new(width, SIZE.1));
        turn(&mut rig, -99.0, 0.0);
        rig.frame();
        assert_eq!(nodes(&mut rig, Role::Column).len(), 8);
    }
    let mut own = app(Some(3));
    own.tree = true;
    own.widths[0] = 400.0;
    let mut rig = self::rig(own);
    assert!(
        title(&mut rig, "A").width < 320.0,
        "others are to be seen beside it"
    );
}

#[test]
fn nothing_is_drawn_over_the_columns_that_stay() {
    let picture = |cell: Option<&'static str>, edited: bool, several: bool, turned: f32| {
        let mut own = app(Some(1));
        own.cells = cell.is_some();
        own.choice = CellChoice::one(2, cell.unwrap_or("A"));
        own.edit = cell.filter(|_| edited).map(|cell| (2, cell));
        let mut rig = rig(own);
        if several {
            // Only several cells have a ground of their own.
            let at = rig.find("B2");
            rig.click(at);
            rig.press(Key::Named(Named::ArrowDown), Modifiers::SHIFT);
            assert!(rig.app.choice != CellChoice::one(2, "B"));
        }
        turn(&mut rig, turned, 0.0);
        rig.point(Point::new(SIZE.0 - 1.0, 1.0));
        let edge = title(&mut rig, "A");
        let (size, dots) = rig.picture(&Theme::Light, 1.0);
        let (width, end) = (size.width as usize, (edge.x + edge.width) as usize);
        // Without the bar and the row that is cut off above it.
        let rows = dots.chunks(width * 4).take(200);
        rows.map(|row| row[..end * 4].to_vec()).collect::<Vec<_>>()
    };
    for (cell, edited, several) in [
        (None, false, false),
        (Some("A"), false, false),
        (Some("B"), false, false),
        (Some("B"), true, false),
        (Some("B"), false, true),
    ] {
        let still = picture(cell, edited, several, 0.0);
        // B is behind A, first a part of it and then all.
        for by in [-0.5, -1.5] {
            let turned = picture(cell, edited, several, by);
            assert!(
                still == turned,
                "{cell:?}, {edited}, {several}, {by}: something shines through"
            );
        }
    }
}

#[test]
fn another_table_begins_at_its_left_end_and_empty_ones_do_not_mind() {
    let mut rig = rig(app(Some(1)));
    to_end(&mut rig);
    rig.app.id = "two";
    rig.frame();
    assert_eq!(moved(&mut rig), 0.0);
    to_end(&mut rig);
    rig.app.rows = 0;
    rig.frame();
    turn(&mut rig, 99.0, 0.0);
    assert_eq!(moved(&mut rig), 0.0);
    rig.app.order.clear();
    rig.frame();
    turn(&mut rig, -9.0, 0.0);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::empty());
}

#[test]
fn a_dragged_title_moves_the_others_as_fast_on_every_screen() {
    // A second and a half, with 50 pictures in a second and with 200.
    let after = |count: u32, pause: u64| {
        let mut rig = rig(app(Some(1)));
        let from = title(&mut rig, "B").center();
        rig.hold(from, Button::Left);
        rig.point(Point::new(SIZE.0 - 20.0, from.y));
        rig.frame();
        for _ in 0..count {
            rig.now += Duration::from_millis(pause);
            rig.frame();
        }
        moved(&mut rig)
    };
    let (slow, fast) = (after(50, 20), after(200, 5));
    assert!((slow - fast).abs() < 10.0, "{slow} {fast}");
    assert!((300.0..420.0).contains(&slow), "{slow}");
}

/// The place of the field of an edit.
fn field(rig: &mut Own) -> Rectangle {
    let fields = nodes(rig, Role::Field);
    assert_eq!(fields.len(), 1);
    fields[0].bounds
}

#[test]
fn an_edit_brings_its_cell_back_into_sight() {
    let away = || {
        let mut own = app(Some(1));
        own.cells = true;
        let mut rig = rig(own);
        focus_rows(&mut rig);
        rig.app.choice = CellChoice::one(2, "G");
        rig.frame();
        turn(&mut rig, 99.0, 0.0);
        rig.frame();
        assert_eq!(moved(&mut rig), 0.0);
        rig
    };
    let shown = |rig: &mut Own, what: &str| {
        rig.frame();
        assert_eq!(rig.app.edit, Some((2, "G")), "{what}");
        let (own, cell) = (field(rig), title(rig, "G"));
        assert_eq!((own.x, own.width), (cell.x, 100.0), "{what}");
        assert!(own.x + own.width <= SIZE.0, "{what}: {own:?}");
    };
    let mut rig = away();
    rig.named(Named::F2);
    shown(&mut rig, "F2");
    // While it goes on, somebody may look elsewhere, and its end moves nothing either.
    turn(&mut rig, 99.0, 0.0);
    rig.frame();
    assert_eq!(moved(&mut rig), 0.0);
    rig.app.edit = None;
    rig.frame();
    assert_eq!(moved(&mut rig), 0.0);
    let mut rig = away();
    rig.write("x");
    shown(&mut rig, "a letter");
}

#[test]
fn a_field_stays_in_sight_when_the_window_gets_narrower() {
    let mut own = app(Some(1));
    own.cells = true;
    let mut rig = rig(own);
    let at = rig.find("C2");
    rig.click(at);
    rig.named(Named::F2);
    rig.frame();
    rig.resize(Size::new(260.0, SIZE.1));
    rig.frame();
    let (own, cell, stays) = (field(&mut rig), title(&mut rig, "C"), title(&mut rig, "A"));
    assert_eq!((own.x, own.width), (cell.x, 100.0));
    assert!(own.x >= stays.x + stays.width, "{own:?}");
    assert!(own.x + own.width <= 260.0, "{own:?}");
}

#[test]
fn a_narrow_tree_leaves_the_others_only_what_they_need() {
    let mut own = app(Some(1));
    own.tree = true;
    own.order = vec!["A", "B"];
    (own.widths[0], own.widths[1]) = (390.0, 50.0);
    let mut narrow = rig(own);
    let (a, b) = (title(&mut narrow, "A"), title(&mut narrow, "B"));
    assert_eq!(b.width, 50.0);
    assert!(b.x + b.width > SIZE.0 - 40.0, "{a:?} {b:?}");
    turn(&mut narrow, -9.0, 0.0);
    assert_eq!(title(&mut narrow, "B"), b, "nothing is hidden");
    // Alone it has all the room.
    let mut own = app(Some(1));
    own.tree = true;
    own.order = vec!["A"];
    own.widths[0] = 500.0;
    let alone = title(&mut rig(own), "A");
    assert!(alone.width > SIZE.0 - 40.0, "{alone:?}");
}

fn framed(app: &App) -> Element<'_, Message> {
    let columns = app.order.iter();
    let columns = columns.map(|of| Column::new(*of, *of, Width::fixed(100.0)));
    let cell = |row: usize, of: &&'static str| text(format!("{of}{row}")).into();
    let keys = Keys::new(9, |row| row);
    let name = |row: usize| format!("Row {row}");
    let mut table = Table::new("T", keys, &app.chosen, columns.collect(), name, cell)
        .around((30.0, 60.0), |row, cells| {
            let behind = text(format!("behind{row}")).width(60);
            iced_widget::row![text("m").width(30), cells, behind].into()
        })
        .on_columns(Message::Columns)
        .on_event(Message::Rows);
    if let Some(stays) = app.wide {
        table = table.wide(stays);
    }
    Window::new(table).into()
}

#[test]
fn what_stands_behind_the_cells_follows_them_where_all_have_room() {
    let places = |wide, order: &[&'static str]| {
        let mut own = app(wide);
        own.order = order.to_vec();
        let mut rig = Rig::new(own, framed, update, SIZE);
        ["A2", "B2", "behind2"].map(|what| rig.find(what))
    };
    assert_eq!(places(Some(1), &["A", "B"]), places(None, &["A", "B"]));
    // Where they scroll it stands at the end.
    let end = places(Some(1), &NAMES)[2].x;
    assert!(end > SIZE.0 - 80.0 && end < SIZE.0, "{end}");
}

fn grouped(app: &App) -> Element<'_, Message> {
    let columns = app.order.iter();
    let columns = columns.map(|of| Column::new(*of, *of, Width::fixed(100.0)));
    let keys = Keys::new(app.rows, |row| row);
    let nothing = || -> Element<'_, Message> { iced_widget::space().into() };
    let name = |row: usize| format!("Row {row}");
    let cell = move |_: usize, _: &&'static str| nothing();
    let mut table = Table::new("T", keys, &app.chosen, columns.collect(), name, cell)
        .on_columns(Message::Columns)
        .on_event(Message::Rows)
        .empty(nothing)
        .wide(1);
    if app.rows > 0 {
        let group = |start| list::Group { start, len: 2 };
        let groups = vec![group(0), group(2)];
        table = table.groups(groups, move |_| nothing());
    }
    Window::new(table).into()
}

#[test]
fn the_line_beside_the_columns_that_stay_ends_at_headings_and_other_words() {
    // At which heights it is to be seen below the head.
    let line = |rows| {
        let mut own = app(Some(1));
        own.rows = rows;
        let mut rig = Rig::new(own, grouped, update, SIZE);
        let (a, b) = (title(&mut rig, "A"), title(&mut rig, "B"));
        let x = (a.x + a.width + (b.x - a.x - a.width) / 2.0).round() as usize;
        turn(&mut rig, -1.5, 0.0);
        assert!(moved(&mut rig) > 0.0);
        rig.point(Point::new(SIZE.0 - 1.0, 1.0));
        let (size, dots) = rig.picture(&Theme::Light, 1.0);
        let width = size.width as usize;
        let dot = |x: usize, y: usize| dots[(y * width + x) * 4..][..4].to_vec();
        let head = (a.y + a.height) as usize + 4;
        let seen = (head..200).filter(|y| dot(x, *y) != dot(x - 2, *y));
        seen.collect::<Vec<_>>()
    };
    assert_eq!(line(0), [0; 0], "an empty table");
    let line = line(4);
    let breaks = line.windows(2).filter(|pair| pair[1] - pair[0] > 10);
    assert_eq!(breaks.count(), 1, "at the second heading: {line:?}");
    assert!(line.len() > 80, "beside four rows: {line:?}");
}

#[test]
fn an_event_goes_through_the_cells_only_once() {
    // As many as nobody has, so that going from the first one to each of them would show.
    let time = |count: usize| {
        let cells = (0..count).map(|_| iced_widget::space().into());
        let cells: Vec<crate::Element<'_, (), ()>> = cells.collect();
        let places = (0..count).map(|at| (at as f32, 1.0)).collect();
        let mut lane = Lane {
            cells,
            widths: vec![1.0; count].into(),
            gap: 0.0,
            across: Rc::new(Across::new(places, 1, 0.0, 100.0)),
            before: 0.0,
        };
        let mut tree = Tree::empty();
        tree.children = lane.children();
        let limits = Limits::new(Size::ZERO, Size::new(100.0, 10.0));
        let node = lane.layout(&mut tree, &(), &limits);
        let event = Input::Mouse(mouse::Event::CursorLeft);
        let mut messages = Vec::new();
        let one = |_| {
            let from = Instant::now();
            lane.update(
                &mut tree,
                &event,
                Layout::new(&node),
                mouse::Cursor::Unavailable,
                &(),
                &mut iced_core::clipboard::Null,
                &mut Shell::new(&mut messages),
                &Rectangle::with_size(Size::new(100.0, 10.0)),
            );
            from.elapsed()
        };
        (0..7).map(one).min().expect("a time")
    };
    let (few, many) = (time(500), time(16_000));
    // 32 times as many. Each from the first one on would take about a thousand times as long.
    assert!(many < few * 150, "{few:?} {many:?}");
}
