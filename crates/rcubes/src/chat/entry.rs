//! The field below the messages.

use iced_core::text::Renderer;
use iced_core::{Font, alignment::Vertical};
use iced_widget::Row;
use iced_widget::text_editor::{Action, Content};

use crate::Element;
use crate::float::{Mention, Mentions, Suggestions};
use crate::focus::Marked;
use crate::icon::Icon;
use crate::input::{Kind, TextArea, icon_button, text_area};
use crate::theme::space;

/// What the area makes of a list of names.
type With<'a, Message, R> =
    Box<dyn FnOnce(TextArea<'a, Message, R>) -> Element<'a, Message, R> + 'a>;

/// The field for the next message of a [`Chat`](super::Chat), with a button to send it.
///
/// Enter sends, and Shift+Enter begins a new line. It grows with its text up to eight lines. The program keeps
/// the [`Content`], and empties it once the message is sent.
pub struct Entry<'a, Message, R: Renderer = iced_widget::Renderer> {
    area: TextArea<'a, Message, R>,
    has_words: bool,
    send: String,
    on_send: Option<Message>,
    cancel: Option<(String, Message)>,
    mentions: Option<With<'a, Message, R>>,
}

impl<'a, Message, R> Entry<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// `label` stands above the field, and `send` is the name of the button.
    pub fn new(label: impl Into<Marked>, send: impl Into<String>, content: &'a Content<R>) -> Self {
        Self {
            area: text_area(label, content).lines(1..=8).enter_submits(),
            has_words: content.lines().any(|line| !line.text.trim().is_empty()),
            send: send.into(),
            on_send: None,
            cancel: None,
            mentions: None,
        }
    }

    /// What is sent when somebody writes, as in [`TextArea::on_action`]. Without it the field is disabled.
    #[must_use]
    pub fn on_action(mut self, on_action: impl Fn(Action) -> Message + 'a) -> Self {
        self.area = self.area.on_action(on_action);
        self
    }

    /// What the button and Enter send. Without words in the field, and without this, they do nothing.
    #[must_use]
    pub fn on_send(mut self, on_send: Message) -> Self {
        self.on_send = Some(on_send);
        self
    }

    /// While an answer is on its way: a button with this name to stop it, which Escape in the field presses, too.
    #[must_use]
    pub fn on_cancel(mut self, name: impl Into<String>, on_cancel: Message) -> Self {
        self.cancel = Some((name.into(), on_cancel));
        self
    }

    /// Changes the field: an example in it, its id, its look or how many lines it gets.
    #[must_use]
    pub fn area(
        mut self,
        change: impl FnOnce(TextArea<'a, Message, R>) -> TextArea<'a, Message, R>,
    ) -> Self {
        self.area = change(self.area);
        self
    }

    /// Proposes names behind this sign, see [`Mentions`]. `on_choose` hears who was taken, and `on_search`, if it
    /// is there, what is looked for.
    #[must_use]
    pub fn mentions(
        mut self,
        sign: char,
        names: Suggestions<'a, Mention>,
        on_choose: impl Fn(Mention) -> Message + 'a,
        on_search: Option<impl Fn(String) -> Message + 'a>,
    ) -> Self {
        self.mentions = Some(Box::new(move |area| {
            let mentions = Mentions::area(area, sign, names).on_choose(on_choose);
            match on_search {
                Some(on_search) => mentions.on_search(on_search).into(),
                None => mentions.into(),
            }
        }));
        self
    }
}

impl<'a, Message, R> From<Entry<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(entry: Entry<'a, Message, R>) -> Self {
        let sent = entry.on_send.filter(|_| entry.has_words);
        let escape = entry.cancel.as_ref().map(|(_, message)| message.clone());
        let mut area = entry.area.on_escape(escape);
        if let Some(sent) = sent.clone() {
            area = area.on_submit(sent);
        }
        let area = match entry.mentions {
            Some(with) => with(area),
            None => area.into(),
        };
        let cancel = entry
            .cancel
            .map(|(name, message)| icon_button(Icon::Stop, name, Some(message)));
        let send = icon_button(Icon::Send, entry.send, sent).kind(Kind::Main);
        // At the last line, where the field ends when it grows.
        Row::new()
            .push(area)
            .push(cancel.map(Element::from))
            .push(Element::from(send))
            .spacing(space::SMALL)
            .align_y(Vertical::Bottom)
            .into()
    }
}
