//! The look of a picture that somebody can enlarge.

use iced_core::Theme;
use iced_core::border::rounded;
use iced_widget::{container, scrollable};

use super::{Focus, Paint, Ring, thumb};
use crate::theme::{Colors, RADIUS, RING_WIDTH};

/// How a program draws its pictures, for [`Viewer::look`](crate::image::Viewer::look).
#[derive(Debug, Clone)]
pub struct Viewer {
    pub(crate) paint: Paint<scrollable::Status, scrollable::Style>,
    pub(crate) ground: Paint<(), container::Style>,
    pub(crate) bar: (f32, f32),
    pub(crate) inset: f32,
    pub(crate) corner: bool,
    pub(crate) focus: Focus,
}

impl Viewer {
    /// With these scroll bars, on this ground.
    pub fn new(
        bars: impl Fn(&Theme, scrollable::Status) -> scrollable::Style + 'static,
        ground: impl Fn(&Theme) -> container::Style + 'static,
    ) -> Self {
        Self {
            paint: Paint::new(bars),
            ground: Paint::new(move |theme, ()| ground(theme)),
            bar: (10.0, 10.0),
            inset: 0.0,
            corner: false,
            focus: Focus::Ring(within(0.0)),
        }
    }

    /// How wide a scroll bar is, and its thumb.
    #[must_use]
    pub fn bar(mut self, width: f32, thumb: f32) -> Self {
        self.bar = (width, thumb);
        self
    }

    /// Room round the picture, in which the ring has its place.
    #[must_use]
    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = inset;
        self
    }

    /// One that is smaller than the room stands in its upper left corner unless it fits, and when the
    /// program changes the size the upper left stays where it is. Else that is the middle.
    #[must_use]
    pub fn from_corner(mut self) -> Self {
        self.corner = true;
        self
    }

    /// Another ring, or none.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}

/// Inside of the frame, because there is mostly none outside.
fn within(radius: f32) -> Ring {
    Ring {
        gap: -RING_WIDTH,
        radius,
        ..Ring::default()
    }
}

impl Default for Viewer {
    fn default() -> Self {
        let bars = |theme: &Theme, _: scrollable::Status| {
            let colors = Colors::of(theme);
            let mut rail = thumb(colors.field_border().into(), 4.0);
            // It lies on the picture, which may have any colour.
            let ground = iced_core::Color::from(colors.get(crate::theme::Role::Background));
            rail.scroller.border = rail.scroller.border.width(1).color(ground);
            scrollable::Style {
                vertical_rail: rail,
                horizontal_rail: rail,
                ..scrollable::default(
                    theme,
                    scrollable::Status::Active {
                        is_horizontal_scrollbar_disabled: false,
                        is_vertical_scrollbar_disabled: false,
                    },
                )
            }
        };
        let ground = |theme: &Theme| {
            let ground = Colors::of(theme).get(crate::theme::Role::Surface);
            container::background(iced_core::Color::from(ground)).border(rounded(RADIUS))
        };
        Self {
            // Room for a finger.
            bar: (12.0, 8.0),
            inset: RING_WIDTH + 1.0,
            focus: Focus::Ring(within(RADIUS)),
            ..Self::new(bars, ground)
        }
    }
}
