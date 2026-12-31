//! The look of the panels that float over the content.

use iced_core::{Border, Color, Font, Padding, Pixels, Theme};
use iced_widget::container::Style;

use super::{Button, Focus, Paint};
use crate::float::paint::shadow;
use crate::theme::{Colors, RADIUS_LARGE, Role, space};

/// How a panel is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct PanelStatus {
    /// Something in it has the keyboard.
    pub focused: bool,
    /// It is dragged, or its size is.
    pub held: bool,
}

/// How a program draws its panels, for [`Panels::look`](crate::panels::Panels::look).
#[derive(Debug, Clone)]
pub struct Panels {
    pub(crate) paint: Paint<PanelStatus, Style>,
    pub(crate) head: Padding,
    pub(crate) padding: Padding,
    pub(crate) inset: f32,
    pub(crate) button: Option<Button>,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) icon: Pixels,
    pub(crate) focus: Focus,
}

impl Default for Panels {
    /// That of `rcubes`: a card with a shadow, whose edge has the accent while the keyboard is in it.
    fn default() -> Self {
        Self::new(|theme, status| {
            let colors = Colors::of(theme);
            let color = |role| Color::from(colors.get(role));
            let edge = Border::default().rounded(RADIUS_LARGE);
            let edge = if status.focused || status.held {
                edge.width(2.0).color(colors.accent_text())
            } else {
                edge.width(1.0).color(color(Role::Border))
            };
            Style::default()
                .background(color(Role::Surface))
                .color(color(Role::Text))
                .border(edge)
                .shadow(shadow())
        })
    }
}

impl Panels {
    /// Panels painted like this.
    pub fn new(style: impl Fn(&Theme, PanelStatus) -> Style + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            head: Padding::new(space::TINY).left(space::MEDIUM),
            padding: Padding::new(space::MEDIUM).top(space::TINY),
            inset: RADIUS_LARGE / 2.0,
            button: None,
            text: None,
            font: None,
            icon: Pixels(16.0),
            focus: Focus::default(),
        }
    }

    /// Round the title and the buttons, and round what the panel shows.
    #[must_use]
    pub fn padding(mut self, head: impl Into<Padding>, content: impl Into<Padding>) -> Self {
        (self.head, self.padding) = (head.into(), content.into());
        self
    }

    /// Closer to the edge than this, 4 without it, nothing of the content is drawn or pressed.
    #[must_use]
    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = inset.max(0.0);
        self
    }

    /// The buttons in the head.
    #[must_use]
    pub fn button(mut self, button: Button) -> Self {
        self.button = Some(button);
        self
    }

    /// The size of the title, else that of a note.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// The font of the title, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// The size of the sign before the title.
    #[must_use]
    pub fn icon(mut self, size: impl Into<Pixels>) -> Self {
        self.icon = size.into();
        self
    }

    /// What the heads have to do with the keyboard. Its ring lies inside of the head.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}
