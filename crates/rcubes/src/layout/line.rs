//! A line between parts of a page.

use iced_core::alignment::{Horizontal, Vertical};
use iced_core::text::Renderer;
use iced_core::{Font, Length, Theme};
use iced_widget::{Column, Container, Row, Space, container};

use crate::Element;
use crate::look;
use crate::text::{Cut, Size as Step, muted, shortened};

/// A line that parts what stands above and below it, or beside it.
pub struct Divider {
    upright: bool,
    words: Option<String>,
    at_start: bool,
    look: look::Divider,
}

impl Default for Divider {
    fn default() -> Self {
        Self::new()
    }
}

impl Divider {
    /// A line from one side to the other.
    pub fn new() -> Self {
        Self {
            upright: false,
            words: None,
            at_start: false,
            look: look::Divider::default(),
        }
    }

    /// A line from the top to the bottom. What it stands in needs a height, or it has none.
    pub fn upright() -> Self {
        Self {
            upright: true,
            ..Self::new()
        }
    }

    /// A word in the middle of it, such as "or".
    #[must_use]
    pub fn words(mut self, words: impl Into<String>) -> Self {
        self.words = Some(words.into());
        self
    }

    /// The word stands at the beginning and names what follows.
    #[must_use]
    pub fn at_start(mut self) -> Self {
        self.at_start = true;
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Divider) -> Self {
        self.look = look;
        self
    }
}

impl<'a, Message, R> From<Divider> for Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(line: Divider) -> Self {
        let Divider {
            upright,
            words,
            at_start,
            look,
        } = line;
        let part = |there: bool| {
            let paint = look.color.clone();
            let style = move |theme: &Theme| container::background(paint.style(theme, ()));
            let (width, height) = if upright {
                (look.width.into(), Length::Fill)
            } else {
                (Length::Fill, look.width.into())
            };
            there.then(|| {
                let space = Space::new().width(width).height(height);
                Container::new(space).style(style)
            })
        };
        let Some(words) = words else {
            return Container::new(part(true)).into();
        };
        // In a narrow room the word goes on in the next line.
        let words = shortened(words).style(muted).cut(Cut::Lines(u16::MAX));
        let words = match look.text {
            Some(size) => words.points(size),
            None => words.size(Step::Note),
        };
        if upright {
            let parts = Column::new()
                .push(part(!at_start))
                .push(words)
                .push(part(true));
            parts
                .spacing(look.gap)
                .align_x(Horizontal::Center)
                .height(Length::Fill)
                .into()
        } else {
            let parts = Row::new()
                .push(part(!at_start))
                .push(words)
                .push(part(true));
            parts
                .spacing(look.gap)
                .align_y(Vertical::Center)
                .width(Length::Fill)
                .into()
        }
    }
}
