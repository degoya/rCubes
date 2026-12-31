//! The small parts of a look: a colour, letters above or below the line, lines around a paragraph.

/// A colour, without alpha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
}

/// Text above or below its line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Script {
    /// Above the line.
    Super,
    /// Below the line.
    Sub,
}

impl Script {
    /// The size of such letters over that of the text around them: written, read and printed
    /// alike.
    pub const SMALLER: f32 = 0.7;

    /// How far they stand above their line, over the size of the text around them; below it is
    /// less than nothing.
    #[must_use]
    pub const fn rise(self) -> f32 {
        match self {
            Self::Super => 0.33,
            Self::Sub => -0.14,
        }
    }
}

/// The edges of an element a line is drawn on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Edges(u8);

impl Edges {
    /// No edge.
    pub const NONE: Self = Self(0);
    /// The upper edge.
    pub const TOP: Self = Self(1);
    /// The right edge.
    pub const RIGHT: Self = Self(2);
    /// The lower edge.
    pub const BOTTOM: Self = Self(4);
    /// The left edge.
    pub const LEFT: Self = Self(8);
    /// All four.
    pub const ALL: Self = Self(15);

    /// Whether there is a line at all.
    #[must_use]
    pub fn any(self) -> bool {
        self != Self::NONE
    }

    /// Whether there is one on all of `edges`.
    #[must_use]
    pub fn has(self, edges: Self) -> bool {
        self.0 & edges.0 == edges.0
    }

    /// It with a line on `edges` or (`on` is false) without.
    #[must_use]
    pub fn with(self, edges: Self, on: bool) -> Self {
        Self(if on {
            self.0 | edges.0
        } else {
            self.0 & !edges.0
        })
    }
}
