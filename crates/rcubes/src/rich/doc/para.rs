//! What a paragraph looks like as a whole: its style, how high its lines are, the
//! room above and below it, its shading and the lines around it. The words of a heading carry
//! its look as their own formats, so every reader shows it and it can be changed word by word;
//! the style says what the paragraph is.

use crate::rich::doc::Edges;

use super::{Block, Color, Format, Kind, Shape};

/// The room above or below a paragraph that has some, in pixels.
pub const ROOM: u16 = 12;

/// The heights of a line that are kept, in hundredths of the usual one. What is lower is the
/// usual one: word processors write 107 % where nothing was chosen.
pub const LINES: std::ops::RangeInclusive<u16> = 110..=500;

/// The room between a paragraph's frame and its text, with the line.
pub const BOX_PAD: u16 = 7;
/// The room between a frame and the text above and below, in pixels.
pub const BOX_PAD_ACROSS: u16 = 3;

/// What a paragraph is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Style {
    /// Ordinary text.
    #[default]
    Normal,
    /// Ordinary text without room around it.
    NoSpacing,
    /// The largest heading.
    Heading1,
    /// The second heading.
    Heading2,
    /// The third heading.
    Heading3,
    /// The title of the whole text.
    Title,
    /// The line below the title.
    Subtitle,
}

/// How the words of a style look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Look {
    /// The size of its letters, in pixels.
    pub size: u16,
    /// Whether its letters are bold.
    pub bold: bool,
    /// None: the text's own.
    pub color: Option<Color>,
}

impl Style {
    /// Every style, as a list offers them.
    pub const ALL: [Self; 7] = [
        Self::Normal,
        Self::NoSpacing,
        Self::Heading1,
        Self::Heading2,
        Self::Heading3,
        Self::Title,
        Self::Subtitle,
    ];

    /// How its words look; `None`: as any text.
    #[must_use]
    pub fn look(self) -> Option<Look> {
        let look = |size, bold, color| Some(Look { size, bold, color });
        match self {
            Self::Normal | Self::NoSpacing => None,
            Self::Heading1 => look(27, true, None),
            Self::Heading2 => look(21, true, None),
            Self::Heading3 => look(16, true, None),
            Self::Title => look(35, false, None),
            Self::Subtitle => look(
                19,
                false,
                // fixed-colour: that of the document, as word processors have it
                Some(Color {
                    r: 89,
                    g: 89,
                    b: 89,
                }),
            ),
        }
    }

    /// The level of a heading.
    #[must_use]
    pub fn level(self) -> Option<u8> {
        match self {
            Self::Heading1 => Some(1),
            Self::Heading2 => Some(2),
            Self::Heading3 => Some(3),
            _ => None,
        }
    }
}

impl Look {
    /// Gives `format` this look; italics, lines, the font and the link stay.
    pub fn put(self, format: &mut Format) {
        format.size = Some(self.size);
        format.bold = self.bold;
        if self.color.is_some() {
            format.color = self.color;
        }
    }

    /// Takes it away again: what it says is `base`'s.
    fn take(self, format: &mut Format, base: &Format) {
        format.size = base.size;
        format.bold = base.bold;
        if self.color.is_some() && format.color == self.color {
            format.color = base.color;
        }
    }
}

/// What a paragraph looks like as a whole.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Para {
    /// Of a paragraph alone: an item and a cell have none.
    pub style: Style,
    /// How high its lines are, in hundredths of the usual one, within [`LINES`].
    pub line: Option<u16>,
    /// Whether there is room above it, and below. Not in a cell.
    pub before: bool,
    /// Whether there is room below it.
    pub after: bool,
    /// A cell's are its own ([`super::table::Cell`]).
    pub fill: Option<Color>,
    /// The edges of its frame that are drawn.
    pub edges: Edges,
}

impl Para {
    /// Whether it is painted or has a line around it.
    #[must_use]
    pub fn is_boxed(&self) -> bool {
        self.fill.is_some() || self.edges.any()
    }

    /// Whether its text keeps away from the sides: a line above or below alone moves nothing in.
    #[must_use]
    pub fn has_sides(&self) -> bool {
        self.fill.is_some() || self.edges.has(Edges::LEFT) || self.edges.has(Edges::RIGHT)
    }
}

/// Whether two paragraphs that follow each other stand in one frame.
#[must_use]
pub fn share_box(above: &Shape, below: &Shape) -> bool {
    above.para.is_boxed()
        && above.kind == Kind::Paragraph
        && below.kind == Kind::Paragraph
        && (above.quote, above.mark) == (below.quote, below.mark)
        && (above.para.fill, above.para.edges) == (below.para.fill, below.para.edges)
}

/// The room above a paragraph of `shape` that comes after one of `above`: of two that meet the
/// larger one counts, as in every mail program; a frame between them keeps both.
#[must_use]
pub fn room_above(above: Option<&Shape>, shape: &Shape) -> u16 {
    let meets = above.is_some_and(|above| {
        above.para.after
            && (share_box(above, shape) || !(above.para.is_boxed() || shape.para.is_boxed()))
    });
    if shape.para.before && !meets { ROOM } else { 0 }
}

/// Whether a reader of the plain text sees an empty line between the two.
#[must_use]
pub fn is_apart(above: &Shape, below: &Shape) -> bool {
    above.para.after || below.para.before
}

/// Whether a colour is the paper's: white, or hardly darker. A paragraph painted with it is not
/// painted.
#[must_use]
pub fn is_paper(color: Color) -> bool {
    color.r.min(color.g).min(color.b) >= 0xf8
}

impl Block {
    /// What it is painted with: a cell's fill, or a paragraph's.
    #[must_use]
    pub fn fill(&self) -> Option<Color> {
        match self.shape.kind {
            Kind::Cell(cell) => cell.fill,
            _ => self.shape.para.fill,
        }
    }

    /// Makes it a paragraph of `style`: its words get that look; from a style with one back they
    /// look like `base`.
    pub fn restyle(&mut self, style: Style, base: &Format) {
        let all = 0..self.len();
        if let Some(look) = self.shape.para.style.look() {
            self.format(&all, &|format| look.take(format, base));
        }
        if let Some(look) = style.look() {
            self.format(&all, &|format| look.put(format));
        }
        let para = &mut self.shape.para;
        para.style = style;
        if style == Style::NoSpacing {
            (para.line, para.before, para.after) = (None, false, false);
        }
    }
}

#[cfg(test)]
#[path = "../para_tests.rs"]
mod tests;
