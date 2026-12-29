//! The look of a progress bar.

use iced_core::{Length, Theme};
use iced_widget::progress_bar::Style;

use super::Paint;

/// How a program draws its progress, for
/// [`notice::Progress::look`](crate::notice::Progress::look).
///
/// It is the bar of iced, and only that. The name and the words are for `access` alone and the
/// button is left out: the program shows them where it wants. Nothing runs to and fro, so an
/// [unknown](crate::notice::Amount::Unknown) length is an empty bar.
#[derive(Debug, Clone)]
pub struct Progress {
    pub(crate) paint: Paint<(), Style>,
    pub(crate) girth: f32,
    pub(crate) length: Length,
}

impl Progress {
    /// Painted like this, as wide as its room.
    pub fn new(style: impl Fn(&Theme) -> Style + 'static) -> Self {
        Self {
            paint: Paint::new(move |theme, ()| style(theme)),
            girth: 8.0,
            length: Length::Fill,
        }
    }

    /// How high the bar is.
    #[must_use]
    pub fn girth(mut self, dots: f32) -> Self {
        self.girth = dots;
        self
    }

    /// How long it is.
    #[must_use]
    pub fn length(mut self, length: impl Into<Length>) -> Self {
        self.length = length.into();
        self
    }
}
