//! Cards on a page, and frames round fields that belong together.

use iced_core::alignment::Vertical;
use iced_core::text::Renderer;
use iced_core::{Font, Length};
use iced_widget::{Column, Container, Row, Scrollable};

use crate::Element;
use crate::access::Role;
use crate::look;
use crate::notice::said;
use crate::text::{Cut, Size as Step, shortened};
use crate::theme::space;

/// A longer title pushes away what the card is about.
const TITLE_LINES: u16 = 3;

/// A part of a page with a ground of its own, made by [`card`] or [`fields`].
pub struct Card<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    title: Option<String>,
    head: Option<Element<'a, Message, Renderer>>,
    actions: Option<Element<'a, Message, Renderer>>,
    size: (Length, Length),
    scrolls: bool,
    look: look::Card,
}

/// Something that belongs together, on a ground of its own. For what lies above the page and has to be
/// answered there is the [`dialog`](super::dialog).
pub fn card<'a, Message, R>(content: impl Into<Element<'a, Message, R>>) -> Card<'a, Message, R> {
    Card {
        content: content.into(),
        title: None,
        head: None,
        actions: None,
        size: (Length::Fill, Length::Shrink),
        scrolls: false,
        look: look::Card::default(),
    }
}

/// A frame round fields that belong together, with their name. It is a [`card`] with less room inside.
pub fn fields<'a, Message, R>(
    name: impl Into<String>,
    content: impl Into<Element<'a, Message, R>>,
) -> Card<'a, Message, R> {
    let look = look::Card::default().spacing(space::SMALL);
    card(content).title(name).look(look)
}

impl<'a, Message, R> Card<'a, Message, R> {
    /// Its name, above the content. A screen reader says it, too, when somebody comes in.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// What stands at the right of the title: a button, a switch, a number.
    #[must_use]
    pub fn head(mut self, head: impl Into<Element<'a, Message, R>>) -> Self {
        self.head = Some(head.into());
        self
    }

    /// What can be done with it, below the content, mostly a row of [`Buttons`](super::Buttons).
    #[must_use]
    pub fn actions(mut self, actions: impl Into<Element<'a, Message, R>>) -> Self {
        self.actions = Some(actions.into());
        self
    }

    /// The content scrolls where the card has less height than it needs. The title and the actions
    /// stay.
    #[must_use]
    pub fn scrolls(mut self) -> Self {
        self.scrolls = true;
        self
    }

    /// How wide it is, else all there is.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.size.0 = width.into();
        self
    }

    /// How high it is, else as high as what is in it.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.size.1 = height.into();
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Card) -> Self {
        self.look = look;
        self
    }
}

impl<'a, Message, R> From<Card<'a, Message, R>> for Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(card: Card<'a, Message, R>) -> Self {
        let Card {
            content,
            title,
            head,
            actions,
            size: (width, height),
            scrolls,
            look,
        } = card;
        let words = title.clone().map(|title| {
            let words = shortened(title.clone())
                .cut(Cut::Lines(TITLE_LINES))
                .width(Length::Fill);
            let words = match look.title {
                Some(size) => words.points(size),
                None => words.size(Step::Heading),
            };
            let words = match look.font {
                Some(font) => words.font(font),
                None => words,
            };
            said(words, Role::Heading, title, None, None)
        });
        let has_head = words.is_some() || head.is_some();
        let head = has_head.then(|| {
            let words = Container::new(words).width(Length::Fill);
            let line = Row::new().push(words).push(head);
            line.spacing(space::SMALL).align_y(Vertical::Center)
        });
        let content = if scrolls {
            // What has a ring keeps room for it, and the bar stands beside the content.
            let content = Scrollable::new(content).width(Length::Fill);
            let height = match height {
                Length::Shrink => Length::Shrink,
                _ => Length::Fill,
            };
            content.spacing(space::TINY).height(height).into()
        } else {
            content
        };
        let parts = Column::new().push(head).push(content).push(actions);
        let paint = look.paint;
        let card = Container::new(parts.spacing(look.spacing))
            .padding(look.padding)
            .width(width)
            .height(height)
            .style(move |theme| paint.style(theme, ()));
        match title {
            Some(title) => said(card, Role::Region, title, None, None),
            None => card.into(),
        }
    }
}
