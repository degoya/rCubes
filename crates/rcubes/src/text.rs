//! Sizes of text, text that shortens itself, and names that hide something.
//!
//! Text in the size of the body is iced's own `text`.

mod cut;
#[cfg(any(feature = "print", feature = "rich"))]
mod faces;
mod hidden;
mod shortened;

pub use cut::Cut;
pub(crate) use cut::shorten;
#[cfg(all(test, any(feature = "print", feature = "rich")))]
pub(crate) use faces::tests::only_oblique;
#[cfg(any(feature = "print", feature = "rich"))]
pub(crate) use faces::there;
pub use hidden::{reveal, reveal_lines};
#[cfg(test)]
pub(crate) use shortened::measured;
pub use shortened::{SHORTENED, Shortened, shortened};

use iced_core::text::{IntoFragment, Renderer};
use iced_core::{Pixels, Theme};
use iced_widget::Text;
use iced_widget::text::Style;

use crate::theme::{Colors, Role};

/// How large a text is, beside the size that the program chose for its body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Size {
    /// Explanations and what stands under a thing.
    Note,
    /// Everything that has no other size.
    #[default]
    Body,
    /// Above a group.
    Heading,
    /// Above a page or a dialog.
    Title,
}

impl Size {
    /// All of them, from small to large.
    pub const ALL: [Self; 4] = [Self::Note, Self::Body, Self::Heading, Self::Title];

    /// The size in whole points. `body` is the default text size in the settings of iced.
    pub fn of(self, body: impl Into<Pixels>) -> Pixels {
        let ratio = match self {
            Self::Note => 0.875,
            Self::Body => 1.0,
            Self::Heading => 1.25,
            Self::Title => 1.625,
        };
        Pixels((body.into().0 * ratio).round())
    }
}

/// A text in the size of a note. `body` is the size that the program chose for its body.
pub fn note<'a, R: Renderer>(
    words: impl IntoFragment<'a>,
    body: impl Into<Pixels>,
) -> Text<'a, Theme, R> {
    Text::new(words).size(Size::Note.of(body))
}

/// A text in the size of a heading. `body` is the size that the program chose for its body.
pub fn heading<'a, R: Renderer>(
    words: impl IntoFragment<'a>,
    body: impl Into<Pixels>,
) -> Text<'a, Theme, R> {
    Text::new(words).size(Size::Heading.of(body))
}

/// A text in the size of a title. `body` is the size that the program chose for its body.
pub fn title<'a, R: Renderer>(
    words: impl IntoFragment<'a>,
    body: impl Into<Pixels>,
) -> Text<'a, Theme, R> {
    Text::new(words).size(Size::Title.of(body))
}

/// The colour of explanations, for `.style(text::muted)`.
pub fn muted(theme: &Theme) -> Style {
    Style {
        color: Some(Colors::of(theme).get(Role::TextMuted).into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_follow_the_body_in_whole_points() {
        let sizes = |body: f32| Size::ALL.map(|size| size.of(body).0);
        assert_eq!(sizes(16.0), [14.0, 16.0, 20.0, 26.0]);
        assert_eq!(sizes(13.0), [11.0, 13.0, 16.0, 21.0]);
    }

    #[test]
    fn the_muted_colour_is_that_of_the_theme() {
        for colors in Colors::ALL {
            let color = muted(&colors.theme("any")).color;
            assert_eq!(color, Some(colors.get(Role::TextMuted).into()));
        }
    }
}
