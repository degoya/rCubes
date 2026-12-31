//! Where rows of a tree go that are moved.

use std::collections::BTreeSet;
use std::iter::successors;
use std::ops::Range;

use super::Level;

/// Where moved rows of a [tree](crate::tree) belong: in which row, and before which of those that are in
/// it. None of them is ever one that is moved itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot<Key> {
    /// The row that they go into. `None` is the outermost level.
    pub parent: Option<Key>,
    /// The row in it that comes right behind them. `None` is the end, also of a closed row and of one with
    /// nothing in it.
    pub before: Option<Key>,
}

impl<Key: Ord> Spot<Key> {
    /// Takes the rows with these keys and all that is in them out of `rows` and puts them back in at this
    /// spot. For a program whose rows stand one after the other, each followed by what is in it, also what is
    /// not shown. `key` gives the key of a row, `depth` in how many others it is, which is changed.
    ///
    /// The rows keep their order. Nothing happens when the parent is gone or is moved itself.
    pub fn bring<T>(
        &self,
        rows: &mut Vec<T>,
        moved: &[Key],
        key: impl Fn(&T) -> Key,
        depth: impl Fn(&mut T) -> &mut usize,
    ) {
        let moved: BTreeSet<&Key> = moved.iter().collect();
        // For each row that goes how deep the outermost one was that takes it along.
        let mut root = None;
        let mut taken = Vec::with_capacity(rows.len());
        for row in rows.iter_mut() {
            let deep = *depth(row);
            root = root.filter(|root| deep > *root);
            if root.is_none() && moved.contains(&key(row)) {
                root = Some(deep);
            }
            taken.push(root);
        }
        if let Some(parent) = &self.parent {
            let at = rows.iter().position(|row| key(row) == *parent);
            if at.is_none_or(|at| taken[at].is_some()) {
                return;
            }
        }
        let (mut hand, mut rest) = (Vec::new(), Vec::new());
        for (row, root) in rows.drain(..).zip(taken) {
            match root {
                Some(root) => hand.push((row, root)),
                None => rest.push(row),
            }
        }
        let (from, base) = match &self.parent {
            None => (0, 0),
            Some(parent) => {
                let at = rest.iter().position(|row| key(row) == *parent);
                let at = at.unwrap_or_default();
                (at + 1, *depth(&mut rest[at]) + 1)
            }
        };
        let mut inside = rest[from..].iter_mut();
        let inside = inside.position(|row| *depth(row) < base);
        let inside = inside.unwrap_or(rest.len() - from);
        let before = self.before.as_ref();
        let to = before.and_then(|before| {
            let mut inside = rest[from..from + inside].iter();
            inside.position(|row| key(row) == *before)
        });
        let behind = rest.split_off(from + to.unwrap_or(inside));
        rows.extend(rest);
        rows.extend(hand.into_iter().map(|(mut row, root)| {
            let deep = depth(&mut row);
            *deep = *deep - root + base;
            row
        }));
        rows.extend(behind);
    }
}

/// A [`Spot`] by the numbers of the rows, and how it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Aim {
    pub parent: Option<usize>,
    pub before: Option<usize>,
    pub mark: Mark,
}

/// What shows where rows would go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    /// An edge round this row, which they go into.
    Row(usize),
    /// A line above the row of this number, or below the last one, that begins at this depth.
    Line { gap: usize, depth: usize },
}

/// Where a key leads rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Up,
    Down,
    First,
    Last,
    /// Behind the row that they are in.
    Out,
    /// Into the nearest row beside them that takes them.
    In,
}

/// The rows that are shown, while some of them are moved.
pub(crate) struct Stand<'r> {
    /// The part of a row at its upper and at its lower edge that means before and behind it, when something
    /// can go into it.
    pub edge: f32,
    pub len: usize,
    pub level: &'r dyn Fn(usize) -> Level,
    /// The rows that are moved, none of which is in another one.
    pub roots: &'r [usize],
    /// These with what is in them, and any row that does not count, in their order.
    pub away: Vec<Range<usize>>,
}

/// The first row behind a row and all that is in it.
pub(crate) fn end_of(row: usize, len: usize, level: &dyn Fn(usize) -> Level) -> usize {
    let depth = level(row).depth;
    let mut behind = row + 1..len;
    behind
        .find(|row| level(*row).depth <= depth)
        .unwrap_or(len)
        .max(row + 1)
}

impl Stand<'_> {
    fn depth(&self, row: usize) -> usize {
        (self.level)(row).depth
    }

    /// What is moved and has this row in it.
    pub fn away_at(&self, row: usize) -> Option<&Range<usize>> {
        let at = self.away.partition_point(|away| away.end <= row);
        self.away.get(at).filter(|away| away.contains(&row))
    }

    /// The nearest row above this one that stays.
    fn above(&self, row: usize) -> Option<usize> {
        let mut row = row.checked_sub(1)?;
        while let Some(away) = self.away_at(row) {
            row = away.start.checked_sub(1)?;
        }
        Some(row)
    }

    /// The first row from this one on that stays.
    fn below(&self, mut row: usize) -> Option<usize> {
        while let Some(away) = self.away_at(row) {
            row = away.end;
        }
        (row < self.len).then_some(row)
    }

    /// The row that one of this depth is in, which would stand right above this row.
    fn parent(&self, row: usize, depth: usize) -> Option<usize> {
        if depth == 0 {
            return None;
        }
        let mut above = successors(self.above(row), |row| self.above(*row));
        above.find(|row| self.depth(*row) < depth)
    }

    /// The rows of this depth from a row on that are in the same one.
    fn next(&self, row: usize, depth: usize) -> impl Iterator<Item = usize> {
        successors(self.below(row), |row| self.below(row + 1))
            .take_while(move |row| self.depth(*row) >= depth)
            .filter(move |row| self.depth(*row) == depth)
    }

    /// The same upwards, from the nearest one above a row.
    fn before(&self, row: usize, depth: usize) -> impl Iterator<Item = usize> {
        successors(self.above(row), |row| self.above(*row))
            .take_while(move |row| self.depth(*row) >= depth)
            .filter(move |row| self.depth(*row) == depth)
    }

    /// Whether nothing would change.
    pub fn rests(&self, aim: &Aim) -> bool {
        let Some((first, last)) = self.roots.first().zip(self.roots.last()) else {
            return true;
        };
        let depth = self.depth(*first);
        let next = self.next(*first, depth).next();
        self.roots.iter().all(|row| self.depth(*row) == depth)
            // None that stays stands between them, and none that they are in begins there.
            && self.parent(*first, depth) == aim.parent
            && self.parent(*last, depth) == aim.parent
            && next.is_none_or(|next| next > *last)
            && next == aim.before
    }

    /// The places between two rows, from the outermost level to the innermost. There are several where a
    /// row is the last one of what it is in.
    fn levels(&self, gap: usize) -> Vec<Aim> {
        let (above, below) = (self.above(gap), self.below(gap));
        let least = below.map_or(0, |row| self.depth(row));
        let most = above.map_or(0, |row| {
            let Level { depth, open } = (self.level)(row);
            depth + usize::from(open == Some(true))
        });
        let aim = |depth| Aim {
            parent: self.parent(gap, depth),
            before: below.filter(|_| depth == least),
            mark: Mark::Line { gap, depth },
        };
        (least..=most.max(least)).map(aim).collect()
    }

    /// The one of these places that the pointer is nearest to and that may be. `level` is the deepest level
    /// that begins at its left.
    fn nearest(levels: &[Aim], level: usize, may: &dyn Fn(&Aim) -> bool) -> Option<Aim> {
        let far = |aim: &&Aim| match aim.mark {
            Mark::Line { depth, .. } => depth.abs_diff(level),
            Mark::Row(_) => 0,
        };
        let may = levels.iter().filter(|aim| may(aim));
        may.min_by_key(far).copied()
    }

    /// Where the pointer is: over which row, how far down in it as a part of its height, and which level
    /// begins last at its left. No row is the room below them.
    pub fn aim(
        &self,
        at: Option<(usize, f32)>,
        level: usize,
        may: &dyn Fn(&Aim) -> bool,
    ) -> Option<Aim> {
        let may = |aim: &Aim| self.rests(aim) || may(aim);
        let Some((row, part)) = at else {
            let end = Aim {
                parent: None,
                before: None,
                mark: Mark::Line {
                    gap: self.len,
                    depth: 0,
                },
            };
            return Some(end).filter(|end| may(end));
        };
        if let Some(away) = self.away_at(row) {
            // It stays where it is, or goes out of what it is in. It never slips into the one above.
            let mut levels = self.levels(away.end);
            let own = self.depth(away.start);
            levels.retain(|aim| !matches!(aim.mark, Mark::Line { depth, .. } if depth > own));
            return Self::nearest(&levels, level.min(own), &may);
        }
        let into = Aim {
            parent: Some(row),
            before: None,
            mark: Mark::Row(row),
        };
        let into = Some(into).filter(|into| may(into));
        let edge = if into.is_some() { self.edge } else { 0.5 };
        let beside = if part < edge {
            let depth = self.depth(row);
            let before = Aim {
                parent: self.parent(row, depth),
                before: Some(row),
                mark: Mark::Line { gap: row, depth },
            };
            Some(before).filter(|before| may(before))
        } else if part >= 1.0 - edge {
            Self::nearest(&self.levels(row + 1), level, &may)
        } else {
            None
        };
        beside.or(into)
    }

    /// Where a key leads. What may not be is passed over.
    pub fn step(&self, step: Step, may: &dyn Fn(&Aim) -> bool) -> Option<Aim> {
        let (first, last) = (*self.roots.first()?, *self.roots.last()?);
        let (high, low) = (self.depth(first), self.depth(last));
        let aim = |parent, before: Option<usize>| Aim {
            parent,
            before,
            mark: Mark::Line {
                gap: before.unwrap_or(self.len),
                depth: 0,
            },
        };
        let fits = |aim: &Aim| !self.rests(aim) && may(aim);
        let (above, below) = (self.parent(first, high), self.parent(last, low));
        match step {
            Step::Up => {
                let mut before = self.before(first, high).map(|row| aim(above, Some(row)));
                before.find(fits)
            }
            Step::Down => {
                let behind = |row| aim(below, self.next(row + 1, low).next());
                self.next(last, low).map(behind).find(fits)
            }
            Step::First => {
                let first = self
                    .before(first, high)
                    .last()
                    .or(self.next(first, high).next());
                Some(aim(above, first)).filter(fits)
            }
            Step::Last => Some(aim(below, None)).filter(fits),
            Step::Out => {
                let around = successors(above, |row| self.parent(*row, self.depth(*row)));
                let mut behind = around.map(|row| {
                    let depth = self.depth(row);
                    aim(self.parent(row, depth), self.next(row + 1, depth).next())
                });
                behind.find(fits)
            }
            Step::In => {
                let beside = self.before(first, high).chain(self.next(last, low));
                beside.map(|row| aim(Some(row), None)).find(fits)
            }
        }
    }
}

#[cfg(test)]
mod tests;
