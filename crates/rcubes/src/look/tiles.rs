//! The measures of tiles.

use crate::theme::space;

/// How large tiles are, for [`Tiles::shape`](crate::tiles::Tiles::shape). As many as fit stand beside
/// each other, and they share what is left of the width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tiles {
    pub(crate) least: f32,
    pub(crate) more: f32,
    pub(crate) gap: f32,
    pub(crate) lead: f32,
    pub(crate) fixed: bool,
}

impl Default for Tiles {
    fn default() -> Self {
        Self::new(140.0, 28.0).gap(space::SMALL)
    }
}

impl Tiles {
    /// The least width of a tile, and how much higher than wide it is: the room for the words below a
    /// square picture.
    pub fn new(least: f32, more: f32) -> Self {
        Self {
            least,
            more,
            gap: 0.0,
            lead: 0.0,
            fixed: false,
        }
    }

    /// The room between two tiles, beside and below each other.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// The room above the first ones, which scrolls along.
    #[must_use]
    pub fn lead(mut self, lead: f32) -> Self {
        self.lead = lead;
        self
    }

    /// Each tile is just as wide as the least width. The lines stand at the left, and what is left of the
    /// width stays empty.
    #[must_use]
    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }

    /// How many stand beside each other in this width, and how wide each is.
    pub(crate) fn fit(&self, width: f32) -> (usize, f32) {
        if !width.is_finite() {
            return (1, self.least.max(1.0));
        }
        let least = self.least.max(1.0);
        let columns = ((width + self.gap) / (least + self.gap)).max(1.0) as usize;
        if self.fixed {
            return (columns, least);
        }
        let gaps = self.gap * (columns - 1) as f32;
        (columns, ((width - gaps) / columns as f32).floor().max(1.0))
    }
}
