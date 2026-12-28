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
