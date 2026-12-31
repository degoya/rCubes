//! The horizontal line in the editor. It is a block without text: the caret goes over
//! it, and stands on it only where a click chose it or nothing else is left on that side. Then
//! Backspace and Delete take it away, and what is typed or pasted comes into a line of its own
//! below it. Nothing is ever written into it.

use super::{Block, Editor, Move, Pos, Selection, Shape, graphemes, history::Group};
use crate::rich::doc::{Kind, MAX_BLOCKS, MAX_TEXT};

impl Editor {
    /// Whether the caret alone stands on a horizontal line: the line is chosen.
    #[must_use]
    pub fn on_rule(&self) -> bool {
        self.selection.is_empty() && self.block(self.selection.caret.block).is_rule()
    }

    /// Whether a horizontal line can stand here: not in a table, whose cells hold text alone.
    #[must_use]
    pub fn takes_rule(&self) -> bool {
        let (start, end) = self.selection.ends();
        !self.touches_cell(start, end)
    }

    /// Puts a horizontal line in the place of the selection, and the caret into the line after
    /// it. `false`: no room, or none can stand here.
    pub fn insert_rule(&mut self) -> bool {
        if !self.takes_rule() {
            return false;
        }
        let quote = self.block(self.selection.ends().0.block).shape.quote;
        self.put(&[Block::rule(quote)], Group::Single)
    }

    /// The horizontal line `step` would go over from `from`, the start or the end of its block.
    pub(super) fn rule_beside(&self, from: Pos, step: Move) -> Option<usize> {
        let at = match step {
            Move::Left | Move::WordLeft if from.offset == 0 => from.block.checked_sub(1)?,
            Move::Right | Move::WordRight if from.offset == self.block(from.block).len() => {
                from.block + 1
            }
            _ => return None,
        };
        let block = self.doc.blocks.get(at)?;
        block.is_rule().then_some(at)
    }

    /// Takes the horizontal line `at` away. The words beside it stay apart; an empty line comes
    /// in its place where it is all there is, or where it parted two tables.
    pub(super) fn remove_rule(&mut self, at: usize, back: bool) {
        let cell = |at: usize| self.doc.blocks.get(at).map(|block| block.cell().is_some());
        let (before, after) = (at.checked_sub(1).and_then(cell), cell(at + 1));
        let needed = match (before, after) {
            (None, None) => true,
            (Some(before), after) => before && after != Some(false),
            (None, Some(_)) => false,
        };
        let caret = self.selection.caret;
        let new = if needed {
            vec![self.block(at).beside()]
        } else {
            Vec::new()
        };
        let to = if needed {
            Pos::new(caret.block, caret.offset)
        } else if caret.block > at {
            Pos::new(caret.block - 1, caret.offset)
        } else if caret.block < at {
            caret
        } else if after.is_some() && !(back && before.is_some()) {
            Pos::new(at, 0)
        } else {
            let above = self.doc.over(at.saturating_sub(1));
            Pos::new(above, self.block(above).len())
        };
        self.replace(at..at + 1, new, Group::Single, Selection::at(to));
        self.pending = None;
    }

    /// Enter with the caret on a horizontal line: a line below it, above it where it begins the
    /// text.
    pub(super) fn enter_at_rule(&mut self) -> bool {
        let at = self.selection.caret.block;
        if at > 0 {
            return self.put(&[Block::default()], Group::Single);
        }
        if self.doc.blocks.len() >= MAX_BLOCKS {
            return false;
        }
        let line = self.block(at).beside();
        self.replace(0..0, vec![line], Group::Single, Selection::default());
        true
    }

    /// Whether `pieces` in the place of the selection touch a horizontal line.
    pub(super) fn puts_by_rule(&self, pieces: &[Block]) -> bool {
        let (start, end) = self.selection.ends();
        let ends = [self.block(start.block), self.block(end.block)];
        let mut all = ends.into_iter().chain(pieces.first()).chain(pieces.last());
        all.any(Block::is_rule)
    }

    /// `put` where a horizontal line is at an end of the selection or of `pieces`: it joins no
    /// text. The one the caret stands on alone stays, and the pieces come below it; one that was
    /// chosen with what is beside it goes.
    pub(super) fn put_by_rule(&mut self, pieces: &[Block], group: Group) -> bool {
        let (start, end) = self.selection.ends();
        let Some((first, rest)) = pieces.split_first() else {
            return true;
        };
        let (from, to) = (self.block(start.block), self.block(end.block));
        let mut new = Vec::with_capacity(pieces.len() + 3);
        if start == end && from.is_rule() {
            new.push(from.clone());
        }
        let tail = to.slice(end.offset..to.len()).or_line();
        let mut head = from.slice(0..start.offset).or_line();
        let is_whole = |block: &Block| block.is_rule() || block.cell().is_some();
        if is_whole(first) {
            // An empty line before a table stays only to part it from another.
            let before = start.block.checked_sub(1);
            let parts = first.cell().is_some()
                && new.is_empty()
                && before.is_some_and(|at| self.block(at).cell().is_some());
            if parts || !head.is_empty() {
                new.push(head);
            }
            new.push(first.clone());
        } else {
            let bare = head.is_empty() && (tail.is_empty() || !rest.is_empty());
            if bare && first.shape != Shape::default() {
                head.shape = first.shape;
            } else if from.is_rule() && rest.is_empty() && !tail.is_empty() {
                // The line before it went: what is left of the words keeps its own shape.
                head.shape = tail.shape;
            }
            head.append(first);
            new.push(head);
        }
        new.extend(rest.iter().cloned());
        if new.last().is_some_and(Block::is_rule) {
            let mut line = tail.beside();
            if tail.is_empty() {
                line.shape.kind = Kind::Paragraph;
            }
            new.push(line);
        }
        let closing = new.last_mut().expect("the first piece is in it");
        let offset = closing.len();
        closing.append(&tail);
        let offset = graphemes::snap(closing.text(), offset);
        let adds: usize = pieces.iter().map(Block::len).sum();
        let blocks = self.doc.blocks.len() + new.len();
        if self.size + adds > MAX_TEXT || blocks > MAX_BLOCKS + (end.block + 1 - start.block) {
            return false;
        }
        let after = Selection::at(Pos::new(start.block + new.len() - 1, offset));
        self.replace(start.block..end.block + 1, new, group.opened(), after);
        self.pending = None;
        true
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "../edit_rule_tests.rs"]
mod tests;
