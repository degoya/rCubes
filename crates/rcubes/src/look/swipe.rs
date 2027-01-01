//! The look of rows that are swiped.

use iced_core::{Background, Color, Font, Pixels, Theme};

use super::Paint;
use crate::theme::{Colors, Role, rgb, space};

/// How far a swipe is, and what it does.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub struct SwipeStatus {
    /// Lifting the finger does it.
    pub ready: bool,
    /// It takes something away.
    pub danger: bool,
    /// The colour that it has of its own.
    pub color: Option<Color>,
}

/// The colours of a swipe.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwipeStyle {
    /// Behind the sign and the words. It lies over the row, so nothing should shine through.
    pub ground: Background,
    /// The sign.
    pub sign: Color,
    /// The words.
    pub words: Color,
}

/// How a program draws a row that is swiped, for [`List::swipe`](super::List::swipe).
#[derive(Debug, Clone)]
pub struct Swipe {
    pub(crate) paint: Paint<SwipeStatus, SwipeStyle>,
    pub(crate) sides: f32,
    pub(crate) gap: f32,
    pub(crate) icon: f32,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    far: (f32, f32, f32),
}

impl Default for Swipe {
    /// That of `rcubes`: quiet until lifting the finger does something, and then in its colour.
    fn default() -> Self {
        Self::new(|theme, status| {
            let colors = Colors::of(theme);
            let own = status.color.map(rgb);
            let role = if status.danger {
                Role::Danger
            } else {
                Role::Accent
            };
            let color = own.unwrap_or_else(|| colors.get(role));
            if status.ready {
                let on = Color::from(color.on());
                return SwipeStyle {
                    ground: Color::from(color).into(),
                    sign: on,
                    words: on,
                };
            }
            let ground = colors.get(Role::Surface);
            SwipeStyle {
                ground: Color::from(ground).into(),
                sign: color.readable(&[ground], 3.0).into(),
                words: colors.get(Role::Text).into(),
            }
        })
    }
}

impl Swipe {
    /// Painted like this.
    pub fn new(style: impl Fn(&Theme, SwipeStatus) -> SwipeStyle + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            sides: 16.0,
            gap: space::SMALL,
            icon: 16.0,
            text: None,
            font: None,
            far: (0.3, 96.0, 160.0),
        }
    }

    /// Between the edge of the row and the sign, and between the sign and the words.
    #[must_use]
    pub fn room(mut self, sides: f32, gap: f32) -> Self {
        (self.sides, self.gap) = (sides, gap);
        self
    }

    /// The size of the sign.
    #[must_use]
    pub fn icon(mut self, size: f32) -> Self {
        self.icon = size;
        self
    }

    /// The size of the words, else that of the program.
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

    /// How far a finger has to go until lifting it does something: this part of the width of a row, but at
    /// least and at most so many dots. Without it 0.3, 96 and 160.
    #[must_use]
    pub fn far(mut self, part: f32, least: f32, most: f32) -> Self {
        self.far = (part, least, most);
        self
    }

    pub(crate) fn threshold(&self, width: f32) -> f32 {
        let (part, least, most) = self.far;
        // In a very narrow row it is still to be reached.
        (width * part).min(most).max(least).min(width * 0.8)
    }
}
