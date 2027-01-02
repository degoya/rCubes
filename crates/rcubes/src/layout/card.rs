//! Cards on a page, and frames round fields that belong together.

use iced_core::alignment::Vertical;
use iced_core::text::Renderer;
use iced_core::{Font, Length, Padding, Theme, border};
use iced_widget::text::Style;
use iced_widget::{Column, Container, Row, Scrollable, Space, Stack, container};

use crate::Element;
use crate::access::Role;
use crate::focus::Stop;
use crate::icon::{Glyph, Icon};
use crate::input::{icon_button, plain};
use crate::look;
use crate::notice::said;
use crate::text::{Cut, Size as Step, shortened};
use crate::theme::{Colors, Density, space};

/// A longer title pushes away what the card is about.
const TITLE_LINES: u16 = 3;
/// The icon before the title.
const ICON: f32 = 20.0;
/// How far the strip of the edge goes on below the card, behind its corners.
const CORNER: f32 = 16.0;

/// Whether the card is open, and what makes its title a stop and the arrow behind it.
type Folds<'a, Message, Renderer> = (bool, Box<Foldable<'a, Message, Renderer>>);
type Foldable<'a, Message, Renderer> =
    dyn FnOnce(Element<'a, Message, Renderer>, String) -> [Element<'a, Message, Renderer>; 2] + 'a;

/// A part of a page with a ground of its own, made by [`card`] or [`fields`].
pub struct Card<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    title: Option<String>,
    /// The title as it shows, where it is more than the words.
    words: Option<Element<'a, Message, Renderer>>,
    sign: Option<Element<'a, Message, Renderer>>,
    head: Option<Element<'a, Message, Renderer>>,
    folds: Option<Folds<'a, Message, Renderer>>,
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
        words: None,
        sign: None,
        head: None,
        folds: None,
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

    /// An icon before the title, in the accent colour. It shows what the title says, so nobody hears of it.
    #[must_use]
    pub fn icon(self, icon: impl Into<Glyph>) -> Self
    where
        Message: 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let style = |theme: &Theme| Style {
            color: Some(Colors::of(theme).accent_text().into()),
        };
        self.sign(crate::icon::icon(icon, ICON).style(style))
    }

    /// Shows the title in this way.
    pub(super) fn words(mut self, words: Element<'a, Message, R>) -> Self {
        self.words = Some(words);
        self
    }

    /// Something else before the title that only shows, such as a letter on a colour. It is no place for a
    /// button.
    #[must_use]
    pub fn sign(mut self, sign: impl Into<Element<'a, Message, R>>) -> Self {
        self.sign = Some(sign.into());
        self
    }

    /// Its title opens and closes it, with a click, Enter or Space. The program keeps whether it is `open` and
    /// hears of the wish with `on_toggle`. Closed, it has only its title and its [`head`](Self::head), which
    /// can be used as before and is a stop of its own. It needs a title.
    #[must_use]
    pub fn folds(mut self, open: bool, on_toggle: Message) -> Self
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let stop = move |words, name| {
            // no-keyboard: the stop goes round it
            let words = iced_widget::button(words)
                .padding([space::TINY, 0.0])
                .style(plain)
                .on_press(on_toggle.clone());
            let words = Stop::button(words, name, Some(on_toggle.clone())).expanded(open);
            let arrow = if open { Icon::Collapse } else { Icon::Expand };
            // The title does the same, so Tab passes the arrow over and it needs no name.
            let arrow = icon_button(arrow, "", Some(on_toggle)).density(Density::Compact);
            [words.into(), arrow.face()]
        };
        self.folds = Some((open, Box::new(stop)));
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
            words: own,
            sign,
            head,
            folds,
            actions,
            size: (width, height),
            scrolls,
            look,
        } = card;
        let usual = |title: String| {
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
            if folds.is_some() {
                // The stop round it says the same.
                words.into()
            } else {
                said(words, Role::Heading, title, None, None)
            }
        };
        let words = own.or_else(|| title.clone().map(usual));
        let is_open = folds.as_ref().is_none_or(|(open, _)| *open);
        let has_head = words.is_some() || head.is_some();
        let head = has_head.then(|| {
            let words = Container::new(words).width(Length::Fill);
            let words: Element<'a, Message, R> = match sign {
                Some(sign) => {
                    let words = Row::new().push(sign).push(words);
                    words.spacing(space::SMALL).align_y(Vertical::Center).into()
                }
                None => words.into(),
            };
            let Some((_, stop)) = folds else {
                let line = Row::new().push(words).push(head);
                return line.spacing(space::SMALL).align_y(Vertical::Center);
            };
            let [words, arrow] = stop(words, title.clone().unwrap_or_default());
            let line = Row::new().push(words).push(head).push(arrow);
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
        let parts = Column::new()
            .push(head)
            .push(is_open.then_some(content))
            .push(actions.filter(|_| is_open));
        let paint = look.paint;
        let under = paint.clone();
        let card = Container::new(parts.spacing(look.spacing))
            .padding(look.padding)
            .width(width)
            .height(height)
            .style(move |theme| paint.style(theme, ()));
        let card: Element<'a, Message, R> = match look.edge {
            None => card.into(),
            Some((thick, color)) => {
                // It lies below the card, whose corners leave it to be seen, and only at the top: nowhere else
                // may it shine through.
                let strip = Container::new(Space::new())
                    .width(Length::Fill)
                    .height(thick + CORNER)
                    .style(move |theme| {
                        let radius = under.style(theme, ()).border.radius;
                        let corners = border::top_left(radius.top_left).top_right(radius.top_right);
                        container::background(color.style(theme, ())).border(iced_core::Border {
                            radius: corners,
                            ..iced_core::Border::default()
                        })
                    });
                let card = Container::new(card).padding(Padding::ZERO.top(thick));
                Stack::new()
                    .push(card.width(width).height(height))
                    .push_under(strip)
                    .into()
            }
        };
        match title {
            Some(title) => said(card, Role::Region, title, None, None),
            None => card,
        }
    }
}
