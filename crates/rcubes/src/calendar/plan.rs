//! A plan: one day from left to right, with a row for each calendar, so that free time in all of them is
//! seen at once. Below them stand people whose time the program knows.

use super::Group;
use super::arrange::columns;
use super::entry::{DAY, Entry};
use super::page::{Page, ground};
use super::scene::{Face, Scene, Shade, Shape, Spot, Step, Tint, Words, rect};

/// The names at the left, and the hours over the rows.
const NAMES: f32 = 150.0;
const HOURS: f32 = 28.0;
/// The place of the scroll bar at the right.
const SCROLLBAR: f32 = 12.0;
/// What is free round the events of a row.
const ROUND: f32 = 4.0;
/// The least an event is wide, and the least its title is while somebody writes it.
const LEAST: f32 = 18.0;
const WRITTEN: f32 = 160.0;
/// How high the thin line with somebody's whole days is.
const WHOLE: f32 = 14.0;
/// How near its border a press drags an event's begin or end.
const EDGE: f32 = 5.0;
/// The hours that always show.
const USUAL: (i32, i32) = (7 * 60, 19 * 60);

/// Somebody whose time stands in a plan below the calendars, see [`Calendar::people`](super::Calendar::people).
/// It only shows: nobody can choose or move it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Person {
    /// The name, or an address.
    pub name: String,
    /// What takes the time. Without a title it says how the time counts.
    pub taken: Vec<Entry<()>>,
    /// What there is to say in the row, such as that nothing is known.
    pub note: Option<String>,
}

impl Person {
    /// Somebody with what takes the time.
    pub fn new(name: impl Into<String>, taken: Vec<Entry<()>>) -> Self {
        Self {
            name: name.into(),
            taken,
            note: None,
        }
    }
}

/// What stands in the row of a calendar.
struct Row {
    part: Option<usize>,
    /// The events in the order of their begin: which, from when to when, and in which line of the row.
    events: Vec<(usize, (i32, i32), usize)>,
    y: f32,
    high: f32,
}

/// Where everything is, for a width.
pub(super) struct Rows {
    rows: Vec<Row>,
    /// Where each of the people begins, and how high it is.
    people: Vec<(f32, f32)>,
    /// The first and the last minute that show.
    from: i32,
    to: i32,
    /// Where the hours begin, and how wide they are.
    left: f32,
    wide: f32,
    /// How high all of it is.
    pub height: f32,
}

/// The whole hours that show: the usual ones, those worked, and those with something in them. They only
/// become more while the day stays, and what is dragged counts where it was, or the hours would run away below
/// the pointer.
pub(super) fn span<Key>(page: &Page<'_, Key>) -> (i32, i32) {
    let own = page
        .settled
        .iter()
        .filter_map(|one| one.minutes_on(page.day));
    let people = page.people.iter().flat_map(|one| &one.taken);
    let people = people.filter_map(|one| one.minutes_on(page.day));
    let slot = page.slot.filter(|slot| slot.first == page.day);
    let slot = slot.and_then(|slot| slot.span());
    let all = own.chain(people).filter(|taken| *taken != (0, DAY));
    let all = all.chain((page.work)(page.day).minutes()).chain(slot);
    let before = page.hours.unwrap_or(USUAL);
    let (from, to) = all.fold(before, |(from, to), one| (from.min(one.0), to.max(one.1)));
    (from / 60 * 60, ((to + 59) / 60 * 60).min(DAY))
}

impl Rows {
    pub fn new<Key>(page: &Page<'_, Key>, width: f32) -> Self {
        let (from, to) = span(page);
        let named = page.parts.iter().any(Option::is_some) || !page.people.is_empty();
        let left = if named {
            (NAMES * page.scale()).min(width * 0.35)
        } else {
            0.0
        };
        let wide = (width - left - SCROLLBAR).max(1.0);
        let least = (LEAST * (to - from) as f32 / wide).ceil() as i32;
        // All at once, because there may be many rows and many events.
        let mut of: Vec<Vec<(usize, (i32, i32))>> = vec![Vec::new(); page.parts.len()];
        let all_in_one = page.parts == [None];
        for (index, entry) in page.entries.iter().enumerate() {
            let row = if all_in_one { 0 } else { entry.calendar };
            if let (Some(row), Some(taken)) = (of.get_mut(row), entry.minutes_on(page.day)) {
                row.push((index, taken));
            }
        }
        let mut y = 0.0;
        let rows = page.parts.iter().zip(of).map(|(part, events)| {
            // At the right end a short one is moved back, so that it keeps its width.
            let begin = |(from, until): (i32, i32)| (from.min(to - least), until);
            let taken: Vec<_> = events.iter().map(|event| begin(event.1)).collect();
            let places = columns(&taken, least);
            let lines = places.iter().map(|place| place.at + 1).max().unwrap_or(1);
            let high = lines.max(2) as f32 * page.sizes.row + 2.0 * ROUND;
            let events = events.into_iter().zip(places);
            let mut events: Vec<_> = events
                .map(|((index, taken), place)| (index, taken, place.at))
                .collect();
            events.sort_by_key(|event| (event.1.0, event.2));
            y += high;
            Row {
                part: *part,
                events,
                y: y - high,
                high,
            }
        });
        let rows = rows.collect();
        let people = page.people.iter().map(|one| {
            let whole = one.taken.iter().any(|one| one.whole && one.is_on(page.day));
            let whole = if whole { WHOLE * page.scale() } else { 0.0 };
            let high = page.sizes.row + 2.0 * ROUND + whole;
            y += high;
            (y - high, high)
        });
        let people = people.collect();
        Self {
            rows,
            people,
            from,
            to,
            left,
            wide,
            height: y + 1.0,
        }
    }

    /// Where a minute of the day is, or the nearest that shows.
    fn x(&self, minute: i32) -> f32 {
        let minute = minute.clamp(self.from, self.to) - self.from;
        self.left + self.wide * minute as f32 / (self.to - self.from) as f32
    }

    /// The events of each row, in the order of their begin, with the calendar and the place of the row.
    pub fn told(&self) -> impl Iterator<Item = (Option<usize>, iced_core::Rectangle, Vec<usize>)> {
        self.rows.iter().map(|row| {
            let at = rect(0.0, row.y, self.left + self.wide, row.high);
            let events = row.events.iter().map(|event| event.0).collect();
            (row.part, at, events)
        })
    }

    /// Where the row of each of the people is.
    pub fn told_people(&self) -> impl Iterator<Item = iced_core::Rectangle> {
        let wide = self.left + self.wide;
        let places = self.people.iter();
        places.map(move |(y, high)| rect(0.0, *y, wide, *high))
    }

    /// Where something is that takes these minutes, in a row at `y`.
    pub fn taken(&self, (from, to): (i32, i32), y: f32, high: f32) -> iced_core::Rectangle {
        let x = self.x(from).min(self.left + self.wide - LEAST);
        rect(x + 1.0, y, (self.x(to) - x - 2.0).max(LEAST), high)
    }
}

/// How high the names of the hours are.
pub(super) fn head_height<Key>(page: &Page<'_, Key>) -> f32 {
    HOURS * page.scale()
}

/// The names of the hours, which stay where they are while the rows scroll.
pub(super) fn head<Key>(page: &Page<'_, Key>, rows: &Rows, size: iced_core::Size) -> Scene {
    let mut scene = Scene::default();
    let hour = rows.wide * 60.0 / (rows.to - rows.from) as f32;
    // In a narrow window not each hour has room for its name.
    let every = (44.0 * page.scale() / hour).ceil().max(1.0) as i32;
    for (at, name) in (rows.from / 60..=rows.to / 60).enumerate() {
        let x = rows.x(name * 60);
        let line = rect(x, size.height - 6.0, 1.0, 6.0);
        scene.push(Shape::fill(line, Tint::Line));
        if at as i32 % every == 0 && name * 60 < rows.to {
            let time = super::Moment::midnight(page.day).plus_minutes(name * 60);
            let words = Words::small(page.texts.time(time.time), Tint::Quiet);
            let room = rect(x + 4.0, 2.0, hour * every as f32 - 6.0, size.height - 6.0);
            scene.push(Shape::words(room, words));
        }
    }
    scene
}

/// The rows.
pub(super) fn plan<Key>(page: &Page<'_, Key>, rows: &Rows, size: iced_core::Size) -> Scene {
    let mut scene = Scene {
        along: true,
        ..Scene::default()
    };
    let work = (page.work)(page.day)
        .minutes()
        .unwrap_or((rows.to, rows.to));
    for (from, to) in [(rows.from, work.0), (work.1, rows.to)] {
        let (from, to) = (rows.x(from), rows.x(to));
        scene.push(Shape::fill(
            rect(from, 0.0, to - from, size.height),
            Tint::Off,
        ));
    }
    for hour in rows.from / 60..=rows.to / 60 {
        let line = rect(rows.x(hour * 60), 0.0, 1.0, size.height);
        scene.push(Shape::fill(line, Tint::Line));
    }
    let right = rows.left + rows.wide;
    let mut written = None;
    for row in &rows.rows {
        scene.push(Shape::fill(rect(0.0, row.y, right, 1.0), Tint::Line));
        if let Some(group) = row.part.and_then(|part| page.calendars.get(part)) {
            name(&mut scene, rows, row, group);
        }
        let all = rect(rows.left, row.y, rows.wide, row.high);
        if let Some(part) = row.part {
            scene.spot(all, Spot::Of(part));
        }
        let (day, from, to) = (page.day, rows.from, rows.to);
        scene.spot(all, Spot::Along { day, from, to });
        let slot = page
            .slot
            .filter(|slot| (row.part.is_none() || slot.calendar == row.part) && slot.has(day));
        if let Some(slot) = slot {
            let (from, to) = slot.span().unwrap_or((rows.from, rows.to));
            let (from, to) = (rows.x(from), rows.x(to));
            let at = rect(from, row.y + 1.0, to - from, row.high - 1.0);
            scene.push(Shape::fill(at, Tint::Taken).edged(Tint::Accent, 1.0));
        }
        // From the last one on, so that each knows how much is free behind it.
        let mut free = vec![right; row.events.len()];
        for (index, taken, line) in row.events.iter().rev() {
            let y = row.y + ROUND + *line as f32 * page.sizes.row;
            let at = rows.taken(*taken, y, page.sizes.row - 2.0);
            let behind = at.x + at.width + 4.0;
            let beside = rect(behind, at.y, free[*line] - behind - 4.0, at.height);
            free[*line] = at.x;
            if page.named(*index).is_some() {
                let wide = at.width.max(WRITTEN * page.scale()).min(rows.wide);
                written = Some((*index, rect(at.x.min(right - wide), at.y, wide, at.height)));
                continue;
            }
            event(page, &mut scene, *index, at, beside);
        }
    }
    people(page, &mut scene, rows);
    let now = page.now.minute();
    if page.now.day == page.day && (rows.from..rows.to).contains(&now) {
        let line = rect(rows.x(now) - 1.0, 0.0, 2.0, size.height);
        scene.push(Shape::fill(line, Tint::Now));
    }
    // The title that somebody writes stands over what is there.
    if let Some((index, at)) = written {
        page.block(&mut scene, index, at, true, String::new());
    }
    scene
}

/// The name of a calendar before its row.
fn name(scene: &mut Scene, rows: &Rows, row: &Row, group: &Group) {
    let bar = rect(8.0, row.y + 8.0, 4.0, row.high - 16.0);
    let shade = Shade::from(group.color);
    scene.push(Shape::fill(bar, Tint::Edge(shade)).round(2.0));
    let name = Words::small(group.name.clone(), Tint::Text)
        .step(Step::Text)
        .face(Face::Strong);
    let room = rect(20.0, row.y, rows.left - 28.0, row.high);
    scene.push(Shape::words(room, name));
}

/// An event in its row. A short one has its title beside it, where there is more room.
fn event<Key>(
    page: &Page<'_, Key>,
    scene: &mut Scene,
    index: usize,
    at: iced_core::Rectangle,
    beside: iced_core::Rectangle,
) {
    let entry = page.entries[index];
    let title = page.title(entry);
    let words = match entry.place.as_str() {
        "" => title,
        place => format!("{title}, {place}"),
    };
    let begins = page.day == entry.from.day;
    page.block(scene, index, at, begins, words);
    if let Some(words) = scene.shapes.last_mut().and_then(|one| one.words.as_mut()) {
        words.beside = Some(beside);
    }
    if at.width >= 3.0 * EDGE && !entry.locked && !entry.whole {
        if begins {
            scene.spot(rect(at.x, at.y, EDGE, at.height), Spot::Start(index));
        }
        if page.day == entry.last_day() {
            let edge = rect(at.x + at.width - EDGE, at.y, EDGE, at.height);
            scene.spot(edge, Spot::End(index));
        }
    }
}

/// The rows of the people.
fn people<Key>(page: &Page<'_, Key>, scene: &mut Scene, rows: &Rows) {
    let scale = page.scale();
    for (one, (y, high)) in page.people.iter().zip(&rows.people) {
        let (mut y, mut high) = (*y, *high);
        let right = rows.left + rows.wide;
        scene.push(Shape::fill(rect(0.0, y, right, 1.0), Tint::Line));
        let words = Words::small(one.name.clone(), Tint::Text);
        scene.push(Shape::words(rect(8.0, y, rows.left - 16.0, high), words));
        let today = one.taken.iter().filter(|one| one.is_on(page.day));
        let (whole, hours): (Vec<_>, Vec<_>) = today.partition(|one| one.whole);
        if !whole.is_empty() {
            let thin = WHOLE * scale;
            let at = rect(rows.left + 1.0, y + 2.0, rows.wide - 2.0, thin - 2.0);
            scene.push(Shape::fill(at, Tint::Line).round(3.0));
            let words: Vec<_> = whole.iter().map(|one| says(page, one)).collect();
            let words = Words::small(words.join("; "), Tint::Text);
            let room = rect(at.x + 7.0, at.y, at.width - 11.0, at.height);
            scene.push(Shape::words(room, words));
            (y, high) = (y + thin, high - thin);
        }
        if let Some(note) = &one.note {
            let room = rect(rows.left + 8.0, y, rows.wide - 12.0, high);
            scene.push(Shape::words(room, Words::small(note.clone(), Tint::Quiet)));
        }
        for entry in hours {
            let Some((from, to)) = entry.minutes_on(page.day) else {
                continue;
            };
            let (from_x, to_x) = (rows.x(from), rows.x(to));
            let at = rect(
                from_x,
                y + ROUND,
                (to_x - from_x).max(3.0),
                high - 2.0 * ROUND,
            );
            let shade = entry.color.map_or(Shade::Quiet, Shade::Own);
            let begins = page.day == entry.from.day;
            ground(scene, at, entry, shade, (begins, false));
            if at.width > 48.0 * scale {
                let words = Words::small(says(page, entry), Tint::Ink(shade));
                let room = rect(at.x + 8.0, at.y, at.width - 12.0, at.height);
                scene.push(Shape::words(room, words));
            }
        }
    }
}

/// What an event of one of the people is, or how its time counts.
pub(super) fn says<Key>(page: &Page<'_, Key>, entry: &Entry<()>) -> String {
    if entry.title.is_empty() {
        page.texts.held(entry.held)
    } else {
        entry.title.clone()
    }
}
