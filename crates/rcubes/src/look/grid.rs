//! The look of a window that is divided into areas.

use iced_core::{Border, Color, Padding, Theme};
use iced_widget::container::Style;

use super::{Paint, Split, Tabs};
use crate::theme::{Colors, EDGE, RADIUS, RADIUS_LARGE, Role, space};

/// How an area is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct AreaStatus {
    /// Somebody worked in it last. It is never set while there is only one area.
    pub active: bool,
}

/// How a program draws the areas, for [`Grid::look`](crate::dock::Grid::look).
#[derive(Debug, Clone)]
pub struct Grid {
    pub(crate) area: Paint<AreaStatus, Style>,
    pub(crate) goal: Paint<(), Style>,
    pub(crate) padding: Padding,
    pub(crate) head: f32,
    pub(crate) inset: f32,
    pub(crate) border: Split,
    pub(crate) tabs: Option<Tabs>,
}

impl Default for Grid {
    /// That of `rcubes`: a card for each area, whose edge has the accent where somebody worked last.
    fn default() -> Self {
        Self::new(|theme, status| {
            let colors = Colors::of(theme);
            let color = |role| Color::from(colors.get(role));
            let edge = Border::default().rounded(RADIUS_LARGE);
            Style::default()
                .background(color(Role::Surface))
                .color(color(Role::Text))
                .border(if status.active {
                    edge.width(2.0).color(colors.accent_text())
                } else {
                    edge.width(1.0).color(color(Role::Border))
                })
        })
    }
}

impl Grid {
    /// Areas painted like this.
    pub fn new(style: impl Fn(&Theme, AreaStatus) -> Style + 'static) -> Self {
        Self {
            area: Paint::new(style),
            goal: Paint::new(|theme, ()| {
                let colors = Colors::of(theme);
                let grounds = [Role::Background, Role::Surface].map(|role| colors.get(role));
                let edge = colors.get(Role::Accent).readable(&grounds, EDGE);
                Style::default()
                    .background(Color::from(edge).scale_alpha(0.2))
                    .border(Border::default().rounded(RADIUS).width(2.0).color(edge))
            }),
            padding: space::SMALL.into(),
            head: space::SMALL / 2.0,
            // As in a dock.
            inset: RADIUS_LARGE / 2.0,
            border: Split::default(),
            tabs: None,
        }
    }

    /// Between the edge of an area and its page.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Between the edge of an area and its tabs, at the left, the right and above.
    #[must_use]
    pub fn head(mut self, gap: f32) -> Self {
        self.head = gap;
        self
    }

    /// Closer to the edge of an area than this, 4 without it, nothing of its page is drawn or pressed.
    #[must_use]
    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = inset.max(0.0);
        self
    }

    /// The borders between the areas, and how wide the gap is that they lie in.
    #[must_use]
    pub fn border(mut self, border: Split) -> Self {
        self.border = border;
        self
    }

    /// The tabs of each area.
    #[must_use]
    pub fn tabs(mut self, tabs: Tabs) -> Self {
        self.tabs = Some(tabs);
        self
    }

    /// The place where a dragged page would go. Its ground lies over what is there, so it has to let
    /// that through.
    #[must_use]
    pub fn goal(mut self, style: impl Fn(&Theme) -> Style + 'static) -> Self {
        self.goal = Paint::new(move |theme, ()| style(theme));
        self
    }
}
