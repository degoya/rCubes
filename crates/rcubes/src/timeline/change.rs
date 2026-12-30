//! What a drag would do.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use super::{Axis, Block};

/// An end of a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum End {
    /// Where it begins.
    Start,
    /// Where it ends.
    End,
}

/// What somebody does with blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Deed {
    /// They go elsewhere, or copies of them do.
    Move,
    /// One gets another end.
    Trim(End),
}

/// Where a block comes to lie.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed<T, B> {
    /// The block.
    pub block: B,
    /// Its track.
    pub track: T,
    /// Where it begins.
    pub from: f64,
    /// Where it ends. One that does not end behind its beginning is gone.
    pub to: f64,
    /// It is a new one that looks like `block`, and that one stays where it is.
    pub copy: bool,
}

/// What a drag or a key does with the blocks. What is not named stays as it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Change<T, B> {
    /// What somebody does.
    pub deed: Deed,
    /// The block that the hand holds.
    pub held: B,
    /// Where the blocks come to lie.
    pub blocks: Vec<Placed<T, B>>,
}

/// How strongly a place pulls what is dragged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pull {
    /// Stronger than the ends of the other blocks: a mark that somebody has set for this.
    Strong,
    /// As strong as those.
    Usual,
    /// Weaker, and not at all where such places lie so close that they would pull everywhere: a
    /// grid.
    Weak,
}

/// A place that pulls the ends of a block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Snap {
    /// Where it is.
    pub at: f64,
    /// How strongly it pulls.
    pub pull: Pull,
}

/// Where a block is drawn: which one, the number of its track, and its ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Laid {
    pub block: usize,
    pub row: usize,
    pub from: f64,
    pub to: f64,
    pub copy: bool,
}

/// All blocks as they would lie after this change. Those of an unknown track lie nowhere.
pub(super) fn laid<T: Eq + Hash, B: Eq + Hash>(
    blocks: &[Block<'_, T, B>],
    rows: &HashMap<T, usize>,
    change: Option<&Change<T, B>>,
) -> Vec<Laid> {
    let placed = change.map_or(&[][..], |change| &change.blocks);
    let own = placed.iter().filter(|placed| !placed.copy);
    let moved: HashMap<&B, &Placed<T, B>> = own.map(|placed| (&placed.block, placed)).collect();
    let mut all = Vec::with_capacity(blocks.len() + placed.len());
    let mut lay = |block, track, from: f64, to: f64, copy| {
        if let Some(row) = rows.get(track)
            && to > from
        {
            all.push(Laid {
                block,
                row: *row,
                from,
                to,
                copy,
            });
        }
    };
    for (at, block) in blocks.iter().enumerate() {
        match moved.get(&block.key) {
            Some(placed) => lay(at, &placed.track, placed.from, placed.to, false),
            None => lay(at, &block.track, block.from, block.to, false),
        }
    }
    for copy in placed.iter().filter(|placed| placed.copy) {
        if let Some(at) = blocks.iter().position(|block| block.key == copy.block) {
            lay(at, &copy.track, copy.from, copy.to, true);
        }
    }
    all
}

/// What pulls, and from how far.
pub(super) struct Magnets<'s> {
    pub snaps: &'s [Snap],
    /// Places of the timeline itself: its ends and the mark for now.
    pub own: Vec<f64>,
    /// How far they reach, on the axis.
    pub reach: f64,
    /// Nothing pulls, because somebody said so.
    pub off: bool,
}

impl Magnets<'_> {
    /// The strongest place near this one. The blocks `without` do not count.
    pub fn pull<T, B: Eq + Hash>(
        &self,
        at: f64,
        blocks: &[Block<'_, T, B>],
        without: &HashSet<&B>,
    ) -> Option<f64> {
        if self.off {
            return None;
        }
        let near = |place: f64, reach: f64| (place - at).abs() <= reach;
        let grid = self.snaps.iter().filter(|snap| snap.pull == Pull::Weak);
        let is_free = grid
            .filter(|snap| near(snap.at, self.reach * 2.0))
            .nth(3)
            .is_none();
        let ends = blocks.iter().filter(|block| !without.contains(&block.key));
        let ends = ends.flat_map(|block| [block.from, block.to]);
        // The end of a block beside a line of the grid is meant more often than that line, and a mark
        // was set for this.
        let usual = ends
            .chain(self.own.iter().copied())
            .map(|place| (place, 0.6));
        let snaps = self.snaps.iter().filter_map(|snap| {
            let weight = match snap.pull {
                Pull::Strong => 0.3,
                Pull::Usual => 0.6,
                Pull::Weak if is_free => 1.0,
                Pull::Weak => return None,
            };
            Some((snap.at, weight))
        });
        let near = usual
            .chain(snaps)
            .filter(|(place, _)| near(*place, self.reach));
        let best = near.min_by(|a, b| {
            let [a, b] = [a, b].map(|(place, weight)| (place - at).abs() * weight);
            a.total_cmp(&b)
        });
        best.map(|(place, _)| place)
    }
}

/// What the pointer or a key wants of the held blocks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Wish<T> {
    /// So far along the axis, to this track, and as copies.
    Move(f64, Option<T>, bool),
    /// This end comes to this place.
    Trim(End, f64),
}

/// The change that this wish leads to, and the place that pulled it there.
pub(super) fn attempt<T, B>(
    (blocks, held): (&[Block<'_, T, B>], &B),
    chosen: &HashSet<B>,
    wish: Wish<T>,
    magnets: &Magnets<'_>,
    axis: &Axis,
) -> Option<(Change<T, B>, Option<f64>)>
where
    T: Clone + Eq,
    B: Clone + Eq + Hash,
{
    let mine = blocks.iter().find(|block| block.key == *held)?;
    let ends = blocks.iter().map(|block| block.to);
    let limit = ends.fold(axis.length, f64::max);
    let placed = |block: &Block<'_, T, B>| Placed {
        block: block.key.clone(),
        track: block.track.clone(),
        from: block.from,
        to: block.to,
        copy: false,
    };
    let (deed, all, guide) = match wish {
        Wish::Move(by, track, copy) => {
            let is_chosen = chosen.contains(held);
            let moves = |block: &&Block<'_, T, B>| {
                block.key == *held || is_chosen && chosen.contains(&block.key)
            };
            let moving: Vec<_> = blocks.iter().filter(moves).collect();
            let first = moving.iter().map(|block| block.from);
            let first = first.fold(f64::INFINITY, f64::min);
            let last = moving.iter().map(|block| block.to).fold(0.0, f64::max);
            let most = (limit - last).max(0.0);
            let within = |by: f64| by.min(most).max(-first);
            let shift = within(by);
            // A copy may stick to the one it is made of.
            let without = moving.iter().filter(|_| !copy).map(|block| &block.key);
            let without: HashSet<&B> = without.collect();
            let off = |at: f64| {
                let place = magnets.pull(at, blocks, &without)?;
                Some((place - at, place))
            };
            let both = [off(mine.from + shift), off(mine.to + shift)];
            let closest = both.into_iter().flatten();
            let closest = closest.min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()));
            let shift = match closest {
                Some((more, _)) => shift + more,
                // The block comes to a whole step, also when it was beside one.
                None => axis.near(mine.from + shift) - mine.from,
            };
            let shift = within(shift);
            // Blocks of several tracks would fall onto each other.
            let same = moving.iter().all(|block| block.track == mine.track);
            let track = track.filter(|_| same);
            let all = moving.into_iter().map(|block| Placed {
                from: block.from + shift,
                to: block.to + shift,
                track: track.clone().unwrap_or_else(|| block.track.clone()),
                copy,
                ..placed(block)
            });
            (Deed::Move, all.collect(), closest.map(|(_, place)| place))
        }
        Wish::Trim(end, at) => {
            let without = HashSet::from([held]);
            let guide = magnets.pull(at, blocks, &without);
            let at = guide.unwrap_or_else(|| axis.near(at));
            let least = axis.step.max(0.0);
            let mut one = placed(mine);
            match end {
                End::Start => one.from = at.min(one.to - least).max(0.0),
                End::End => one.to = at.min(limit).max(one.from + least),
            }
            (Deed::Trim(end), vec![one], guide)
        }
    };
    let change = Change {
        deed,
        held: held.clone(),
        blocks: all,
    };
    Some((change, guide))
}

/// Whether a block of this change ends at a place, so that the line of the magnet is right.
pub(super) fn reaches<T, B>(change: &Change<T, B>, at: f64) -> bool {
    // A sum of large numbers is off by a hair.
    let is_there = |end: f64| (end - at).abs() <= end.abs().max(1.0) * 1e-9;
    let mut ends = change.blocks.iter().flat_map(|one| [one.from, one.to]);
    ends.any(is_there)
}
