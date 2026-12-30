//! What a list is filtered by, each filter to be taken away by itself.
//!
//! The bar only shows what is set and says what is taken away. The program filters.

#[cfg(test)]
mod tests;

use std::borrow::Cow;

use iced_core::Font;
use iced_core::text::Renderer;
use iced_core::widget::Id;

use crate::Element;
use crate::chips::{Chip, End, Event, Flow, hinted};
use crate::input::{Kind, button};
use crate::look;
use crate::theme::Density;

/// The filters that are set, as chips. They stand beside each other and go on in a new line where there
/// is too little room. Without any the bar takes no room.
///
/// The bar is one stop for Tab. The arrows, Home and End go through the filters, Delete and Backspace
/// take one away, and the keyboard stays on the one behind it, else on the last one. When
/// none is left Tab goes on from where the bar was. With [`on_open`](Self::on_open) Enter, F2 and a
/// double click open one.
pub struct Filters<'a, Message> {
    label: String,
    filters: Cow<'a, [Chip<'a>]>,
    on_remove: Box<dyn Fn(usize) -> Message + 'a>,
    on_open: Option<Box<dyn Fn(usize) -> Message + 'a>>,
    cross: String,
    clear: Option<(String, Message)>,
    id: Option<Id>,
    look: look::Chips,
}

impl<'a, Message> Filters<'a, Message> {
    /// The label names the bar for whoever cannot see it, and `cross` names what takes one filter away,
    /// such as `Remove`. The message hears the number of the filter.
    pub fn new(
        label: impl Into<String>,
        filters: impl Into<Cow<'a, [Chip<'a>]>>,
        cross: impl Into<String>,
        on_remove: impl Fn(usize) -> Message + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            filters: filters.into(),
            on_remove: Box::new(on_remove),
            on_open: None,
            cross: cross.into(),
            clear: None,
            id: None,
            look: look::Chips::usual(Density::default()),
        }
    }

    /// A button behind them that takes all away.
    #[must_use]
    pub fn clear(mut self, words: impl Into<String>, on_clear: Message) -> Self {
        self.clear = Some((words.into(), on_clear));
        self
    }

    /// A filter can be opened to change it.
    #[must_use]
    pub fn on_open(mut self, on_open: impl Fn(usize) -> Message + 'a) -> Self {
        self.on_open = Some(Box::new(on_open));
        self
    }

    /// Names it whatever its label says, and lets an operation find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Draws the chips as the program does. Nothing of the field is drawn.
    #[must_use]
    pub fn look(mut self, look: look::Chips) -> Self {
        self.look = look;
        self
    }
}

impl<'a, Message, R> From<Filters<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(filters: Filters<'a, Message>) -> Self {
        let clear = filters.clear.filter(|_| !filters.filters.is_empty());
        let clear = clear.map(|(words, message)| {
            // no-keyboard: the button is a stop of its own
            let button = button(words, Some(message)).kind(Kind::Quiet);
            button.density(Density::Compact).into()
        });
        let (on_remove, on_open) = (filters.on_remove, filters.on_open);
        let mut look = filters.look;
        look.field.padding = iced_core::Padding::ZERO;
        look.one_line = false;
        hinted(Flow {
            label: filters.label,
            chips: filters.filters,
            end: End::Other(clear),
            opens: on_open.is_some(),
            on_event: Box::new(move |event| match (event, &on_open) {
                (Event::Opened(at), Some(on_open)) => on_open(at),
                (Event::Opened(at) | Event::Removed(at), _) => on_remove(at),
                _ => unreachable!("nothing is typed in a bar"),
            }),
            separators: Cow::Borrowed(&[]),
            cross: Some(filters.cross),
            enabled: true,
            wrong: false,
            moves: None,
            counts: false,
            fresh: None,
            arrow: 0.0,
            id: filters.id,
            look,
        })
    }
}
