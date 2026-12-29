//! The look of the border between two parts.

use iced_core::{Color, Theme};

use super::{Focus, Paint, Ring};
use crate::theme::{Colors, RADIUS, Role, space};

/// What the hand does with a border.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SplitStatus {
    /// The pointer is on it.
    pub hovered: bool,
    /// It is being dragged.
    pub held: bool,
}

/// How a program draws the border between two parts, for
/// [`Split::look`](crate::split::Split::look).
#[derive(Debug, Clone)]
pub struct Split {
    pub(crate) paint: Paint<SplitStatus, Option<Color>>,
    pub(crate) gap: f32,
    pub(crate) line: f32,
    pub(crate) focus: Focus,
}

impl Default for Split {
    /// That of `rcubes`: a thin line in a gap. The ring lies inside of the gap, because there is no
    /// room beside it.
    fn default() -> Self {
        let ring = Ring {
            gap: -2.0,
            width: 2.0,
            radius: RADIUS,
            color: None,
        };
        Self::new(|theme, status| {
            let colors = Colors::of(theme);
            let lit = status.hovered || status.held;
            Some(if lit {
                colors.accent_text().into()
            } else {
                colors.get(Role::Border).into()
            })
        })
        .focus(Focus::Ring(ring))
    }
}

impl Split {
    /// A line in this colour, or none at all: then only the pointer shows that something can be
    /// dragged.
    pub fn new(line: impl Fn(&Theme, SplitStatus) -> Option<Color> + 'static) -> Self {
        Self {
            paint: Paint::new(line),
            gap: space::SMALL,
            line: 1.0,
            focus: Focus::default(),
        }
    }

    /// Between the two parts. All of it can be dragged.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// How thick the line in the middle of the gap is.
    #[must_use]
    pub fn line(mut self, thick: f32) -> Self {
        self.line = thick;
        self
    }

    /// The ring while it has the keyboard, or that it takes none.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}
