use rcubes::Element;
use rcubes::timeline::{Axis, Block, Change, Event, Track, View, timeline};

struct Task {
    id: u32,
    who: &'static str,
    /// Days since the work began. The last one is no part of it.
    from: f64,
    to: f64,
    name: &'static str,
}

struct Work {
    tasks: Vec<Task>,
    chosen: Vec<u32>,
    today: f64,
    view: View,
}

/// Twelve weeks. The closest zoom shows one.
const WEEKS: Axis = Axis::new(84.0).closest(7.0);

fn view(work: &Work) -> Element<'_, Event<&'static str, u32>> {
    let tracks = ["Ada", "Ben", "Cleo"].map(|who| Track::new(who, who));
    let blocks = work.tasks.iter().map(|task| {
        // The first key is that of the block, the second one that of its track.
        Block::new(task.id, task.who, task.from, task.to, task.name)
    });
    timeline("Plan", WEEKS, work.view, tracks.into(), blocks.collect())
        .chosen(work.chosen.iter().copied())
        .now(work.today)
        // A name for each week or for each fourth one, and a line for each day or each week.
        .steps([(7.0, 7), (28.0, 4)])
        .names(|day, _| format!("Week {}", day / 7.0 + 1.0))
        .words(|from, to| {
            if from == to {
                format!("Day {:.0}", from + 1.0)
            } else {
                format!("Day {} to {to}", from + 1.0)
            }
        })
        .rule(|change| has_room(work, &change).then_some(change))
        .on_event(|event| event)
        .into()
}

/// Nobody does two things at a time.
fn has_room(work: &Work, change: &Change<&'static str, u32>) -> bool {
    change.blocks.iter().all(|new| {
        let mut others = work.tasks.iter().filter(|task| task.id != new.block);
        !new.copy && others.all(|old| old.who != new.track || old.to <= new.from || new.to <= old.from)
    })
}

fn update(work: &mut Work, event: Event<&'static str, u32>) {
    match event {
        Event::View(view) => work.view = view,
        Event::Choose(chosen) => work.chosen = chosen,
        Event::Seek { at, .. } => work.today = at.floor(),
        // What was seen in the middle of the drag, once the hand lets go.
        Event::Change(change) => {
            for new in change.blocks {
                if let Some(task) = work.tasks.iter_mut().find(|task| task.id == new.block) {
                    (task.who, task.from, task.to) = (new.track, new.from, new.to);
                }
            }
        }
        // Double clicks, menus and tracks: not in this program.
        _ => {}
    }
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use iced::{Point, mouse::Button};
use rcubes::access::{self, Role};
use rcubes_test::Rig;

use super::{Shoot, framed};

type Page = Rig<Work, Event<&'static str, u32>>;

fn open(wide: f32) -> Page {
    let task = |id, who, from, to, name| Task {
        id,
        who,
        from,
        to,
        name,
    };
    let work = Work {
        tasks: vec![
            task(1, "Ada", 0.0, 12.0, "Draw the house"),
            task(2, "Ada", 14.0, 30.0, "Choose the stones"),
            task(3, "Ben", 12.0, 33.0, "Dig and pour the ground"),
            task(4, "Ben", 35.0, 61.0, "Walls"),
            task(5, "Cleo", 40.0, 47.0, "Windows"),
            task(6, "Cleo", 56.0, 80.0, "Roof"),
        ],
        chosen: vec![3],
        today: 21.0,
        view: View::whole(&WEEKS),
    };
    let update = |work: &mut Work, event| {
        update(work, event);
        iced::Task::none()
    };
    let mut rig = Rig::new(work, |work| framed(view(work)), update, (wide, 200.0));
    rig.frame();
    rig
}

/// The middle of a block in the window.
fn place(rig: &mut Page, name: &str) -> Point {
    let nodes = rig.result(access::tree()).expect("the timeline");
    let mut blocks = nodes.iter().filter(|node| node.info.role == Role::GridCell);
    let block = blocks.find(|node| node.info.label == name);
    block.expect("a block").bounds.center()
}

/// The windows are moved to somebody else.
fn held() -> Page {
    let mut rig = open(760.0);
    let from = place(&mut rig, "Windows");
    let to = Point::new(from.x + 7.0, place(&mut rig, "Choose the stones").y);
    rig.hold(from, Button::Left);
    rig.point(to);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("timeline", || open(760.0));
    shoot.take("timeline-held", held);
    shoot.take("timeline-keyboard", || {
        let mut rig = open(760.0);
        rig.named(Named::Tab);
        rig.named(Named::ArrowRight);
        rig
    });
    shoot.take("timeline-narrow", || open(360.0));
}

#[test]
fn a_task_goes_only_where_somebody_has_time() {
    let mut rig = held();
    rig.let_go(Button::Left);
    let task = &rig.app.tasks[4];
    assert_eq!((task.who, task.from, task.to), ("Ada", 41.0, 48.0));
    // On the walls of Ben it has no room, so it stays.
    let from = place(&mut rig, "Windows");
    let to = Point::new(from.x + 1.0, place(&mut rig, "Walls").y);
    rig.point(from);
    rig.hold(from, Button::Left);
    rig.point(to + iced::Vector::new(20.0, 0.0));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.tasks[4].who, "Ada");
}

#[test]
fn the_keys_move_it_by_a_day() {
    let mut rig = open(760.0);
    rig.named(Named::Tab);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::ALT);
    let task = &rig.app.tasks[2];
    // With all weeks in sight there is a line for each of them, so it goes by a week, and there
    // the walls stand.
    assert_eq!(task.from, 12.0);
    for _ in 0..3 {
        rig.press(Key::Character("+".into()), Modifiers::empty());
    }
    rig.press(Key::Named(Named::ArrowRight), Modifiers::ALT);
    assert_eq!(rig.app.tasks[2].from, 13.0);
}
