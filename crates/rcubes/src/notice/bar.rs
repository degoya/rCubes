//! The one place in a window for what has to be said.

use iced_core::text::{self, Wrapping};
use iced_core::{Alignment, Color, Font, Length, Padding, Theme};
use iced_widget::{Column, Responsive, Row, container};

use super::said::said;
use super::{ICON, Kind};
use crate::Element;
use crate::access;
use crate::focus::Marked;
use crate::icon::{Icon, icon};
use crate::input::{self, icon_button};
use crate::theme::{Colors, Density, RADIUS, Role, space};

/// Below this width the buttons stand under the words.
const NARROW: f32 = 520.0;

/// One thing to be said.
#[derive(Debug, Clone)]
pub struct Notice<Message> {
    kind: Kind,
    kind_words: String,
    words: String,
    action: Option<(Marked, Message)>,
}

impl<Message> Notice<Message> {
    /// `kind_words` say what the icon shows, such as "Error", for whoever cannot see it.
    pub fn new(kind: Kind, kind_words: impl Into<String>, words: impl Into<String>) -> Self {
        Self {
            kind,
            kind_words: kind_words.into(),
            words: words.into(),
            action: None,
        }
    }

    /// Its button: what can be done about it.
    #[must_use]
    pub fn action(mut self, words: Marked, message: Message) -> Self {
        self.action = Some((words, message));
        self
    }
}

type Words<'a> = Box<dyn Fn(usize) -> String + 'a>;

/// One line that says the most important thing and how much more there is. Without a notice it has
/// no height, so it can always stand in the view and what is below keeps its state.
pub struct Bar<'a, Message> {
    /// The most important first.
    notices: Vec<Notice<Message>>,
    more: Option<(Words<'a>, bool, Message)>,
    close: Option<(String, Message)>,
    density: Density,
}

impl<'a, Message> Bar<'a, Message> {
    /// The notices in any order. Of one kind the first one counts more.
    pub fn new(notices: impl IntoIterator<Item = Notice<Message>>) -> Self {
        let mut notices: Vec<_> = notices.into_iter().collect();
        notices.sort_by_key(|notice| std::cmp::Reverse(notice.kind));
        Self {
            notices,
            more: None,
            close: None,
            density: Density::default(),
        }
    }

    /// The button behind the words when there is more than one: `words` get the number of the
    /// others, for "and 2 more". The program keeps whether they are `open`; then they stand below.
    #[must_use]
    pub fn more(
        mut self,
        words: impl Fn(usize) -> String + 'a,
        open: bool,
        on_toggle: Message,
    ) -> Self {
        self.more = Some((Box::new(words), open, on_toggle));
        self
    }

    /// The cross that puts the bar away, and its name.
    #[must_use]
    pub fn close(mut self, name: impl Into<String>, message: Message) -> Self {
        self.close = Some((name.into(), message));
        self
    }

    /// How much room its buttons take.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }
}

impl<'a, Message: Clone + 'a> Bar<'a, Message> {
    /// All of it. Called whenever the width changes, so it gives nothing away.
    fn lines<R: text::Renderer<Font = Font> + 'a>(&self, narrow: bool) -> Element<'a, Message, R> {
        let others = self.notices.len().saturating_sub(1);
        let mut lines = Column::new().spacing(space::SMALL);
        for (at, notice) in self.notices.iter().enumerate() {
            let head = at == 0;
            if !head && !self.more.as_ref().is_some_and(|(_, open, _)| *open) {
                break;
            }
            let more = self.more.as_ref().filter(|_| head && others > 0);
            let more = more.map(|(words, open, message)| {
                let words = words(others);
                let sign = if *open { Icon::Collapse } else { Icon::Expand };
                let more = input::button(words, Some(message.clone()));
                let more = more.icon(sign).kind(input::Kind::Quiet);
                more.density(self.density).stop().expanded(*open)
            });
            let close = self.close.as_ref().filter(|_| head);
            let close = close.map(|(name, message)| {
                icon_button(Icon::Close, name, Some(message.clone())).density(self.density)
            });
            lines = lines.push(self.line(notice, more.map(Into::into), close, narrow));
        }
        lines.into()
    }

    fn line<R: text::Renderer<Font = Font> + 'a>(
        &self,
        notice: &Notice<Message>,
        more: Option<Element<'a, Message, R>>,
        close: Option<impl Into<Element<'a, Message, R>>>,
        narrow: bool,
    ) -> Element<'a, Message, R> {
        let kind = notice.kind;
        let sign = icon(kind.icon(), ICON).style(move |theme: &Theme| text_style(kind, theme));
        let words = iced_widget::text(notice.words.clone())
            .width(Length::Fill)
            .wrapping(Wrapping::WordOrGlyph);
        let action = notice.action.as_ref().map(|(words, message)| {
            input::button(words.clone(), Some(message.clone())).density(self.density)
        });
        let under = narrow && (more.is_some() || action.is_some());
        let buttons = Row::new().push(more).push(action).spacing(space::SMALL);
        // What can be pressed has its room first; long words break in what is left.
        let first = Row::new()
            .push(sign)
            .push(words)
            .spacing(space::SMALL)
            .align_y(Alignment::Center);
        let content = if under {
            let below = Padding::ZERO.left(ICON + space::SMALL);
            Column::new()
                .push(first.push(close.map(Into::into)))
                .push(container(buttons.wrap()).padding(below))
                .spacing(space::SMALL)
        } else {
            Column::new().push(first.push(buttons).push(close.map(Into::into)))
        };
        let kind_words = Some(notice.kind_words.clone());
        said(
            content,
            access::Role::Status,
            notice.words.clone(),
            kind_words,
            None,
        )
    }
}

fn text_style(kind: Kind, theme: &Theme) -> iced_widget::text::Style {
    iced_widget::text::Style {
        color: Some(kind.color(&Colors::of(theme)).into()),
    }
}

impl<'a, Message, R> From<Bar<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(bar: Bar<'a, Message>) -> Self {
        let kind = bar.notices.first().map(|notice| notice.kind);
        let lines = Responsive::new(move |size| bar.lines(size.width < NARROW));
        let shown = container(lines.height(Length::Shrink)).width(Length::Fill);
        let Some(kind) = kind else {
            return shown.into();
        };
        shown
            .padding([space::SMALL, space::MEDIUM])
            .style(move |theme| {
                let colors = Colors::of(theme);
                let edge = iced_core::border::rounded(RADIUS).width(1.0);
                container::background(Color::from(colors.get(Role::Surface)))
                    .border(edge.color(kind.color(&colors)))
            })
            .into()
    }
}
