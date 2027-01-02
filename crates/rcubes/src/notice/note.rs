//! Words in a page that stay, with an edge of their own.

use iced_core::text::{self, Wrapping};
use iced_core::{Alignment, Color, Font, Length, Padding, Theme, border};
use iced_widget::{Row, container};

use super::Kind;
use super::said::said;
use crate::Element;
use crate::access;
use crate::icon::icon;
use crate::theme::{Colors, RADIUS, Role, TEXT, space};

/// How wide the edge at the left is.
const EDGE: f32 = 3.0;
const ICON: f32 = 20.0;
/// So much of its colour is in the ground.
const TINT: u16 = 12;

/// Words that belong to a place of a page and stay there, made by [`note`].
#[derive(Debug, Clone)]
pub struct Note {
    kind: Kind,
    kind_words: String,
    words: String,
    plain: bool,
}

/// A hint or a warning in a page, where it belongs to what stands around it. All its words are there, in as many
/// lines as they need, and nobody can put it away. `kind_words` say what the icon and the colour show, such as
/// "Warning", for whoever cannot see them.
///
/// What holds for the whole window and wants an answer belongs into the [`Bar`](super::Bar).
pub fn note(kind: Kind, kind_words: impl Into<String>, words: impl Into<String>) -> Note {
    Note {
        kind,
        kind_words: kind_words.into(),
        words: words.into(),
        plain: false,
    }
}

impl Note {
    /// Without the icon. Then only the colour of the edge shows what kind it is, so its words have to say it.
    #[must_use]
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }
}

impl<'a, Message, R> From<Note> for Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(note: Note) -> Self {
        let kind = note.kind;
        let color = move |theme: &Theme| kind.color(&Colors::of(theme));
        let ground = move |theme: &Theme| {
            let surface = Colors::of(theme).get(Role::Surface);
            surface.mix(color(theme), TINT)
        };
        let sign = (!note.plain).then(|| {
            icon(kind.icon(), ICON).style(move |theme: &Theme| iced_widget::text::Style {
                color: Some(color(theme).readable(&[ground(theme)], TEXT).into()),
            })
        });
        let words = iced_widget::text(note.words.clone())
            .width(Length::Fill)
            .wrapping(Wrapping::WordOrGlyph);
        let line = Row::new()
            .push(sign)
            .push(words)
            .spacing(space::SMALL)
            .align_y(Alignment::Center);
        // The edge is what the inner ground leaves of the outer one.
        let inner = container(line)
            .width(Length::Fill)
            .padding([space::SMALL, space::MEDIUM])
            .style(move |theme: &Theme| {
                let ground = ground(theme);
                let ink = Colors::of(theme).get(Role::Text).readable(&[ground], TEXT);
                container::background(Color::from(ground))
                    .color(ink)
                    .border(border::rounded(border::right(RADIUS)))
            });
        let whole = container(inner)
            .width(Length::Fill)
            .padding(Padding::ZERO.left(EDGE))
            .style(move |theme: &Theme| {
                container::background(Color::from(color(theme))).border(border::rounded(RADIUS))
            });
        said(
            whole,
            access::Role::Status,
            note.words,
            Some(note.kind_words),
            None,
        )
    }
}
