//! The look of the columns beside the main part of a window.

use iced_core::{Border, Color, Padding, Theme};
use iced_widget::container::Style;

use super::{Paint, Split};
use crate::dock::Side;
use crate::float::paint::shadow;
use crate::theme::{Colors, RADIUS_LARGE, Role, space};

/// How a column is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct DockStatus {
    /// Which one it is.
    pub side: Side,
    /// Something in it has the keyboard, or the program says that it is [active].
    ///
    /// [active]: crate::dock::Column::active
    pub focused: bool,
}

/// How a program draws the columns, for [`Dock::look`](crate::dock::Dock::look).
#[derive(Debug, Clone)]
pub struct Dock {
    pub(crate) paint: Paint<DockStatus, Style>,
    pub(crate) gap: f32,
    pub(crate) padding: Padding,
    pub(crate) inset: f32,
    pub(crate) border: Split,
}

impl Default for Dock {
    /// That of `rcubes`: a card, whose edge has the accent and a shadow while the keyboard is in it.
    fn default() -> Self {
        Self::new(|theme, status| {
            let colors = Colors::of(theme);
            let color = |role| Color::from(colors.get(role));
            let usual = Style::default()
                .background(color(Role::Surface))
                .color(color(Role::Text));
            let edge = Border::default().rounded(RADIUS_LARGE);
            if status.focused {
                let edge = edge.width(2.0).color(colors.accent_text());
                usual.border(edge).shadow(shadow())
            } else {
                usual.border(edge.width(1.0).color(color(Role::Border)))
            }
        })
    }
}

impl Dock {
    /// Columns painted like this.
    pub fn new(style: impl Fn(&Theme, DockStatus) -> Style + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            gap: space::SMALL,
            padding: space::SMALL.into(),
            // At half of its radius the corner of a rectangle lies well inside of a round one.
            inset: RADIUS_LARGE / 2.0,
            border: Split::default(),
        }
    }

    /// Between a column and the main part. The border that can be moved lies in it.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Between the edge of a column and its content. The ring of the focus lies in it.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Closer to the edge of a column than this, 4 without it, nothing of its content is drawn or
    /// pressed, whatever the padding is. From half the radius of the corners on, nothing sticks out of
    /// them.
    #[must_use]
    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = inset.max(0.0);
        self
    }

    /// The border of a [movable](crate::dock::Column::movable) column. The gap is that of the dock.
    #[must_use]
    pub fn border(mut self, border: Split) -> Self {
        self.border = border;
        self
    }
}
