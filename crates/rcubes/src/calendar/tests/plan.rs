//! One day from left to right, with a row for each calendar.

use std::time::Duration;

use iced_core::mouse::Interaction;
use iced_core::{Event as Input, Vector, mouse, window};
use iced_widget::column;

use super::*;
use crate::calendar::{Group, Person, Work};
use crate::look::{self, Focus};
use crate::theme::Rgb;

struct Plans {
    app: App,
    groups: Vec<Group>,
    people: Vec<Person>,
    led: bool,
    /// Work round the clock.
    always: bool,
}

/// Work: Plan from 10 to 12, Call from 11 to 12. Home: Yoga from 9 to 10, a locked one from 14 to 15, and a whole
/// day. Ada is away from 13 to 15, and of Ben nothing is known.
fn plans() -> Plans {
    let mut app = App::new(View::Plan);
    let mut yoga = entry(3, "Yoga", at(24, 9, 0), at(24, 10, 0));
    let mut fixed = entry(4, "Fixed", at(24, 14, 0), at(24, 15, 0));
    let mut fair = Entry::days(5, "Fair", day(24), day(25));
    (yoga.calendar, fixed.calendar, fair.calendar) = (1, 1, 1);
    fixed.locked = true;
    app.entries = vec![
        entry(1, "Plan", at(24, 10, 0), at(24, 12, 0)),
        entry(2, "Call", at(24, 11, 0), at(24, 12, 0)),
        yoga,
        fixed,
        fair,
    ];
    let mut away = Entry::new((), "", at(24, 13, 0), at(24, 15, 0));
    away.held = Held::Away;
    let trip = Entry::days((), "Trip", day(24), day(24));
    let mut ben = Person::new("Ben", Vec::new());
    ben.note = Some("not known".to_owned());
    Plans {
        app,
        groups: vec![
            // fixed-colour: any colour
            Group::new("Work", Rgb([0x1f, 0x62, 0xb5])),
            Group::default(),
        ],
        people: vec![Person::new("Ada", vec![away, trip]), ben],
        led: false,
        always: false,
    }
}

type Test = Rig<Plans, Option<Event<u32>>>;

fn open(mut plans: Plans) -> Test {
    plans.groups[1].name = "Home".to_owned();
    fn view(plans: &Plans) -> Element<'_, Option<Event<u32>>> {
        let app = &plans.app;
        let entries = &app.entries;
        let days =
            super::super::calendar("Days", app.view, app.day, at(24, 11, 20), entries, Plain);
        let mut look = look::Calendar::usual();
        if plans.led {
            look.focus = Focus::Program;
        }
        let days = days
            .look(look)
            .calendars(&plans.groups)
            .people(&plans.people)
            .chosen(app.chosen.clone())
            .on_event(Some);
        let days = if plans.always {
            days.work(|_| Work::new(at(24, 0, 0).time, at(24, 0, 0).time))
        } else {
            days
        };
        let after = Stop::button(button(text("After")).on_press(None), "After", Some(None));
        Window::new(column![days, after]).into()
    }
    let update = |plans: &mut Plans, event| update(&mut plans.app, event);
    let mut rig = Rig::new(plans, view, update, (900.0, 500.0));
    rig.now = crate::clock::now();
    rig
}

fn drag(rig: &mut Test, from: Point, to: Point) {
    rig.hold(from, Button::Left);
    rig.point(to);
    rig.let_go(Button::Left);
}

fn said(rig: &mut Test) -> Vec<Event<u32>> {
    std::mem::take(&mut rig.app.app.said)
}

fn nodes(rig: &mut Test) -> Vec<Node> {
    rig.result(access::tree()).expect("the controls")
}

/// Where something is that is read like this.
fn place(rig: &mut Test, role: Role, words: &str) -> Rectangle {
    let nodes = nodes(rig);
    let mut found = nodes.iter().filter(|node| node.info.role == role);
    let found = found.find(|node| node.info.label.contains(words));
    found.unwrap_or_else(|| panic!("no such one")).bounds
}

fn event(rig: &mut Test, words: &str) -> Rectangle {
    place(rig, Role::ListItem, words)
}

/// A place in the row of a calendar at an hour.
fn hour(rig: &mut Test, row: &str, hour: f32) -> Point {
    let plan = event(rig, "Plan");
    let (wide, row) = ((plan.width + 2.0) / 2.0, place(rig, Role::List, row));
    Point::new(
        plan.x - 1.0 + (hour - 10.0) * wide,
        row.y + row.height - 8.0,
    )
}

fn slot(from: u32, to: u32, calendar: usize) -> Chosen<u32> {
    let mut slot = Slot::hours(day(24), from * 30, to * 30);
    slot.calendar = Some(calendar);
    Chosen::Slot(slot)
}

fn moved(key: u32, from: Moment, to: Moment, calendar: Option<usize>) -> Event<u32> {
    Event::Move {
        key,
        from,
        to,
        calendar,
        copy: calendar.is_some(),
    }
}

#[test]
fn each_calendar_has_its_row_and_the_people_stand_below() {
    let mut rig = open(plans());
    let rows = ["Work", "Home", "Ada", "Ben"].map(|name| place(&mut rig, Role::List, name));
    for pair in rows.windows(2) {
        assert!((pair[0].y + pair[0].height - pair[1].y).abs() < 1.0);
    }
    let [plan, call, yoga] = ["Plan", "Call", "Yoga"].map(|name| event(&mut rig, name));
    assert!(rows[0].contains(plan.center()) && rows[0].contains(call.center()));
    assert!(call.y > plan.y && call.x > plan.x, "at once, so below");
    assert!(rows[1].contains(yoga.center()) && yoga.x < plan.x);
    let [away, trip] = ["away", "Trip"].map(|name| event(&mut rig, name));
    assert!(rows[2].contains(away.center()) && rows[2].contains(trip.center()));
    assert!(away.x > plan.x + plan.width);
    let told = nodes(&mut rig);
    let ben = told.iter().find(|node| node.info.label == "Ben");
    let ben = ben.and_then(|node| node.info.description.as_deref());
    assert_eq!(ben, Some("not known"));
    let grid = told.iter().find(|node| node.info.role == Role::Grid);
    let grid = grid.and_then(|node| node.info.state.value.as_deref());
    assert_eq!(grid, Some("2027-3-24"), "one day");
}

#[test]
fn an_event_moves_along_the_hours_and_a_copy_goes_into_another_row() {
    let mut rig = open(plans());
    let wide = (event(&mut rig, "Plan").width + 2.0) / 2.0;
    let from = event(&mut rig, "Plan").center();
    rig.point(from);
    rig.hold(from, Button::Left);
    rig.point(from + Vector::new(1.3 * wide, 0.0));
    let shown = event(&mut rig, "Plan");
    assert!(
        (shown.center_x() - from.x - 1.25 * wide).abs() < 1.0,
        "shown there"
    );
    rig.let_go(Button::Left);
    let there = moved(1, at(24, 11, 15), at(24, 13, 15), None);
    assert_eq!(said(&mut rig).last(), Some(&there));
    // Into the row of another calendar goes only a copy, and it shows there.
    let home = place(&mut rig, Role::List, "Home");
    let from = event(&mut rig, "Call").center();
    let to = Point::new(from.x, home.y + home.height - 6.0);
    rig.hold(from, Button::Left);
    rig.point(to);
    rig.let_go(Button::Left);
    let heard = said(&mut rig);
    assert!(!heard.iter().any(|one| matches!(one, Event::Move { .. })));
    crate::clock::pass(Duration::from_secs(1));
    rig.hold(from, Button::Left);
    let copies = if crate::MAC {
        Modifiers::ALT
    } else {
        Modifiers::CTRL
    };
    rig.send(Input::Keyboard(
        iced_core::keyboard::Event::ModifiersChanged(copies),
    ));
    rig.point(to);
    let all = nodes(&mut rig);
    // The sign at the pointer says its name as well, so only events count.
    let calls = all.iter().filter(|node| node.info.role == Role::ListItem);
    let calls = calls.filter(|node| node.info.label.contains("Call"));
    assert_eq!(
        calls
            .filter(|node| home.contains(node.bounds.center()))
            .count(),
        1
    );
    rig.let_go(Button::Left);
    let there = moved(2, at(24, 11, 0), at(24, 12, 0), Some(1));
    assert_eq!(said(&mut rig).last(), Some(&there));
}

#[test]
fn its_ends_are_dragged_and_what_is_locked_or_whole_stays() {
    let mut rig = open(plans());
    let plan = event(&mut rig, "Plan");
    let wide = (plan.width + 2.0) / 2.0;
    let end = Point::new(plan.x + plan.width - 2.0, plan.center_y());
    rig.point(end);
    assert_eq!(rig.interaction(), Interaction::ResizingHorizontally);
    drag(&mut rig, end, end + Vector::new(wide, 0.0));
    let longer = moved(1, at(24, 10, 0), at(24, 13, 0), None);
    assert_eq!(said(&mut rig).last(), Some(&longer));
    let begin = Point::new(plan.x + 2.0, plan.center_y());
    drag(&mut rig, begin, begin - Vector::new(wide, 0.0));
    let longer = moved(1, at(24, 9, 0), at(24, 13, 0), None);
    assert_eq!(said(&mut rig).last(), Some(&longer));
    let fixed = event(&mut rig, "Fixed").center();
    drag(&mut rig, fixed, fixed + Vector::new(wide, 0.0));
    assert_eq!(said(&mut rig).last(), Some(&Event::Locked(4)));
    let fair = event(&mut rig, "Fair").center();
    drag(&mut rig, fair, fair + Vector::new(wide, 0.0));
    assert_eq!(said(&mut rig), [Event::Choose(Chosen::Events(vec![5]))]);
}

#[test]
fn held_beside_the_hours_the_day_turns() {
    let mut rig = open(plans());
    let from = event(&mut rig, "Plan").center();
    rig.point(from);
    rig.hold(from, Button::Left);
    rig.point(Point::new(898.0, from.y));
    crate::clock::pass(Duration::from_millis(800));
    rig.now = crate::clock::now();
    rig.send(Input::Window(window::Event::RedrawRequested(rig.now)));
    let next = Event::Show {
        view: View::Plan,
        day: day(25),
    };
    assert!(said(&mut rig).contains(&next));
    rig.named(Named::Escape);
    rig.send(Input::Mouse(mouse::Event::ButtonReleased(Button::Left)));
    let heard = said(&mut rig);
    assert!(!heard.iter().any(|one| matches!(one, Event::Move { .. })));
}

#[test]
fn free_hours_are_chosen_in_the_row_of_a_calendar() {
    let mut rig = open(plans());
    let [from, to] = [16.2, 17.2].map(|at| hour(&mut rig, "Home", at));
    drag(&mut rig, from, to);
    assert_eq!(rig.app.app.chosen, slot(32, 35, 1));
    let chosen = event(&mut rig, "16:00 – 17:30");
    let home = place(&mut rig, Role::List, "Home");
    assert!(home.contains(chosen.center()) && chosen.height > home.height - 3.0);
    // The same hours of another calendar are another place.
    let from = hour(&mut rig, "Work", 16.2);
    let to = hour(&mut rig, "Work", 16.3);
    drag(&mut rig, from, to);
    assert_eq!(rig.app.app.chosen, slot(32, 33, 0));
    said(&mut rig);
    // There is no room to write in, so the program opens its form.
    rig.write("T");
    let Chosen::Slot(slot) = slot(32, 33, 0) else {
        unreachable!()
    };
    let title = "T".to_owned();
    assert_eq!(said(&mut rig), [Event::New { slot, title }]);
}

#[test]
fn the_arrows_go_through_the_hours_and_the_calendars() {
    let mut rig = open(plans());
    rig.named(Named::Tab);
    assert_eq!(rig.app.app.chosen, Chosen::Nothing, "only the keys came");
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.app.chosen, slot(16, 17, 0), "where the work begins");
    rig.named(Named::ArrowRight);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::SHIFT);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.app.chosen, slot(17, 19, 1));
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.app.chosen, slot(17, 19, 1), "the last one");
    rig.named(Named::End);
    assert_eq!(rig.app.app.chosen, slot(34, 35, 1));
    // Beyond the hours that show there are more of them.
    for _ in 0..12 {
        rig.named(Named::ArrowRight);
    }
    assert_eq!(rig.app.app.chosen, slot(46, 47, 1));
    let here = event(&mut rig, "23:00 – 23:30");
    assert!(here.width > 10.0 && here.x + here.width < 900.0);
    rig.named(Named::Home);
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.app.chosen, slot(16, 17, 0));
    rig.named(Named::PageDown);
    assert_eq!(rig.app.app.day, day(25));
}

#[test]
fn the_keys_do_what_the_pointer_does() {
    let mut rig = open(plans());
    rig.app.app.chosen = Chosen::Events(vec![2]);
    rig.frame();
    rig.named(Named::Tab);
    said(&mut rig);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::ALT);
    let later = moved(2, at(24, 11, 15), at(24, 12, 15), None);
    assert_eq!(said(&mut rig), [later]);
    rig.press(
        Key::Named(Named::ArrowRight),
        Modifiers::ALT | Modifiers::SHIFT,
    );
    let longer = moved(2, at(24, 11, 15), at(24, 12, 30), None);
    assert_eq!(said(&mut rig), [longer]);
    let over = Modifiers::COMMAND | Modifiers::SHIFT;
    rig.press(Key::Named(Named::ArrowUp), over);
    assert!(said(&mut rig).is_empty(), "there is none above");
    rig.press(Key::Named(Named::ArrowDown), over);
    let copy = moved(2, at(24, 11, 15), at(24, 12, 30), Some(1));
    assert_eq!(said(&mut rig), [copy]);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.app.chosen, slot(22, 23, 1), "on from the event");
}

#[test]
fn with_the_keys_at_the_program_it_scrolls_to_what_that_chooses() {
    let mut plans = plans();
    plans.led = true;
    plans.groups.extend((0..40).map(|at| {
        // fixed-colour: any colour
        Group::new(format!("Room {at}"), Rgb([0x1e, 0x7b, 0x34]))
    }));
    let mut rig = open(plans);
    rig.named(Named::ArrowDown);
    assert!(said(&mut rig).is_empty(), "it takes no key");
    let last = |rig: &mut Test| place(rig, Role::List, "Room 39").y;
    let before = last(&mut rig);
    rig.app.app.chosen = slot(20, 22, 41);
    rig.frame();
    let after = last(&mut rig);
    assert!(before > 500.0 && after < 480.0, "{before} {after}");
}

/// The hours that show stay below the pointer, also when what widened them is no longer chosen.
#[test]
fn a_press_does_not_move_the_hours_away() {
    let mut rig = open(plans());
    rig.app.app.chosen = slot(10, 11, 0);
    rig.frame();
    let before = event(&mut rig, "Plan");
    let on = before.center();
    drag(&mut rig, on, on + Vector::new(1.0, 0.0));
    let heard = said(&mut rig);
    assert!(
        !heard.iter().any(|one| matches!(one, Event::Move { .. })),
        "{heard:?}"
    );
    assert_eq!(event(&mut rig, "Plan"), before);
    // Another day begins with the usual ones.
    rig.app.app.day = day(25);
    rig.frame();
    rig.app.app.day = day(24);
    rig.frame();
    assert!(event(&mut rig, "Plan").width > before.width);
}

#[test]
fn a_key_that_is_held_makes_one_copy() {
    let mut rig = open(plans());
    rig.app.app.chosen = Chosen::Events(vec![2]);
    rig.frame();
    rig.named(Named::Tab);
    said(&mut rig);
    let over = Modifiers::COMMAND | Modifiers::SHIFT;
    rig.press(Key::Named(Named::ArrowDown), over);
    assert_eq!(said(&mut rig).len(), 1);
    let key = Key::Named(Named::ArrowDown);
    let code = iced_core::keyboard::key::NativeCode::Unidentified;
    rig.send(Input::Keyboard(iced_core::keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: iced_core::keyboard::key::Physical::Unidentified(code),
        location: iced_core::keyboard::Location::Standard,
        modifiers: over,
        text: None,
        repeat: true,
    }));
    assert!(said(&mut rig).is_empty());
}

/// Hours that were chosen in another view belong to no calendar. In a plan they stand in the first row.
#[test]
fn hours_without_a_calendar_stand_in_the_first_row() {
    let hours = || Chosen::Slot(Slot::hours(day(24), 16 * 30, 17 * 30));
    let mut rig = open(plans());
    rig.app.app.chosen = hours();
    rig.frame();
    rig.named(Named::Tab);
    said(&mut rig);
    rig.named(Named::Enter);
    let heard = said(&mut rig);
    let [Event::New { slot: new, .. }] = heard.as_slice() else {
        panic!("{heard:?}");
    };
    assert_eq!(new.calendar, Some(0));
    rig.app.app.chosen = hours();
    rig.frame();
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.app.chosen, slot(16, 17, 1));
}

#[test]
fn a_plan_begins_at_its_first_row_after_a_scrolled_week() {
    let many = || {
        let mut plans = plans();
        plans.groups.extend((0..40).map(|at| {
            // fixed-colour: any colour
            Group::new(format!("Room {at}"), Rgb([0x1e, 0x7b, 0x34]))
        }));
        plans
    };
    let first = place(&mut open(many()), Role::List, "Work").y;
    let mut week = many();
    week.app.view = View::Week;
    let mut rig = open(week);
    rig.app.app.view = View::Plan;
    rig.frame();
    assert_eq!(place(&mut rig, Role::List, "Work").y, first);
}

#[test]
fn work_round_the_clock_shows_all_hours() {
    let usual = event(&mut open(plans()), "Plan").width;
    let mut plans = plans();
    plans.always = true;
    let all = event(&mut open(plans), "Plan").width;
    assert!(
        (all + 2.0 - (usual + 2.0) / 2.0).abs() < 0.5,
        "{all} {usual}"
    );
}

#[test]
fn at_the_right_end_a_short_event_covers_no_other() {
    let mut plans = plans();
    plans.app.entries = vec![
        entry(1, "Plan", at(24, 17, 0), at(24, 18, 50)),
        entry(2, "Call", at(24, 18, 50), at(24, 19, 0)),
    ];
    let mut rig = open(plans);
    let (long, short) = (event(&mut rig, "Plan"), event(&mut rig, "Call"));
    assert!(!long.intersects(&short), "{long:?} {short:?}");
}

#[test]
fn what_is_told_of_people_has_an_end() {
    let mut plans = plans();
    let busy = |_| Entry::new((), "Busy", at(24, 13, 0), at(24, 15, 0));
    let busy: Vec<_> = (0..1_000).map(busy).collect();
    plans.people = vec![Person::new("Ada", busy), Person::new("Eve", Vec::new())];
    let mut rig = open(plans);
    let nodes = nodes(&mut rig);
    let count = nodes.iter().filter(|node| node.info.label.contains("Busy"));
    assert_eq!(count.count(), 400);
    assert!(nodes.iter().any(|node| node.info.label == "Eve"));
}

/// Thousands of events in hundreds of rows do not stop the window.
#[test]
fn many_rows_and_events_are_laid_out_in_time() {
    let mut plans = plans();
    let row = |at: usize| {
        // fixed-colour: any colour
        Group::new(format!("Room {at}"), Rgb([0x1e, 0x7b, 0x34]))
    };
    plans.groups = (0..500).map(row).collect();
    plans.app.entries = (0..10_000_u32)
        .map(|key| {
            let from = at(24, 7 + key % 11, key % 4 * 15);
            let mut one = entry(key, "Busy", from, from.plus_minutes(45));
            one.calendar = key as usize % 500;
            one
        })
        .collect();
    let start = std::time::Instant::now();
    let mut rig = open(plans);
    for _ in 0..5 {
        rig.app.app.day = day(25);
        rig.frame();
        rig.app.app.day = day(24);
        rig.frame();
    }
    // Far more than it takes, also on a slow machine without optimisation.
    assert!(start.elapsed() < Duration::from_secs(20));
}
