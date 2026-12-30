//! The look of a tooltip.

use std::time::Duration;

use iced_core::{Font, Padding, Pixels, Theme};
use iced_widget::container::Style;

use super::Paint;
use crate::float::paint::usual_card;
use crate::theme::{RADIUS, space};

/// How a program draws its tooltips, for [`float::Tooltip::look`](crate::float::Tooltip::look).
#[derive(Debug, Clone)]
pub struct Tooltip {
    pub(crate) paint: Paint<(), Style>,
    pub(crate) padding: Padding,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) widest: f32,
    pub(crate) gap: f32,
    pub(crate) delay: Duration,
    pub(crate) pointer_only: bool,
    pub(crate) stays: bool,
    pub(crate) edge: Option<f32>,
    /// That of `rcubes`: with kerning, and as wide as whole dots. Else as iced sets its texts.
    pub(crate) usual: bool,
}

impl Default for Tooltip {
    /// That of `rcubes`.
    fn default() -> Self {
        Self {
            usual: true,
            ..Self::new(|theme| usual_card(theme, RADIUS))
        }
    }
}

impl Tooltip {
    /// Painted like this: the ground, the edge, the shadow and the colour of the words.
    pub fn new(style: impl Fn(&Theme) -> Style + 'static) -> Self {
        Self {
            paint: Paint::new(move |theme, ()| style(theme)),
            padding: Padding::from([space::TINY, space::SMALL]),
            text: None,
            font: None,
            widest: 340.0,
            gap: space::TINY,
            delay: Duration::from_millis(500),
            pointer_only: false,
            stays: false,
            edge: None,
            usual: false,
        }
    }

    /// Between the edge and the words.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// The size of the words, else that of a note.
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

    /// Longer words break into lines. The edge and the padding count.
    #[must_use]
    pub fn widest(mut self, width: f32) -> Self {
        self.widest = width;
        self
    }

    /// Between the control and the tooltip.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// How long the pointer rests before it shows. With none it comes and goes with the pointer.
    #[must_use]
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Only the pointer shows it, not the focus.
    #[must_use]
    pub fn pointer_only(mut self) -> Self {
        self.pointer_only = true;
        self
    }

    /// A click or a key does not take it away: it stands as long as the pointer or the focus is
    /// there.
    #[must_use]
    pub fn stays(mut self) -> Self {
        self.stays = true;
        self
    }

    /// How close it comes to the edge of the window, else 4 dots. Where neither side of the control
    /// has the room, it then lies over the control instead of being cut.
    #[must_use]
    pub fn edge(mut self, dots: f32) -> Self {
        self.edge = Some(dots);
        self
    }
}
