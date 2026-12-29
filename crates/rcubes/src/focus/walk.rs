//! Looks at the stops of a window and leads the focus among them.

use std::any::Any;
use std::time::Duration;

use iced_core::widget::operation::scrollable::AbsoluteOffset;
use iced_core::widget::operation::{Focusable, Scrollable};
use iced_core::widget::{Id, Operation};
use iced_core::{Point, Rectangle, Vector};

use super::area::Edge;
use super::arrows::{self, Arrow};
use super::letters::Pressed;
use super::stop::{Kind, State};
use crate::shortcut::Recording;
use crate::theme::{RING_GAP, RING_WIDTH};

/// Runs an operation over the content of the window.
pub(super) type Run<'a> = &'a mut dyn FnMut(&mut dyn Operation);

/// How to find something again after the view was built anew.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Who {
    Stop(u64),
    /// A field of iced, by its id if it has one.
    Field(Option<Id>),
}

/// Something that can have the focus.
#[derive(Debug, Clone)]
pub(super) struct Seen {
    /// Its number among all of the window, disabled ones too. [`Give`] counts the same way.
    pub at: usize,
    pub who: Who,
    pub focused: bool,
    presses: bool,
    letter: Option<char>,
    safe: bool,
    /// It stands beside the work, see [`Edge::Aside`].
    pub aside: bool,
    /// The row of buttons that it is one of.
    row: Option<usize>,
    bounds: Rectangle,
    /// The innermost scrollable around it.
    scroll: Option<usize>,
}

/// The window without its areas, or one area.
#[derive(Debug, Default)]
pub(super) struct Zone {
    /// `None` for the window.
    pub key: Option<u64>,
    pub unasked: Option<Duration>,
    pub stops: Vec<Seen>,
}

impl Zone {
    pub fn focused(&self) -> Option<usize> {
        self.stops.iter().position(|stop| stop.focused)
    }

    /// Where the focus begins.
    pub fn first(&self) -> Option<&Seen> {
        let safe = self.stops.iter().find(|stop| stop.safe);
        safe.or(self.stops.first())
    }

    /// Where an arrow leads from a button of a row. When nothing has the focus, it leads to the safe
    /// answer, so a key that was pressed blindly never comes to rest on another one.
    pub fn toward(&self, arrow: Arrow) -> Option<&Seen> {
        let Some(from) = self.focused() else {
            return self.stops.iter().find(|stop| stop.safe);
        };
        let row = self.stops[from].row?;
        let row = self.stops.iter().filter(|stop| stop.row == Some(row));
        let row: Vec<_> = row.collect();
        let from = row.iter().position(|stop| stop.focused)?;
        let places: Vec<_> = row.iter().map(|stop| stop.bounds).collect();
        arrows::next(&places, from, arrow).map(|to| row[to])
    }

    /// What a letter reaches, and whether it also presses it. Several with the same letter take
    /// turns with the focus, as in Windows.
    pub fn reached(&self, pressed: Pressed) -> Option<(&Seen, bool)> {
        let focused = self.focused();
        // Without Alt only in a dialog, and not while something is focused that takes letters.
        let alone = self.key.is_some() && focused.is_some_and(|at| self.stops[at].presses);
        if !pressed.alt && !alone {
            return None;
        }
        let with = |letter: Option<char>| {
            let all = self.stops.iter().enumerate();
            let hits = all.filter(|(_, stop)| letter.is_some() && stop.letter == letter);
            hits.collect::<Vec<_>>()
        };
        let mut hits = with(Some(pressed.letter));
        if hits.is_empty() {
            hits = with(pressed.latin);
        }
        let next = hits
            .iter()
            .find(|(at, _)| focused.is_some_and(|from| *at > from));
        let (_, stop) = next.or(hits.first())?;
        Some((stop, stop.presses && hits.len() == 1))
    }
}

#[derive(Debug)]
struct Scroll {
    bounds: Rectangle,
    content: Rectangle,
    moved: Vector,
    around: Option<usize>,
}

/// All stops of a window as they are now.
#[derive(Debug)]
pub(super) struct Survey {
    /// The window itself, then its areas from the bottom to the top.
    zones: Vec<Zone>,
    inside: Vec<usize>,
    scrolls: Vec<Scroll>,
    scroll: Option<usize>,
    /// The scrollable whose content comes next.
    next: Option<usize>,
    aside: bool,
    /// The rows of buttons so far, and whether the last one goes on.
    rows: usize,
    in_row: bool,
    count: usize,
    /// A shortcut is being recorded, so no key does anything else.
    pub records: bool,
}

impl Survey {
    pub fn of(run: Run<'_>) -> Self {
        let mut survey = Self {
            zones: vec![Zone::default()],
            inside: vec![0],
            scrolls: Vec::new(),
            scroll: None,
            next: None,
            aside: false,
            rows: 0,
            in_row: false,
            count: 0,
            records: false,
        };
        run(&mut survey);
        survey
    }

    /// Where the keys belong: the area on top, else the window.
    pub fn active(&self) -> &Zone {
        &self.zones[self.zones.len() - 1]
    }

    pub fn areas(&self) -> &[Zone] {
        &self.zones[1..]
    }

    /// What has the focus, and in which zone.
    pub fn focused(&self) -> Option<(&Zone, &Seen)> {
        let with = |zone| Zone::focused(zone).map(|at| (zone, &zone.stops[at]));
        self.zones.iter().find_map(with)
    }

    /// The stop under a point of the window, in the active zone.
    pub fn under(&self, point: Point) -> Option<usize> {
        self.active().stops.iter().position(|stop| {
            let mut bounds = stop.bounds;
            let mut scroll = stop.scroll;
            while let Some(at) = scroll {
                bounds = bounds - self.scrolls[at].moved;
                scroll = self.scrolls[at].around;
            }
            bounds.contains(point)
        })
    }

    /// How far each scrollable around a stop has to move until the stop and its ring are in sight.
    fn needs(&self, at: usize) -> Vec<(usize, Vector)> {
        let mut needs = Vec::new();
        let mut stops = self.zones.iter().flat_map(|zone| &zone.stops);
        let Some(stop) = stops.find(|stop| stop.at == at) else {
            return needs;
        };
        let mut place = stop.bounds.expand(RING_GAP + RING_WIDTH);
        let mut scroll = stop.scroll;
        while let Some(at) = scroll {
            let Scroll {
                bounds,
                content,
                moved,
                around,
            } = &self.scrolls[at];
            let Some(inside) = place.intersection(content) else {
                break;
            };
            let by = Vector::new(
                out_of(inside.x - bounds.x, inside.width, moved.x, bounds.width),
                out_of(inside.y - bounds.y, inside.height, moved.y, bounds.height),
            );
            // iced scrolls by whole dots, so less than one is no way at all.
            if by.x.abs() >= 1.0 || by.y.abs() >= 1.0 {
                needs.push((at, by));
            }
            let Some(seen) = (inside - *moved - by).intersection(bounds) else {
                break;
            };
            place = seen;
            scroll = *around;
        }
        needs
    }

    fn here(&mut self) -> &mut Vec<Seen> {
        let zone = self.inside.last().copied().unwrap_or(0);
        &mut self.zones[zone].stops
    }
}

/// How far a part lies outside of what is seen of a line, below 0 for the beginning. What is
/// longer than there is room shows its beginning.
fn out_of(start: f32, length: f32, moved: f32, room: f32) -> f32 {
    let (before, after) = (start - moved, start + length - moved - room);
    if before < 0.0 {
        before
    } else {
        after.min(before).max(0.0)
    }
}

impl Operation for Survey {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        let scroll = self.scroll;
        self.scroll = self.next.take().or(scroll);
        visit(self);
        self.scroll = scroll;
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        moved: Vector,
        _: &mut dyn Scrollable,
    ) {
        self.next = Some(self.scrolls.len());
        self.scrolls.push(Scroll {
            bounds,
            content,
            moved,
            around: self.scroll,
        });
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        let seen = Seen {
            at: self.count,
            who: Who::Field(id.cloned()),
            focused: state.is_focused(),
            presses: false,
            letter: None,
            safe: false,
            aside: self.aside,
            row: None,
            bounds,
            scroll: self.scroll,
        };
        self.count += 1;
        self.here().push(seen);
    }

    fn custom(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        if let Some(edge) = state.downcast_ref::<Edge>() {
            match *edge {
                Edge::Begin { key, unasked } => {
                    self.inside.push(self.zones.len());
                    self.zones.push(Zone {
                        key: Some(key),
                        unasked,
                        stops: Vec::new(),
                    });
                }
                Edge::End => {
                    self.inside.pop();
                }
                Edge::Aside(aside) => self.aside = aside,
                Edge::Buttons(begins) => {
                    self.rows += usize::from(begins);
                    self.in_row = begins;
                }
            }
        } else if state.is::<Recording>() {
            self.records = true;
        } else if let Some(state) = state.downcast_ref::<State>() {
            let field = state.kind == Kind::Field;
            let row = (self.in_row && state.kind == Kind::Button).then_some(self.rows);
            if !field && !state.enabled {
                return;
            }
            // The one reported just before is the stop itself, or the field inside it.
            let Some(seen) = self.here().last_mut() else {
                return;
            };
            if field && !bounds.contains(seen.bounds.center()) {
                return;
            }
            if !state.enabled {
                self.here().pop();
                return;
            }
            if !field {
                seen.who = Who::Stop(state.key);
            }
            seen.presses = state.presses();
            seen.letter = state.letter;
            seen.safe = state.safe;
            seen.row = row;
        }
    }
}

/// Gives the focus to one and takes it from all others.
pub(super) fn give(to: Option<usize>, press: bool, run: Run<'_>) {
    run(&mut Give {
        to,
        press,
        count: 0,
    });
    let Some(to) = to else {
        return;
    };
    // What is held at its end counts the other way round, and iced does not tell. If the first
    // try led away, the second one leads back.
    for way in [1.0, -1.0] {
        let needs = Survey::of(run).needs(to);
        if needs.is_empty() {
            break;
        }
        run(&mut Move {
            needs,
            way,
            count: 0,
        });
    }
}

struct Give {
    to: Option<usize>,
    press: bool,
    count: usize,
}

impl Operation for Give {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        if self.to == Some(self.count) {
            state.focus();
        } else if state.is_focused() {
            state.unfocus();
        }
        self.count += 1;
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        if let Some(state) = state.downcast_mut::<State>()
            && self.press
            && state.enabled
            && state.is_focused()
        {
            state.armed = true;
        }
    }
}

struct Move {
    needs: Vec<(usize, Vector)>,
    way: f32,
    count: usize,
}

impl Operation for Move {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        _: Vector,
        state: &mut dyn Scrollable,
    ) {
        if let Some((_, by)) = self.needs.iter().find(|(at, _)| *at == self.count) {
            let by = *by * self.way;
            state.scroll_by(AbsoluteOffset { x: by.x, y: by.y }, bounds, content);
        }
        self.count += 1;
    }
}

/// The one after `from`, or before it, round the end. Without `from` the first, or the last.
pub(super) fn next(total: usize, from: Option<usize>, back: bool) -> Option<usize> {
    let last = total.checked_sub(1)?;
    Some(match (from, back) {
        (Some(from), false) if from < last => from + 1,
        (Some(from), true) if from > 0 => from - 1,
        (_, false) => 0,
        (_, true) => last,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_walk_goes_round() {
        for (total, from, back, to) in [
            (2, Some(0), false, Some(1)),
            (2, Some(1), false, Some(0)),
            (2, Some(0), true, Some(1)),
            (3, Some(2), true, Some(1)),
            (3, None, false, Some(0)),
            (3, None, true, Some(2)),
            (0, None, false, None),
        ] {
            assert_eq!(next(total, from, back), to);
        }
    }

    #[test]
    fn only_as_far_as_needed() {
        assert_eq!(out_of(50.0, 20.0, 0.0, 100.0), 0.0, "in sight");
        assert_eq!(out_of(90.0, 20.0, 0.0, 100.0), 10.0, "below");
        assert_eq!(out_of(90.0, 20.0, 100.0, 100.0), -10.0, "above");
        assert_eq!(
            out_of(90.0, 200.0, 0.0, 100.0),
            90.0,
            "longer than the room"
        );
        assert_eq!(out_of(0.0, 200.0, 0.0, 100.0), 0.0);
    }
}
