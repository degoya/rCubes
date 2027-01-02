//! A list whose first row belongs to the program.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use iced_core::{Point, Rectangle, Shell};

use super::hand::{Places, State};
use super::plan::{Plan, first_where};
use super::swipe::Swipes;
use super::{Extent, List};

/// How much of a list is in sight, for a program that says itself where the list stands.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Room {
    /// How many whole rows stand below each other, at least 1.
    pub rows: usize,
    /// How many stand beside each other: 1 in a list, more with [tiles](crate::tiles) and in a
    /// [brief list](crate::brief).
    pub columns: usize,
    /// How wide the part with the rows is, without the scroll bar.
    pub width: f32,
    /// How high it is.
    pub height: f32,
    /// How wide a row is, or a tile.
    pub row_width: f32,
    /// How high it is.
    pub row_height: f32,
    /// How many rows it goes on by at once: a line of tiles, a column of a brief list, else 1.
    pub step: usize,
}

impl Room {
    /// How many whole rows are in sight.
    pub fn page(&self) -> usize {
        self.rows * self.columns
    }

    /// The last row that may stand first, of a list with `len` rows. The last one is all in sight then.
    pub fn last_top(&self, len: usize) -> usize {
        let step = self.step.max(1);
        (len.div_ceil(step)).saturating_sub(self.page() / step) * step
    }

    /// Which row stands first so that `row` is all in sight, when `top` does now. It goes no further
    /// than it must. For rows of one height without headings.
    pub fn top_to_show(&self, row: usize, top: usize, len: usize) -> usize {
        let step = self.step.max(1);
        let (line, first) = (row / step, top / step);
        let page = (self.page() / step).max(1);
        let first = first.min(line).max((line + 1).saturating_sub(page));
        (first * step).min(self.last_top(len))
    }
}

/// The row that stands first, as one view has it.
pub(crate) struct Top<'a, Message> {
    row: usize,
    /// Each view has another one: only then the list goes back to what the program says.
    view: u64,
    tell: Rc<dyn Fn(usize) -> Message + 'a>,
}

impl<Message> Clone for Top<'_, Message> {
    fn clone(&self) -> Self {
        Self {
            tell: Rc::clone(&self.tell),
            ..*self
        }
    }
}

impl<'a, Message> Top<'a, Message> {
    pub fn new(row: usize, tell: impl Fn(usize) -> Message + 'a) -> Self {
        static VIEWS: AtomicU64 = AtomicU64::new(1);
        Self {
            row,
            view: VIEWS.fetch_add(1, Ordering::Relaxed),
            tell: Rc::new(tell),
        }
    }
}

/// What a program that knows more of its rows than a list does takes over. Tables, tiles and brief lists
/// hand it on.
pub(crate) struct Ways<'a, Message> {
    pub top: Option<Top<'a, Message>>,
    pub on_room: Option<Rc<dyn Fn(Room) -> Message + 'a>>,
    pub is_chosen: Option<Rc<dyn Fn(usize) -> bool + 'a>>,
    /// A right click chooses nothing.
    pub keeps_choice: bool,
    /// [`Event::Beside`](super::Event::Beside) is told.
    pub tells_beside: bool,
    /// [`Event::OpenWith`](super::Event::OpenWith) is told.
    pub opens_with: bool,
    pub swipes: Option<Swipes<'a>>,
    /// Whether a field above it that keeps the keyboard leads through the rows now. The row of the cursor
    /// is told and painted as the one with the keyboard then.
    pub led: Option<Rc<Cell<bool>>>,
}

impl<Message> Default for Ways<'_, Message> {
    fn default() -> Self {
        Self {
            top: None,
            on_room: None,
            is_chosen: None,
            keeps_choice: false,
            tells_beside: false,
            opens_with: false,
            swipes: None,
            led: None,
        }
    }
}

impl<Message> Clone for Ways<'_, Message> {
    fn clone(&self) -> Self {
        Self {
            top: self.top.clone(),
            on_room: self.on_room.clone(),
            is_chosen: self.is_chosen.clone(),
            swipes: self.swipes.clone(),
            led: self.led.clone(),
            ..*self
        }
    }
}

/// Where a list stands that stops only at certain places.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum At {
    /// Where a line begins.
    #[default]
    Line,
    /// At the heading of a folded group, which has no line.
    Group(usize),
    /// At the very end, where neither begins.
    End,
}

/// What a list whose first row belongs to the program knows of that, and what it told.
#[derive(Debug, Default)]
pub(super) struct Told {
    view: u64,
    /// The row that stands first, and where that is. It counts and not the dots: with another width these
    /// are others. `None` after an operation has scrolled the list.
    first: Option<usize>,
    at: At,
    /// Somebody scrolled since the last view.
    asks: bool,
    /// The row that was given then, and the one told.
    top: Option<(usize, usize)>,
    room: Option<Room>,
}

impl Told {
    /// Somebody scrolled.
    pub fn ask(&mut self) {
        (self.asks, self.top, self.first) = (true, None, None);
    }
}

/// Less than this is nowhere to be seen.
const NOTHING: f64 = 0.01;

/// The first line that begins at this place or below it.
fn line_from(plan: &Plan<'_>, offset: f64) -> usize {
    first_where(plan.len(), |line| stop(plan, line) >= offset - NOTHING)
}

/// The first folded group from this place on that begins above `until`.
fn folded_from(plan: &Plan<'_>, offset: f64, until: f64) -> Option<usize> {
    let from = first_where(plan.groups.len(), |at| {
        plan.group_top(at) >= offset - NOTHING
    });
    let groups = (from..plan.groups.len()).take_while(|at| plan.group_top(*at) < until);
    // Between two lines no group has any.
    folded(plan)
        .then_some(groups)?
        .find(|at| plan.groups[*at].len == 0)
}

/// The last folded group above this place that begins below `until`.
fn folded_above(plan: &Plan<'_>, offset: f64, until: f64) -> Option<usize> {
    let from = first_where(plan.groups.len(), |at| {
        plan.group_top(at) >= offset - NOTHING
    });
    let mut groups = (0..from).rev().take_while(|at| plan.group_top(*at) > until);
    folded(plan).then(|| groups.find(|at| plan.groups[*at].len == 0))?
}

/// Whether there can be headings without rows.
fn folded(plan: &Plan<'_>) -> bool {
    plan.heading > 0.0 && plan.groups.len() > 1
}

/// Where the list stands with this line at the top. A heading above it is in sight.
fn stop(plan: &Plan<'_>, line: usize) -> f64 {
    if line == 0 && plan.group_of(0).is_none_or(|group| group == 0) {
        return 0.0;
    }
    let top = plan.top_of(line).unwrap_or_else(|| plan.total());
    let group = plan.group_of(line).map(|at| plan.groups[at]);
    let begins = group.is_some_and(|group| group.start == line);
    top - if begins { plan.heading } else { 0.0 }
}

/// How far such a list goes with so much room: to the first place where all that follows is in sight.
pub(super) fn farthest(plan: &Plan<'_>, room: f64) -> f64 {
    let least = plan.total() - room;
    if least <= NOTHING {
        return 0.0;
    }
    let line = line_from(plan, least);
    let line = (line < plan.len()).then(|| stop(plan, line));
    let until = line.unwrap_or(f64::INFINITY);
    let folded = folded_from(plan, least, until).map(|at| plan.group_top(at));
    // What follows the last of them may be higher than the room.
    folded.or(line).unwrap_or(least)
}

impl<Key, Message, R> List<'_, Key, Message, R>
where
    Key: Ord + Clone + 'static,
    R: iced_core::Renderer,
{
    /// The row of a list that stands first with this offset.
    fn first_row(&self, plan: &Plan<'_>, offset: f64) -> usize {
        let line = line_from(plan, offset).min(plan.len().saturating_sub(1));
        self.rows_of(line).start
    }

    /// Whether it stands only where a line begins, whatever the lines are.
    pub(super) fn stops(&self) -> bool {
        self.ways.top.is_some() || self.is_across()
    }

    /// Whether the lines stand beside each other.
    pub(super) fn is_across(&self) -> bool {
        self.tiles.is_some_and(|tiles| tiles.across)
    }

    /// The nearest place where it may stand.
    pub(super) fn stand_at(&self, extent: &Extent, offset: f64) -> f64 {
        if !self.stops() {
            return extent.held(offset);
        }
        self.nearest(&self.plan(), extent, offset).0
    }

    fn nearest(&self, plan: &Plan<'_>, extent: &Extent, offset: f64) -> (f64, At) {
        let farthest = extent.farthest();
        let end = offset >= farthest;
        let offset = offset.clamp(0.0, farthest);
        let after = line_from(plan, offset);
        let below = (after < plan.len()).then(|| stop(plan, after));
        let above = after.checked_sub(1).map(|line| stop(plan, line));
        let until = (
            above.unwrap_or(f64::NEG_INFINITY),
            below.unwrap_or(f64::INFINITY),
        );
        let group = |at| (plan.group_top(at), At::Group(at));
        let all = [
            below.map(|place| (place, At::Line)),
            above.map(|place| (place, At::Line)),
            folded_from(plan, offset, until.1).map(group),
            folded_above(plan, offset, until.0).map(group),
        ];
        let away = |place: &(f64, At)| (place.0 - offset).abs();
        let all = all.into_iter().flatten();
        let best = all.min_by(|one, two| away(one).total_cmp(&away(two)));
        match best {
            // It stands at the end, and nothing begins there.
            Some(best) if end && away(&best) > NOTHING => (farthest, At::End),
            Some((place, at)) if place <= farthest + NOTHING => (place.min(farthest), at),
            _ => (farthest, At::End),
        }
    }

    /// How far the smallest step goes, for a wheel that sends small parts.
    pub(super) fn step(&self, extent: &Extent) -> f64 {
        if self.stops() {
            self.plan().rows.usual()
        } else {
            extent.step
        }
    }

    /// Scrolls by so much. A small step over something high still gets to the next place.
    pub(super) fn scroll_by(
        &self,
        state: &mut State<Key>,
        places: &Places,
        by: f64,
        shell: &mut Shell<'_, Message>,
    ) {
        let mut to = state.offset + by;
        if self.stops() && by != 0.0 && self.stand_at(&places.extent, to) == state.offset {
            let (plan, from) = (self.plan(), state.offset);
            to = if by > 0.0 {
                let from = from + 2.0 * NOTHING;
                let line = line_from(&plan, from);
                let line = (line < plan.len()).then(|| stop(&plan, line));
                let until = line.unwrap_or(f64::INFINITY);
                let group = folded_from(&plan, from, until).map(|at| plan.group_top(at));
                group.or(line).unwrap_or(f64::INFINITY)
            } else {
                let line = line_from(&plan, from).checked_sub(1);
                let line = line.map_or(0.0, |line| stop(&plan, line));
                let group = folded_above(&plan, from, line).map(|at| plan.group_top(at));
                group.unwrap_or(line)
            };
        }
        self.scroll(state, places, to, shell);
    }

    /// Puts the list where the program wants it. Whether the program does that at all.
    pub(super) fn stand_as_given(&self, state: &mut State<Key>, extent: &Extent) -> bool {
        // Also of a field in a list like this one it is told when it is out of sight.
        let begun = self.ways.top.is_some().then(|| {
            let begun = self.begun(state).and_then(|key| self.keys.find(&key));
            self.draft_begun(state).or(begun)
        });
        let Some((top, begun)) = self.ways.top.as_ref().zip(begun) else {
            return false;
        };
        let plan = self.plan();
        if state.told.view != top.view {
            (state.told.view, state.told.asks) = (top.view, false);
            if state.told.top.is_some_and(|(given, _)| given != top.row) {
                state.told.top = None;
            }
            if state.told.first != Some(top.row) {
                (state.told.first, state.told.at) = (Some(top.row), At::Line);
            }
        }
        let farthest = extent.farthest();
        if let Some(first) = state.told.first {
            let place = match state.told.at {
                At::Group(at) if plan.groups.get(at).is_some_and(|group| group.len == 0) => {
                    plan.group_top(at)
                }
                At::End => farthest,
                At::Line | At::Group(_) => {
                    stop(&plan, self.line_of(first).min(plan.len().saturating_sub(1)))
                }
            };
            state.offset = place.min(farthest);
        } else {
            let (offset, at) = self.nearest(&plan, extent, state.offset);
            state.offset = offset;
            (state.told.first, state.told.at) = (Some(self.first_row(&plan, offset)), at);
        }
        // Whoever begins to type has to see it. That is asked for as after the wheel.
        let line = begun.map(|row| self.line_of(row));
        let to = line.and_then(|line| plan.offset_to_show(line, state.offset, extent.page));
        if let Some(to) = to {
            let line = line_from(&plan, to).min(plan.len().saturating_sub(1));
            state.offset = stop(&plan, line).min(farthest);
            state.told.ask();
            (state.told.first, state.told.at) = (Some(self.rows_of(line).start), At::Line);
        }
        (state.top, state.wished) = (None, None);
        state.laid = (state.offset, farthest);
        true
    }

    /// Tells the row that is to stand first, if that is another one than the program has.
    pub(super) fn tell_top(
        &self,
        state: &mut State<Key>,
        bounds: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(top) = &self.ways.top else {
            return;
        };
        let row = self.first_row(&self.plan(), state.offset);
        let now = Some((top.row, row));
        // Another width gives a line other tiles, and the one given is still in the first of them.
        let is_other = self.line_of(row) != self.line_of(top.row);
        if state.told.top != now && (state.told.asks || is_other) {
            state.told.top = now;
            shell.publish((top.tell)(row));
        }
        if state.told.first.is_none() {
            // The view that comes now may not know it from the row alone: folded groups share one.
            let plan = self.plan();
            let extent = self.places(bounds, state.offset).extent;
            let (offset, at) = self.nearest(&plan, &extent, state.offset);
            state.offset = offset;
            (state.told.first, state.told.at) = (Some(self.first_row(&plan, offset)), at);
        }
    }

    /// Tells how many rows there is room for, if that is another number than before.
    pub(super) fn tell_room(
        &self,
        state: &mut State<Key>,
        bounds: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(on_room) = &self.ways.on_room else {
            return;
        };
        let rows = self.places(bounds, 0.0).rows;
        let line = self.plan().rows.usual() as f32;
        let fits = |room: f32, one: f32| ((room / one.max(1.0) + 0.01) as usize).max(1);
        let now = match self.tiles {
            Some(tiles) if tiles.across => Room {
                rows: tiles.columns,
                columns: fits(rows.width + tiles.gap, line),
                width: rows.width,
                height: rows.height,
                row_width: line - tiles.gap,
                row_height: tiles.width,
                step: tiles.columns,
            },
            Some(tiles) => Room {
                rows: fits(rows.height, line),
                columns: tiles.columns,
                width: rows.width,
                height: rows.height,
                row_width: tiles.width,
                row_height: line - tiles.gap,
                step: tiles.columns,
            },
            None => Room {
                rows: fits(rows.height, line),
                columns: 1,
                width: rows.width,
                height: rows.height,
                row_width: rows.width,
                row_height: line,
                step: 1,
            },
        };
        if state.told.room != Some(now) {
            state.told.room = Some(now);
            shell.publish(on_room(now));
        }
    }

    /// Whether a row is chosen, as the program has it.
    pub(super) fn is_chosen(&self, row: usize, key: &Key) -> bool {
        match &self.ways.is_chosen {
            Some(is_chosen) => is_chosen(row),
            None => self.chosen.contains(key),
        }
    }

    /// Below a row in a list whose lines stand beside each other, where its menu belongs.
    pub(super) fn below_across(&self, places: &Places, row: usize) -> Point {
        let top = self.plan().top_of(self.line_of(row)).unwrap_or(0.0);
        let along = (top - places.extent.offset) as f32 + self.look.sides;
        let (above, _, _) = self.spot(row);
        let high = self.tiles.map_or(0.0, |tiles| tiles.width);
        Point::new(
            places.rows.x + along.clamp(0.0, places.rows.width),
            places.rows.y + (above + high).min(places.rows.height),
        )
    }

    /// The tile at a place in a list whose lines stand beside each other.
    pub(super) fn across_at(&self, places: &Places, at: Point) -> Option<usize> {
        let tiles = self.tiles?;
        let along = f64::from(at.x - places.rows.x) + places.extent.offset;
        let plan = self.plan();
        let line = plan.row_at(along)?;
        let deep = (along - plan.top_of(line)?) as f32;
        let row = ((at.y - places.rows.y) / tiles.width) as usize;
        let is_there = row < tiles.columns && deep < plan.rows.at(line) as f32 - tiles.gap;
        let row = line * tiles.columns + row;
        (is_there && row < self.keys.len()).then_some(row)
    }
}

#[cfg(test)]
mod tests;
