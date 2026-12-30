//! The month: whole weeks, each day's events in rows, what lasts for days as one bar over them. The
//! strip over the hours draws its bars the same way.

use iced_core::alignment::Horizontal;
use iced_core::{Rectangle, Size};

use super::arrange::{Bar, lanes};
use super::page::Page;
use super::scene::{Face, Scene, Shape, Spot, Step, Tint, Words, rect};
use crate::date::Day;

/// The weekdays' names over the weeks.
const NAMES: f32 = 26.0;
/// The weeks' numbers at the left, when they show.
const WEEKS: f32 = 26.0;
/// The day's number at the top of its cell.
const NUMBER: f32 = 24.0;
/// How many events a day has, beside its number.
const COUNT: f32 = 24.0;

/// A row of days with their bars.
pub(super) struct Bars<'a> {
    pub days: &'a [Day],
    /// The events' places in the page, and their days' places among `days`.
    pub events: &'a [usize],
    pub spans: &'a [(i32, i32)],
    /// Where the bars stand: all days wide.
    pub at: Rectangle,
}

/// The bars that are drawn in `rows` rows, and how many of each day are not: their place is the last
/// row's, which says so. A bar of the last row stands when no day it takes needs the place.
fn cut(all: &[Bar], days: usize, rows: usize) -> (Vec<Bar>, Vec<usize>) {
    let last = rows.saturating_sub(1);
    let mut over = vec![false; days];
    for bar in all.iter().filter(|bar| bar.lane >= rows) {
        over[bar.from..=bar.to].fill(true);
    }
    let stays = |bar: &Bar| {
        bar.lane < last || bar.lane == last && !over[bar.from..=bar.to].iter().any(|over| *over)
    };
    let mut hidden = vec![0; days];
    let mut drawn = Vec::new();
    for bar in all {
        if stays(bar) {
            drawn.push(*bar);
        } else {
            for day in &mut hidden[bar.from..=bar.to] {
                *day += 1;
            }
        }
    }
    (drawn, hidden)
}

/// Draws a row of days' events.
pub(super) fn bars<Key>(page: &Page<'_, Key>, scene: &mut Scene, of: &Bars<'_>) {
    let days = of.days.len();
    let row = page.sizes.row;
    let width = of.at.width / days.max(1) as f32;
    let rows = ((of.at.height / row + 0.05).floor().max(1.0)) as usize;
    let all = lanes(of.spans, days);
    let (drawn, mut hidden) = cut(&all, days, rows);
    let last = |day: usize| {
        rect(
            of.at.x + day as f32 * width + 6.0,
            of.at.y + (rows - 1) as f32 * row,
            width - 10.0,
            row - 2.0,
        )
    };
    // A title is written where it can be read, also when its event has no row of its own.
    let named = |bar: &&Bar| page.named(of.events[bar.event]).is_some();
    if !drawn.iter().any(|bar| named(&bar))
        && let Some(bar) = all.iter().find(named)
        && let Some(text) = page.named(of.events[bar.event])
    {
        hidden[bar.from] = 0;
        page.line_box(scene, last(bar.from), text);
        scene.spot(last(bar.from), Spot::Event(of.events[bar.event]));
    }
    for bar in drawn {
        let index = of.events[bar.event];
        let entry = page.entries[index];
        // Up to the day's border where it goes on.
        let left = if bar.before { 0.0 } else { 3.0 };
        let right = if bar.after { 0.0 } else { 4.0 };
        let at = rect(
            of.at.x + bar.from as f32 * width + left,
            of.at.y + bar.lane as f32 * row,
            (bar.to - bar.from + 1) as f32 * width - left - right,
            row - 2.0,
        );
        let title = page.title(entry);
        let words = if entry.whole || bar.before {
            title
        } else {
            format!("{} {title}", page.texts.time(entry.from.time))
        };
        page.block(scene, index, at, !bar.before, words);
    }
    let hidden = hidden.into_iter().enumerate();
    for (at, count) in hidden.filter(|(_, count)| *count > 0) {
        let room = last(at);
        let words = Words::small(page.texts.more(count), Tint::Quiet);
        scene.push(Shape::words(room, words));
        if let Some(day) = of.days.get(at) {
            scene.spot(room, Spot::Rest(*day));
        }
    }
}

/// The weeks are too low for a row under the numbers: how many events a day has stands beside its
/// number, and a title is written over it.
fn beside<Key>(page: &Page<'_, Key>, scene: &mut Scene, of: &Bars<'_>) {
    let scale = page.scale();
    let width = of.at.width / of.days.len().max(1) as f32;
    let place = |at: usize| {
        let x = of.at.x + at as f32 * width;
        rect(x + 4.0, of.at.y + 3.0, width - 8.0, NUMBER * scale - 4.0)
    };
    for (at, day) in of.days.iter().enumerate() {
        let of_day = |(from, to): &&(i32, i32)| (*from..=*to).contains(&(at as i32));
        let count = of.spans.iter().filter(of_day).count();
        if count > 0 {
            let whole = place(at);
            let wide = COUNT * scale;
            let room = rect(whole.x + whole.width - wide, whole.y, wide, whole.height);
            let words = Words::small(format!("+{count}"), Tint::Quiet);
            scene.push(Shape::words(room, words.align(Horizontal::Right)));
            scene.spot(room, Spot::Rest(*day));
        }
    }
    let mut events = of.events.iter().zip(of.spans);
    let named = events.find_map(|(index, span)| Some((*index, span.0, page.named(*index)?)));
    if let Some((index, from, text)) = named {
        let at = place(usize::try_from(from).unwrap_or(0));
        page.line_box(scene, at, text);
        scene.spot(at, Spot::Event(index));
    }
}

/// The whole month.
pub(super) fn month<Key>(page: &Page<'_, Key>, size: Size) -> Scene {
    let mut scene = Scene::default();
    let scale = page.scale();
    let (names, numbers) = (NAMES * scale, NUMBER * scale);
    let weeks = page.days.len().div_ceil(7).max(1);
    let left = page.weeks.map_or(0.0, |_| WEEKS * scale);
    let width = (size.width - left) / 7.0;
    let height = (size.height - names) / weeks as f32;
    for (at, day) in page.days.iter().take(7).enumerate() {
        let words = Words::small(page.texts.weekday(day.weekday()), Tint::Quiet);
        let room = rect(left + at as f32 * width + 8.0, 0.0, width - 12.0, names);
        scene.push(Shape::words(room, words));
    }
    for (week, days) in page.days.chunks(7).enumerate() {
        let y = names + week as f32 * height;
        for (at, day) in days.iter().enumerate() {
            let at = rect(left + at as f32 * width, y, width, height);
            cell(page, &mut scene, *day, at);
        }
        if let Some((first, rule)) = page.weeks {
            let number = days[0].week(first, rule).to_string();
            let words = Words::small(number, Tint::Quiet).align(Horizontal::Center);
            scene.push(Shape::words(rect(0.0, y + 3.0, left, numbers - 4.0), words));
            scene.push(Shape::fill(rect(0.0, y, left, 1.0), Tint::Line));
        }
        let (events, spans): (Vec<usize>, Vec<(i32, i32)>) = page
            .entries
            .iter()
            .enumerate()
            .map(|(index, entry)| (index, entry.columns(days)))
            .filter(|(_, (from, to))| from <= to)
            .unzip();
        let room = height - numbers - 2.0;
        let low = room < page.sizes.row - 2.0;
        let top = if low { y } else { y + numbers };
        let of = Bars {
            days,
            events: &events,
            spans: &spans,
            at: rect(left, top, size.width - left, room),
        };
        if low {
            beside(page, &mut scene, &of);
        } else {
            bars(page, &mut scene, &of);
        }
    }
    scene
}

/// A day's cell: its number, shaded outside the month.
fn cell<Key>(page: &Page<'_, Key>, scene: &mut Scene, day: Day, at: Rectangle) {
    let outside = day.month() != page.day.month();
    let taken = page.is_taken(day);
    if taken {
        scene.push(Shape::fill(at, Tint::Taken));
    } else if outside {
        scene.push(Shape::fill(at, Tint::Off));
    }
    scene.push(Shape::fill(rect(at.x, at.y, at.width, 1.0), Tint::Line));
    if at.x > 0.5 {
        scene.push(Shape::fill(rect(at.x, at.y, 1.0, at.height), Tint::Line));
    }
    let today = day == page.now.day;
    if today {
        if !taken {
            scene.push(Shape::fill(at, Tint::Today));
        }
        scene.push(Shape::fill(rect(at.x, at.y, at.width, 3.0), Tint::Accent));
    }
    let ink = match (today, outside) {
        (true, _) => Tint::Accent,
        (_, true) => Tint::Quiet,
        _ => Tint::Text,
    };
    // The first of a month says which.
    let number = if day.day() == 1 {
        page.texts.first_of_month(day)
    } else {
        day.day().to_string()
    };
    let face = if today { Face::Strong } else { Face::Usual };
    let words = Words::small(number, ink).step(Step::Text).face(face);
    let height = NUMBER * page.scale();
    let room = rect(at.x + 8.0, at.y + 3.0, at.width - 12.0, height - 4.0);
    scene.spot(at, Spot::Day(day));
    scene.push(Shape::words(room, words));
    let name = rect(at.x, at.y, (34.0 * page.scale()).min(at.width), height);
    scene.spot(name, Spot::Name(day));
}
