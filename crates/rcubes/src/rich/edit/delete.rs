//! Deleting: the selection, or what a move goes over; Backspace at the start of a block.

use super::{Block, Editor, Kind, Move, history::Group};

impl Editor {
    /// Deletes the selection, or what `step` goes over from the caret.
    pub fn delete(&mut self, step: Move) {
        let mut group = Group::Single;
        if self.selection.is_empty() {
            let caret = self.selection.caret;
            let back = step.is_back();
            if self.on_rule() {
                return self.remove_rule(caret.block, back);
            }
            if back && caret.offset == 0 && self.leave_at_start() {
                return;
            }
            if let Some(rule) = self.rule_beside(caret, step) {
                return self.remove_rule(rule, back);
            }
            let to = self.target(caret, step);
            if to == caret {
                return;
            }
            if to.block != caret.block && self.touches_cell(caret, to) {
                return self.over_the_edge(caret, to);
            }
            let before = self.selection;
            group = if to.block != caret.block {
                Group::Single
            } else if back {
                Group::Backspace
            } else {
                Group::Delete
            };
            self.selection.anchor = to;
            self.put(&[Block::default()], group);
            // Undo brings the caret back, not a selection nobody made.
            self.history.set_before(before);
            return;
        }
        if self.put(&[Block::default()], group) {
            self.pending = None;
        }
    }

    /// Backspace at a block's start: a list item becomes a paragraph, a quoted block behind one
    /// less quoted steps out of the quote; else the block joins the one before.
    fn leave_at_start(&mut self) -> bool {
        let at = self.selection.caret.block;
        let shape = self.block(at).shape;
        let before = at.checked_sub(1).map(|at| self.block(at).shape.quote);
        let quoted = shape.quote > before.unwrap_or(0);
        let cell = matches!(shape.kind, Kind::Cell(_));
        if cell || (shape.kind == Kind::Paragraph && !quoted) {
            return false;
        }
        let mut block = self.block(at).clone();
        if shape.kind == Kind::Paragraph {
            block.shape.quote -= 1;
        } else {
            block.shape.kind = Kind::Paragraph;
        }
        self.replace(at..at + 1, vec![block], Group::Single, self.selection);
        true
    }
}
