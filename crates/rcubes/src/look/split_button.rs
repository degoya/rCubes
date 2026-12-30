//! The look of a button with an arrow of its own.

use iced_core::{Color, Theme};

use super::{Button, Paint, Tooltip};
use crate::icon::{Glyph, Icon};

/// How a program draws its buttons of two parts, for
/// [`SplitButton::look`](crate::input::SplitButton::look).
#[derive(Debug, Clone)]
pub struct SplitButton {
    pub(crate) acts: Button,
    pub(crate) opens: Button,
    pub(crate) open: Button,
    pub(crate) line: Paint<(), Color>,
    pub(crate) inset: f32,
    pub(crate) room: f32,
    pub(crate) sign: Glyph,
    pub(crate) tip: Tooltip,
}

impl SplitButton {
    /// The part that acts, the one with the arrow, and the colour of the line between them.
    pub fn new(acts: Button, opens: Button, line: impl Fn(&Theme) -> Color + 'static) -> Self {
        Self {
            acts,
            open: opens.clone(),
            opens,
            line: Paint::new(move |theme, ()| line(theme)),
            inset: 0.0,
            room: 24.0,
            sign: Icon::Expand.into(),
            tip: Tooltip::default(),
        }
    }

    /// The part with the arrow while what belongs to it is open.
    #[must_use]
    pub fn open(mut self, open: Button) -> Self {
        self.open = open;
        self
    }

    /// How far the line stays away from the upper and the lower edge.
    #[must_use]
    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = inset;
        self
    }

    /// How wide the part with the arrow is, and its sign.
    #[must_use]
    pub fn arrow(mut self, room: f32, sign: impl Into<Glyph>) -> Self {
        (self.room, self.sign) = (room, sign.into());
        self
    }

    /// The hint of the arrow, and that of a button that shows only an icon.
    #[must_use]
    pub fn tip(mut self, tip: Tooltip) -> Self {
        self.tip = tip;
        self
    }
}
