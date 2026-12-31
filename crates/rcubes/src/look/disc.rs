//! The look of a disc.

use iced_core::{Color, Theme};

use super::{Focus, Paint};
use crate::disc::Zone;
use crate::theme::{Colors, EDGE, Role};

/// What is with a disc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiscStatus {
    /// Where a hand holds it.
    pub held: Option<Zone>,
    /// It cannot be turned.
    pub disabled: bool,
}

/// The colours of a disc.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiscStyle {
    /// The ground of the rim.
    pub rim: Color,
    /// The ground inside of it.
    pub face: Color,
    /// The line round each of them. A disabled one has none round the rim.
    pub edge: Color,
    /// The small lines on the rim, which turn. A disabled one has none.
    pub notches: Color,
    /// Thin circles on the face.
    pub grooves: Option<Color>,
    /// Two beams of light on the face, opposite each other, which stand still. This is their middle,
    /// and they get paler to their sides by themselves. A colour that lets much through suits.
    pub shine: Option<Color>,
    /// The pointer, unless the disc has a [`tint`](crate::disc::Disc::tint).
    pub pointer: Color,
    /// The [`mark`](crate::disc::Disc::mark) on the rim.
    pub mark: Color,
}

impl DiscStyle {
    /// That of `rcubes`, for `..DiscStyle::of(theme, status)`.
    pub fn of(theme: &Theme, status: DiscStatus) -> Self {
        let colors = Colors::of(theme);
        let color = |role| Color::from(colors.get(role));
        let ground = |zone, usual| {
            color(if status.held == Some(zone) {
                Role::Selection
            } else {
                usual
            })
        };
        let grounds = [Role::Background, Role::Selection].map(|role| colors.get(role));
        let edge = Color::from(colors.field_border());
        Self {
            rim: ground(Zone::Rim, Role::Surface),
            face: ground(Zone::Face, Role::Background),
            edge,
            notches: edge,
            grooves: None,
            shine: None,
            pointer: if status.disabled {
                color(Role::TextMuted)
            } else {
                colors.get(Role::Accent).readable(&grounds, EDGE).into()
            },
            mark: color(Role::Text),
        }
    }
}

/// How a program draws its discs, for [`Disc::look`](crate::disc::Disc::look).
#[derive(Debug, Clone)]
pub struct Disc {
    pub(crate) paint: Paint<DiscStatus, DiscStyle>,
    pub(crate) outline: Option<Paint<DiscStatus, (Color, f32)>>,
    /// A disabled one is a ring of dots.
    pub(crate) dots: bool,
    pub(crate) grooves: u8,
    pub(crate) focus: Option<Focus>,
}

impl Disc {
    /// That of `rcubes`.
    pub(crate) fn usual() -> Self {
        Self {
            dots: true,
            ..Self::new(DiscStyle::of)
        }
    }

    /// Painted like this.
    pub fn new(style: impl Fn(&Theme, DiscStatus) -> DiscStyle + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            outline: None,
            dots: false,
            grooves: 12,
            focus: None,
        }
    }

    /// How many circles there are on the face when the style has a colour for them, else 12.
    #[must_use]
    pub fn grooves(mut self, count: u8) -> Self {
        self.grooves = count;
        self
    }

    /// The line round all of it in a colour and a width of its own, such as a thicker one while a hand
    /// holds it. Else it is that of the [`edge`](DiscStyle::edge), one point wide.
    #[must_use]
    pub fn outline(mut self, line: impl Fn(&Theme, DiscStatus) -> (Color, f32) + 'static) -> Self {
        self.outline = Some(Paint::new(line));
        self
    }

    /// What it has to do with the keyboard, else a ring that follows the disc.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = Some(focus);
        self
    }
}
