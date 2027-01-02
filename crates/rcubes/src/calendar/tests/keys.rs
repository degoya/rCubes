//! The keys, and what is told to whoever cannot see it.

use super::*;

fn slot(rig: &mut Test) -> Slot {
    rig.app.chosen.slot().expect("a place")
}

#[test]
fn the_arrows_walk_the_hours_and_the_days() {
    let mut rig = rig(App::new(View::Week));
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Days");
    // The first one only shows where the keys stand: where the work begins.
    rig.named(Named::ArrowDown);
    assert_eq!(slot(&mut rig), Slot::hours(day(24), 480, 510));
    rig.named(Named::ArrowDown);
    rig.press(Key::Named(Named::ArrowDown), Modifiers::SHIFT);
    assert_eq!(slot(&mut rig), Slot::hours(day(24), 510, 570));
    assert_eq!(focused(&mut rig), "2027-3-24, 8:30 – 9:30");
    rig.named(Named::ArrowRight);
    rig.named(Named::End);
    assert_eq!(slot(&mut rig), Slot::hours(day(25), 1020, 1050));
    rig.named(Named::Home);
    assert_eq!(slot(&mut rig), Slot::hours(day(25), 480, 510));
    // Over the first hour lies the whole day, and beside the last day the next week.
    for _ in 0..17 {
        rig.named(Named::ArrowUp);
    }
    assert_eq!(slot(&mut rig), Slot::day(day(25)));
    rig.named(Named::End);
    said(&mut rig);
    rig.named(Named::ArrowRight);
    let next = Event::Show {
        view: View::Week,
        day: day(29),
    };
    assert_eq!(said(&mut rig)[0], next);
    assert_eq!(slot(&mut rig), Slot::day(day(29)));
}

#[test]
fn a_month_goes_by_weeks_and_a_letter_opens_something_new() {
    let mut rig = rig(App::new(View::Month));
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowDown);
    assert_eq!(slot(&mut rig), Slot::day(day(31)));
    rig.press(Key::Named(Named::ArrowRight), Modifiers::SHIFT);
    assert_eq!(slot(&mut rig).last, Day::new(2027, 4, 1).expect("a day"));
    assert_eq!(rig.app.day.month(), 4, "it turns to where the end is");
    rig.write("T");
    let title = "T".to_owned();
    let slot = slot(&mut rig);
    assert_eq!(said(&mut rig).last(), Some(&Event::New { slot, title }));
}

#[test]
fn tab_goes_through_the_events_and_on() {
    let mut rig = rig(App::new(View::Week));
    rig.named(Named::Tab);
    let mut seen = Vec::new();
    for _ in 0..5 {
        rig.named(Named::Tab);
        seen.push(focused(&mut rig));
    }
    assert_eq!(
        seen,
        [
            "10:00 - 12:00, Plan",
            "13:00 - 14:00, Call",
            "9:00 - 10:00, Fixed",
            "all day, Fair",
            "After"
        ]
    );
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    assert_eq!(focused(&mut rig), "all day, Fair");
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    said(&mut rig);
    rig.named(Named::Enter);
    rig.named(Named::Delete);
    assert_eq!(said(&mut rig), [Event::Open(3), Event::Locked(3)]);
}

#[test]
fn several_stay_chosen_and_go_together() {
    let mut rig = rig(App::new(View::Week));
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    let keep = if crate::MAC {
        Modifiers::COMMAND | Modifiers::SHIFT
    } else {
        Modifiers::COMMAND
    };
    rig.press(Key::Named(Named::Space), keep);
    rig.named(Named::Tab);
    assert_eq!(rig.app.chosen, Chosen::Events(vec![2, 1]));
    said(&mut rig);
    rig.named(Named::Delete);
    assert_eq!(said(&mut rig), [Event::Delete(vec![2, 1])]);
    rig.press(Key::Character("a".into()), Modifiers::COMMAND);
    assert_eq!(rig.app.chosen.events().len(), 4);
}

#[test]
fn pages_turn_and_today_comes_back() {
    let mut rig = rig(App::new(View::Month));
    rig.named(Named::Tab);
    rig.named(Named::PageDown);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::COMMAND);
    assert_eq!(rig.app.day, Day::new(2027, 5, 24).expect("a day"));
    rig.named(Named::PageUp);
    rig.press(Key::Named(Named::Home), Modifiers::ALT);
    assert_eq!(rig.app.day, day(24));
}

#[test]
fn the_menu_key_stands_where_the_keys_are() {
    let mut rig = rig(App::new(View::Week));
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    said(&mut rig);
    let plan = place(&mut rig, "Plan");
    rig.press(Key::Named(Named::F10), Modifiers::SHIFT);
    match &said(&mut rig)[..] {
        [Event::Menu { at, .. }] => assert!(plan.contains(*at), "{at:?} in {plan:?}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_list_goes_from_row_to_row_and_scrolls_after() {
    let mut app = App::new(View::List);
    for key in 10..60 {
        let of = 1 + key % 31;
        app.entries
            .push(entry(key, "Row", at(of, 15, 0), at(of, 16, 0)));
    }
    let mut rig = rig(app);
    rig.named(Named::Tab);
    rig.named(Named::End);
    let last = rig.app.chosen.events()[0];
    let shown = rig.app.entries.iter().find(|entry| entry.key == last);
    assert_eq!(shown.map(|entry| entry.from.day), Some(day(31)));
    // It came into sight.
    let nodes = nodes(&mut rig);
    let row = nodes.iter().find(|node| node.focused);
    assert!(row.is_some_and(|row| row.bounds.y < 600.0), "{row:?}");
    rig.named(Named::Home);
    let first = rig.app.chosen.events()[0];
    rig.named(Named::ArrowDown);
    assert_ne!(rig.app.chosen.events()[0], first);
}

#[test]
fn every_state_is_told_in_words() {
    let mut app = App::new(View::Week);
    app.entries[0].held = Held::Away;
    app.entries[0].asked = true;
    app.entries[0].place = "Hall".to_owned();
    app.entries[0].description = Some("again".to_owned());
    app.entries[1].cancelled = true;
    app.entries[1].title.clear();
    let mut rig = rig(app);
    let nodes = nodes(&mut rig);
    let labels: Vec<&str> = nodes.iter().map(|node| node.info.label.as_str()).collect();
    for wanted in [
        "10:00 - 12:00, Plan, away, not answered, Hall",
        "13:00 - 14:00, untitled, cancelled",
        "2027-3-22",
    ] {
        assert!(labels.contains(&wanted), "{wanted} is not in {labels:?}");
    }
    let said = |label: &str| {
        let node = nodes.iter().find(|node| node.info.label == label);
        node.and_then(|node| node.info.description.clone())
    };
    assert_eq!(said("2027-3-24").as_deref(), Some("today"));
    assert_eq!(said("2027-3-22").as_deref(), Some("nothing"));
    assert_eq!(nodes[0].info.role, Role::Grid);
    assert_eq!(
        nodes[0].info.state.value.as_deref(),
        Some("2027-3-22 – 2027-3-28")
    );
}

/// Without a message it only shows, and a program with its own keys keeps them.
#[test]
fn it_takes_nothing_that_is_not_its_own() {
    fn still(app: &App) -> Element<'_, Option<Event<u32>>> {
        let now = at(24, 11, 20);
        super::super::calendar("Days", app.view, app.day, now, &app.entries, Plain).into()
    }
    let mut rig = Rig::new(App::new(View::Week), still, update, (786.0, 640.0));
    let plan = place(&mut rig, "Plan").center();
    rig.click(plan);
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    assert!(said(&mut rig).is_empty());
    assert!(!nodes(&mut rig).iter().any(|node| node.focused));
    assert!(nodes(&mut rig)[0].info.state.disabled);
}

/// Letters wait for a place, and other controls get what is not the calendar's.
#[test]
fn a_title_goes_with_its_place() {
    let mut rig = rig(App::new(View::Week));
    rig.named(Named::Tab);
    rig.write("x");
    assert!(said(&mut rig).is_empty());
    rig.named(Named::ArrowDown);
    rig.write("Tea");
    // The program turns to other days on its own: nothing is made of half a title.
    rig.app.chosen = Chosen::Nothing;
    rig.frame();
    said(&mut rig);
    rig.named(Named::Enter);
    let made = |event: &Event<u32>| matches!(event, Event::Create { .. });
    assert!(!said(&mut rig).iter().any(made));
}

#[test]
#[ignore = "a measurement"]
fn measure() {
    let theme = iced_core::Theme::Light;
    for view in [View::Week, View::Month, View::List] {
        // All in one month, and 5000 in a year.
        for (count, days) in [(50, 31_u32), (500, 31), (5000, 31), (5000, 365)] {
            let mut app = App::new(view);
            for key in 10..10 + count {
                let on = day(1).plus_days((key % days).cast_signed());
                let from = moment(on, 6 + key % 14, key % 4 * 15);
                app.entries
                    .push(entry(key, "Something", from, from.plus_minutes(45)));
            }
            let mut rig = rig(app);
            rig.picture(&theme, 1.0);
            let steps = 20_u16;
            let time = |work: &mut dyn FnMut(u16)| {
                let start = std::time::Instant::now();
                (0..steps).for_each(work);
                start.elapsed() / u32::from(steps)
            };
            let build = time(&mut |_| {
                rig.frame();
            });
            let draw = time(&mut |_| drop(rig.picture(&theme, 1.0)));
            let nodes = nodes(&mut rig);
            let first = nodes.iter().find(|node| node.info.role == Role::ListItem);
            let plan = first.expect("an event").bounds.center();
            rig.hold(plan, Button::Left);
            let drag = time(&mut |step| {
                rig.point(plan + iced_core::Vector::new(0.0, f32::from(step % 7) * 14.0));
            });
            rig.let_go(Button::Left);
            rig.named(Named::Tab);
            let key = time(&mut |_| rig.named(Named::ArrowDown));
            println!(
                "{view:?} {count} in {days} days: frame {build:?}, picture {draw:?}, drag {drag:?}, key {key:?}"
            );
        }
    }
}

#[test]
fn the_comma_of_the_keypad_deletes_nothing() {
    let mut rig = rig(App::new(View::Week));
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::Space);
    said(&mut rig);
    for event in crate::focus::keypad::num_lock(Named::Delete, ",") {
        rig.send(event);
    }
    assert!(said(&mut rig).is_empty());
    rig.named(Named::Delete);
    assert!(matches!(said(&mut rig)[..], [Event::Delete(_)]));
}

#[test]
fn alt_and_an_arrow_move_the_chosen_event() {
    let moved = |from, to| Event::Move {
        key: 1,
        from,
        to,
        calendar: None,
        copy: false,
    };
    let mut rig = rig(App::new(View::Week));
    let plan = place(&mut rig, "Plan").center();
    rig.click(plan);
    said(&mut rig);
    let longer = Modifiers::ALT | Modifiers::SHIFT;
    for (key, held, from, to) in [
        (
            Named::ArrowRight,
            Modifiers::ALT,
            at(25, 10, 0),
            at(25, 12, 0),
        ),
        (
            Named::ArrowDown,
            Modifiers::ALT,
            at(25, 10, 15),
            at(25, 12, 15),
        ),
        (Named::ArrowUp, longer, at(25, 10, 15), at(25, 12, 0)),
        (
            Named::ArrowLeft,
            Modifiers::ALT,
            at(24, 10, 15),
            at(24, 12, 0),
        ),
    ] {
        rig.press(Key::Named(key), held);
        assert_eq!(said(&mut rig), [moved(from, to)], "{key:?}");
    }
    let fixed = place(&mut rig, "Fixed").center();
    rig.click(fixed);
    said(&mut rig);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::ALT);
    assert_eq!(said(&mut rig), [Event::Locked(3)]);
}
