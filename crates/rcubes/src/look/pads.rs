//! The look of a grid of pads.

use iced_core::Theme;
use iced_widget::container;

use super::{Focus, Paint};
use crate::theme::Rgb;

/// What is with a pad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PadStatus {
    /// Its own colour, if it has one.
    pub color: Option<Rgb>,
    /// There is something behind it.
    pub filled: bool,
    /// What is behind it goes on.
    pub on: bool,
    /// It is down.
    pub held: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// It cannot be pressed.
    pub disabled: bool,
}

/// How a program draws its pads, for [`Pads::look`](crate::pads::Pads::look).
#[derive(Debug, Clone)]
pub struct Pads {
    pub(crate) paint: Paint<PadStatus, container::Style>,
    pub(crate) number: Option<f32>,
    pub(crate) focus: Focus,
}

impl Pads {
    /// Painted like this. The text of the style is that of the number and the name.
    pub fn new(style: impl Fn(&Theme, PadStatus) -> container::Style + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            number: None,
            focus: Focus::default(),
        }
    }

    /// Only the number shows, so large and in the middle. A screen reader still says the name. So a
    /// pad has room in a low line, too.
    #[must_use]
    pub fn number(mut self, size: f32) -> Self {
        self.number = Some(size);
        self
    }

    /// What it has to do with the keyboard.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}
