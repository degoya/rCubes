//! The room above and below a paragraph, and the frame around those that share one
//!: where a row's text stands between its edges.

use iced_core::Rectangle;

use super::Row;
use crate::rich::doc::{
    Block,
    para::{BOX_PAD, BOX_PAD_ACROSS, ROOM, room_above, share_box},
};

/// Which ends of a frame a row has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ends {
    pub first: bool,
    pub last: bool,
}

/// How far a frame's paint and lines stand out of the text at its sides.
pub(super) fn side(block: &Block) -> f32 {
    if block.cell().is_none() && block.shape.para.has_sides() {
        f32::from(BOX_PAD)
    } else {
        0.0
    }
}

impl Row {
    /// Places the text of the block `at`, which is no cell, below the row's upper edge; answers
    /// how high the row is.
    pub(super) fn space(&mut self, blocks: &[Block], at: usize) -> f32 {
        let shape = &blocks[at].shape;
        let above = at.checked_sub(1).map(|above| &blocks[above].shape);
        let below = blocks.get(at + 1).map(|below| &below.shape);
        let boxed = shape.para.is_boxed();
        self.ends = Ends {
            first: boxed && !above.is_some_and(|above| share_box(above, shape)),
            last: boxed && !below.is_some_and(|below| share_box(shape, below)),
        };
        let pad = |end| if end { BOX_PAD_ACROSS } else { 0 };
        let above = above.filter(|above| {
            // A cell ends its own: nothing of it is below it.
            !matches!(above.kind, crate::rich::doc::Kind::Cell(_))
        });
        self.head = f32::from(room_above(above, shape) + pad(self.ends.first));
        let after = if shape.para.after { ROOM } else { 0 };
        self.head + self.text + f32::from(after + pad(self.ends.last))
    }

    /// The row's part of its frame.
    #[must_use]
    pub fn frame(&self) -> Rectangle {
        Rectangle {
            x: self.start - self.side,
            y: self.top,
            width: self.width + 2.0 * self.side,
            height: self.height,
        }
    }
}
