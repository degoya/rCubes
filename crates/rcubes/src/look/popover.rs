//! The look of a popover.

use iced_core::{Padding, Theme};
use iced_widget::container::Style;

use super::Paint;
use crate::float::paint::usual_card;
use crate::theme::{RADIUS_LARGE, space};

/// How a program draws its popovers, for [`float::Popover::look`](crate::float::Popover::look).
#[derive(Debug, Clone)]
pub struct Popover {
    pub(crate) paint: Paint<(), Style>,
    pub(crate) padding: Padding,
    pub(crate) gap: f32,
    pub(crate) above: bool,
    pub(crate) centred: bool,
}

impl Default for Popover {
    /// That of `rcubes`.
    fn default() -> Self {
        Self::new(|theme| usual_card(theme, RADIUS_LARGE))
    }
}

impl Popover {
    /// Painted like this. A transparent style leaves it all to the content.
    pub fn new(style: impl Fn(&Theme) -> Style + 'static) -> Self {
        Self {
            paint: Paint::new(move |theme, ()| style(theme)),
            padding: space::MEDIUM.into(),
            gap: space::TINY,
            above: false,
            centred: false,
        }
    }

    /// Between the edge and the content.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Between the control and the popover.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Stands above the control, below only where there is no room.
    #[must_use]
    pub fn above(mut self) -> Self {
        self.above = true;
        self
    }

    /// Has the same middle as the control, else the same left edge.
    #[must_use]
    pub fn centred(mut self) -> Self {
        self.centred = true;
        self
    }
}
