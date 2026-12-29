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
    pub(crate) right: bool,
    pub(crate) bottom: f32,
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
            right: false,
            bottom: 0.0,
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

    /// Keeps clear of so much above the lower edge of the window, such as of a line with the state of the
    /// program. What it has no room for then has to scroll.
    #[must_use]
    pub fn bottom(mut self, room: f32) -> Self {
        self.bottom = room.max(0.0);
        self
    }

    /// Has the same right edge as the control, else the same left edge.
    #[must_use]
    pub fn right(mut self) -> Self {
        self.right = true;
        self
    }
}
