use std::cell::Cell;

use iced_core::keyboard::{Event as Pressed, Modifiers};
use iced_core::mouse::{Button, ScrollDelta};
use iced_core::{Event as Input, Point, mouse, touch};
use iced_runtime::Task;
use iced_widget::text;
use rcubes_test::{Element, Rig};

use super::super::{
    Arrows, Chosen, Event, Group, Heights, Keys, List, Naming, Rename, Room, count_tall,
};
use crate::focus::Window;
use crate::look;
use crate::table::{Column, Table, Width};
use crate::tiles::Tiles;

thread_local! {
    /// How many keys were asked for.
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Kind {
    #[default]
    List,
    Groups,
    Tall,
    Table,
    Tiles,
    /// It says no to every other place.
    Fixed,
    /// The older ways, without a top.
    Loose,
    /// Those with the small wishes.
    Tidy,
}

#[derive(Default)]
struct App {
    kind: Kind,
    len: usize,
    top: usize,
    tops: Vec<usize>,
    rooms: Vec<Room>,
    heard: Vec<Event<usize>>,
    chosen: Chosen<usize>,
    tall: Vec<u32>,
    groups: Vec<Group>,
    /// The row that gets another name, and what was told of its field.
    named: Option<usize>,
    naming: Vec<Naming>,
}

#[derive(Debug, Clone)]
enum Message {
    List(Event<usize>),
    Top(usize),
    Room(Room),
    Naming(Naming),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::List(event) => {
            let keys = Keys::new(app.len, |row| row);
            app.chosen.follow(&event, Arrows::Choose, &keys);
            app.heard.push(event);
        }
        Message::Top(row) => {
            app.tops.push(row);
            if app.kind != Kind::Fixed {
                app.top = row;
            }
        }
        Message::Room(room) => app.rooms.push(room),
        Message::Naming(naming) => app.naming.push(naming),
    }
    Task::none()
}

fn plain() -> look::List {
    let bar = look::Bar {
        width: 10.0,
        left: 0.0,
        right: 0.0,
        ends: 0.0,
        least: 10.0,
        ..look::Bar::default()
    };
    look::List::new(|_, _| look::RowStyle::default())
        .row(20.0, 0.0)
        .bar(bar, |_, _| look::thumb(iced_core::Color::BLACK, 0.0))
}

fn view(app: &App) -> Element<'_, Message> {
    let keys = Keys::new(app.len, |row| {
        ASKED.set(ASKED.get() + 1);
        row
    });
    let name = |row: usize| format!("Row {row}");
    let row = move |row: usize| text(format!("Row {row}")).size(12).into();
    let content: Element<'_, Message> = match app.kind {
        Kind::Table => {
            let rest = Width::Rest {
                least: 20.0,
                share: 1.0,
            };
            let columns = vec![Column::new(0, "Name", rest)];
            Table::new("Files", keys, &app.chosen, columns, name, move |at, _| {
                row(at)
            })
            .look(plain())
            .top(app.top, Message::Top)
            .on_room(Message::Room)
            .chosen_by(|row| row % 2 == 0)
            .keeps_choice()
            .tells_beside()
            .on_event(Message::List)
            .into()
        }
        Kind::Tiles => Tiles::new("Files", keys, &app.chosen, name, move |at, _| row(at))
            .look(plain())
            .shape(look::Tiles::new(40.0, 10.0))
            .top(app.top, Message::Top)
            .on_room(Message::Room)
            .on_event(Message::List)
            .into(),
        _ => {
            let look = if app.kind == Kind::Tidy {
                plain()
                    .only_whole_rows()
                    .pointer(mouse::Interaction::Pointer)
            } else {
                plain()
            };
            let mut list = List::new("Files", keys, &app.chosen, name, row)
                .look(look)
                .on_event(Message::List);
            if app.kind == Kind::Tidy {
                list = list.keeps_in_sight();
            } else if app.kind != Kind::Loose {
                list = list.top(app.top, Message::Top).on_room(Message::Room);
            }
            if app.kind == Kind::Groups {
                list = list.groups(&app.groups[..], |at| text(format!("Group {at}")).into());
            }
            if app.kind == Kind::Tall {
                list = list.heights(Heights::some_higher(20.0, 60.0, &app.tall));
            }
            let field = |row| Rename::new(row, "New name", "a", Message::Naming);
            list = list.rename(app.named.map(field));
            list.into()
        }
    };
    Window::new(content).into()
}

/// Ten rows and a half are in sight.
fn rig(kind: Kind, len: usize, top: usize) -> Rig<App, Message> {
    let app = App {
        kind,
        len,
        top,
        tall: count_tall((0..len).map(|row| row % 3 == 0)),
        groups: vec![
            Group { start: 0, len: 7 },
            Group {
                start: 7,
                len: len.saturating_sub(7),
            },
        ],
        ..App::default()
    };
    let mut rig = Rig::new(app, view, update, (200.0, 210.0));
    rig.frame();
    rig
}

fn height_of(rig: &mut Rig<App, Message>, row: usize) -> Option<f32> {
    let wanted = format!("Row {row}");
    let texts = rig.texts();
    let place = texts.iter().find(|(words, _)| *words == wanted)?.1;
    Some(place.center_y())
}

const MIDDLE: Point = Point::new(50.0, 50.0);

#[test]
fn it_stands_where_the_program_says_and_only_tells() {
    let mut rig = rig(Kind::List, 100, 5);
    assert_eq!(height_of(&mut rig, 5), Some(10.0));
    assert!(rig.app.tops.is_empty(), "that is where it was put");
    rig.wheel(MIDDLE, -1.0);
    assert_eq!(rig.app.tops, [8]);
    assert_eq!(height_of(&mut rig, 8), Some(10.0));
    assert!(height_of(&mut rig, 18).is_some(), "cut off below");
    rig.wheel(MIDDLE, 100.0);
    assert_eq!((rig.app.top, height_of(&mut rig, 0)), (0, Some(10.0)));
    rig.app.tops.clear();
    rig.wheel(MIDDLE, 1.0);
    assert!(rig.app.tops.is_empty(), "there is nothing above");
}

#[test]
fn the_last_row_is_whole_at_the_end() {
    let mut rig = rig(Kind::List, 100, 0);
    rig.wheel(MIDDLE, -1000.0);
    assert_eq!(rig.app.tops, [90]);
    assert_eq!(height_of(&mut rig, 99), Some(190.0));
    // More than there is becomes what there is.
    rig.app.top = 98;
    rig.carry_out(Vec::new());
    rig.frame();
    assert_eq!((rig.app.top, height_of(&mut rig, 99)), (90, Some(190.0)));
    rig.app.len = 4;
    rig.carry_out(Vec::new());
    rig.frame();
    assert_eq!(rig.app.top, 0);
}

#[test]
fn a_program_that_says_no_is_heard() {
    let mut rig = rig(Kind::Fixed, 100, 5);
    rig.wheel(MIDDLE, -1.0);
    assert_eq!(height_of(&mut rig, 5), Some(10.0));
    rig.wheel(MIDDLE, -1.0);
    assert_eq!(rig.app.tops, [8, 8], "each time it is asked");
    // Nor does it ask without end when there are too few rows.
    rig.app.tops.clear();
    rig.app.len = 3;
    rig.carry_out(Vec::new());
    for _ in 0..5 {
        rig.frame();
    }
    assert_eq!(rig.app.tops, [0]);
}

#[test]
fn several_notches_before_the_next_view_add_up() {
    for kind in [Kind::List, Kind::Tiles, Kind::Table] {
        let mut rig = rig(kind, 1000, 0);
        rig.point(MIDDLE);
        let notch = Input::Mouse(mouse::Event::WheelScrolled {
            delta: ScrollDelta::Lines { x: 0.0, y: -1.0 },
        });
        rig.together(&[notch.clone(), notch.clone(), notch]);
        let columns = if kind == Kind::Tiles { 4 } else { 1 };
        assert_eq!(rig.app.top, 9 * columns);
    }
}

#[test]
fn a_touchpad_adds_up_to_rows() {
    let mut rig = rig(Kind::List, 100, 0);
    rig.point(MIDDLE);
    for _ in 0..5 {
        rig.send(Input::Mouse(mouse::Event::WheelScrolled {
            delta: ScrollDelta::Pixels { x: 0.0, y: -9.0 },
        }));
    }
    assert_eq!(rig.app.tops, [1, 2]);
}

#[test]
fn the_wheel_with_ctrl_is_left_to_the_program() {
    let mut rig = rig(Kind::List, 100, 0);
    let held = Pressed::ModifiersChanged(Modifiers::COMMAND);
    rig.send(Input::Keyboard(held));
    rig.wheel(MIDDLE, -1.0);
    assert!(rig.app.tops.is_empty());
}

#[test]
fn the_bar_goes_by_rows() {
    let mut rig = rig(Kind::List, 100, 0);
    let bar = |y| Point::new(195.0, y);
    rig.hold(bar(2.0), Button::Left);
    rig.point(bar(60.0));
    let top = rig.app.top;
    assert!(top > 20 && height_of(&mut rig, top) == Some(10.0));
    // Also beside it.
    rig.point(Point::new(20.0, 900.0));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.top, 90);
    rig.click(bar(20.0));
    assert_eq!(rig.app.top, 80, "a page back");
}

#[test]
fn a_finger_goes_by_rows() {
    let mut rig = rig(Kind::List, 100, 0);
    let id = touch::Finger(1);
    let at = |y| Point::new(50.0, y);
    let position = at(150.0);
    rig.point(position);
    rig.send(Input::Touch(touch::Event::FingerPressed { id, position }));
    for y in [130.0, 95.0, 85.0] {
        let position = at(y);
        rig.point(position);
        rig.send(Input::Touch(touch::Event::FingerMoved { id, position }));
    }
    let position = at(85.0);
    rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(rig.app.top, 3);
    assert!(rig.app.heard.is_empty(), "that was no tap");
}

#[test]
fn it_does_not_go_after_the_cursor() {
    let mut rig = rig(Kind::List, 100, 0);
    rig.app.chosen = Chosen::one(50);
    rig.carry_out(Vec::new());
    rig.frame();
    assert!(rig.app.tops.is_empty() && height_of(&mut rig, 0) == Some(10.0));
}

#[test]
fn headings_and_high_rows_are_no_end() {
    for kind in [Kind::Groups, Kind::Tall] {
        for by in [
            ScrollDelta::Lines { x: 0.0, y: -0.4 },
            ScrollDelta::Pixels { x: 0.0, y: -20.0 },
        ] {
            let mut rig = rig(kind, 40, 0);
            rig.point(MIDDLE);
            let back = match by {
                ScrollDelta::Lines { .. } => ScrollDelta::Lines { x: 0.0, y: 0.4 },
                ScrollDelta::Pixels { .. } => ScrollDelta::Pixels { x: 0.0, y: 20.0 },
            };
            for _ in 0..200 {
                rig.send(Input::Mouse(mouse::Event::WheelScrolled { delta: by }));
            }
            let end = rig.app.top;
            assert!(height_of(&mut rig, 39).is_some_and(|y| y < 210.0), "{end}");
            let is_rising = |tops: &[usize]| tops.is_sorted_by(|one, two| one < two);
            assert!(is_rising(&rig.app.tops));
            for _ in 0..200 {
                rig.send(Input::Mouse(mouse::Event::WheelScrolled { delta: back }));
            }
            assert_eq!(rig.app.top, 0);
        }
    }
}

#[test]
fn it_says_how_much_there_is_room_for() {
    let mut list = rig(Kind::List, 100, 0);
    let room = list.app.rooms[0];
    assert_eq!((room.rows, room.columns, room.step), (10, 1, 1));
    assert_eq!((room.width, room.height), (190.0, 210.0));
    assert_eq!((room.row_width, room.row_height), (190.0, 20.0));
    list.frame();
    assert_eq!(list.app.rooms.len(), 1);
    list.resize((200.0, 100.0));
    list.frame();
    assert_eq!(list.app.rooms.last().map(|room| room.rows), Some(5));

    let tiles = rig(Kind::Tiles, 100, 0);
    let room = tiles.app.rooms[0];
    assert_eq!((room.rows, room.columns, room.page()), (3, 4, 12));
    assert_eq!(
        (room.last_top(100), room.last_top(99), room.last_top(5)),
        (88, 88, 0)
    );
}

#[test]
fn a_row_is_brought_into_sight_by_the_least() {
    let room = rig(Kind::List, 100, 0).app.rooms[0];
    assert_eq!(room.top_to_show(5, 0, 100), 0);
    assert_eq!(room.top_to_show(10, 0, 100), 1);
    assert_eq!(room.top_to_show(3, 20, 100), 3);
    assert_eq!(room.top_to_show(99, 0, 100), 90);
    assert_eq!(room.top_to_show(0, 5, 4), 0);
    let room = rig(Kind::Tiles, 100, 0).app.rooms[0];
    assert_eq!(room.top_to_show(13, 0, 100), 4);
    assert_eq!(room.top_to_show(1, 8, 100), 0);
}

#[test]
fn tiles_go_by_lines() {
    let first = height_of(&mut rig(Kind::Tiles, 100, 0), 0);
    let mut rig = rig(Kind::Tiles, 100, 6);
    assert!(first.is_some());
    assert_eq!(
        (rig.app.top, height_of(&mut rig, 4)),
        (6, first),
        "in its line"
    );
    rig.wheel(MIDDLE, -1.0);
    assert_eq!(rig.app.top, 16);
    rig.wheel(MIDDLE, -100.0);
    assert_eq!(rig.app.top, 88);
}

#[test]
fn a_million_rows_cost_what_is_in_sight() {
    let mut rig = rig(Kind::Table, 1_000_000, 500_000);
    rig.app.chosen = Chosen::one(999_999);
    rig.carry_out(Vec::new());
    rig.frame();
    ASKED.set(0);
    rig.wheel(MIDDLE, -1.0);
    rig.frame();
    rig.point(Point::new(60.0, 90.0));
    let click = Point::new(60.0, 90.0);
    rig.click(click);
    assert!(ASKED.get() < 1000, "{}", ASKED.get());
    assert_eq!(rig.app.top, 500_003);
    rig.wheel(MIDDLE, -1_000_000.0);
    assert!(rig.app.top > 999_980 && height_of(&mut rig, 999_999).is_some());
}

#[test]
fn a_right_click_leaves_the_choice_to_the_program() {
    let mut rig = rig(Kind::Table, 3, 0);
    let row = rig.find("Row 1");
    rig.hold(row, Button::Right);
    rig.let_go(Button::Right);
    assert_eq!(rig.app.heard, [Event::Menu { key: 1, at: row }]);
    let at = Point::new(50.0, 190.0);
    rig.hold(at, Button::Right);
    rig.let_go(Button::Right);
    rig.click(at);
    let beside = |right| Event::Beside { at, right };
    assert_eq!(rig.app.heard[1..], [beside(true), beside(false)]);
}

#[test]
fn without_a_top_nothing_of_it_is_told() {
    let mut rig = rig(Kind::Loose, 100, 0);
    rig.wheel(MIDDLE, -1.0);
    rig.click(Point::new(50.0, 50.0));
    assert!(rig.app.tops.is_empty() && rig.app.rooms.is_empty());
    assert_eq!(height_of(&mut rig, 3), Some(10.0));
}

#[test]
fn no_row_is_cut_off_on_wish() {
    let mut loose = rig(Kind::Loose, 100, 0);
    assert!(height_of(&mut loose, 10).is_some());
    let mut tidy = rig(Kind::Tidy, 100, 0);
    let below = Point::new(50.0, 205.0);
    tidy.click(below);
    assert!(tidy.app.heard.is_empty(), "nothing is there");
    tidy.wheel(MIDDLE, -1000.0);
    assert_eq!(height_of(&mut tidy, 99), Some(190.0));
    // To the eye, too: what is left below is one colour.
    let (size, dots) = tidy.picture(&iced_core::Theme::Light, 1.0);
    let row = |y: u32| {
        let from = (y * size.width * 4) as usize;
        &dots[from..from + 190 * 4]
    };
    let ground = &row(209)[..4];
    assert!((201..210).all(|y| row(y).chunks(4).all(|dot| dot == ground)));
}

#[test]
fn a_lower_list_keeps_its_cursor_in_sight_on_wish() {
    for (kind, stays) in [(Kind::Loose, false), (Kind::Tidy, true)] {
        let mut rig = rig(kind, 100, 0);
        rig.click(Point::new(50.0, 190.0));
        rig.resize((200.0, 110.0));
        rig.frame();
        let seen = height_of(&mut rig, 9);
        assert_eq!(seen == Some(90.0), stays, "{seen:?}");
        // One that was scrolled away does not come back.
        rig.wheel(MIDDLE, -10.0);
        rig.resize((200.0, 150.0));
        rig.frame();
        assert_eq!(height_of(&mut rig, 9), None);
    }
}

#[test]
fn the_pointer_is_a_hand_over_rows_on_wish() {
    for (kind, hand) in [(Kind::Loose, false), (Kind::Tidy, true)] {
        let mut rig = rig(kind, 3, 0);
        rig.point(MIDDLE);
        let is_hand = |rig: &Rig<App, Message>| rig.interaction() == mouse::Interaction::Pointer;
        assert_eq!(is_hand(&rig), hand);
        rig.point(Point::new(50.0, 150.0));
        assert!(!is_hand(&rig), "no row is there");
    }
}

#[test]
fn another_width_keeps_the_place() {
    let first = height_of(&mut rig(Kind::Tiles, 100, 0), 0);
    let mut rig = rig(Kind::Tiles, 1_000_000, 500_000);
    assert_eq!(height_of(&mut rig, 500_000), first);
    for width in 200..260_u16 {
        rig.stretch((f32::from(width), 210.0));
        assert!(rig.app.tops.is_empty(), "{width}: {:?}", rig.app.tops);
        assert!(height_of(&mut rig, 500_000).is_some_and(|y| y < 30.0));
    }
    // There and back nothing has moved.
    rig.stretch((200.0, 210.0));
    assert_eq!(height_of(&mut rig, 500_000), first);
}

/// Folded groups have headings and no row that could stand first.
#[test]
fn folded_groups_are_no_end_either() {
    let folded = |start| Group { start, len: 0 };
    let kinds = [
        (
            6,
            vec![
                vec![Group { start: 0, len: 5 }],
                vec![folded(5); 50],
                vec![Group { start: 5, len: 1 }],
            ],
        ),
        (
            100,
            vec![
                vec![Group { start: 0, len: 99 }],
                vec![folded(99); 20],
                vec![Group { start: 99, len: 1 }],
            ],
        ),
        (
            5,
            vec![vec![Group { start: 0, len: 5 }], vec![folded(5); 50]],
        ),
        (
            5,
            vec![vec![folded(0); 50], vec![Group { start: 0, len: 5 }]],
        ),
        (0, vec![vec![folded(0); 50]]),
    ];
    for (len, groups) in kinds {
        let groups = groups.concat();
        let count = groups.len();
        let mut rig = rig(Kind::Groups, len, 0);
        rig.app.groups = groups;
        rig.carry_out(Vec::new());
        rig.frame();
        let mut seen = std::collections::BTreeSet::new();
        let mut look = |rig: &mut Rig<App, Message>| {
            let texts = rig.texts();
            // No gap that is not filled.
            let low = texts.iter().map(|(_, place)| place.y + place.height);
            assert!(low.fold(0.0, f32::max) > 170.0, "{len} {count}");
            seen.extend(texts.into_iter().map(|(words, _)| words));
        };
        rig.point(MIDDLE);
        for by in [-20.0, 20.0] {
            for _ in 0..300 {
                look(&mut rig);
                rig.send(Input::Mouse(mouse::Event::WheelScrolled {
                    delta: ScrollDelta::Pixels { x: 0.0, y: by },
                }));
            }
        }
        assert_eq!(seen.len(), len + count, "each row and each heading");
        assert_eq!(rig.app.top, 0);
    }
}

#[test]
fn the_first_row_says_nothing_about_the_others() {
    let mut rig = rig(Kind::Tall, 40, 0);
    let room = rig.app.rooms[0];
    assert_eq!((room.rows, room.row_height), (10, 20.0), "it is a high one");
    rig.click(Point::new(195.0, 205.0));
    let top = rig.app.top;
    // What is seen after a page follows what was seen before.
    assert!(top > 0 && top <= 6, "{top}");
}

#[test]
fn a_field_for_a_name_is_brought_into_sight() {
    let mut rig = rig(Kind::List, 100, 0);
    for (before, row) in [50, 5].into_iter().enumerate() {
        rig.app.named = Some(row);
        rig.carry_out(Vec::new());
        rig.frame();
        let top = rig.app.top;
        assert!((top..top + 10).contains(&row), "{row} from {top}");
        assert_eq!(rig.app.naming.len(), before, "it is in sight");
        // Once told, and for the next field again.
        rig.wheel(MIDDLE, if row == 50 { -10.0 } else { -20.0 });
        rig.frame();
        assert!(rig.app.top > row);
        assert!(matches!(rig.app.naming[before..], [Naming::Gone]), "{row}");
        rig.app.named = None;
        rig.carry_out(Vec::new());
        rig.frame();
    }
}
