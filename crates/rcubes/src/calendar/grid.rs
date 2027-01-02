//! Days side by side over their hours, and what lasts a whole day in a strip above them. Several
//! calendars may stand beside each other, each with its days; the hours can be named in further time
//! zones.

use iced_core::alignment::Horizontal;
use iced_core::{Rectangle, Size};

use super::Moment;
use super::arrange::{columns, lanes};
use super::entry::DAY;
use super::month::{Bars, bars};
use super::page::Page;
use super::scene::{Face, Scene, Shape, Spot, Step, Tint, Words, rect};
use crate::date::Day;

/// The hours' names at the left for one zone, and the place of the scroll bar at the right.
const GUTTER: f32 = 74.0;
const SCROLLBAR: f32 = 12.0;
/// The days' names over the strip, and a calendar's over those.
const NAMES: f32 = 34.0;
const CALENDAR: f32 = 24.0;
/// The free place at a day's right: a press beside the events still meets the day.
const BESIDE: f32 = 8.0;
/// The rows of the strip that show at once.
const STRIP: usize = 5;
/// How near its border a press drags an event's start or end.
const EDGE: f32 = 5.0;
/// A day narrower than this has no room for words beside its name.
const ROOMY: f32 = 150.0;

/// The hours' names: a column for each zone.
pub(super) fn gutter<Key>(page: &Page<'_, Key>) -> f32 {
    GUTTER * page.scale() * (1 + page.zones.len()) as f32
}

/// A column: a day of one part.
struct Column {
    day: Day,
    part: Option<usize>,
    x: f32,
    /// The first of its part.
    first: bool,
}

/// The columns from left to right, and how wide each is.
fn places<Key>(page: &Page<'_, Key>, size: Size) -> (Vec<Column>, f32) {
    let left = gutter(page);
    let count = (page.days.len() * page.parts.len()).max(1);
    let width = (size.width - left - SCROLLBAR).max(0.0) / count as f32;
    let parts = page.parts.iter().flat_map(|part| {
        let days = page.days.iter().enumerate();
        days.map(|(at, day)| (*part, *day, at == 0))
    });
    let columns = parts.enumerate().map(|(at, (part, day, first))| Column {
        day,
        part,
        x: left + at as f32 * width,
        first,
    });
    (columns.collect(), width)
}

/// How high the line with the calendars' names is.
fn calendars_height<Key>(page: &Page<'_, Key>) -> f32 {
    if page.parts.iter().any(Option::is_some) {
        CALENDAR * page.scale()
    } else {
        0.0
    }
}

/// How high the names and the strip are.
pub(super) fn head_height<Key>(page: &Page<'_, Key>) -> f32 {
    let rows = page.parts.iter().filter_map(|part| {
        let spans = strip(page, *part).1;
        let bars = lanes(&spans, page.days.len());
        bars.iter().map(|bar| bar.lane + 1).max()
    });
    let rows = rows.max().unwrap_or(1).clamp(1, STRIP);
    calendars_height(page) + NAMES * page.scale() + rows as f32 * page.sizes.row + 6.0
}

/// The events of the strip of `part`, and the columns they take.
fn strip<Key>(page: &Page<'_, Key>, part: Option<usize>) -> (Vec<usize>, Vec<(i32, i32)>) {
    let events = page.entries.iter().enumerate();
    events
        .filter(|(_, entry)| entry.is_bar() && page.in_part(entry, part))
        .map(|(index, entry)| (index, entry.columns(page.days)))
        .unzip()
}

/// The zones' names over their hours, when there is more than one.
fn zones<Key>(page: &Page<'_, Key>, scene: &mut Scene, y: f32) {
    if page.zones.is_empty() {
        return;
    }
    let scale = page.scale();
    // That of the days stands next to them.
    let others = page.zones.iter().map(|zone| zone.name.as_str());
    let names: Vec<&str> = std::iter::once(page.zone).chain(others).collect();
    for (at, name) in names.iter().rev().enumerate() {
        let room = rect(
            4.0 + at as f32 * GUTTER * scale,
            y,
            GUTTER * scale - 12.0,
            NAMES * scale - 4.0,
        );
        let words = Words::small(*name, Tint::Quiet);
        scene.push(Shape::words(room, words.align(Horizontal::Right)));
    }
}

/// The days' names and numbers, and the strip.
pub(super) fn head<Key>(page: &Page<'_, Key>, size: Size) -> Scene {
    let mut scene = Scene::default();
    let scale = page.scale();
    let (columns, width) = places(page, size);
    let (calendar, names) = (CALENDAR * scale, NAMES * scale);
    let top = calendars_height(page);
    let under = top + names;
    // In a very narrow window not each day has room for its number.
    let every = ((14.0 * scale / width.max(1.0)).ceil() as usize).max(1);
    for (at, column) in columns.iter().enumerate() {
        let (day, x) = (column.day, column.x);
        if let Some(group) = column.part.and_then(|at| page.calendars.get(at))
            && column.first
        {
            let wide = width * page.days.len() as f32;
            let at = rect(x + 1.0, 1.0, wide - 2.0, calendar - 2.0);
            scene.push(Shape::fill(at, Tint::Fill(group.color.into())));
            let name =
                Words::small(group.name.clone(), Tint::Ink(group.color.into())).face(Face::Strong);
            let room = rect(x + 8.0, 1.0, wide - 12.0, calendar - 2.0);
            scene.push(Shape::words(room, name));
        }
        let today = day == page.now.day;
        let ink = if today { Tint::Accent } else { Tint::Text };
        if today {
            scene.push(Shape::fill(rect(x, top, width, 3.0), Tint::Accent));
        }
        let number = Words::small(day.day().to_string(), ink).face(Face::Strong);
        if width >= 8.0 + 20.0 * scale {
            let room = rect(x + 8.0, top + 4.0, 26.0 * scale, names - 4.0);
            scene.push(Shape::words(room, number.step(Step::Title)));
        } else if (at % page.days.len()).is_multiple_of(every) {
            let room = rect(x, top + 4.0, width * every as f32, names - 4.0);
            scene.push(Shape::words(room, number.align(Horizontal::Center)));
        }
        let name = Words::small(page.texts.weekday(day.weekday()), ink).step(Step::Text);
        let left = 8.0 + 28.0 * scale;
        let room = rect(x + left, top + 5.0, width - left - 4.0, names - 4.0);
        scene.push(Shape::words(room, name));
        // Where the day is worked.
        let place = (page.work)(day)
            .place
            .filter(|place| !place.is_empty() && width >= ROOMY * scale);
        if let Some(place) = place {
            let left = 8.0 + 68.0 * scale;
            let room = rect(x + left, top + 5.0, width - left - 8.0, names - 4.0);
            let place = Words::small(place, Tint::Quiet).align(Horizontal::Right);
            scene.push(Shape::words(room, place));
        }
        let below = rect(x, under, width, size.height - under);
        if is_taken(page, column) {
            scene.push(Shape::fill(below, Tint::Taken));
        } else if today {
            scene.push(Shape::fill(below, Tint::Today));
        }
        let border = rect(x, if column.first { 0.0 } else { under }, 1.0, size.height);
        scene.push(Shape::fill(border, Tint::Line));
        if let Some(calendar) = column.part {
            scene.spot(rect(x, 0.0, width, size.height), Spot::Of(calendar));
        }
        scene.spot(rect(x, 0.0, width, under), Spot::Name(day));
        scene.spot(below, Spot::Day(day));
    }
    zones(page, &mut scene, top + 4.0);
    let label = Words::small(page.texts.all_day(), Tint::Quiet).align(Horizontal::Right);
    let left = gutter(page);
    let room = rect(2.0, under, left - 10.0, page.sizes.row);
    scene.push(Shape::words(room, label));
    scene.push(Shape::fill(
        rect(0.0, size.height - 1.0, size.width, 1.0),
        Tint::Line,
    ));
    let wide = width * page.days.len() as f32;
    for (at, part) in page.parts.iter().enumerate() {
        let (events, spans) = strip(page, *part);
        let of = Bars {
            days: page.days,
            events: &events,
            spans: &spans,
            at: rect(
                left + at as f32 * wide,
                under + 2.0,
                wide,
                size.height - under - 6.0,
            ),
        };
        bars(page, &mut scene, &of);
    }
    typing_strip(page, &mut scene, &columns, width, under + 2.0);
    scene
}

/// How high the hours are.
pub(super) fn hours_height<Key>(page: &Page<'_, Key>) -> f32 {
    DAY as f32 * page.minute()
}

/// The hours' lines and names, in every zone.
fn lines<Key>(page: &Page<'_, Key>, scene: &mut Scene, size: Size, right: f32) {
    let minute = size.height / DAY as f32;
    let (left, scale) = (gutter(page), page.scale());
    for at in 1..DAY / page.grid {
        let from = at * page.grid;
        let line = rect(left, from as f32 * minute, right - left, 1.0);
        let ink = if from % 60 == 0 {
            Tint::Line
        } else {
            Tint::Faint
        };
        scene.push(Shape::fill(line, ink));
    }
    let count = page.zones.len();
    for hour in 1..24 {
        let y = (hour * 60) as f32 * minute;
        let at = Moment::midnight(page.day).plus_minutes(hour * 60);
        let mut name = |column: usize, at: Moment| {
            let words = Words::small(page.texts.time(at.time), Tint::Quiet);
            let room = rect(
                2.0 + column as f32 * GUTTER * scale,
                y - 8.0 * scale,
                GUTTER * scale - 10.0,
                16.0 * scale,
            );
            scene.push(Shape::words(room, words.align(Horizontal::Right)));
        };
        name(count, at);
        for (place, zone) in page.zones.iter().enumerate() {
            name(count - 1 - place, (zone.clock)(at));
        }
    }
}

/// The hours and what is in them.
pub(super) fn hours<Key>(page: &Page<'_, Key>, size: Size) -> Scene {
    let mut scene = Scene::default();
    let (columns, width) = places(page, size);
    let minute = size.height / DAY as f32;
    for column in &columns {
        // What is not worked is shaded.
        let mut off = |from: i32, to: i32| {
            let high = (to - from) as f32 * minute;
            let at = rect(column.x, from as f32 * minute, width, high);
            scene.push(Shape::fill(at, Tint::Off));
        };
        if let Some((from, to)) = (page.work)(column.day).minutes() {
            off(0, from);
            off(to, DAY);
        } else {
            off(0, DAY);
        }
        if column.day == page.now.day {
            let at = rect(column.x, 0.0, width, size.height);
            scene.push(Shape::fill(at, Tint::Today));
        }
    }
    let right = size.width - SCROLLBAR;
    lines(page, &mut scene, size, right);
    let now = page.now.day;
    let now_y = page.now.minute() as f32 * minute;
    if page.days.contains(&now) {
        // The line of now goes on over the other days, faint and under what stands there.
        let left = gutter(page);
        let line = rect(left, now_y, right - left, 1.0);
        scene.push(Shape::fill(line, Tint::NowFaint));
    }
    for column in &columns {
        let (day, x) = (column.day, column.x);
        scene.push(Shape::fill(rect(x, 0.0, 1.0, size.height), Tint::Line));
        if let Some(calendar) = column.part {
            scene.spot(rect(x, 0.0, width, size.height), Spot::Of(calendar));
        }
        scene.spot(rect(x, 0.0, width, size.height), Spot::Hours(day));
        let taken = slot(page, &mut scene, column, width, minute);
        events(page, &mut scene, column, width, minute);
        // The box a title is written into stands over what is there.
        if let Some(at) = taken {
            page.typing_box(&mut scene, at);
        }
        if day == now {
            let line = rect(x, now_y - 1.0, width, 2.0);
            scene.push(Shape::fill(line, Tint::Now));
            let dot = rect(x - 4.0, now_y - 4.0, 8.0, 8.0);
            scene.push(Shape::fill(dot, Tint::Now).round(4.0));
        }
    }
    scene
}

/// Whether the slot may stand in `column`: in every one, or in its calendar's.
fn is_slots<Key>(page: &Page<'_, Key>, column: &Column) -> bool {
    let calendar = page.slot.and_then(|slot| slot.calendar);
    column.part.is_none() || calendar.is_none() || column.part == calendar
}

fn is_taken<Key>(page: &Page<'_, Key>, column: &Column) -> bool {
    page.is_taken(column.day) && is_slots(page, column)
}

/// The hours taken for a new event, and where they are.
fn slot<Key>(
    page: &Page<'_, Key>,
    scene: &mut Scene,
    column: &Column,
    width: f32,
    minute: f32,
) -> Option<Rectangle> {
    let slot = page.slot.filter(|slot| slot.first == column.day)?;
    let (from, to) = slot.span().filter(|_| is_slots(page, column))?;
    let at = rect(
        column.x + 1.0,
        from as f32 * minute,
        width - 1.0,
        (to - from) as f32 * minute,
    );
    scene.push(Shape::fill(at, Tint::Taken).edged(Tint::Accent, 1.0));
    Some(at)
}

/// The box a title is written into over the whole days taken, in the strip's first row.
fn typing_strip<Key>(
    page: &Page<'_, Key>,
    scene: &mut Scene,
    columns: &[Column],
    width: f32,
    y: f32,
) {
    let taken = columns.iter().filter(|column| is_taken(page, column));
    let (left, right) = taken.fold((f32::MAX, f32::MIN), |(left, right), column| {
        (left.min(column.x), right.max(column.x + width))
    });
    if left < right {
        let at = rect(left + 2.0, y, right - left - 4.0, page.sizes.row - 2.0);
        page.typing_box(scene, at);
    }
}

/// The events of one column, those that overlap side by side.
fn events<Key>(page: &Page<'_, Key>, scene: &mut Scene, column: &Column, width: f32, minute: f32) {
    let (day, x) = (column.day, column.x);
    let (which, taken): (Vec<usize>, Vec<(i32, i32)>) = page
        .entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| !entry.is_bar() && page.in_part(entry, column.part))
        .filter_map(|(index, entry)| Some((index, entry.minutes_on(day)?)))
        .unzip();
    // One line of words is the least an event is high.
    let line = page.sizes.line();
    let least = ((line + 3.0) / minute).ceil() as i32;
    let columns = columns(&taken, least);
    for ((index, (start, end)), column) in which.iter().zip(&taken).zip(columns) {
        let entry = page.entries[*index];
        let start_at = (*start).min(DAY - least);
        let end_at = (*end).max(start_at + least);
        let share = |count: usize| (width - BESIDE) * count as f32 / column.of as f32;
        let at = rect(
            x + 2.0 + share(column.at),
            start_at as f32 * minute + 1.0,
            share(column.wide) - 2.0,
            (end_at - start_at) as f32 * minute - 1.0,
        );
        let begins = day == entry.from.day;
        let title = page.title(entry);
        let several = at.height >= 2.0 * line + 4.0;
        let words = match (entry.place.as_str(), several) {
            ("", _) => title,
            (place, true) => format!("{title}\n{place}"),
            (place, false) => format!("{title}, {place}"),
        };
        page.block(scene, *index, at, begins, words);
        if at.height >= 3.0 * EDGE && !entry.locked {
            if begins {
                scene.spot(rect(at.x, at.y, at.width, EDGE), Spot::Start(*index));
            }
            if day == entry.last_day() {
                let edge = rect(at.x, at.y + at.height - EDGE, at.width, EDGE);
                scene.spot(edge, Spot::End(*index));
            }
        }
    }
}
