//! Rows of a tree that are moved, also into each other.

use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use iced_core::border::rounded;
use iced_core::keyboard::{Key as Pressed, key::Named};
use iced_core::{Border, Color, Point, Rectangle, Shell, Size, mouse, renderer};

use super::{Carried, Event, List, Places, State};
use crate::tree::{Aim, Mark, Spot, Stand, Step, end_of};

/// A closed row opens when what is in the hand rests on it for so long.
const OPENS: Duration = Duration::from_millis(700);
/// How thick the edge is round the row that something goes into.
const ROUND: f32 = 2.0;

type May<'a, Key> = Rc<dyn Fn(&[Key], &Spot<Key>) -> bool + 'a>;
type Words<'a, Key> = Rc<dyn Fn(&[Key], &Spot<Key>) -> String + 'a>;

/// How the rows of a tree are moved.
pub(crate) struct Nested<'a, Key> {
    /// Whether these rows may go to this spot.
    pub may: May<'a, Key>,
    /// The words at the pointer.
    pub words: Option<Words<'a, Key>>,
}

impl<Key> Clone for Nested<'_, Key> {
    fn clone(&self) -> Self {
        Self {
            may: Rc::clone(&self.may),
            words: self.words.clone(),
        }
    }
}

/// The closed row that the hand rests on, since when, and whether it was asked to open.
pub(super) type Rest<Key> = Option<(Key, Instant, bool)>;

impl<Key, Message, R> List<'_, Key, Message, R>
where
    Key: Ord + Clone + 'static,
    R: iced_core::Renderer,
{
    /// Lets through the rows that are in no other one that it has let through. What is in one goes along
    /// with it anyway.
    pub(super) fn outermost(&self) -> impl FnMut(usize) -> bool {
        let level = self.tree.as_ref().filter(|_| self.moves.nested.is_some());
        let mut until = 0;
        move |row| {
            let Some((_, level)) = level else {
                return true;
            };
            let is_out = row >= until;
            if is_out {
                until = end_of(row, self.keys.len(), &**level);
            }
            is_out
        }
    }

    /// The rows in the hand with all that is in them. None in a plain list.
    pub(super) fn along(&self, carried: Option<&Carried<Key>>) -> Vec<Range<usize>> {
        let tree = self.tree.as_ref().filter(|_| self.moves.nested.is_some());
        let Some(((_, level), carried)) = tree.zip(carried) else {
            return Vec::new();
        };
        let len = self.keys.len();
        let rows = carried.rows.iter().filter(|row| **row < len);
        rows.map(|row| *row..end_of(*row, len, &**level)).collect()
    }

    fn staying<'r>(&'r self, carried: &'r Carried<Key>) -> Option<Stand<'r>> {
        let (_, level) = self.tree.as_ref()?;
        let mut away = self.along(Some(carried));
        // The row that does not exist yet is no place for anything.
        if let Some(draft) = self.keys.draft {
            let at = away.partition_point(|away| away.end <= draft);
            if !away.get(at).is_some_and(|away| away.contains(&draft)) {
                away.insert(at, draft..draft + 1);
            }
        }
        Some(Stand {
            edge: (1.0 - self.look.drag.into) / 2.0,
            len: self.keys.len(),
            level: &**level,
            roots: &carried.rows,
            away,
        })
    }

    pub(super) fn spot_of(&self, aim: &Aim) -> Spot<Key> {
        let key = |row: Option<usize>| row.and_then(|row| self.keys.get(row));
        Spot {
            parent: key(aim.parent),
            before: key(aim.before),
        }
    }

    fn may(&self, carried: &Carried<Key>, aim: &Aim) -> bool {
        let nested = self.moves.nested.as_ref();
        nested.is_some_and(|nested| (nested.may)(&carried.keys, &self.spot_of(aim)))
    }

    /// The row under the hand, and how far down in it that is, as a part of its height.
    fn row_under(&self, places: &Places, y: f32) -> Option<(usize, f32)> {
        let (plan, y) = (self.plan(), places.inside(y));
        let row = plan.row_at(y)?;
        let high = plan.rows.at(row) - f64::from(self.look.below());
        let part = (y - plan.top_of(row)?) / high.max(1.0);
        Some((row, part.clamp(0.0, 1.0) as f32))
    }

    /// Where the hand is, if the rows can go there or stand there already.
    pub(super) fn aim(
        &self,
        carried: &Carried<Key>,
        places: &Places,
        cursor: mouse::Cursor,
    ) -> Option<Aim> {
        let at = cursor.position_over(self.field(places))?;
        let above = f64::from(places.rows.y) + self.plan().around.0 - places.extent.offset;
        if f64::from(at.y) < above {
            return None;
        }
        let row = places.rows.contains(at).then_some(at.y);
        let row = row.and_then(|y| self.row_under(places, y));
        let (shape, _) = self.tree.as_ref()?;
        let x = at.x - places.rows.x - self.look.sides;
        let stand = self.staying(carried)?;
        let depth = |row| (stand.level)(row).depth;
        // No level is deeper than one more than that of the row, or of one above it.
        let most = row.map_or(0, |(row, _)| depth(row) + 1);
        let level = (0..=most).rfind(|level| shape.places(*level).0 <= x);
        stand.aim(row, level.unwrap_or(0), &|aim| self.may(carried, aim))
    }

    /// The row that what is in the hand would go into.
    pub(super) fn goes_into(
        &self,
        carried: &Carried<Key>,
        places: &Places,
        cursor: mouse::Cursor,
    ) -> Option<usize> {
        let aim = self.aim(carried, places, cursor)?;
        match aim.mark {
            Mark::Row(row) if !self.stays_at(carried, &aim) => Some(row),
            _ => None,
        }
    }

    /// Whether the rows stand there already.
    pub(super) fn stays_at(&self, carried: &Carried<Key>, aim: &Aim) -> bool {
        self.staying(carried).is_none_or(|stand| stand.rests(aim))
    }

    fn nest(
        &self,
        state: &mut State<Key>,
        keys: Vec<Key>,
        aim: &Aim,
        shell: &mut Shell<'_, Message>,
    ) {
        // The row at the top may be one that goes away, and must not take the list along.
        state.top = None;
        let spot = self.spot_of(aim);
        self.tell(Event::Nest { keys, spot }, shell);
    }

    /// The hand lets go of rows of a tree. Whether that was over it.
    pub(super) fn drop_nested(
        &self,
        state: &mut State<Key>,
        carried: Carried<Key>,
        (places, cursor): (&Places, mouse::Cursor),
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        // Others may have come or gone since the last look.
        let carried = self.carry(carried.all);
        let aim = carried.and_then(|carried| {
            let aim = self.aim(&carried, places, cursor)?;
            Some((carried, aim))
        });
        let is_here = aim.is_some() || cursor.is_over(places.rows);
        match aim.filter(|(carried, aim)| !self.stays_at(carried, aim)) {
            Some((carried, aim)) => self.nest(state, carried.keys, &aim, shell),
            None => self.goes_nowhere(shell),
        }
        is_here
    }

    /// A closed row under a hand that rests is asked to open.
    pub(super) fn open_under(
        &self,
        state: &mut State<Key>,
        now: Instant,
        (places, cursor): (&Places, mouse::Cursor),
        shell: &mut Shell<'_, Message>,
    ) {
        if self.moves.nested.is_none() {
            return;
        }
        let closed = state.sort.carried.as_ref().and_then(|carried| {
            let at = cursor.position_over(places.rows)?;
            let (row, part) = self.row_under(places, at.y)?;
            // At its edges it is about the places beside it.
            let edge = (1.0 - self.look.drag.into) / 2.0;
            let is_on = (edge..1.0 - edge).contains(&part);
            let (_, level) = self.tree.as_ref()?;
            let is_closed = is_on && level(row).open == Some(false);
            let is_away = || {
                self.along(Some(carried))
                    .iter()
                    .any(|away| away.contains(&row))
            };
            (is_closed && !is_away()).then_some(row)
        });
        let Some((row, key)) = closed.and_then(|row| Some((row, self.keys.get(row)?))) else {
            state.sort.opens = None;
            return;
        };
        let before = state.sort.opens.take().filter(|(other, ..)| *other == key);
        let (_, since, mut is_told) = before.unwrap_or((key.clone(), now, false));
        if !is_told && now >= since + OPENS {
            is_told = true;
            self.turn(row, true, shell);
        } else if !is_told {
            shell.request_redraw_at(since + OPENS);
        }
        state.sort.opens = Some((key, since, is_told));
    }

    /// Alt with a key moves rows of a tree. Whether it was one of these keys.
    pub(super) fn nest_key(
        &self,
        state: &mut State<Key>,
        key: &Pressed,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let step = match key {
            Pressed::Named(Named::ArrowUp) => Step::Up,
            Pressed::Named(Named::ArrowDown) => Step::Down,
            Pressed::Named(Named::Home) => Step::First,
            Pressed::Named(Named::End) => Step::Last,
            Pressed::Named(Named::ArrowLeft) => Step::Out,
            Pressed::Named(Named::ArrowRight) => Step::In,
            _ => return false,
        };
        let Some(carried) = self.carry(self.all_chosen()) else {
            return false;
        };
        let stand = self.staying(&carried);
        let aim = stand.and_then(|stand| stand.step(step, &|aim| self.may(&carried, aim)));
        let Some(aim) = aim else {
            return true;
        };
        if step == Step::In
            && let Some(row) = aim.parent
            && let Some((_, level)) = &self.tree
            && level(row).open != Some(true)
        {
            // Else the cursor would vanish in it.
            self.turn(row, true, shell);
        }
        self.nest(state, carried.keys, &aim, shell);
        // The rows are to be in sight where they are then.
        state.followed = None;
        true
    }

    /// The line where the rows would go, or the edge round the row that they would go into.
    pub(super) fn draw_aim(
        &self,
        renderer: &mut R,
        carried: &Carried<Key>,
        (places, cursor): (&Places, mouse::Cursor),
        top: f32,
        color: Color,
    ) {
        let aim = self.aim(carried, places, cursor);
        let Some(aim) = aim.filter(|aim| !self.stays_at(carried, aim)) else {
            return;
        };
        let (plan, look, area) = (self.plan(), &self.look.drag, places.rows);
        let place = |row: usize| {
            let high = plan.rows.at(row) as f32 - self.look.below();
            Some((places.seen(plan.top_of(row)?), high))
        };
        let mut fill = |bounds, border: Border, color: Color| {
            let quad = renderer::Quad {
                bounds,
                border,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, color);
        };
        match aim.mark {
            Mark::Row(_) if look.edgeless => {}
            Mark::Row(row) => {
                let Some((y, height)) = place(row) else {
                    return;
                };
                let left = self.ground(row);
                let bounds = Rectangle {
                    x: area.x + left,
                    y,
                    width: (area.width - left).max(0.0),
                    height,
                };
                let edge = rounded(look.corners).width(ROUND).color(color);
                fill(bounds, edge, Color::TRANSPARENT);
            }
            Mark::Line { gap, depth } => {
                let y = if gap < plan.len() {
                    place(gap).map(|(top, _)| top - 1.0)
                } else {
                    let last = gap.checked_sub(1).and_then(place);
                    last.map(|(top, height)| top + height + 1.0)
                };
                // The first line would lie half beyond the list.
                let y = y.unwrap_or(area.y).max(top + 2.0);
                let shape = self.tree.as_ref().map(|(shape, _)| shape.places(depth).0);
                // Something of it is to be seen, however deep that is.
                let left = self.look.sides + shape.unwrap_or(0.0);
                let left = left.min(area.width / 2.0);
                let (thick, knob) = look.line;
                let line = Rectangle {
                    x: area.x + left,
                    y: y - thick / 2.0,
                    width: area.width - left,
                    height: thick,
                };
                fill(line, rounded(thick / 2.0), color);
                let at = Point::new(line.x, y - knob / 2.0);
                let bounds = Rectangle::new(at, Size::new(knob, knob));
                fill(bounds, rounded(knob / 2.0), color);
            }
        }
    }
}
