//! The one way the document changes, and the way back: undo and redo.

use std::ops::Range;

use super::{Block, Editor, Selection, history::Group};

impl Editor {
    /// The one way the document changes: `new` in place of the blocks in `range`, the caret at
    /// `after`.
    pub(super) fn replace(
        &mut self,
        range: Range<usize>,
        mut new: Vec<Block>,
        group: Group,
        after: Selection,
    ) {
        if let Some(keeps) = self.keeps {
            keeps(&self.doc.blocks[range.clone()], &mut new);
        }
        self.replace_as_is(range, new, group, after);
    }

    /// [`Self::replace`] with the marks of `new` as they are.
    pub(super) fn replace_as_is(
        &mut self,
        range: Range<usize>,
        new: Vec<Block>,
        group: Group,
        after: Selection,
    ) {
        let before = self.selection;
        let now = new.len();
        let removed = self.splice(range.clone(), new);
        self.history.push(range.start, removed, now, before, group);
        self.selection = after;
    }

    /// Puts `new` in the place of the blocks in `range` and answers those.
    fn splice(&mut self, range: Range<usize>, new: Vec<Block>) -> Vec<Block> {
        let (at, now) = (range.start, new.len());
        let first = self.next_id;
        self.next_id += new.len() as u64;
        self.ids.splice(range.clone(), first..self.next_id);
        self.size += new.iter().map(Block::len).sum::<usize>();
        let removed: Vec<Block> = self.doc.blocks.splice(range, new).collect();
        self.size -= removed.iter().map(Block::len).sum::<usize>();
        self.move_held(at, &removed, now);
        removed
    }

    /// Takes back the last operation; `false` when there is none.
    pub fn undo(&mut self) -> bool {
        self.turn(true)
    }

    /// Does the last undone operation again.
    pub fn redo(&mut self) -> bool {
        self.turn(false)
    }

    fn turn(&mut self, back: bool) -> bool {
        let Some(mut entry) = self.history.take(back) else {
            return false;
        };
        let range = entry.at..entry.at + entry.now;
        entry.now = entry.blocks.len();
        let blocks = std::mem::take(&mut entry.blocks);
        entry.blocks = self.splice(range, blocks);
        std::mem::swap(&mut entry.selection, &mut self.selection);
        if let Some(way) = &mut entry.way {
            std::mem::swap(way, &mut self.way);
        }
        self.pending = None;
        self.history.put(entry, back);
        true
    }
}
