//! The history of the editor. An operation is the blocks it took away and how many
//! stand there now; undoing swaps the two, which makes it its own redo. Typing without a pause
//! in the text - no move, no Enter, no other command - is one operation, as in Outlook; so are
//! several Backspaces or Deletes in a row.

use super::{Selection, Way};
use crate::rich::doc::Block;

/// The most operations kept, and the most text they keep in bytes; the oldest go first.
pub const MAX_STEPS: usize = 1_000;
pub const MAX_KEPT: usize = 16 * 1024 * 1024;

/// What an operation may grow with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Typing,
    /// Typing over a selection: the first of a row of typing.
    TypingOver,
    Backspace,
    Delete,
    /// Never grows.
    Single,
    /// Addresses made links of their own accord; never grows.
    Links,
}

impl Group {
    /// The group of an operation that takes a selection away as well.
    pub fn opened(self) -> Self {
        match self {
            Self::Typing => Self::TypingOver,
            other => other,
        }
    }

    /// Whether an operation of this group goes into the last one of group `last`.
    fn joins(self, last: Self) -> bool {
        match self {
            Self::Typing => matches!(last, Self::Typing | Self::TypingOver),
            Self::Backspace | Self::Delete => self == last,
            Self::TypingOver | Self::Single | Self::Links => false,
        }
    }
}

/// One operation.
#[derive(Debug, Clone)]
pub struct Entry {
    /// The first block it changed.
    pub at: usize,
    /// What stood there.
    pub blocks: Vec<Block>,
    /// How many blocks stand there now.
    pub now: usize,
    /// The selection to go back to.
    pub selection: Selection,
    /// The way the text is written on its other side, where that is another one.
    pub way: Option<Way>,
    group: Group,
    /// The state of the document on its other side.
    state: u64,
}

impl Entry {
    fn kept(&self) -> usize {
        self.blocks
            .iter()
            .map(|b| b.len() + size_of::<Block>())
            .sum()
    }
}

#[derive(Debug, Clone, Default)]
pub struct History {
    undo: std::collections::VecDeque<Entry>,
    redo: Vec<Entry>,
    /// Whether the last operation may still grow.
    open: bool,
    kept: usize,
    /// The number of the document's state now, and of the one that counts as kept.
    state: u64,
    saved: u64,
    last_state: u64,
}

impl History {
    /// Notes an operation, or lets the last one grow.
    pub fn push(
        &mut self,
        at: usize,
        blocks: Vec<Block>,
        now: usize,
        selection: Selection,
        group: Group,
    ) {
        self.redo.clear();
        let before = self.state;
        self.last_state += 1;
        self.state = self.last_state;
        if self.open
            && now == 1
            && blocks.len() == 1
            && let Some(last) = self.undo.back_mut()
            && group.joins(last.group)
            // Typing over several cells goes on in the first of them.
            && (last.at..last.at + last.now).contains(&at)
        {
            return;
        }
        self.open = true;
        let entry = Entry {
            at,
            blocks,
            now,
            selection,
            way: None,
            group,
            state: before,
        };
        self.kept += entry.kept();
        self.undo.push_back(entry);
        while self.undo.len() > MAX_STEPS || (self.kept > MAX_KEPT && self.undo.len() > 1) {
            if let Some(oldest) = self.undo.pop_front() {
                self.kept -= oldest.kept();
            }
        }
    }

    /// Before the last operation the text was written like this.
    pub fn note_way(&mut self, before: Way) {
        if let Some(last) = self.undo.back_mut() {
            last.way.get_or_insert(before);
        }
    }

    /// No operation brings the name `name` back any more.
    pub fn let_go(&mut self, name: &str) {
        let ways = self.undo.iter_mut().chain(&mut self.redo);
        for way in ways.filter_map(|entry| entry.way.as_mut()) {
            way.carried.retain(|one| **one != *name);
        }
    }

    /// The last operation takes nothing more.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// The selection the operation just noted goes back to, unless it grew an older one.
    pub fn set_before(&mut self, selection: Selection) {
        if let Some(last) = self.undo.back_mut()
            && !last.selection.is_empty()
            && last.group != Group::TypingOver
        {
            last.selection = selection;
        }
    }

    /// The operation to undo (`back`) or to do again.
    pub fn take(&mut self, back: bool) -> Option<Entry> {
        self.open = false;
        if back {
            let entry = self.undo.pop_back()?;
            self.kept -= entry.kept();
            Some(entry)
        } else {
            self.redo.pop()
        }
    }

    /// The turned operation, for the other direction.
    pub fn put(&mut self, mut entry: Entry, back: bool) {
        std::mem::swap(&mut entry.state, &mut self.state);
        if back {
            self.redo.push(entry);
        } else {
            self.kept += entry.kept();
            self.undo.push_back(entry);
        }
    }

    pub fn is_changed(&self) -> bool {
        self.state != self.saved
    }

    pub fn mark_kept(&mut self) {
        self.saved = self.state;
        self.open = false;
    }

    /// The last operation: its first block, how many blocks it left, and its group.
    pub fn last(&self) -> Option<(usize, usize, Group)> {
        self.undo.back().map(|last| (last.at, last.now, last.group))
    }

    /// The blocks the last undo gave back.
    pub fn undone(&self) -> Option<std::ops::Range<usize>> {
        self.redo.last().map(|last| last.at..last.at + last.now)
    }

    /// The number of the document's state: the same again once a change is undone.
    pub fn state(&self) -> u64 {
        self.state
    }

    /// How many operations can be undone (`back`) or done again.
    pub fn steps(&self, back: bool) -> usize {
        if back {
            self.undo.len()
        } else {
            self.redo.len()
        }
    }
}

impl super::Editor {
    /// Whether [`Self::undo`] (`back`) or [`Self::redo`] has something to do.
    #[must_use]
    pub fn can_turn(&self, back: bool) -> bool {
        self.history.steps(back) > 0
    }
}
