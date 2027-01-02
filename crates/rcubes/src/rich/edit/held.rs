//! Places held for a paste that is still being made ready: what is typed and undone
//! meanwhile moves them along, so the paste comes to where it was asked for, and the caret stays
//! with what is typed.

use std::sync::atomic::{AtomicU64, Ordering};

use super::{Block, Document, Editor, Format, Pos, Selection, Way};

/// The key of the caret's own place while a paste is put into a held one.
const CARET: u64 = u64::MAX;

/// The places held, in the order they were asked for.
#[derive(Debug, Clone, Default)]
pub(super) struct Held {
    places: Vec<(u64, Selection)>,
    /// The one something is put into now: those asked for later, and the caret, go behind it.
    putting: Option<u64>,
    /// The format chosen for the next letter of who is writing, while something is put in.
    pending: Option<Format>,
    /// The lines begun below the writer's own words in a quoted text: theirs as well.
    own: Vec<Pos>,
}

impl Held {
    /// Every place where `to` says it is.
    fn through(&mut self, to: impl Fn(Pos) -> Pos) {
        for (_, place) in &mut self.places {
            (place.anchor, place.caret) = (to(place.anchor), to(place.caret));
            place.columns = None;
        }
        self.own.iter_mut().for_each(|pos| *pos = to(*pos));
    }
}

impl Editor {
    /// Holds the place of the selection for what comes later, such as a picture that is still being
    /// loaded; answers its key. Whatever is written or undone meanwhile moves it along, and
    /// [`Rich::act_held`](crate::rich::Rich::act_held) puts something there.
    pub fn hold(&mut self) -> u64 {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let key = NEXT.fetch_add(1, Ordering::Relaxed);
        self.held.places.push((key, self.selection));
        key
    }

    /// Whether the place `key` is held.
    #[must_use]
    pub fn awaits(&self, key: u64) -> bool {
        self.held.places.iter().any(|(one, _)| *one == key)
    }

    /// Whether any place is held.
    #[must_use]
    pub fn awaits_paste(&self) -> bool {
        !self.held.places.is_empty()
    }

    /// Lets the place `key` go.
    pub fn let_place_go(&mut self, key: u64) {
        self.held.places.retain(|(one, _)| *one != key);
    }

    /// Chooses the held place `key`, for what is put there up to [`Self::end_held`]. Without it
    /// the caret stays where it is.
    pub(crate) fn begin_held(&mut self, key: u64) {
        let of_key = |(one, _): &(u64, Selection)| *one == key;
        let Some(at) = self.held.places.iter().position(of_key) else {
            return;
        };
        let (_, place) = self.held.places.remove(at);
        self.held.putting = Some(key);
        if place == self.selection {
            // Nothing else was done: the caret goes behind what comes, as after any paste.
            return;
        }
        self.held.places.push((CARET, self.selection));
        self.held.pending = self.pending.take();
        self.select(place.anchor, place.caret);
        self.selection.columns = place.columns;
    }

    /// What came is put in: the caret is back with what was typed.
    pub(crate) fn end_held(&mut self) {
        self.held.putting = None;
        let of_caret = |(one, _): &(u64, Selection)| *one == CARET;
        if let Some(at) = self.held.places.iter().position(of_caret) {
            let (_, back) = self.held.places.remove(at);
            self.select(back.anchor, back.caret);
            self.selection.columns = back.columns;
            self.pending = self.held.pending.take();
        }
    }

    /// The line `at` is the writer's own from now on.
    pub(super) fn is_own_now(&mut self, at: usize) {
        self.held.own.retain(|pos| pos.block != at);
        self.held.own.push(Pos::new(at, 0));
    }

    /// Whether the line `at` was begun below the writer's own words.
    pub(super) fn is_own(&self, at: usize) -> bool {
        self.held.own.iter().any(|pos| pos.block == at)
    }

    /// [`rewrite`](Self::rewrite) by who knows where each place is then.
    pub(crate) fn rewrite_placed(
        &mut self,
        doc: Document,
        way: Way,
        caret: Pos,
        place: impl Fn(Pos) -> Pos,
    ) -> bool {
        let mut held = self.held.clone();
        let room = self.rewrite(doc, way, caret);
        if room {
            held.through(|pos| self.clamp(place(pos)));
            self.held = held;
        }
        room
    }

    /// The held places after `now` blocks from `at` on took the place of `removed`.
    pub(super) fn move_held(&mut self, at: usize, removed: &[Block], now: usize) {
        if self.held.places.is_empty() && self.held.own.is_empty() {
            return;
        }
        let putting = self.held.putting;
        let mut held = std::mem::take(&mut self.held);
        let moves = Moves::new(at, removed, &self.doc.blocks[at..at + now]);
        for (key, place) in &mut held.places {
            let behind = putting.is_some_and(|putting| *key > putting);
            *place = moves.selection(*place, behind);
            place.anchor = self.clamp(place.anchor);
            place.caret = self.clamp(place.caret);
        }
        for pos in &mut held.own {
            *pos = self.clamp(moves.selection(Selection::at(*pos), false).caret);
        }
        self.held = held;
    }
}

/// A change, block by block where there are as many as before: then one can have changed in several
/// places, as when a word is replaced everywhere.
struct Moves<'a> {
    at: usize,
    removed: &'a [Block],
    new: &'a [Block],
    whole: Moved,
}

impl<'a> Moves<'a> {
    fn new(at: usize, removed: &'a [Block], new: &'a [Block]) -> Self {
        Self {
            at,
            removed,
            new,
            whole: Moved::new(at, removed, new),
        }
    }

    /// The change of the block `block` alone.
    fn of(&self, block: usize) -> Option<Moved> {
        let here = block.checked_sub(self.at)?;
        let (one, other) = (self.removed.get(here)?, self.new.get(here)?);
        let both = (std::slice::from_ref(one), std::slice::from_ref(other));
        Some(Moved::new(block, both.0, both.1))
    }

    fn selection(&self, place: Selection, behind: bool) -> Selection {
        let (from, to) = place.ends();
        if self.removed.len() != self.new.len() || place.columns.is_some() {
            return self.whole.selection(place, behind);
        }
        let (first, last) = (self.of(from.block), self.of(to.block));
        if from.block == to.block {
            return first.map_or(place, |first| first.selection(place, behind));
        }
        let between = (from.block + 1..to.block).any(|block| {
            self.of(block)
                .is_some_and(|one| one.before.bytes != one.after.bytes)
        });
        let end = Pos::new(from.block, usize::MAX / 2);
        let inside = between
            || first.as_ref().is_some_and(|one| one.is_inside(from, end))
            || last
                .as_ref()
                .is_some_and(|one| one.is_inside(Pos::new(to.block, 0), to));
        let moved = |one: &Option<Moved>, pos, behind| {
            one.as_ref().map_or(pos, |one: &Moved| one.pos(pos, behind))
        };
        if inside {
            return Selection::at(moved(&first, from, behind));
        }
        // What was written at either end is not chosen.
        let (from, to) = (moved(&first, from, true), moved(&last, to, false));
        if place.anchor <= place.caret {
            Selection::of(from, to)
        } else {
            Selection::of(to, from)
        }
    }
}

/// One change of the document: the blocks before and after it, and what both begin and end with.
struct Moved {
    at: usize,
    before: Flat,
    after: Flat,
    /// How many bytes are the same at the start and at the end, each counted alone.
    start: usize,
    end: usize,
}

impl Moved {
    fn new(at: usize, removed: &[Block], new: &[Block]) -> Self {
        let (before, after) = (Flat::of(removed), Flat::of(new));
        let same = |(one, other): &(&u8, &u8)| one == other;
        let start = before.bytes.iter().zip(&after.bytes).take_while(same);
        let start = start.count();
        let ends = before.bytes.iter().rev().zip(after.bytes.iter().rev());
        let end = ends.take_while(same).count();
        Self {
            at,
            before,
            after,
            start,
            end,
        }
    }

    /// Where `place` is now. What was written over a chosen place took its words, and it is only
    /// where they stood. `behind`: something put in right at it stands before it.
    fn selection(&self, place: Selection, behind: bool) -> Selection {
        let (from, to) = place.ends();
        if from == to {
            return Selection {
                columns: place.columns.filter(|_| !self.touches(from)),
                ..Selection::at(self.pos(from, behind))
            };
        }
        // Chosen columns are cells, not a stretch of the text.
        if (place.columns.is_some() && (self.touches(from) || self.touches(to)))
            || self.is_inside(from, to)
        {
            return Selection::at(self.pos(from, behind));
        }
        // What was written at either end is not chosen.
        let (from, to) = (self.pos(from, true), self.pos(to, false));
        let to = to.max(from);
        let (anchor, caret) = if place.anchor <= place.caret {
            (from, to)
        } else {
            (to, from)
        };
        Selection {
            columns: place.columns,
            ..Selection::of(anchor, caret)
        }
    }

    /// Whether `pos` stands in one of the changed blocks.
    fn touches(&self, pos: Pos) -> bool {
        (self.at..self.at + self.before.starts.len()).contains(&pos.block)
    }

    /// Whether the change reaches between `from` and `to`.
    fn is_inside(&self, from: Pos, to: Pos) -> bool {
        let blocks = self.at + self.before.starts.len();
        if to.block < self.at || from.block >= blocks {
            return false;
        }
        let first = if from.block < self.at {
            0
        } else {
            self.before.flat(self.at, from)
        };
        let last = if to.block >= blocks {
            self.before.bytes.len()
        } else {
            self.before.flat(self.at, to)
        };
        let end = self.end.min(self.shorter() - self.start);
        let changed = self.start..self.before.bytes.len() - end;
        let words = self.before.bytes != self.after.bytes;
        words && changed.start < last && changed.end > first
    }

    fn shorter(&self) -> usize {
        self.before.bytes.len().min(self.after.bytes.len())
    }

    fn pos(&self, pos: Pos, behind: bool) -> Pos {
        if pos.block < self.at {
            return pos;
        }
        if !self.touches(pos) {
            let block = pos.block - self.before.starts.len() + self.after.starts.len();
            return Pos::new(block, pos.offset);
        }
        let flat = self.before.flat(self.at, pos);
        let from_end = self.before.bytes.len() - flat;
        // Which end is asked first says on which side of new words it stays.
        let (start, end) = if behind {
            (self.start.min(self.shorter() - self.end), self.end)
        } else {
            (self.start, self.end.min(self.shorter() - self.start))
        };
        let flat = if behind && from_end <= end {
            self.after.bytes.len() - from_end
        } else if flat <= start {
            flat
        } else if from_end <= end {
            self.after.bytes.len() - from_end
        } else {
            start
        };
        self.after.pos(self.at, flat)
    }
}

/// The text of some blocks in one piece.
struct Flat {
    bytes: Vec<u8>,
    /// Where each block begins.
    starts: Vec<usize>,
}

impl Flat {
    fn of(blocks: &[Block]) -> Self {
        let mut flat = Self {
            bytes: Vec::new(),
            starts: Vec::with_capacity(blocks.len()),
        };
        for block in blocks {
            if !flat.starts.is_empty() {
                // No byte of a text.
                flat.bytes.push(0xFF);
            }
            flat.starts.push(flat.bytes.len());
            flat.bytes.extend(block.text().as_bytes());
        }
        flat
    }

    fn flat(&self, at: usize, pos: Pos) -> usize {
        (self.starts[pos.block - at] + pos.offset).min(self.bytes.len())
    }

    /// The place of the byte `flat`, its blocks beginning at the block `at`.
    fn pos(&self, at: usize, flat: usize) -> Pos {
        let block = self.starts.partition_point(|start| *start <= flat);
        let block = block.saturating_sub(1);
        let start = self.starts.get(block).copied().unwrap_or_default();
        Pos::new(at + block, flat - start)
    }
}

#[cfg(test)]
#[path = "../held_tests.rs"]
mod tests;
