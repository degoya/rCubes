//! Distances and heights. iced scales all of them with the window, so they are for 100 percent.

/// Distances between things.
pub mod space {
    /// Inside of a thing, such as between an icon and its words.
    pub const TINY: f32 = 4.0;
    /// Between things of one group.
    pub const SMALL: f32 = 8.0;
    /// Between things that belong together.
    pub const MEDIUM: f32 = 12.0;
    /// Inside of a card.
    pub const LARGE: f32 = 16.0;
    /// Between groups, and at the edge of a page.
    pub const HUGE: f32 = 24.0;
}

/// The corners of buttons and fields.
pub const RADIUS: f32 = 4.0;
/// The corners of cards, dialogs and menus.
pub const RADIUS_LARGE: f32 = 8.0;
/// Between a control and the ring that shows the focus.
pub const RING_GAP: f32 = 2.0;
/// The ring that shows the focus.
pub const RING_WIDTH: f32 = 2.0;

/// How high a row is whose text has this size: its line and some room around it. 24 for a text of 13,
/// and 28 for 16. What a user wants on top of that is added, as in `row_height(13.0) + 4.0`.
pub fn row_height(text: f32) -> f32 {
    (text * 1.3 + 7.0).round()
}

/// How much room controls and rows take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Density {
    /// More on the screen.
    Compact,
    /// The usual.
    #[default]
    Normal,
    /// More room around everything, also easier to hit.
    Comfortable,
}

impl Density {
    /// All of them, from narrow to wide.
    pub const ALL: [Self; 3] = [Self::Compact, Self::Normal, Self::Comfortable];

    /// The height of a button or a field. Never below 24, the smallest target WCAG 2.2 allows.
    pub const fn control(self) -> f32 {
        match self {
            Self::Compact => 24.0,
            Self::Normal => 28.0,
            Self::Comfortable => 32.0,
        }
    }

    /// The height of a row in a list or a menu.
    pub const fn row(self) -> f32 {
        self.control()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_height_of_a_row_follows_the_size_of_its_text() {
        for (text, height) in [(8, 17.0), (13, 24.0), (16, 28.0), (24, 38.0)] {
            assert_eq!(row_height(text as f32), height, "{text}");
        }
        let sizes = || (8..=24).map(|size| size as f32);
        let heights: Vec<_> = sizes().map(row_height).collect();
        assert!(heights.is_sorted(), "{heights:?}");
        // The lines of iced are 1.3 times as high as their text.
        assert!(sizes().all(|size| row_height(size) > size * 1.3));
    }
}
