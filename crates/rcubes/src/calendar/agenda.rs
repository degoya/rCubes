//! The list: the events of a month day by day, one row each.

use iced_core::Size;

use super::entry::{Entry, between};
use super::page::{Page, ground};
use super::scene::{Face, Scene, Shape, Spot, Step, Tint, Words, rect};
use crate::date::Day;

/// A day's heading.
const HEADING: f32 = 30.0;

/// One row of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Row {
    Day(Day),
    Event(usize, Day),
}

impl Row {
    /// The day that it stands under.
    pub fn day(self) -> Day {
        match self {
            Self::Day(day) | Self::Event(_, day) => day,
        }
    }
}

/// Every day of `days` with events, and its events in their order; what lasts for days stands under
/// each of them.
pub(super) fn rows<Key>(entries: &[&Entry<Key>], days: &[Day]) -> Vec<Row> {
    let mut on: Vec<Vec<usize>> = vec![Vec::new(); days.len()];
    for (index, entry) in entries.iter().enumerate() {
        let (from, to) = entry.columns(days);
        for day in from.max(0)..=to.min(days.len() as i32 - 1) {
            on[day as usize].push(index);
        }
    }
    let mut out = Vec::new();
    for (day, mut events) in days.iter().zip(on) {
        if events.is_empty() {
            continue;
        }
        events.sort_by_key(|index| entries[*index].order(*day));
        out.push(Row::Day(*day));
        out.extend(events.into_iter().map(|index| Row::Event(index, *day)));
    }
    out
}

fn height_of<Key>(page: &Page<'_, Key>, row: Row) -> f32 {
    match row {
        Row::Day(_) => HEADING * page.scale(),
        Row::Event(..) => page.sizes.row + 6.0,
    }
}

/// How high the list is.
pub(super) fn height<Key>(page: &Page<'_, Key>, rows: &[Row]) -> f32 {
    rows.iter().map(|row| height_of(page, *row)).sum::<f32>() + 12.0
}

/// From when to when, as the list and whoever reads it aloud say it: times on one day, days and times
/// over several.
pub(super) fn when<Key, Of>(page: &Page<'_, Key>, entry: &Entry<Of>) -> String {
    let texts = page.texts;
    let (first, last) = (entry.from.day, entry.last_day());
    match (entry.whole, between(first, last) == 0) {
        (true, true) => texts.all_day(),
        (true, false) => format!("{} - {}", texts.date(first), texts.date(last)),
        (false, true) => format!(
            "{} - {}",
            texts.time(entry.from.time),
            texts.time(entry.to.time)
        ),
        (false, false) => format!(
            "{} {} - {} {}",
            texts.date(first),
            texts.time(entry.from.time),
            texts.date(entry.to.day),
            texts.time(entry.to.time)
        ),
    }
}

/// The list of `rows`.
pub(super) fn list<Key>(page: &Page<'_, Key>, rows: &[Row], size: Size) -> Scene {
    let mut scene = Scene::default();
    let scale = page.scale();
    let width = size.width - 12.0;
    let mut y = 0.0;
    for row in rows {
        let high = height_of(page, *row);
        match *row {
            Row::Day(day) => {
                let today = day == page.now.day;
                let ink = if today { Tint::Accent } else { Tint::Text };
                let words = Words::small(page.texts.day(day), ink)
                    .step(Step::Text)
                    .face(Face::Strong);
                scene.spot(rect(0.0, y, width, high), Spot::Day(day));
                let room = rect(12.0, y + 4.0, width - 16.0, high - 4.0);
                scene.push(Shape::words(room, words));
            }
            Row::Event(index, day) => {
                let entry = page.entries[index];
                let at = rect(4.0, y, width - 4.0, high);
                if page.chosen.contains(&index) {
                    scene.push(Shape::fill(at, Tint::Taken).round(4.0));
                }
                let block = rect(12.0, y + 6.0, 22.0, high - 12.0);
                ground(&mut scene, block, entry, page.shade(entry), (true, false));
                let inner = width - 50.0;
                // The day is its heading's: only what lasts for days says from when to when.
                let first = (inner * 0.26).clamp(90.0 * scale, 240.0 * scale);
                let second = (inner - first) * 0.6;
                let cell = |x: f32, wide: f32| rect(42.0 + x, y, wide - 8.0, high);
                let grey = |words: String| Words::small(words, Tint::Quiet).step(Step::Text);
                scene.push(Shape::words(cell(0.0, first), grey(when(page, entry))));
                let mut room = cell(first, second);
                let sign = 16.0 * scale;
                let mut signs = rect(room.x, y + (high - sign) / 2.0, room.width, sign);
                page.signs(&mut scene, entry, &mut signs, Tint::Quiet);
                room.width = signs.width;
                if let Some(text) = page.named(index) {
                    let at = rect(room.x, y + 2.0, room.width, high - 4.0);
                    page.line_box(&mut scene, at, text);
                } else {
                    let title = Words::small(page.title(entry), Tint::Text).step(Step::Text);
                    scene.push(Shape::words(room, title));
                }
                let place = cell(first + second, inner - first - second);
                scene.push(Shape::words(place, grey(entry.place.clone())));
                scene.spot(at, Spot::Day(day));
                scene.spot(at, Spot::Event(index));
            }
        }
        y += high;
    }
    scene
}
