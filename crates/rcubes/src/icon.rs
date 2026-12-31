//! The icons that every program needs. `resources/icons.json` says what they mean, `scripts/icons.py`
//! makes the font. A program shows icons of its own with a font of its own.

mod names;
mod pictures;

pub use names::{COUNT, Icon};
pub use pictures::Pictures;

use iced_core::{Alignment, Element, Font, Pixels, text as core};
use iced_widget::{Row, Text};

use crate::theme::space;

/// A picture out of a font: an [`Icon`], or one of the program's own font.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Glyph {
    /// The letter that the font has for it.
    pub code: char,
    /// The font. The program loads it.
    pub font: Font,
}

impl From<Icon> for Glyph {
    fn from(icon: Icon) -> Self {
        Self {
            code: icon.glyph(),
            font: FAMILY,
        }
    }
}

/// The font, for `iced::application(…).font(…)`.
pub const FONT: &[u8] = include_bytes!("../resources/icons.ttf");
pub(crate) const FAMILY: Font = Font::with_name("App Icons");

/// The picture alone. It has the colour of the text around it. Words for it belong beside it, or
/// into the hint and the label of the button that holds it.
pub fn icon<'a, Theme, Renderer>(
    icon: impl Into<Glyph>,
    size: impl Into<Pixels>,
) -> Text<'a, Theme, Renderer>
where
    Theme: iced_widget::text::Catalog + 'a,
    Renderer: core::Renderer<Font = Font>,
{
    let Glyph { code, font } = icon.into();
    iced_widget::text(code)
        .font(font)
        .size(size)
        .line_height(1.0)
}

/// The picture with its words behind it, a text or a [`shortened`](crate::text::shortened) one.
pub fn labelled<'a, Message, Theme, Renderer>(
    icon: impl Into<Glyph>,
    size: impl Into<Pixels>,
    words: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Row<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: iced_widget::text::Catalog + 'a,
    Renderer: core::Renderer<Font = Font> + 'a,
{
    Row::new()
        .push(self::icon(icon, size))
        .push(words)
        .spacing(space::TINY)
        .align_y(Alignment::Center)
}
