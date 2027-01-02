//! Which days show, where events stand in them, and what a finger or the pointer meets.

use iced_core::{Point, Size};

use super::{Plain, at, day, entry};
use crate::calendar::agenda::{Row, rows};
use crate::calendar::page::{Page, Sizes};
use crate::calendar::scene::{Room, Scene, Spot};
use crate::calendar::{Entry, Group, Slot, View, Work, Zone, grid, month, usual_work};
use crate::date::{Day, WeekRule, Weekday};
use crate::time::Time;

const SIZES: Sizes = Sizes {
    small: 12.0,
    text: 13.0,
    title: 18.0,
    slot: 24.0,
    row: 24.0,
};
/// The hours' names at the left for one zone, and the days beside each other.
const LEFT: f32 = 74.0;
const WIDE: Size = Size::new(74.0 + 700.0 + 12.0, 48.0 * 24.0);

fn on_page<T>(
    view: View,
    on: Day,
    entries: &[Entry<u32>],
    with: impl FnOnce(Page<'_, u32>) -> T,
) -> T {
    let days = view.days(on, Weekday::Monday, |day| usual_work(day).hours.is_some());
    let shown: Vec<&Entry<u32>> = entries.iter().collect();
    with(Page {
        sizes: SIZES,
        texts: &Plain,
        days: &days,
        parts: &[None],
        grid: 30,
        weeks: None,
        work: &usual_work,
        zones: &[],
        zone: "Here",
        now: at(24, 11, 20),
        day: on,
        entries: &shown,
        settled: entries,
        people: &[],
        calendars: &[],
        chosen: &[],
        slot: None,
        hours: None,
        typing: None,
        naming: None,
    })
}

fn place(scene: &Scene, index: usize) -> iced_core::Rectangle {
    let found = scene.place(|spot| spot == Spot::Event(index));
    found.unwrap_or_else(|| panic!("event {index} is not drawn"))
}

fn texts(scene: &Scene) -> Vec<&str> {
    let words = scene.shapes.iter().filter_map(|shape| shape.words.as_ref());
    words.map(|words| words.text.as_str()).collect()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 3.0
}

#[test]
fn each_view_shows_its_days() {
    let works = |day: Day| usual_work(day).hours.is_some();
    let span = |view: View, on: Day| view.span(on, Weekday::Monday, works);
    let date = |month, of| Day::new(2026, month, of).expect("a day");
    let thursday = date(12, 17);
    assert_eq!(span(View::Days(1), thursday), (thursday, thursday));
    assert_eq!(span(View::Days(0), thursday), (thursday, thursday));
    assert_eq!(span(View::Days(3), thursday), (thursday, date(12, 19)));
    assert_eq!(span(View::WorkWeek, thursday), (date(12, 14), date(12, 18)));
    assert_eq!(span(View::Week, date(12, 20)), (date(12, 14), date(12, 20)));
    // Five weeks, six, and the four of a February that begins on a Monday. The first goes on into the
    // next year.
    let new_year = Day::new(2027, 1, 3).expect("a day");
    assert_eq!(span(View::Month, thursday), (date(11, 30), new_year));
    assert_eq!(span(View::Month, date(8, 1)), (date(7, 27), date(9, 6)));
    let february = |of| Day::new(2027, 2, of).expect("a day");
    assert_eq!(span(View::Month, february(9)), (february(1), february(28)));
    assert_eq!(span(View::List, thursday), (date(12, 1), date(12, 31)));
    // The week over the turn of the year.
    assert_eq!(span(View::Week, new_year), (date(12, 28), new_year));
    let sunday = View::Week.span(thursday, Weekday::Sunday, works);
    assert_eq!(sunday, (date(12, 13), date(12, 19)));
    // Monday, Wednesday and Saturday are worked; the other days are left out.
    let some = |day: Day| matches!(day.day() % 7, 0 | 2 | 5);
    let days = View::WorkWeek.days(thursday, Weekday::Monday, some);
    assert_eq!(days, [date(12, 14), date(12, 16), date(12, 19)]);
    // A week without a day of work shows all of it.
    let days = View::WorkWeek.days(thursday, Weekday::Monday, |_| false);
    assert_eq!(days.len(), 7);
}

#[test]
fn a_step_is_as_long_as_the_view() {
    let date = |year, month, of| Day::new(year, month, of).expect("a day");
    let last = date(2027, 1, 31);
    for (view, forward, to) in [
        (View::Days(1), true, date(2027, 2, 1)),
        (View::Days(3), false, date(2027, 1, 28)),
        (View::WorkWeek, true, date(2027, 2, 7)),
        (View::Week, false, date(2027, 1, 24)),
        (View::Month, true, date(2027, 2, 28)),
        (View::List, false, date(2026, 12, 31)),
    ] {
        assert_eq!(view.step(last, forward), to, "{view:?}");
    }
    // Where there are no more days it stops, and shows what there is.
    assert_eq!(View::Week.step(Day::MAX, true), Day::MAX);
    for view in [View::Week, View::WorkWeek, View::Month, View::Days(9)] {
        for end in [Day::MIN, Day::MAX] {
            assert!(!view.days(end, Weekday::Monday, |_| true).is_empty());
        }
    }
}

#[test]
fn events_stand_on_their_day_at_their_hour_side_by_side() {
    let mut night = entry(4, "Night shift", at(28, 1, 30), at(28, 4, 0));
    // The clocks go forward: at the hours that the clock shows.
    night.lasts = Some(90);
    let events = [
        entry(1, "Plan", at(24, 10, 0), at(24, 12, 0)),
        entry(2, "Call", at(24, 10, 0), at(24, 10, 30)),
        entry(3, "Sketch", at(24, 11, 0), at(24, 11, 30)),
        night,
        entry(5, "Party", at(26, 20, 0), at(27, 2, 0)),
    ];
    on_page(View::Week, day(24), &events, |page| {
        let scene = grid::hours(&page, WIDE);
        let hour = 48.0;
        for (index, on, from, lasts) in [(0, 2, 10.0, 2.0), (3, 6, 1.5, 2.5), (4, 4, 20.0, 4.0)] {
            let at = place(&scene, index);
            let left = LEFT + on as f32 * 100.0;
            assert!(left < at.x && at.x + at.width < left + 100.0, "{at:?}");
            assert!(close(at.y, from * hour), "{index}: {at:?}");
            assert!(close(at.height, lasts * hour), "{index}: {at:?}");
        }
        let (plan, call, sketch) = (place(&scene, 0), place(&scene, 1), place(&scene, 2));
        assert!(call.x >= plan.x + plan.width, "side by side");
        assert!(close(call.x, sketch.x), "one after the other in one column");
        // Over midnight: on both days, and dragged only at its ends.
        let party = scene.spots.iter();
        let party: Vec<f32> = party
            .filter(|(_, spot)| *spot == Spot::Event(4))
            .map(|(at, _)| at.x)
            .collect();
        assert!(matches!(party[..], [one, two] if close(two - one, 100.0)));
        let ends = |wanted| {
            scene
                .spots
                .iter()
                .filter(|(_, spot)| *spot == wanted)
                .count()
        };
        assert_eq!((ends(Spot::Start(4)), ends(Spot::End(4))), (1, 1));
    });
}

#[test]
fn an_hour_that_comes_twice_makes_no_event_end_before_it_begins() {
    // From 2:30 for half an hour, and the clock shows 2:00 then.
    let mut event = Entry::new(1, "Watch", at(28, 2, 30), at(28, 2, 30));
    event.to = at(28, 2, 0);
    event.lasts = Some(30);
    assert_eq!(event.minutes_on(day(28)), Some((150, 180)));
    assert_eq!(event.last_day(), day(28));
    assert_eq!(event.minutes_on(day(27)), None);
    // An end at midnight is the day before's.
    let late = Entry::new(2, "Late", at(28, 22, 0), at(29, 0, 0));
    assert_eq!(late.last_day(), day(28));
    assert_eq!(late.minutes_on(day(28)), Some((1320, 1440)));
    assert!(!late.is_bar());
    // The day with 25 hours is a bar, one with 23 is not when it really lasts less than a day.
    let mut whole = Entry::new(3, "All", at(28, 0, 0), at(29, 0, 0));
    assert!(whole.is_bar());
    whole.lasts = Some(23 * 60);
    assert!(!whole.is_bar());
}

#[test]
fn moments_go_on_over_midnight_and_the_year() {
    let last = super::moment(Day::new(2026, 12, 31).expect("a day"), 23, 50);
    let next = last.plus_minutes(20);
    assert_eq!((next.day.year(), next.day.day()), (2027, 1));
    assert_eq!((next.time.hour(), next.time.minute()), (0, 10));
    assert_eq!(next.plus_minutes(-20), last);
    assert_eq!(next.since(last), 20);
    let slot = Slot::hours(last.day, 1410, 1440);
    assert_eq!(slot.to().day, next.day);
    assert_eq!(Slot::day(last.day).to(), slot.to());
}

#[test]
fn what_lasts_for_days_is_one_bar_over_them() {
    let events = [
        Entry::days(1, "Fair", day(20), day(23)),
        Entry::days(2, "Trip", day(26), day(31)),
        Entry::days(3, "Birthday", day(23), day(23)),
    ];
    on_page(View::Week, day(24), &events, |page| {
        let high = grid::head_height(&page);
        let size = Size::new(WIDE.width, high);
        let scene = grid::head(&page, size);
        let (fair, trip, birthday) = (place(&scene, 0), place(&scene, 1), place(&scene, 2));
        // It began in the week before, so it comes from the border, and goes to Tuesday.
        assert!((fair.x, fair.width) == (LEFT, 196.0), "{fair:?}");
        assert!((trip.x, trip.width) == (LEFT + 403.0, 297.0), "{trip:?}");
        assert!(
            close(birthday.y - fair.y, 24.0),
            "below what is there already"
        );
        assert!(close(birthday.x, LEFT + 103.0));
        // Two rows, the names and the gaps.
        assert_eq!(high, 34.0 + 48.0 + 6.0);
    });
    // A week of work leaves its last two days out.
    on_page(View::WorkWeek, day(24), &events, |page| {
        assert_eq!(events[1].columns(page.days), (4, 5));
        assert_eq!(events[0].columns(page.days), (-1, 1));
    });
}

#[test]
fn a_month_says_how_many_have_no_room() {
    let events: Vec<_> = (0..6)
        .map(|at| {
            super::entry(
                at,
                "Event",
                super::at(24, 8 + at, 0),
                super::at(24, 9 + at, 0),
            )
        })
        .collect();
    on_page(View::Month, day(24), &events, |mut page| {
        page.weeks = Some((Weekday::Monday, WeekRule::FourDays));
        // Five weeks with room for three rows each.
        let scene = month::month(&page, Size::new(726.0, 26.0 + 5.0 * 98.0));
        assert!(texts(&scene).contains(&"4 more"), "{:?}", texts(&scene));
        assert!(texts(&scene).contains(&"9"), "the first week of March");
        let shown = |at: usize| scene.place(|spot| spot == Spot::Event(at)).is_some();
        assert_eq!([0, 1, 2, 5].map(shown), [true, true, false, false]);
        let rest = scene.place(|spot| spot == Spot::Rest(day(24)));
        let rest = rest.expect("a place that says it");
        let hit = scene.hit(rest.center()).expect("a day");
        assert_eq!((hit.spot, hit.day), (Spot::Rest(day(24)), Some(day(24))));
        // Too low for a row: the count stands beside the number.
        let low = month::month(&page, Size::new(726.0, 26.0 + 5.0 * 40.0));
        assert!(texts(&low).contains(&"+6"));
        // The last days of the months round it, and the first one says which it is.
        assert!(texts(&scene).contains(&"first of 4"));
    });
}

#[test]
fn calendars_and_zones_stand_beside_each_other() {
    let mut other = entry(2, "Other", at(24, 9, 0), at(24, 10, 0));
    other.calendar = 1;
    let events = [entry(1, "Own", at(24, 9, 0), at(24, 10, 0)), other];
    let groups = [Group::default(), Group::default()];
    on_page(View::Days(1), day(24), &events, |page| {
        let zones = [Zone::new("There", |at| at.plus_minutes(-9 * 60))];
        let page = Page {
            calendars: &groups,
            parts: &[Some(0), Some(1)],
            zones: &zones,
            ..page
        };
        let scene = grid::hours(&page, Size::new(2.0 * LEFT + 212.0, WIDE.height));
        let (own, other) = (place(&scene, 0), place(&scene, 1));
        assert_eq!(own.y, other.y);
        assert!(close(other.x - own.x, 100.0));
        let hit = scene.hit(other.center()).expect("an event");
        assert_eq!((hit.spot, hit.calendar), (Spot::Event(1), Some(1)));
        // Eight in the evening of the day before is five here.
        assert_eq!(
            texts(&scene)
                .iter()
                .filter(|text| **text == "20:00")
                .count(),
            2
        );
    });
}

#[test]
fn the_pointer_meets_an_hour_and_what_lies_beside_the_days() {
    on_page(View::Week, day(24), &[], |page| {
        let scene = grid::hours(&page, WIDE);
        let hit = scene.hit(Point::new(LEFT + 250.0, 10.3 * 48.0));
        let hit = hit.expect("an hour");
        assert_eq!((hit.day, hit.minute(30)), (Some(day(24)), 600));
        assert_eq!(hit.minute(15), 615);
        assert_eq!(scene.beyond(LEFT - 1.0), Some(false));
        assert_eq!(scene.beyond(LEFT + 300.0), None);
        assert_eq!(scene.beyond(LEFT + 701.0), Some(true));
        assert!(scene.hit(Point::new(10.0, 10.0)).is_none());
    });
}

#[test]
fn hours_without_work_and_the_place_of_work_show() {
    let work = |_: Day| Work {
        place: Some("Studio".to_owned()),
        ..Work::new(Time::new(18, 0).expect("a time"), Time::MIN)
    };
    // Up to midnight.
    assert_eq!(work(day(24)).minutes(), Some((1080, 1440)));
    on_page(View::Days(1), day(24), &[], |page| {
        let page = Page {
            work: &work,
            ..page
        };
        let head = grid::head(&page, Size::new(500.0, grid::head_height(&page)));
        assert!(texts(&head).contains(&"Studio"));
        let narrow = grid::head(&page, Size::new(200.0, grid::head_height(&page)));
        assert!(!texts(&narrow).contains(&"Studio"));
    });
}

#[test]
fn the_list_has_each_day_with_events_in_their_order() {
    let events = [
        entry(1, "Late", at(24, 15, 0), at(24, 16, 0)),
        Entry::days(2, "Trip", day(23), day(24)),
        entry(3, "Early", at(24, 8, 0), at(24, 9, 0)),
    ];
    let shown: Vec<_> = events.iter().collect();
    let days = View::List.days(day(24), Weekday::Monday, |_| true);
    assert_eq!(
        rows(&shown, &days),
        [
            Row::Day(day(23)),
            Row::Event(1, day(23)),
            Row::Day(day(24)),
            Row::Event(1, day(24)),
            Row::Event(2, day(24)),
            Row::Event(0, day(24)),
        ]
    );
}

#[test]
fn a_title_that_is_written_keeps_its_end_in_sight() {
    let events = [entry(1, "Plan", at(24, 10, 0), at(24, 12, 0))];
    on_page(View::Week, day(24), &events, |mut page| {
        page.naming = Some((0, "Planning"));
        page.slot = Some(Slot::hours(day(25), 600, 660));
        page.typing = Some("New");
        let scene = grid::hours(&page, WIDE);
        let lines = scene.shapes.iter().filter_map(|shape| shape.words.as_ref());
        let lines: Vec<&str> = lines
            .filter(|words| words.room == Room::End)
            .map(|words| words.text.as_str())
            .collect();
        assert_eq!(lines, ["Planning|", "New|"]);
        assert!(!texts(&scene).contains(&"Plan"));
    });
}
