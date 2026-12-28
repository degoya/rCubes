//! What an open menu keeps while the view is built anew.

use iced_core::time::Instant;
use iced_core::{Pixels, Rectangle};

use super::item::signature;
use super::keys::next;
use super::{Entry, Item};

/// One of the menus that are open beside each other.
#[derive(Debug, Default)]
pub(super) struct Level {
    /// The row that the keyboard or the pointer is on.
    pub cursor: Option<usize>,
    /// The entry whose submenu is open, which is the next level.
    pub open: Option<usize>,
    /// How far the rows are scrolled.
    pub offset: f32,
    /// The row of the cursor has to come into sight.
    pub fresh: bool,
    /// How wide the words and the keys of each row are, once they are measured.
    pub widths: Vec<(f32, f32)>,
}

impl Level {
    fn at(cursor: Option<usize>) -> Self {
        Self {
            cursor,
            fresh: true,
            ..Self::default()
        }
    }
}

/// An entry that the pointer rests on, with its level and since when.
pub(super) type Rest = (usize, usize, Option<Instant>);

#[derive(Debug, Default)]
pub(super) struct State {
    pub open: bool,
    /// The last thing that went down was a button or a finger and no key.
    pub pointer: bool,
    /// Where a right click or a key opened it, seen from the corner of the content.
    pub anchor: Option<Rectangle>,
    pub levels: Vec<Level>,
    pub rest: Option<Rest>,
    /// Where a button went down: the level and the entry.
    pub pressed: Option<(usize, usize)>,
    /// The size of the letters that the widths belong to.
    pub size: Pixels,
    signature: u64,
}

impl State {
    /// Opens it. With `start` the cursor begins there, else on the first entry, but only for the
    /// keyboard.
    pub fn begin<M>(&mut self, items: &[Item<M>], start: Option<usize>) {
        let first = || next(items, None, false).filter(|_| !self.pointer);
        let cursor = start.or_else(first);
        *self = Self {
            open: true,
            pointer: self.pointer,
            anchor: self.anchor,
            levels: vec![Level::at(cursor)],
            signature: signature(items),
            ..Self::default()
        };
    }

    pub fn close(&mut self) {
        *self = Self {
            pointer: self.pointer,
            anchor: self.anchor,
            ..Self::default()
        };
    }

    /// The view was built anew with these items. When they are others than before, a click that
    /// is under way counts for nothing: another entry may lie under the pointer now.
    pub fn follow<M>(&mut self, items: &[Item<M>]) {
        let now = signature(items);
        if now == self.signature {
            return;
        }
        self.signature = now;
        self.pressed = None;
        self.rest = None;
        for at in 0..self.levels.len() {
            let Some(items) = rows(items, &self.levels, at) else {
                self.levels.truncate(at);
                break;
            };
            let level = &mut self.levels[at];
            let usable = |at: &usize| items.get(*at).and_then(Item::entry).is_some();
            level.cursor = level.cursor.filter(usable);
            level.widths.clear();
        }
        // The last one that is left has nothing open beside it.
        if let Some(last) = self.levels.last_mut() {
            last.open = None;
        }
    }

    /// Opens the submenu of an entry, in the place of what was open there.
    pub fn enter<M>(&mut self, at: usize, entry: usize, items: &[Item<M>]) {
        self.leave(at);
        let cursor = next(items, None, false).filter(|_| !self.pointer);
        self.levels[at].cursor = Some(entry);
        self.levels[at].open = Some(entry);
        self.levels.push(Level::at(cursor));
    }

    /// Closes everything beside this level.
    pub fn leave(&mut self, at: usize) {
        self.levels.truncate(at + 1);
        self.levels[at].open = None;
        self.pressed = None;
        self.rest = None;
    }
}

/// The rows of a level.
pub(super) fn rows<'a, M>(
    items: &'a [Item<M>],
    levels: &[Level],
    at: usize,
) -> Option<&'a [Item<M>]> {
    levels[..at].iter().try_fold(items, |items, level| {
        items.get(level.open?)?.entry().and_then(Entry::opens)
    })
}
