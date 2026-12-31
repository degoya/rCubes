//! The look of a state and of the line at the bottom.

use iced_core::text::Shaping;
use iced_core::{Color, Font, Padding, Pixels, Theme};
use iced_widget::container::{self, Style};

use super::{Paint, Tooltip};
use crate::notice::Kind;
use crate::theme::{Colors, Role, space};

/// The colours of a [`Sign`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SignStyle {
    /// The icon or the dot.
    pub sign: Color,
    /// The words, else as the text around them.
    pub words: Option<Color>,
}

/// How a program draws a state, for [`status::Sign::look`](crate::status::Sign::look).
#[derive(Debug, Clone)]
pub struct Sign {
    pub(crate) paint: Paint<Option<Kind>, SignStyle>,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) shaping: Shaping,
    pub(crate) icon: Pixels,
    pub(crate) dot: f32,
    pub(crate) gap: f32,
    pub(crate) tip: Tooltip,
}

impl Default for Sign {
    /// That of `rcubes`.
    fn default() -> Self {
        Self::new(|theme, kind| {
            let colors = Colors::of(theme);
            let muted = colors.get(Role::TextMuted);
            SignStyle {
                sign: kind.map_or(muted, |kind| kind.color(&colors)).into(),
                words: None,
            }
        })
    }
}

impl Sign {
    /// Painted like this. The function gets no kind for words without a sign.
    pub fn new(style: impl Fn(&Theme, Option<Kind>) -> SignStyle + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            text: None,
            font: None,
            shaping: Shaping::Advanced,
            icon: Pixels(16.0),
            dot: 8.0,
            gap: 6.0,
            tip: Tooltip::default(),
        }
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

    /// Sets the words as iced does it by default, which leaves out the kerning of simple letters.
    #[must_use]
    pub fn no_kerning(mut self) -> Self {
        self.shaping = Shaping::default();
        self
    }

    /// The sizes of the icon and of the dot, and their distance to the words.
    #[must_use]
    pub fn sizes(mut self, icon: impl Into<Pixels>, dot: f32, gap: f32) -> Self {
        (self.icon, self.dot, self.gap) = (icon.into(), dot, gap);
        self
    }

    /// The hint with the whole words.
    #[must_use]
    pub fn tip(mut self, tip: Tooltip) -> Self {
        self.tip = tip;
        self
    }
}

/// How a program draws the line at the bottom, for
/// [`StatusBar::look`](crate::status::StatusBar::look).
#[derive(Debug, Clone)]
pub struct StatusBar {
    pub(crate) sign: Sign,
    pub(crate) ground: Paint<(), Style>,
    pub(crate) padding: Padding,
    pub(crate) spacing: f32,
    pub(crate) height: Option<f32>,
}

impl Default for StatusBar {
    /// That of `rcubes`.
    fn default() -> Self {
        Self::new(Sign::default(), |theme| {
            let color = Color::from(Colors::of(theme).get(Role::Surface));
            container::background(color)
        })
    }
}

impl StatusBar {
    /// Its words, and what all of it lies on.
    pub fn new(sign: Sign, ground: impl Fn(&Theme) -> Style + 'static) -> Self {
        Self {
            sign,
            ground: Paint::new(move |theme, ()| ground(theme)),
            padding: Padding::from([space::TINY, space::MEDIUM]),
            spacing: space::MEDIUM,
            height: None,
        }
    }

    /// Between two parts, and round all of them.
    #[must_use]
    pub fn spacing(mut self, spacing: f32, padding: impl Into<Padding>) -> Self {
        (self.spacing, self.padding) = (spacing, padding.into());
        self
    }

    /// At least so high. Without this it is as high as its parts.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
}
