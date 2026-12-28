//! The icons that every program needs. `resources/icons.json` says what they mean, `scripts/icons.py`
//! makes the font. A program shows icons of its own with a font of its own.

mod names;

pub use names::{COUNT, Icon};

use iced_core::{Alignment, Element, Font, Pixels, text as core};
use iced_widget::{Row, Text};

use crate::theme::space;

/// The font, for `iced::application(…).font(…)`.
pub const FONT: &[u8] = include_bytes!("../resources/icons.ttf");
pub(crate) const FAMILY: Font = Font::with_name("App Icons");

/// The picture alone. It has the colour of the text around it. Words for it belong beside it, or
/// into the hint and the label of the button that holds it.
pub fn icon<'a, Theme, Renderer>(icon: Icon, size: impl Into<Pixels>) -> Text<'a, Theme, Renderer>
where
    Theme: iced_widget::text::Catalog + 'a,
    Renderer: core::Renderer<Font = Font>,
{
    iced_widget::text(icon.glyph())
        .font(FAMILY)
        .size(size)
        .line_height(1.0)
}

/// The picture with its words behind it, a text or a [`shortened`](crate::text::shortened) one.
pub fn labelled<'a, Message, Theme, Renderer>(
    icon: Icon,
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
