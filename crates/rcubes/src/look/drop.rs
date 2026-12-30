//! The look of a place for files.

use iced_core::border::rounded;
use iced_core::{Color, Padding, Pixels, Theme};
use iced_widget::container::{self, Style};

use super::{Button, Paint};
use crate::icon::{Glyph, Icon};
use crate::layout::card_style;
use crate::theme::{Colors, RADIUS_LARGE, Role, space};

/// How a program draws its place for files, for [`Drop::look`](crate::drop::Drop::look).
#[derive(Debug, Clone)]
pub struct Drop {
    pub(crate) frame: Paint<bool, Style>,
    pub(crate) cover: Paint<bool, Style>,
    pub(crate) hint: Paint<bool, Style>,
    pub(crate) padding: Padding,
    pub(crate) text: Option<Pixels>,
    pub(crate) signs: bool,
    pub(crate) sign: Glyph,
    pub(crate) icon: f32,
    pub(crate) button: Option<Button>,
}

impl Drop {
    /// While files are over the window: `cover` lies on all of it, and `hint` below the words. Each gets
    /// whether a file fits. The words stand alone, without an icon.
    pub fn new(
        cover: impl Fn(&Theme, bool) -> Style + 'static,
        hint: impl Fn(&Theme, bool) -> Style + 'static,
    ) -> Self {
        Self {
            cover: Paint::new(cover),
            hint: Paint::new(hint),
            signs: false,
            ..Self::default()
        }
    }

    /// The frame of an [`area`](crate::drop::area), which gets whether it is enabled.
    #[must_use]
    pub fn frame(mut self, frame: impl Fn(&Theme, bool) -> Style + 'static) -> Self {
        self.frame = Paint::new(frame);
        self
    }

    /// The room round the words while files are over the window.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// The size of those words.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// An icon above the words, also while files are over the window, and its size.
    #[must_use]
    pub fn sign(mut self, sign: impl Into<Glyph>, size: f32) -> Self {
        (self.signs, self.sign, self.icon) = (true, sign.into(), size);
        self
    }

    /// The button of an [`area`](crate::drop::area).
    #[must_use]
    pub fn button(mut self, button: Button) -> Self {
        self.button = Some(button);
        self
    }

    /// That of `rcubes` for an area: its frame gets another edge, and nothing is dimmed.
    pub(crate) fn in_frame() -> Self {
        Self {
            cover: Paint::new(|theme, fits| {
                let colors = Colors::of(theme);
                let edge = colors.get(if fits { Role::Accent } else { Role::Danger });
                let edge = rounded(RADIUS_LARGE).width(2).color(Color::from(edge));
                container::background(Color::from(colors.get(Role::Surface)))
                    .color(Color::from(colors.get(Role::Text)))
                    .border(edge)
            }),
            hint: Paint::new(|_, _| Style::default()),
            padding: Padding::new(space::SMALL),
            ..Self::default()
        }
    }
}

impl Default for Drop {
    fn default() -> Self {
        Self {
            frame: Paint::new(|theme, _| {
                let colors = Colors::of(theme);
                let edge = Color::from(colors.field_border());
                container::background(Color::from(colors.get(Role::Surface)))
                    .border(rounded(RADIUS_LARGE).width(1).color(edge))
            }),
            // fixed-colour: it dims whatever lies below, in every look
            cover: Paint::new(|_, _| Color::BLACK.scale_alpha(0.5).into()),
            hint: Paint::new(|theme, _| {
                card_style(theme).color(Color::from(Colors::of(theme).get(Role::Text)))
            }),
            padding: Padding::new(space::LARGE),
            text: None,
            signs: true,
            sign: Icon::Import.into(),
            icon: 32.0,
            button: None,
        }
    }
}
