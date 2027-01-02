//! The one place in a window for what has to be said.

use iced_core::text;
use iced_core::{Alignment, Font, Length, Padding, Theme};
use iced_widget::{Column, Responsive, Row, container};

use super::Kind;
use super::said::said;
use crate::Element;
use crate::float::Tooltip;
use crate::focus::{Marked, Stop};
use crate::icon::{Glyph, icon};
use crate::input;
use crate::theme::Density;
use crate::{access, look};

/// One thing to be said.
#[derive(Debug, Clone)]
pub struct Notice<Message> {
    kind: Kind,
    icon: Glyph,
    kind_words: String,
    words: String,
    action: Option<(Marked, Message)>,
}

impl<Message> Notice<Message> {
    /// `kind_words` say what the icon shows, such as "Error", for whoever cannot see it.
    pub fn new(kind: Kind, kind_words: impl Into<String>, words: impl Into<String>) -> Self {
        Self {
            kind,
            icon: kind.icon().into(),
            kind_words: kind_words.into(),
            words: words.into(),
            action: None,
        }
    }

    /// Another icon than that of its kind, such as one for what it is about. Then `kind_words` say
    /// what this one shows.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Glyph>) -> Self {
        self.icon = icon.into();
        self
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
pub struct Bar<'a, Message, Renderer = iced_widget::Renderer> {
    /// The most important first.
    notices: Vec<Notice<Message>>,
    more: Option<(Words<'a>, bool, Message)>,
    close: Option<(String, Message)>,
    density: Density,
    look: look::MessageBar,
    hangs: Option<Hangs<'a, Message, Renderer>>,
}

/// Hangs something at the button of a message.
type Hangs<'a, Message, Renderer> =
    Box<dyn Fn(&Message, Stop<'a, Message, Renderer>) -> Element<'a, Message, Renderer> + 'a>;

impl<'a, Message, Renderer> Bar<'a, Message, Renderer> {
    /// The notices in any order. Of one kind the first one counts more.
    pub fn new(notices: impl IntoIterator<Item = Notice<Message>>) -> Self {
        let mut notices: Vec<_> = notices.into_iter().collect();
        notices.sort_by_key(|notice| std::cmp::Reverse(notice.kind));
        Self {
            notices,
            more: None,
            close: None,
            density: Density::default(),
            look: look::MessageBar::default(),
            hangs: None,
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

    /// What opens at the button of a message, such as a [`Popover`](crate::float::Popover) with a list. The
    /// function gets the message of the button, which tells it from others, and the finished button, and gives
    /// back what stands in its place. It gives the same button back where nothing opens. It is asked often,
    /// so it makes the content only while that is open.
    #[must_use]
    pub fn at_action(
        mut self,
        hangs: impl Fn(&Message, Stop<'a, Message, Renderer>) -> Element<'a, Message, Renderer> + 'a,
    ) -> Self {
        self.hangs = Some(Box::new(hangs));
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

    /// Draws it as the program does. The [`density`](Self::density) is then that of buttons without
    /// a look.
    #[must_use]
    pub fn look(mut self, look: look::MessageBar) -> Self {
        self.look = look;
        self
    }
}

impl<'a, Message, R> Bar<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    /// All of it. Called whenever the width changes, so it gives nothing away.
    fn lines(&self, narrow: bool) -> Element<'a, Message, R> {
        let others = self.notices.len().saturating_sub(1);
        let mut lines = Column::new().spacing(self.look.lines);
        for (at, notice) in self.notices.iter().enumerate() {
            let head = at == 0;
            if !head && !self.more.as_ref().is_some_and(|(_, open, _)| *open) {
                break;
            }
            let more = self.more.as_ref().filter(|_| head && others > 0);
            let more = more.map(|(words, open, message)| {
                let words = words(others);
                let mut more = input::button(words, Some(message.clone()))
                    .kind(input::Kind::Quiet)
                    .density(self.density);
                if let Some(signs) = self.look.signs {
                    more = more.icon(signs[usize::from(*open)]);
                }
                if let Some(look) = &self.look.more {
                    more = more.look((**look).clone());
                }
                self.look.says.stop(more).expanded(*open)
            });
            let close = self.close.as_ref().filter(|_| head);
            let close = close.map(|(name, message)| -> Element<'a, Message, R> {
                let says = &self.look.says;
                let cross = says.close(name.clone(), message.clone(), self.density);
                match &self.look.tip {
                    Some(tip) => {
                        let hint = Tooltip::new(cross, name.clone());
                        hint.look((**tip).clone()).into()
                    }
                    None => cross.into(),
                }
            });
            lines = lines.push(self.line(notice, more.map(Into::into), close, narrow));
        }
        lines.into()
    }

    fn line(
        &self,
        notice: &Notice<Message>,
        more: Option<Element<'a, Message, R>>,
        close: Option<Element<'a, Message, R>>,
        narrow: bool,
    ) -> Element<'a, Message, R> {
        let look = &self.look;
        let (kind, color) = (notice.kind, look.sign.clone());
        let sign =
            icon(notice.icon, look.icon).style(move |theme: &Theme| iced_widget::text::Style {
                color: Some(color.style(theme, kind)),
            });
        let words = look.says.words(notice.words.clone());
        let action = notice.action.as_ref().map(|(words, message)| {
            let button = (look.says).action(words.clone(), message.clone(), self.density);
            match &self.hangs {
                Some(hangs) => hangs(message, button),
                None => button.into(),
            }
        });
        let under = narrow && (more.is_some() || action.is_some());
        let buttons = Row::new().push(more).push(action).spacing(look.between);
        // What can be pressed has its room first; long words break in what is left.
        let first = Row::new()
            .push(sign)
            .push(words)
            .spacing(look.spacing)
            .align_y(Alignment::Center);
        let content = if under {
            let below = Padding::ZERO.left(look.icon.0 + look.spacing);
            Column::new()
                .push(first.push(close))
                .push(container(buttons.wrap()).padding(below))
                .spacing(look.spacing)
        } else if look.together {
            Column::new().push(first.push(buttons.push(close)))
        } else {
            Column::new().push(first.push(buttons).push(close))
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

impl<'a, Message, R> From<Bar<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(bar: Bar<'a, Message, R>) -> Self {
        let kind = bar.notices.first().map(|notice| notice.kind);
        let (ground, padding) = (bar.look.ground.clone(), bar.look.padding);
        let narrow = bar.look.narrow;
        let lines = Responsive::new(move |size| bar.lines(size.width < narrow));
        let shown = container(lines.height(Length::Shrink)).width(Length::Fill);
        let Some(kind) = kind else {
            return shown.into();
        };
        shown
            .padding(padding)
            .style(move |theme| ground.style(theme, kind))
            .into()
    }
}
