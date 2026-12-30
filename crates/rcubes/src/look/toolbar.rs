//! The look of a bar of tools.

use iced_core::{Color, Theme};

use super::{Button, Menu, Paint, SplitButton, Tooltip};
use crate::icon::{Glyph, Icon};

/// How a program draws its bars of tools, for [`Toolbar::look`](crate::toolbar::Toolbar::look).
///
/// The bar has no ground of its own: that is what it lies on.
#[derive(Debug, Clone)]
pub struct Toolbar {
    pub(crate) one: Button,
    pub(crate) on: Button,
    pub(crate) split: Option<SplitButton>,
    pub(crate) spacing: f32,
    /// The room of a line along the bar, and how long it is.
    pub(crate) line: (f32, f32),
    pub(crate) line_color: Paint<(), Color>,
    pub(crate) more: Glyph,
    pub(crate) last: Option<Button>,
    pub(crate) tip: Tooltip,
    pub(crate) menu: Option<Menu>,
}

impl Toolbar {
    /// A tool, and one that is on or whose menu is open. The colour is that of the lines between them.
    pub fn new(one: Button, on: Button, line: impl Fn(&Theme) -> Color + 'static) -> Self {
        Self {
            one,
            on,
            split: None,
            spacing: 4.0,
            line: (9.0, 16.0),
            line_color: Paint::new(move |theme, ()| line(theme)),
            more: Icon::More.into(),
            last: None,
            tip: Tooltip::default(),
            menu: None,
        }
    }

    /// The tools of two parts, else they are drawn as the others.
    #[must_use]
    pub fn split(mut self, split: SplitButton) -> Self {
        self.split = Some(split);
        self
    }

    /// Between two tools.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// The room that a line between two tools takes, and how long it is.
    #[must_use]
    pub fn line(mut self, room: f32, length: f32) -> Self {
        self.line = (room, length);
        self
    }

    /// The sign of the button behind which those without room are.
    #[must_use]
    pub fn more(mut self, sign: impl Into<Glyph>) -> Self {
        self.more = sign.into();
        self
    }

    /// That button itself, else it is drawn as a tool.
    #[must_use]
    pub fn last(mut self, last: Button) -> Self {
        self.last = Some(last);
        self
    }

    /// The hints.
    #[must_use]
    pub fn tip(mut self, tip: Tooltip) -> Self {
        self.tip = tip;
        self
    }

    /// The menus.
    #[must_use]
    pub fn menu(mut self, menu: Menu) -> Self {
        self.menu = Some(menu);
        self
    }
}
