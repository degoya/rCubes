//! The look of two versions beside each other.

use iced_core::{Color, Font, Pixels, Theme};

use super::{List, Paint};
use crate::compare::{Kind, Side};
use crate::theme::{Colors, Role, TEXT};

/// Which line it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompareStatus {
    /// What its row is.
    pub kind: Kind,
    /// At which side it stands.
    pub side: Side,
    /// There is a line here, and not only a gap beside one of the other version.
    pub there: bool,
}

/// The colours of a line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompareStyle {
    /// Behind its text.
    pub ground: Option<Color>,
    /// Behind the parts that the other version does not have.
    pub part: Color,
    /// Its text.
    pub text: Color,
    /// Its number, and the sign before the text.
    pub number: Color,
}

impl CompareStyle {
    /// That of `rcubes`, for `..CompareStyle::of(theme, status)`.
    pub fn of(theme: &Theme, status: CompareStatus) -> Self {
        let colors = Colors::of(theme);
        let (ground, text) = (colors.get(Role::Background), colors.get(Role::Text));
        let color = match (status.kind, status.side) {
            (Kind::Same, _) => None,
            (Kind::Removed, _) | (Kind::Changed, Side::Left) => Some(colors.get(Role::Danger)),
            (Kind::Added, _) | (Kind::Changed, Side::Right) => Some(colors.get(Role::Success)),
        };
        let shades = color.map(|color| [ground.mix(color, 14), ground.mix(color, 34)]);
        let [own, part] = shades.unwrap_or([ground; 2]);
        Self {
            ground: if status.there {
                shades.map(|_| own.into())
            } else {
                Some(colors.get(Role::Surface).into())
            },
            part: part.into(),
            text: text.readable(&[own, part], TEXT).into(),
            // It stands on the ground of a chosen row, too.
            number: text.into(),
        }
    }
}

/// How a program draws a comparison, for [`Compare::look`](crate::compare::Compare::look).
#[derive(Debug, Clone)]
pub struct Compare {
    pub(crate) paint: Paint<CompareStatus, CompareStyle>,
    pub(crate) list: List,
    pub(crate) size: Pixels,
    pub(crate) font: Font,
    pub(crate) numbers: Option<f32>,
}

impl Compare {
    /// That of `rcubes`.
    pub(crate) fn usual() -> Self {
        Self::new(CompareStyle::of)
    }

    /// Painted like this.
    pub fn new(style: impl Fn(&Theme, CompareStatus) -> CompareStyle + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            list: List::new(super::list::usual_row).row(20.0, 4.0),
            size: Pixels(13.0),
            font: Font::MONOSPACE,
            numbers: None,
        }
    }

    /// The list that the rows stand in, with their height. A row needs room for its text.
    #[must_use]
    pub fn list(mut self, list: List) -> Self {
        self.list = list;
        self
    }

    /// The size and the font of the lines, else 13 and the one with equally wide letters.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>, font: Font) -> Self {
        (self.size, self.font) = (size.into(), font);
        self
    }

    /// How wide the numbers are, else as the longest one.
    #[must_use]
    pub fn numbers(mut self, width: f32) -> Self {
        self.numbers = Some(width);
        self
    }
}
