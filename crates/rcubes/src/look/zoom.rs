//! The look of the buttons that make something larger and smaller.

use iced_core::{Color, Font, Pixels, Theme};

use super::{Button, Paint, Tooltip};
use crate::icon::{Glyph, Icon};
use crate::theme::space;

/// How a program draws them, for [`Zoom::look`](crate::input::Zoom::look).
#[derive(Debug, Clone)]
pub struct Zoom {
    pub(crate) button: Option<Button>,
    pub(crate) tip: Tooltip,
    pub(crate) signs: [Glyph; 2],
    pub(crate) gap: f32,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) color: Option<Paint<(), Color>>,
    pub(crate) width: Option<f32>,
}

impl Zoom {
    /// Its buttons are drawn like this. The words are as wide as they are.
    pub fn new(button: Button, tip: Tooltip) -> Self {
        Self {
            button: Some(button),
            tip,
            width: None,
            ..Self::default()
        }
    }

    /// Other signs than minus and plus, or letters of the program's font.
    #[must_use]
    pub fn signs(mut self, signs: [impl Into<Glyph>; 2]) -> Self {
        self.signs = signs.map(Into::into);
        self
    }

    /// How far the parts are away from each other.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// The size of the words between the buttons.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// The font of the words.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// The colour of the words.
    #[must_use]
    pub fn color(mut self, color: impl Fn(&Theme) -> Color + 'static) -> Self {
        self.color = Some(Paint::new(move |theme, ()| color(theme)));
        self
    }

    /// The room of the words, the same for every number.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl Default for Zoom {
    /// That of `rcubes`. Without a [`Zoom::look`](crate::input::Zoom::look) the buttons follow its density.
    fn default() -> Self {
        Self {
            button: None,
            tip: Tooltip::default(),
            signs: [Icon::Less, Icon::Add].map(Into::into),
            gap: space::TINY,
            text: None,
            font: None,
            color: None,
            // As wide as "1600 %".
            width: Some(56.0),
        }
    }
}
