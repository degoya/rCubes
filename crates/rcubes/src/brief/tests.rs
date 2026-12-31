use iced_core::keyboard::key::Named;
use iced_core::mouse::Button;
use iced_core::{Event as Input, Point, touch};
use iced_runtime::Task;
use iced_widget::text;
use rcubes_test::{Element, Rig};

use super::Brief;
use crate::focus::Window;
use crate::list::{Arrows, Chosen, Event, Keys, Room};
use crate::look;

struct App {
    len: usize,
    top: Option<usize>,
    chosen: Chosen<usize>,
    heard: Vec<Event<usize>>,
    rooms: Vec<Room>,
}

#[derive(Debug, Clone)]
enum Message {
    Row(Event<usize>),
    Top(usize),
    Room(Room),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Row(event) => {
            let keys = Keys::new(app.len, |row| row);
            app.chosen.follow(&event, Arrows::Choose, &keys);
            app.heard.push(event);
        }
        Message::Top(row) => app.top = Some(row),
        Message::Room(room) => app.rooms.push(room),
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let bar = look::Bar {
        width: 6.0,
        left: 0.0,
        right: 0.0,
        ends: 0.0,
        ..look::Bar::default()
    };
    let look = look::List::new(|_, _| look::RowStyle::default())
        .row(20.0, 0.0)
        .bar(bar, |_, _| look::thumb(iced_core::Color::BLACK, 0.0));
    let name = |row: usize| format!("Row {row}");
    let keys = Keys::new(app.len, |row| row);
    let row = |row: usize, width: f32| text(format!("Row {row}")).size(12).width(width).into();
    let mut brief = Brief::new("Files", keys, &app.chosen, name, row)
        .look(look)
        .on_room(Message::Room)
        .on_event(Message::Row);
    if let Some(top) = app.top {
        brief = brief.top(top, Message::Top);
    }
    Window::new(brief).into()
}

/// Three columns of 200 with a gap of 4 beside a bar of 6, and ten rows in each.
fn rig(len: usize, top: Option<usize>) -> Rig<App, Message> {
    let app = App {
        len,
        top,
        chosen: Chosen::default(),
        heard: Vec::new(),
        rooms: Vec::new(),
    };
    let mut rig = Rig::new(app, view, update, (614.0, 210.0));
    rig.frame();
    rig
}

/// Where a row stands: from the left, its width, and the middle of its height.
fn place(rig: &mut Rig<App, Message>, row: usize) -> Option<(f32, f32, f32)> {
    let wanted = format!("Row {row}");
    let texts = rig.texts();
    let place = texts.iter().find(|(words, _)| *words == wanted)?.1;
    Some((
        place.x.round(),
        place.width.round(),
        place.center_y().round(),
    ))
}

const MIDDLE: Point = Point::new(300.0, 50.0);

#[test]
fn rows_go_down_and_on_in_the_next_column() {
    let mut rig = rig(100, Some(0));
    assert_eq!(place(&mut rig, 0), Some((0.0, 200.0, 10.0)));
    assert_eq!(place(&mut rig, 9), Some((0.0, 200.0, 190.0)));
    assert_eq!(place(&mut rig, 10), Some((204.0, 200.0, 10.0)));
    assert_eq!(place(&mut rig, 29), Some((408.0, 200.0, 190.0)));
    let room = rig.app.rooms[0];
    assert_eq!(
        (room.rows, room.columns, room.step, room.page()),
        (10, 3, 10, 30)
    );
    assert_eq!((room.last_top(100), room.last_top(101)), (70, 80));
    assert_eq!(room.row_width.round(), 200.0);
    assert_eq!(room.top_to_show(35, 0, 100), 10);
}

#[test]
fn there_is_always_one_column() {
    let mut rig = rig(100, Some(0));
    rig.resize((150.0, 210.0));
    rig.frame();
    let last = rig.app.rooms.last().copied();
    assert_eq!(last.map(|room| (room.rows, room.columns)), Some((10, 1)));
    rig.resize((1006.0, 210.0));
    rig.frame();
    let last = rig.app.rooms.last().copied();
    assert_eq!(last.map(|room| room.columns), Some(5));
}

#[test]
fn it_goes_by_whole_columns() {
    for top in [Some(0), None] {
        let mut rig = rig(95, top);
        rig.wheel(MIDDLE, -1.0);
        assert_eq!(place(&mut rig, 10), Some((0.0, 200.0, 10.0)));
        rig.wheel(MIDDLE, -100.0);
        assert_eq!(place(&mut rig, 70), Some((0.0, 200.0, 10.0)));
        assert_eq!(place(&mut rig, 94), Some((408.0, 200.0, 90.0)));
        assert_eq!(rig.app.top, top.map(|_| 70));
        rig.click(Point::new(611.0, 2.0));
        assert_eq!(place(&mut rig, 40), Some((0.0, 200.0, 10.0)), "a page");
        rig.hold(Point::new(611.0, 110.0), Button::Left);
        rig.point(Point::new(611.0, -500.0));
        rig.let_go(Button::Left);
        assert_eq!(place(&mut rig, 0), Some((0.0, 200.0, 10.0)));
    }
}

#[test]
fn another_height_keeps_a_whole_column_first() {
    let mut rig = rig(100, Some(20));
    for height in [130.0, 90.0, 210.0] {
        rig.stretch((614.0, height));
        let room = rig.app.rooms.last().copied().expect("a room");
        let first = 20 / room.rows * room.rows;
        assert_eq!(place(&mut rig, first), Some((0.0, 200.0, 10.0)));
        assert_eq!(rig.app.top, Some(20), "it is still in the first column");
    }
}

#[test]
fn a_click_finds_its_row_and_the_gap_none() {
    let mut rig = rig(95, Some(70));
    rig.click(Point::new(300.0, 50.0));
    assert_eq!(rig.app.chosen.cursor(), Some(&82));
    rig.app.heard.clear();
    rig.click(Point::new(202.0, 50.0));
    rig.click(Point::new(500.0, 150.0));
    rig.click(Point::new(300.0, 205.0));
    assert!(rig.app.heard.is_empty(), "the gap, behind the last, below");
}

#[test]
fn keys_lead_in_all_directions() {
    let mut rig = rig(95, None);
    rig.click(Point::new(20.0, 90.0));
    let mut goes = |key| {
        rig.named(key);
        *rig.app.chosen.cursor().expect("a cursor")
    };
    assert_eq!(goes(Named::ArrowRight), 14);
    assert_eq!(goes(Named::ArrowDown), 15);
    assert_eq!(goes(Named::ArrowLeft), 5);
    assert_eq!(goes(Named::ArrowLeft), 5);
    assert_eq!(goes(Named::PageDown), 14);
    assert_eq!(goes(Named::PageUp), 5);
    assert_eq!(goes(Named::End), 94);
    assert_eq!(goes(Named::ArrowRight), 94);
    assert_eq!(goes(Named::Home), 0);
    for _ in 0..8 {
        rig.named(Named::ArrowRight);
    }
    assert!(
        place(&mut rig, 80).is_some_and(|(x, ..)| x == 408.0),
        "in sight"
    );
    rig.named(Named::ArrowDown);
    for _ in 0..8 {
        rig.named(Named::ArrowDown);
    }
    assert_eq!(rig.app.chosen.cursor(), Some(&89));
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.chosen.cursor(), Some(&94), "a shorter column");
}

#[test]
fn a_finger_drags_it_to_the_side() {
    let mut rig = rig(95, Some(0));
    let id = touch::Finger(1);
    let position = Point::new(500.0, 50.0);
    rig.point(position);
    rig.send(Input::Touch(touch::Event::FingerPressed { id, position }));
    for x in [400.0, 290.0] {
        let position = Point::new(x, 60.0);
        rig.point(position);
        rig.send(Input::Touch(touch::Event::FingerMoved { id, position }));
    }
    let position = Point::new(290.0, 60.0);
    rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(rig.app.top, Some(10));
}

#[test]
fn few_rows_and_none_are_fine() {
    let mut few = rig(3, Some(0));
    few.wheel(MIDDLE, -1.0);
    assert_eq!(
        (few.app.top, place(&mut few, 2)),
        (Some(0), Some((0.0, 200.0, 50.0)))
    );
    let mut none = rig(0, Some(0));
    none.wheel(MIDDLE, -1.0);
    none.click(MIDDLE);
    none.named(Named::ArrowDown);
    assert_eq!(none.app.top, Some(0));
}
