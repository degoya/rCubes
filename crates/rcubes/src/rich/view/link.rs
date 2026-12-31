//! The link under a point of the screen.

use std::sync::Arc;

use iced_core::Rectangle;

use super::{Screen, View};
use crate::rich::{
    doc::{Block, links, picture::MARK},
    edit::Pos,
};

/// A link of the text, and the piece of it that was pointed at.
#[derive(Debug, Clone, PartialEq)]
pub struct LinkAt {
    pub from: Pos,
    pub to: Pos,
    pub target: Arc<str>,
    /// Its words; none for a picture.
    pub words: String,
    pub piece: Rectangle,
}

impl View {
    /// The link of `blocks` under `point`: on its letters, not beside them.
    #[must_use]
    pub fn link_at(&self, blocks: &[Block], point: Screen) -> Option<LinkAt> {
        let at = self.block_at(point);
        let (row, block) = (self.rows.get(at)?, blocks.get(at)?);
        links(block).into_iter().find_map(|link| {
            let (from, to) = (link.place.start, link.place.end);
            let pieces = row.pieces(from, to, point.y, point.y).into_iter();
            let own = row
                .pictures()
                .filter(|(at, _)| (from..to).contains(at))
                .map(|(_, place)| place);
            let mut pieces = pieces.map(|piece| piece.bounds).chain(own);
            let piece = pieces.find(|piece| piece.contains(point))?;
            Some(LinkAt {
                from: Pos::new(at, from),
                to: Pos::new(at, to),
                target: link.target,
                words: block.text()[link.place].replace(MARK, ""),
                piece,
            })
        })
    }
}
