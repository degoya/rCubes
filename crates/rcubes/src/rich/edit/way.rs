//! How the text is written: with formats, or as plain text. The way is part of the history: switching
//! is one operation, and undoing it brings what was before back whole, with its formats, its tables,
//! its pictures and the way it was written.

use std::sync::Arc;

use super::{Block, Document, Editor, Pos, Selection, history::Group};
use crate::rich::doc::{MAX_BLOCKS, MAX_TEXT};

/// The way a document is written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Way {
    /// As plain text: every block is a line of it, without a format.
    pub plain: bool,
    /// Names that the program keeps with the text, such as of the pictures that go along as files
    /// because a plain text shows none.
    pub carried: Vec<Arc<str>>,
}

impl Editor {
    /// How the document is written.
    #[must_use]
    pub fn way(&self) -> &Way {
        &self.way
    }

    /// Whether it is written as plain text.
    #[must_use]
    pub fn is_plain(&self) -> bool {
        self.way.plain
    }

    /// The document is written like this from its opening on: nothing to undo.
    pub fn begin_in(&mut self, way: Way) {
        self.way = way;
    }

    /// Puts `doc` in the place of the whole text, written as `way` says, the caret at `caret`: one
    /// operation. What is the same in both keeps its layout, and each block the mark it has in `doc`:
    /// [`keep_marks`](Self::keep_marks) is not asked. `false`: no room, and nothing changed.
    pub fn rewrite(&mut self, doc: Document, way: Way, caret: Pos) -> bool {
        let mut new = doc.blocks;
        if new.len() > MAX_BLOCKS || new.iter().map(Block::len).sum::<usize>() > MAX_TEXT {
            return false;
        }
        let old = &self.doc.blocks;
        let most = old.len().min(new.len());
        let head = (0..most).take_while(|at| old[*at] == new[*at]).count();
        let tail = (0..most - head)
            .take_while(|at| old[old.len() - 1 - at] == new[new.len() - 1 - at])
            .count();
        let same = head == old.len() && head == new.len();
        if !same || way != self.way {
            let range = head..old.len() - tail;
            new.truncate(new.len() - tail);
            new.drain(..head);
            self.history.close();
            self.replace_as_is(range, new, Group::Single, Selection::at(caret));
            if way != self.way {
                self.go_on(way);
            }
        }
        self.select(caret, caret);
        true
    }

    /// `names` are [carried](Way::carried) from now on: a part of the operation since the
    /// [`state`](Self::state) `since`, else one of its own.
    pub fn carry(&mut self, since: u64, names: impl IntoIterator<Item = Arc<str>>) {
        let mut way = self.way.clone();
        for name in names {
            if !way.carried.contains(&name) {
                way.carried.push(name);
            }
        }
        if way == self.way {
            return;
        }
        if self.history.state() == since {
            self.history.close();
            self.history
                .push(0, Vec::new(), 0, self.selection, Group::Single);
        }
        self.go_on(way);
    }

    /// The way is `way` from now on; undoing the last operation brings the one before back.
    fn go_on(&mut self, way: Way) {
        let before = std::mem::replace(&mut self.way, way);
        self.history.note_way(before);
        self.history.close();
        self.pending = None;
    }

    /// `name` is carried no more, and no undo and no redo brings it back.
    pub fn let_go(&mut self, name: &str) {
        self.way.carried.retain(|one| **one != *name);
        self.history.let_go(name);
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "../way_tests.rs"]
mod tests;
