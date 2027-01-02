//! The look of a pane without content.

use iced_core::{Color, Font, Padding, Pixels, Theme};

use super::{Button, Focus, Paint};
use crate::theme::space;

/// How a program draws the words and the button in a pane without content, for
/// [`Pane::look`](crate::notice::Pane::look).
#[derive(Debug, Clone)]
pub struct Pane {
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) color: Option<Paint<(), Color>>,
    pub(crate) widest: f32,
    pub(crate) spacing: f32,
    pub(crate) padding: Padding,
    pub(crate) button: Option<Box<Button>>,
    pub(crate) focus: Option<Focus>,
}

impl Default for Pane {
    /// That of `rcubes`.
    fn default() -> Self {
        Self {
            text: None,
            font: None,
            color: None,
            widest: 360.0,
            spacing: space::MEDIUM,
            padding: space::LARGE.into(),
            button: None,
            focus: None,
        }
    }
}

impl Pane {
    /// The size of the words, else that of the program.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// The font of the words, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// The colour of the words and of the reason.
    #[must_use]
    pub fn color(mut self, color: impl Fn(&Theme) -> Color + 'static) -> Self {
        self.color = Some(Paint::new(move |theme, ()| color(theme)));
        self
    }

    /// How wide the words get, without a call 360.
    #[must_use]
    pub fn words(mut self, width: f32) -> Self {
        self.widest = width;
        self
    }

    /// Between the words and the button.
    #[must_use]
    pub fn spacing(mut self, gap: f32) -> Self {
        self.spacing = gap;
        self
    }

    /// Between the edge of the pane and all that is in it.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Its button.
    #[must_use]
    pub fn button(mut self, button: Button) -> Self {
        self.button = Some(Box::new(button));
        self
    }

    /// What the button has to do with the keyboard, else what its own look says.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = Some(focus);
        self
    }
}
