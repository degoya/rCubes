use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button, ScrollDelta};
use iced_core::{Color, Event as Input, Point, Rectangle, Size, Theme, touch};
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::change::{Magnets, Wish, attempt};
use super::plan::Sizes;
use super::*;
use crate::access::{self, Node, Role};
use crate::clock::pass;
use crate::focus::Window;
use crate::icon::Icon;
use crate::look::TimelineStyle;
use crate::theme::{Colors, Rgb, TEXT};

type Row = &'static str;

const LONG: Axis = Axis::new(100_000.0).closest(1000.0);

/// Ten points are a thousand.
fn plan() -> Plan {
    let view = View {
        from: 0.0,
        span: 100_000.0,
        top: 0.0,
    };
    let sizes = Sizes {
        strip: 14.0,
        row: (17.0, f32::INFINITY),
    };
    let shares = [1.9, 1.0, 1.0, 1.0, 1.3, 1.0, 1.0, 1.0, 1.0, 1.0];
    Plan::new(Size::new(1150.0, 300.0), view, &shares, 1.6, sizes)
}

#[test]
fn points_and_places_belong_together() {
    let plan = plan();
    for at in [0.0, 1234.0, 99_999.0] {
        assert!((plan.at(plan.x(at)) - at).abs() < 1.0);
    }
    let rows: Vec<_> = plan.rows().collect();
    assert_eq!(rows.len(), 10);
    assert!(
        rows.windows(2)
            .all(|two| two[0].y + two[0].height < two[1].y)
    );
    let (last, foot) = (rows[9], plan.foot());
    assert!(last.y + last.height < foot.y + 0.1);
    assert!((foot.y + foot.height - 300.0).abs() < 0.1);
    for (at, row) in rows.iter().enumerate() {
        assert_eq!(plan.row_at(row.center_y()), Some(at));
    }
    assert_eq!((plan.row_at(5.0), plan.row_at(299.0)), (None, None));
    // All of them have room, and with less height they scroll.
    assert_eq!((plan.beyond(), plan.bar()), (0.0, None));
}

#[test]
fn zooming_keeps_what_is_below_the_pointer() {
    let mut view = View::whole(&LONG);
    for by in [0.5, 0.5, 0.7, 1.3, 0.1] {
        let before = (30_000.0 - view.from) / view.span;
        view = view.zoomed(by, 30_000.0, &LONG);
        assert!(((30_000.0 - view.from) / view.span - before).abs() < 1e-6);
    }
    assert_eq!(view.zoomed(1e-9, 30_000.0, &LONG).span, LONG.closest);
    assert_eq!(view.zoomed(1e9, 30_000.0, &LONG), View::whole(&LONG));
    let end = view.shifted(1e9, &LONG);
    assert!((end.from + end.span - View::whole(&LONG).span).abs() < 1.0);
    assert_eq!(end.showing(0.0, &LONG).from, 0.0);
    let seen = end.showing(40_000.0, &LONG);
    assert!(seen.from < 40_000.0 && seen.from + seen.span > 40_000.0);
    // A slider leads to a closeness, and that is the one that is told.
    let close = view.zoomed(view.closer(0.4, &LONG), 0.0, &LONG);
    assert!((close.closeness(&LONG) - 0.4).abs() < 1e-9);
}

#[test]
fn a_view_that_makes_no_sense_shows_everything() {
    let empty = Axis::new(0.0);
    for (from, span) in [(f64::NAN, f64::NAN), (-5.0, 0.0), (1e12, f64::INFINITY)] {
        let view = View {
            from,
            span,
            top: f32::NAN,
        };
        for axis in [empty, LONG, Axis::new(f64::NAN).closest(0.0).step(0.0)] {
            let view = view.kept(&axis);
            assert!(view.from >= 0.0 && view.span > 0.0, "{view:?}");
            let plan = Plan::new(Size::new(300.0, 0.0), view, &[], 0.0, SIZES);
            assert!(plan.view.top == 0.0 && plan.x(1.0).is_finite());
        }
    }
}

const SIZES: Sizes = Sizes {
    strip: 0.0,
    row: (28.0, 44.0),
};

#[test]
fn the_marks_have_room_and_go_in_whole_steps() {
    let steps = |least: f64, step: f64| ruler::steps(&[], least, step);
    assert_eq!(steps(0.3, 1.0), (1.0, 1));
    assert_eq!(steps(1.0, 1.0), (1.0, 1));
    assert_eq!(steps(4.0, 1.0), (5.0, 5));
    assert_eq!(steps(7.0, 1.0), (10.0, 5));
    assert_eq!(steps(130.0, 1.0), (200.0, 4));
    assert_eq!(steps(0.03, 0.0), (0.05, 5));
    assert_eq!(ruler::steps(&TIMES, 760.0, 1.0), (1000.0, 5));
    assert_eq!(ruler::steps(&TIMES, 1e12, 1.0), (3_600_000.0, 4));
    let name = |at: f64, far: f64| format!("{at}/{far}");
    let marks = ruler::marks((3.0, 11.0), (5.0, 5), &name);
    assert_eq!(marks.len(), 9);
    let names: Vec<_> = marks.into_iter().filter_map(|mark| mark.name).collect();
    assert_eq!(names, ["5/5", "10/5"]);
}

#[test]
fn a_moment_is_written_as_people_do() {
    assert_eq!(clock(65_000.0, 0), "1:05");
    assert_eq!(clock(3_723_456.0, 2), "1:02:03.46");
    assert_eq!(clock(-5.0, 1), "0:00.0");
    assert_eq!(clock(59_999.0, 1), "1:00.0");
}

fn blocks() -> Vec<Block<'static, Row, u32>> {
    vec![
        Block::new(1, "a", 10_000.0, 14_000.0, "A"),
        Block::new(2, "b", 30_000.0, 40_000.0, "B"),
    ]
}

fn moved(to: f64, snaps: &[Snap], off: bool) -> (f64, Option<f64>) {
    let magnets = Magnets {
        snaps,
        own: vec![0.0, 100_000.0, 50_000.0],
        reach: plan().far(8.0),
        off,
    };
    let wish = Wish::Move(to - 11_000.0, None, false);
    let trial = attempt((&blocks(), &1), &HashSet::from([1]), wish, &magnets, &LONG);
    let (change, guide) = trial.unwrap();
    (change.blocks[0].from, guide)
}

#[test]
fn ends_snap_to_neighbours_and_to_now() {
    // The start snaps to the end of the other block, the end to its start and to now.
    assert_eq!(moved(41_500.0, &[], false), (40_000.0, Some(40_000.0)));
    assert_eq!(moved(26_600.0, &[], false), (26_000.0, Some(30_000.0)));
    assert_eq!(moved(47_300.0, &[], false), (46_000.0, Some(50_000.0)));
    assert_eq!(moved(41_500.0, &[], true), (40_500.0, None));
    assert_eq!(moved(61_500.4, &[], false), (60_500.0, None));
    assert_eq!(moved(-90_000.0, &[], false), (0.0, Some(0.0)));
    assert_eq!(moved(500_000.0, &[], false).0, 96_000.0);
}

#[test]
fn a_grid_pulls_only_where_it_has_room() {
    let grid = |far: f64| (0..200).map(move |i| f64::from(i) * far + 300.0);
    let weak = |at| Snap {
        at,
        pull: Pull::Weak,
    };
    let wide: Vec<_> = grid(2000.0).map(weak).collect();
    assert_eq!(moved(61_100.0, &wide, false), (60_300.0, Some(60_300.0)));
    let close: Vec<_> = grid(400.0).map(weak).collect();
    assert_eq!(moved(61_100.0, &close, false), (60_100.0, None));
    // Of two that are as far away a mark that somebody has set wins.
    let both = [
        weak(60_000.0),
        Snap {
            at: 60_400.0,
            pull: Pull::Strong,
        },
    ];
    assert_eq!(moved(61_200.0, &both, false).0, 60_400.0);
}

struct App {
    axis: Axis,
    view: View,
    blocks: Vec<Block<'static, Row, u32>>,
    chosen: Vec<u32>,
    now: f64,
    muted: [bool; 3],
    sent: Vec<Event<Row, u32>>,
    /// How many blocks were painted.
    painted: Rc<Cell<usize>>,
    refuses: bool,
    program: bool,
    silent: bool,
}

/// A thousand points are the axis, and one more is one more.
fn app() -> App {
    let axis = Axis::new(1000.0);
    App {
        axis,
        view: View {
            from: 0.0,
            span: 1000.0,
            top: 0.0,
        },
        blocks: vec![
            Block::new(1, "a", 100.0, 200.0, "First"),
            Block::new(2, "a", 300.0, 400.0, "Second"),
            Block::new(3, "b", 150.0, 350.0, "Third"),
        ],
        chosen: Vec::new(),
        now: 500.0,
        muted: [false; 3],
        sent: Vec::new(),
        painted: Rc::default(),
        refuses: false,
        program: false,
        silent: false,
    }
}

const ROWS: [Row; 3] = ["a", "b", "c"];

fn update(app: &mut App, event: Event<Row, u32>) -> Task<Event<Row, u32>> {
    match event.clone() {
        Event::View(view) => app.view = view,
        Event::Seek { at, .. } => app.now = at,
        Event::Choose(chosen) => app.chosen = chosen,
        Event::Switch { track, on, .. } => {
            let row = ROWS.iter().position(|row| *row == track).unwrap();
            app.muted[row] = on;
        }
        Event::Change(change) => {
            for placed in change.blocks {
                if placed.copy {
                    let key = app.blocks.len() as u32 + 1;
                    let Placed {
                        track, from, to, ..
                    } = placed;
                    app.blocks.push(Block::new(key, track, from, to, "Copy"));
                } else {
                    let mut blocks = app.blocks.iter_mut();
                    let block = blocks.find(|block| block.key == placed.block).unwrap();
                    (block.track, block.from, block.to) = (placed.track, placed.from, placed.to);
                }
            }
        }
        _ => {}
    }
    app.sent.push(event);
    Task::none()
}

fn view(app: &App) -> Element<'_, Event<Row, u32>> {
    let tracks = ROWS.into_iter().zip(app.muted);
    let tracks = tracks.map(|(row, muted)| {
        Track::new(row, format!("Track {row}"))
            .icon(Icon::Folder)
            .quiet(muted)
            .switches([Switch::letters("Mute", "M", muted)])
    });
    let painted = Rc::clone(&app.painted);
    let mut shown = timeline(
        "Plan",
        app.axis,
        app.view,
        tracks.collect(),
        app.blocks.clone(),
    )
    .chosen(app.chosen.clone())
    .now(app.now)
    .corner(Icon::Add, "Add")
    .paint((), move |part, _, _, _| {
        if matches!(part, Part::Block(..)) {
            painted.set(painted.get() + 1);
        }
    })
    .rule(|change| (!app.refuses).then_some(change));
    if !app.silent {
        shown = shown.on_event(|event| event);
    }
    if app.program {
        shown = shown.look(look::Timeline::new(TimelineStyle::of).focus(look::Focus::Program));
    }
    Window::new(shown).into()
}

type Tested = Rig<App, Event<Row, u32>>;

/// The names need 196 points.
const SIZE: (f32, f32) = (1196.0, 300.0);

fn rig(app: App) -> Tested {
    rcubes_test::load_font(crate::icon::FONT);
    let mut rig = Rig::new(app, view, update, SIZE);
    rig.frame();
    rig
}

fn plan_of(rig: &Tested) -> Plan {
    let size = Size::new(SIZE.0, SIZE.1);
    Plan::new(size, rig.app.view, &[1.0; 3], 0.0, SIZES)
}

/// A place of the axis on a track.
fn on(rig: &Tested, row: usize, at: f64) -> Point {
    let plan = plan_of(rig);
    Point::new(plan.x(at), plan.rows().nth(row).unwrap().center_y())
}

fn ends(rig: &Tested, key: u32) -> (Row, f64, f64) {
    let mut blocks = rig.app.blocks.iter();
    let block = blocks.find(|block| block.key == key).unwrap();
    (block.track, block.from, block.to)
}

fn held(rig: &mut Tested, modifiers: Modifiers) {
    rig.send(Input::Keyboard(keyboard::Event::ModifiersChanged(
        modifiers,
    )));
}

fn drag(rig: &mut Tested, from: Point, to: Point) {
    rig.hold(from, Button::Left);
    rig.point(to);
}

#[test]
fn a_block_is_chosen_and_moved_and_only_letting_go_counts() {
    let mut rig = rig(app());
    let (from, to) = (on(&rig, 0, 150.0), on(&rig, 2, 650.0));
    drag(&mut rig, from, to);
    assert_eq!(rig.app.chosen, [1]);
    // Nothing has changed yet, but it is seen where it would be.
    assert_eq!(ends(&rig, 1), ("a", 100.0, 200.0));
    assert!(matches!(rig.app.sent.last(), Some(Event::Try(Some(_)))));
    rig.let_go(Button::Left);
    assert_eq!(ends(&rig, 1), ("c", 600.0, 700.0));
    assert_eq!(
        rig.app
            .sent
            .iter()
            .filter(|e| matches!(e, Event::Change(_)))
            .count(),
        1
    );
    // Without a move nothing changes.
    let at = on(&rig, 2, 650.0);
    rig.click(at);
    assert_eq!(
        rig.app
            .sent
            .iter()
            .filter(|e| matches!(e, Event::Change(_)))
            .count(),
        1
    );
}

#[test]
fn escape_puts_back_what_is_held() {
    let mut rig = rig(app());
    let (from, to) = (on(&rig, 0, 150.0), on(&rig, 2, 650.0));
    drag(&mut rig, from, to);
    rig.named(Named::Escape);
    assert_eq!(rig.app.sent.last(), Some(&Event::Try(None)));
    rig.let_go(Button::Left);
    assert_eq!(ends(&rig, 1), ("a", 100.0, 200.0));
    // The mark for now goes back, too.
    let (from, to) = (Point::new(900.0, 10.0), Point::new(300.0, 10.0));
    drag(&mut rig, from, to);
    assert!((rig.app.now - 104.0).abs() < 1e-3);
    rig.named(Named::Escape);
    assert_eq!(rig.app.now, 500.0);
}

#[test]
fn the_program_says_what_is_allowed() {
    let mut rig = rig(App {
        refuses: true,
        ..app()
    });
    let (from, to) = (on(&rig, 0, 150.0), on(&rig, 2, 650.0));
    drag(&mut rig, from, to);
    rig.let_go(Button::Left);
    assert_eq!(ends(&rig, 1), ("a", 100.0, 200.0));
    assert_eq!(rig.app.sent, [Event::Choose(vec![1])]);
}

#[test]
fn an_end_is_pulled_and_a_magnet_holds_it() {
    let mut rig = rig(app());
    let (from, to) = (on(&rig, 0, 198.0), on(&rig, 0, 296.0));
    drag(&mut rig, from, to);
    rig.let_go(Button::Left);
    // 298 is near the beginning of the next one.
    assert_eq!(ends(&rig, 1), ("a", 100.0, 300.0));
    let (from, to) = (on(&rig, 0, 102.0), on(&rig, 0, 82.0));
    held(&mut rig, Modifiers::ALT);
    drag(&mut rig, from, to);
    rig.let_go(Button::Left);
    assert_eq!(ends(&rig, 1), ("a", 80.0, 300.0));
    // It never ends before it begins.
    let (from, to) = (on(&rig, 0, 298.0), on(&rig, 0, 10.0));
    drag(&mut rig, from, to);
    rig.let_go(Button::Left);
    assert_eq!(ends(&rig, 1), ("a", 80.0, 81.0));
}

#[test]
fn several_are_chosen_and_go_together() {
    let mut rig = rig(app());
    let (one, three) = (on(&rig, 0, 150.0), on(&rig, 1, 250.0));
    rig.click(one);
    held(&mut rig, Modifiers::COMMAND);
    rig.click(three);
    assert_eq!(rig.app.chosen, [1, 3]);
    held(&mut rig, Modifiers::empty());
    pass(Duration::from_secs(1));
    let to = three + iced_core::Vector::new(300.0, 0.0);
    drag(&mut rig, three, to);
    rig.let_go(Button::Left);
    assert_eq!(ends(&rig, 1), ("a", 400.0, 500.0));
    assert_eq!(ends(&rig, 3), ("b", 450.0, 650.0));
    assert_eq!(rig.app.chosen, [1, 3]);
    // A click on one of them means only this one, with Ctrl all but this one.
    rig.click(to);
    assert_eq!(rig.app.chosen, [3]);
    held(&mut rig, Modifiers::COMMAND);
    rig.click(to);
    assert!(rig.app.chosen.is_empty());
}

#[test]
fn a_frame_chooses_what_it_touches() {
    let mut rig = rig(app());
    let (from, to) = (on(&rig, 0, 250.0), on(&rig, 1, 340.0));
    drag(&mut rig, from, to);
    assert_eq!(rig.app.chosen, [2, 3]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.chosen, [2, 3]);
    let free = on(&rig, 2, 700.0);
    rig.click(free);
    assert!(rig.app.chosen.is_empty());
}

#[test]
fn a_copy_leaves_the_block_where_it_is() {
    let mut rig = rig(app());
    let (from, to) = (on(&rig, 0, 150.0), on(&rig, 2, 750.0));
    rig.hold(from, Button::Left);
    held(&mut rig, Modifiers::COMMAND);
    rig.point(to);
    rig.let_go(Button::Left);
    assert_eq!(ends(&rig, 1), ("a", 100.0, 200.0));
    assert_eq!(ends(&rig, 4), ("c", 700.0, 800.0));
}

#[test]
fn a_double_click_opens_what_is_there() {
    let mut rig = rig(app());
    for (at, spot) in [
        (on(&rig, 0, 150.0), Spot::Block(1)),
        (on(&rig, 2, 600.0), Spot::Free("c")),
        (Point::new(60.0, on(&rig, 1, 0.0).y), Spot::Track("b")),
    ] {
        rig.click(at);
        rig.click(at);
        let opened = rig.app.sent.iter().rev().find_map(|event| match event {
            Event::Open { spot, .. } => Some(spot.clone()),
            _ => None,
        });
        assert_eq!(opened, Some(spot));
    }
}

#[test]
fn a_switch_goes_over_all_tracks_on_the_way() {
    let mut rig = rig(app());
    let x = 196.0 - 12.0;
    let place = |row| Point::new(x, on(&rig, row, 0.0).y);
    let (first, last) = (place(0), place(2));
    drag(&mut rig, first, last);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.muted, [true; 3]);
    let first = Point::new(first.x, first.y);
    rig.click(first);
    assert_eq!(rig.app.muted, [false, true, true]);
}

#[test]
fn the_wheel_goes_along_and_zooms_where_the_pointer_is() {
    let mut rig = rig(app());
    let at = on(&rig, 0, 250.0);
    held(&mut rig, Modifiers::COMMAND);
    rig.wheel(at, 3.0);
    assert!((plan_of(&rig).at(at.x) - 250.0).abs() < 0.01);
    assert!(rig.app.view.span < 600.0);
    held(&mut rig, Modifiers::empty());
    let before = rig.app.view.from;
    rig.wheel(at, -1.0);
    assert!(rig.app.view.from > before);
    let sideways = ScrollDelta::Pixels { x: 60.0, y: 0.0 };
    rig.send(Input::Mouse(mouse::Event::WheelScrolled {
        delta: sideways,
    }));
    assert!((rig.app.view.from - before).abs() < 0.01);
}

#[test]
fn at_the_edge_the_timeline_moves_along() {
    let mut rig = rig(App {
        view: View {
            from: 0.0,
            span: 500.0,
            top: 0.0,
        },
        ..app()
    });
    let (from, to) = (on(&rig, 0, 150.0), Point::new(1190.0, on(&rig, 0, 0.0).y));
    drag(&mut rig, from, to);
    let mut before = rig.app.view.from;
    for _ in 0..5 {
        pass(Duration::from_millis(20));
        rig.frame();
        assert!(rig.app.view.from > before);
        before = rig.app.view.from;
    }
    rig.let_go(Button::Left);
    let after = rig.app.view;
    rig.frame();
    assert_eq!(rig.app.view, after);
    assert_eq!(rig.restless(), None);
}

fn finger(rig: &mut Tested, event: fn(touch::Finger, Point) -> touch::Event, id: u64, at: Point) {
    rig.send(Input::Touch(event(touch::Finger(id), at)));
}
fn down(id: touch::Finger, position: Point) -> touch::Event {
    touch::Event::FingerPressed { id, position }
}
fn on_the_way(id: touch::Finger, position: Point) -> touch::Event {
    touch::Event::FingerMoved { id, position }
}
fn up(id: touch::Finger, position: Point) -> touch::Event {
    touch::Event::FingerLifted { id, position }
}

#[test]
fn a_finger_scrolls_chooses_and_then_moves() {
    let mut rig = rig(App {
        view: View {
            from: 100.0,
            span: 500.0,
            top: 0.0,
        },
        ..app()
    });
    let (from, to) = (on(&rig, 0, 350.0), on(&rig, 0, 400.0));
    finger(&mut rig, down, 1, from);
    finger(&mut rig, on_the_way, 1, to);
    finger(&mut rig, up, 1, to);
    // The block was not chosen, so the finger took the whole timeline.
    assert!((rig.app.view.from - 50.0).abs() < 1e-3);
    assert!(rig.app.chosen.is_empty());
    let at = on(&rig, 0, 350.0);
    finger(&mut rig, down, 1, at);
    finger(&mut rig, up, 1, at);
    assert_eq!(rig.app.chosen, [2]);
    pass(Duration::from_secs(1));
    let to = on(&rig, 0, 420.0);
    finger(&mut rig, down, 1, at);
    finger(&mut rig, on_the_way, 1, to);
    finger(&mut rig, up, 1, to);
    assert_eq!(ends(&rig, 2), ("a", 370.0, 470.0));
}

#[test]
fn two_fingers_zoom() {
    let mut rig = rig(app());
    let (left, right) = (on(&rig, 0, 400.0), on(&rig, 2, 600.0));
    finger(&mut rig, down, 1, left);
    finger(&mut rig, down, 2, right);
    let (to_left, to_right) = (on(&rig, 0, 300.0), on(&rig, 2, 700.0));
    finger(&mut rig, on_the_way, 1, to_left);
    finger(&mut rig, on_the_way, 2, to_right);
    // What each of them held is still below it.
    let plan = plan_of(&rig);
    assert!((plan.at(to_left.x) - 400.0).abs() < 0.5, "{:?}", plan.view);
    assert!((plan.at(to_right.x) - 600.0).abs() < 0.5, "{:?}", plan.view);
    finger(&mut rig, up, 1, to_left);
    finger(&mut rig, up, 2, to_right);
    assert!(rig.app.chosen.is_empty() && ends(&rig, 1) == ("a", 100.0, 200.0));
}

#[test]
fn the_keys_choose_move_and_trim() {
    let mut rig = rig(app());
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    // The keys begin with the first block.
    assert_eq!(rig.app.chosen, [2]);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.chosen, [3]);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::ALT);
    // A small part of the ruler: 100, in 5 parts.
    assert_eq!(ends(&rig, 3), ("b", 170.0, 370.0));
    rig.press(Key::Named(Named::ArrowDown), Modifiers::ALT);
    assert_eq!(ends(&rig, 3), ("c", 170.0, 370.0));
    rig.press(
        Key::Named(Named::ArrowRight),
        Modifiers::ALT | Modifiers::SHIFT,
    );
    assert_eq!(ends(&rig, 3), ("c", 170.0, 390.0));
    let start = Modifiers::COMMAND | Modifiers::SHIFT;
    rig.press(Key::Named(Named::ArrowLeft), start);
    assert_eq!(ends(&rig, 3), ("c", 150.0, 390.0));
    rig.press(Key::Character("a".into()), Modifiers::COMMAND);
    assert_eq!(rig.app.chosen, [1, 2, 3]);
    rig.named(Named::Enter);
    let opened = Event::Open {
        spot: Spot::Block(3),
        at: 150.0,
    };
    assert_eq!(rig.app.sent.last(), Some(&opened));
}

#[test]
fn the_keys_reach_names_switches_and_now() {
    let mut rig = rig(app());
    rig.named(Named::Tab);
    rig.named(Named::ArrowLeft);
    rig.named(Named::Space);
    assert_eq!(rig.app.muted, [true, false, false]);
    rig.named(Named::ArrowLeft);
    rig.named(Named::Space);
    assert_eq!(rig.app.sent.last(), Some(&Event::Track("a")));
    rig.named(Named::ArrowUp);
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent.last(), Some(&Event::Corner));
    rig.named(Named::ArrowRight);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.now, 520.0);
    rig.press(Key::Named(Named::ArrowLeft), Modifiers::SHIFT);
    assert_eq!(rig.app.now, 519.0);
    rig.named(Named::End);
    assert_eq!(rig.app.now, 1000.0);
    // Below the last track there is nothing, and an empty one is reached.
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    let Some(Event::Open { spot, .. }) = rig.app.sent.last() else {
        panic!("nothing opened");
    };
    assert_eq!(*spot, Spot::Free("c"));
}

#[test]
fn the_keys_zoom_and_show_where_they_are() {
    let mut rig = rig(app());
    rig.named(Named::Tab);
    for _ in 0..12 {
        rig.press(Key::Character("+".into()), Modifiers::empty());
    }
    let close = rig.app.view;
    assert!(close.span < 100.0);
    rig.named(Named::End);
    let view = rig.app.view;
    assert!(
        view.from <= 300.0 && view.from + view.span > 300.0,
        "{view:?}"
    );
    rig.press(Key::Character("0".into()), Modifiers::empty());
    assert_eq!(rig.app.view, View::whole(&rig.app.axis));
}

#[test]
fn the_menu_opens_with_both() {
    let mut rig = rig(app());
    let at = on(&rig, 0, 350.0);
    rig.hold(at, Button::Right);
    rig.let_go(Button::Right);
    let menu = |rig: &Tested| match rig.app.sent.last() {
        Some(Event::Menu { spot, place, .. }) => (spot.clone(), *place),
        other => panic!("{other:?}"),
    };
    assert_eq!(
        (menu(&rig), &rig.app.chosen[..]),
        ((Spot::Block(2), at), &[2][..])
    );
    rig.named(Named::Tab);
    rig.press(Key::Named(Named::F10), Modifiers::SHIFT);
    let (spot, place) = menu(&rig);
    assert_eq!(spot, Spot::Block(2));
    assert!((place.x - on(&rig, 0, 300.0).x).abs() < 1.0);
}

fn nodes(rig: &mut Tested) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

#[test]
fn all_of_it_is_told() {
    let mut rig = rig(App {
        chosen: vec![2],
        ..app()
    });
    rig.named(Named::Tab);
    let all = nodes(&mut rig);
    let is = |role, label: &str| {
        let found = all
            .iter()
            .find(|n| n.info.role == role && n.info.label == label);
        found.unwrap_or_else(|| panic!("no {label}")).clone()
    };
    assert!(!is(Role::Grid, "Plan").focused);
    let second = is(Role::GridCell, "Second");
    assert!(second.focused);
    assert_eq!(second.info.state.checked, Some(true));
    assert_eq!(second.info.state.position, Some((2, 2)));
    assert_eq!(second.info.state.value.as_deref(), Some("300 – 400"));
    assert_eq!(second.info.description.as_deref(), Some("Track a"));
    assert_eq!(is(Role::Switch, "Mute").info.state.checked, Some(false));
    assert_eq!(
        is(Role::Slider, "Plan").info.state.value.as_deref(),
        Some("500")
    );
    is(Role::Button, "Add");
    is(Role::Row, "Track c");
    assert_eq!(all.iter().filter(|node| node.focused).count(), 1);
}

#[test]
fn a_program_with_the_keyboard_and_a_silent_one_get_no_keys() {
    for (program, silent) in [(true, false), (false, true)] {
        let mut rig = rig(App {
            program,
            silent,
            ..app()
        });
        rig.named(Named::Tab);
        rig.named(Named::ArrowRight);
        assert!(rig.app.sent.is_empty());
        let at = on(&rig, 0, 150.0);
        rig.click(at);
        assert_eq!(rig.app.sent.is_empty(), silent);
    }
}

fn picture(rig: &mut Tested) {
    rig.picture(&Colors::DARK.theme("Dark"), 1.0);
}

#[test]
fn a_mark_that_runs_paints_nothing_again() {
    let mut rig = rig(app());
    picture(&mut rig);
    let first = rig.app.painted.get();
    assert_eq!(first, 3);
    for now in 501..520 {
        rig.carry_out(vec![Event::Seek {
            at: f64::from(now),
            done: false,
        }]);
        picture(&mut rig);
    }
    assert_eq!(rig.app.painted.get(), first);
    // What is seen of the blocks is painted anew at once.
    rig.carry_out(vec![Event::Choose(vec![1])]);
    picture(&mut rig);
    assert_eq!(rig.app.painted.get(), first + 3);
}

/// 5000 blocks in sight. Run it alone, with `--release --ignored --nocapture` and
/// `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true`, which iced needs for tests.
#[test]
#[ignore = "it measures"]
fn five_thousand_blocks_are_fast() {
    use std::time::Instant;
    let blocks = (0..5000_u32).map(|i| {
        let from = f64::from(i / 3) * 0.6;
        Block::new(
            i,
            ROWS[i as usize % 3],
            from,
            from + 0.5,
            format!("Block {i}"),
        )
    });
    let mut rig = rig(App {
        blocks: blocks.collect(),
        ..app()
    });
    picture(&mut rig);
    let time = |rig: &mut Tested, what: &str, act: &mut dyn FnMut(&mut Tested, u32)| {
        let start = Instant::now();
        for i in 0..50 {
            act(rig, i);
        }
        println!("{what}: {:?}", start.elapsed() / 50);
    };
    let from = on(&rig, 0, 100.2);
    time(&mut rig, "mark, without a picture", &mut |rig, i| {
        rig.carry_out(vec![Event::Seek {
            at: i.into(),
            done: false,
        }]);
        rig.frame();
    });
    time(
        &mut rig,
        "mark, with a picture by the processor",
        &mut |rig, i| {
            rig.carry_out(vec![Event::Seek {
                at: i.into(),
                done: false,
            }]);
            picture(rig);
        },
    );
    rig.hold(from, Button::Left);
    time(&mut rig, "drag, without a picture", &mut |rig, i| {
        rig.point(from + iced_core::Vector::new(i as f32 * 3.0 + 5.0, 0.0));
    });
    time(
        &mut rig,
        "drag, with a picture by the processor",
        &mut |rig, i| {
            rig.point(from + iced_core::Vector::new(i as f32 * 3.0 + 6.0, 0.0));
            picture(rig);
        },
    );
}

/// Names can be read on every block, whatever its colour, and its edge is seen on the track.
#[test]
fn it_has_enough_contrast() {
    let rgb = |color: Color| {
        let [red, green, blue, _] = color.into_rgba8();
        Rgb([red, green, blue])
    };
    for colors in Colors::ALL {
        let style = TimelineStyle::of(&colors.theme("Timeline"));
        for text in [style.text, style.ruler, style.quiet[0], style.quiet[1]] {
            for ground in [style.ground, style.track] {
                let contrast = rgb(text).contrast(rgb(ground));
                assert!(contrast >= TEXT, "{text:?} on {ground:?}: {contrast}");
            }
        }
        for [ground, text] in [style.on, style.warns] {
            assert!(rgb(text).contrast(rgb(ground)) >= TEXT);
        }
        for color in [style.now, style.marks[0], style.marks[1]] {
            assert!(rgb(color).contrast(rgb(style.ground)) >= crate::theme::EDGE);
        }
    }
}

#[test]
fn what_is_on_no_track_is_nowhere() {
    let blocks = [
        Block::new(1, "x", 0.0, 5.0, ""),
        Block::new(2, "a", 5.0, 5.0, ""),
    ];
    let rows = HashMap::from([("a", 0)]);
    assert!(change::laid(&blocks, &rows, None).is_empty());
    let place = Rectangle::new(Point::ORIGIN, Size::new(2.0, 10.0));
    assert_eq!(super::plan::grip(place, 1.0, false), Some((true, None)));
    let _: Theme = Colors::DARK.theme("Dark");
}

#[test]
fn the_pointer_says_what_happens() {
    for refuses in [false, true] {
        let mut rig = rig(App { refuses, ..app() });
        let (from, to) = (on(&rig, 0, 150.0), on(&rig, 2, 750.0));
        drag(&mut rig, from, to);
        let (moves, copies) = if refuses {
            (
                mouse::Interaction::NotAllowed,
                mouse::Interaction::NotAllowed,
            )
        } else {
            (mouse::Interaction::Grabbing, mouse::Interaction::Copy)
        };
        assert_eq!(rig.interaction(), moves);
        held(&mut rig, Modifiers::COMMAND);
        assert_eq!(rig.interaction(), copies, "without a move");
    }
}
