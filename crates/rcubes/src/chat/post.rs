//! One message.

use iced_core::text::{Renderer, Wrapping};
use iced_core::{Font, Theme};
use iced_widget::{Column, Row, container, text};

use crate::Element;
use crate::look;
use crate::text::muted;
use crate::theme::space;

/// Whose message it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    /// Somebody wrote it here. It stands at the right.
    Own,
    /// It came from somebody or something else.
    Other,
}

/// One message of a [`Chat`](super::Chat).
pub struct Post<'a, Message, R = iced_widget::Renderer> {
    pub(super) side: Side,
    pub(super) from: String,
    pub(super) words: String,
    pub(super) grows: Option<String>,
    detail: Option<String>,
    content: Element<'a, Message, R>,
}

impl<'a, Message, R> Post<'a, Message, R> {
    /// A message from somebody with any content: a text with formats, a picture, buttons. `words` are what a
    /// screen reader says for it. The content gets as much width as a message may have, and is as high as it
    /// likes, so nothing in it may fill the height.
    pub fn new(
        side: Side,
        from: impl Into<String>,
        words: impl Into<String>,
        content: impl Into<Element<'a, Message, R>>,
    ) -> Self {
        Self {
            side,
            from: from.into(),
            words: words.into(),
            grows: None,
            detail: None,
            content: content.into(),
        }
    }

    /// Plain words. They cannot be marked; for that see [`reading`](super::reading).
    pub fn text(side: Side, from: impl Into<String>, words: impl Into<String>) -> Self
    where
        Message: 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let words = words.into();
        // A long address has no blank to break at.
        let shown = text(words.clone()).wrapping(Wrapping::WordOrGlyph);
        Self::new(side, from, words, shown)
    }

    /// What stands behind the name, such as the time.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// More of it is still to come, and `words` say so below it. A screen reader hears the message once it is
    /// complete, and not each part.
    #[must_use]
    pub fn grows(mut self, words: impl Into<String>) -> Self {
        self.grows = Some(words.into());
        self
    }

    /// What a screen reader says for it.
    pub(super) fn name(&self) -> String {
        if self.from.is_empty() {
            return self.words.clone();
        }
        format!("{}: {}", self.from, self.words)
    }

    /// With all that stands around its content.
    pub(super) fn build(self, look: &look::Chat) -> Element<'a, Message, R>
    where
        Message: 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let small = |words: String| {
            text(words)
                .size(look.small)
                .wrapping(Wrapping::WordOrGlyph)
                .style(muted)
        };
        let mut head = Row::new().spacing(space::SMALL);
        let has_head = !self.from.is_empty() || self.detail.is_some();
        if !self.from.is_empty() {
            head = head.push(small(self.from));
        }
        head = head.push(self.detail.map(small));
        let mut parts = Column::new().spacing(space::TINY);
        if has_head {
            parts = parts.push(head.wrap());
        }
        let parts = parts.push(self.content).push(self.grows.map(small));
        let (paint, own) = (look.paint.clone(), self.side == Side::Own);
        container(parts)
            .padding(look.padding)
            .style(move |theme: &Theme| paint.style(theme, own))
            .into()
    }
}

/// A text with formats to read in a message: the [editor](crate::rich::editor) that nobody writes in, without an
/// edge and as high as its text. Words in it can be marked and copied. Give each
/// [`Event::Act`](crate::rich::Event::Act) to [`Rich::act`](crate::rich::Rich::act), else nothing can be marked.
///
/// For a text that arrives bit by bit there is [`Rich::renew`](crate::rich::Rich::renew), which leaves what is
/// marked.
#[cfg(feature = "rich")]
pub fn reading<'a, Message, R>(
    side: Side,
    label: impl Into<String>,
    rich: &'a crate::rich::Rich,
) -> crate::rich::Editor<'a, Message, R> {
    use iced_core::{Background, Border};

    let own = side == Side::Own;
    let usual = look::Chat::default().paint;
    let style = look::Rich::new(move |theme, status| {
        let of = look::RichStyle::of(theme, status);
        let ground = match usual.style(theme, own).background {
            Some(Background::Color(color)) => color,
            _ => of.ground,
        };
        look::RichStyle {
            ground,
            border: Border::default(),
            ..of
        }
    });
    crate::rich::editor(label, rich)
        .read_only(true)
        .whole()
        .look(style.padding(0.0))
}
