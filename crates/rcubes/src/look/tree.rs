//! The measures of a tree.

use crate::theme::space;

/// Where the signs and the content of a tree stand, for [`Tree::shape`](crate::tree::Tree::shape).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tree {
    pub(crate) indent: f32,
    pub(crate) sign: f32,
    pub(crate) lead: f32,
    pub(crate) gap: f32,
    pub(crate) inset: bool,
    /// Where the column with the signs begins in a row, and how wide it is. Else it is the whole row.
    pub(crate) column: Option<(f32, f32)>,
}

impl Default for Tree {
    fn default() -> Self {
        Self::new(space::LARGE, 20.0).gaps(0.0, space::TINY)
    }
}

impl Tree {
    /// How far each level is moved in, and how wide the place of the sign is.
    pub fn new(indent: f32, sign: f32) -> Self {
        Self {
            indent,
            sign,
            lead: 0.0,
            gap: 0.0,
            inset: false,
            column: None,
        }
    }

    /// The room between what a row is moved in and its sign, and between that and the content. At the
    /// outermost level nothing is moved in.
    #[must_use]
    pub fn gaps(mut self, before: f32, behind: f32) -> Self {
        (self.lead, self.gap) = (before, behind);
        self
    }

    /// The ground of a row begins at its content, and the room before it is no part of the row.
    #[must_use]
    pub fn inset(mut self) -> Self {
        self.inset = true;
        self
    }

    /// Where the content of a row begins in its column. Half of the column is always left for it.
    pub(crate) fn name(&self, depth: usize, width: f32) -> f32 {
        self.places(depth).1.min(width / 2.0)
    }

    /// From where to where a press turns the row.
    pub(crate) fn sign_in(&self, depth: usize) -> std::ops::Range<f32> {
        let (sign, content) = self.places(depth);
        match self.column {
            Some((left, width)) => left + sign..left + content.min(width),
            None => sign..content,
        }
    }

    /// Where the sign of a row begins, and where its content does.
    pub(crate) fn places(&self, depth: usize) -> (f32, f32) {
        let sign = match depth {
            0 => 0.0,
            _ => self.indent * depth as f32 + self.lead,
        };
        // In a column very deep rows stand below each other, or nothing of them would be seen.
        let sign = self.column.map_or(sign, |(_, width)| {
            sign.min(width / 2.0 - self.sign - self.gap).max(0.0)
        });
        (sign, sign + self.sign + self.gap)
    }
}
