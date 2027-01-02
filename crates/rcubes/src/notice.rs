//! What a program has to say: a bar of messages, a short word with a way back, how far something
//! is, and a pane whose content is not there.
//!
//! What stays until somebody acts belongs into the [`Bar`], what may go unseen into the [`Toasts`].

mod bar;
mod fold;
#[cfg(test)]
mod look_tests;
mod note;
mod pane;
mod progress;
#[cfg(feature = "ring")]
mod ring;
mod said;
#[cfg(test)]
mod tests;
mod toast;

pub use bar::{Bar, Notice};
pub(crate) use fold::folding;
pub use fold::{badge, collapsible, empty};
pub use note::{Note, note};
pub use pane::{Pane, blank};
pub use progress::{Amount, Progress};
#[cfg(feature = "ring")]
pub use ring::{Ring, ring, spinner};
pub(crate) use said::{said, told};
pub use toast::{Event, PaintedToasts, STANDS, Toast, Toasts};

use iced_core::text::{self, Wrapping};
use iced_core::{Font, Length};
use iced_widget::container;

use crate::Element;
use crate::focus::{Marked, Stop};
use crate::icon::Icon;
use crate::input::{self, icon_button};
use crate::look::Says;
use crate::theme::{Colors, Density, Rgb, Role};

/// The icons beside words.
const ICON: f32 = 20.0;

/// What kind of message it is, the least important first. Each has an icon of its own, so nobody
/// needs the colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// Good to know.
    Info,
    /// It worked.
    Success,
    /// It needs a look.
    Warning,
    /// It failed.
    Danger,
}

impl Kind {
    /// All of them, the least important first.
    pub const ALL: [Self; 4] = [Self::Info, Self::Success, Self::Warning, Self::Danger];

    /// The icon that shows it.
    pub fn icon(self) -> Icon {
        match self {
            Self::Info => Icon::Info,
            Self::Success => Icon::Success,
            Self::Warning => Icon::Warning,
            Self::Danger => Icon::Error,
        }
    }

    pub(crate) fn color(self, colors: &Colors) -> Rgb {
        match self {
            Self::Info => colors.accent_text(),
            Self::Success => colors.get(Role::Success),
            Self::Warning => colors.get(Role::Warning),
            Self::Danger => colors.get(Role::Danger),
        }
    }
}

/// What the toasts and the bar have in common: words that take the room there is, and buttons.
impl Says {
    fn words<'a, Message, R>(&self, words: String) -> Element<'a, Message, R>
    where
        Message: 'a,
        R: text::Renderer<Font = Font> + 'a,
    {
        let mut shown = iced_widget::text(words)
            .width(Length::Fill)
            .font_maybe(self.font)
            .wrapping(Wrapping::WordOrGlyph);
        if let Some(size) = self.text {
            shown = shown.size(size);
        }
        if self.widest.is_infinite() {
            return shown.into();
        }
        // They end there, and what stands behind them does not move.
        container(container(shown).max_width(self.widest))
            .width(Length::Fill)
            .into()
    }

    fn stop<'a, Message, R>(&self, button: input::Button<Message>) -> Stop<'a, Message, R>
    where
        Message: Clone + 'a,
        R: text::Renderer<Font = Font> + 'a,
    {
        let stop = button.stop();
        match self.focus {
            Some(focus) => stop.look(focus),
            None => stop,
        }
    }

    fn action<'a, Message, R>(
        &self,
        words: Marked,
        message: Message,
        density: Density,
    ) -> Stop<'a, Message, R>
    where
        Message: Clone + 'a,
        R: text::Renderer<Font = Font> + 'a,
    {
        let button = input::button(words, Some(message)).density(density);
        self.stop(match &self.action {
            Some(look) => button.look((**look).clone()),
            None => button,
        })
    }

    fn close<'a, Message, R>(
        &self,
        name: String,
        message: Message,
        density: Density,
    ) -> Stop<'a, Message, R>
    where
        Message: Clone + 'a,
        R: text::Renderer<Font = Font> + 'a,
    {
        self.stop(match self.close.as_deref() {
            Some((sign, look)) => icon_button(*sign, name, Some(message)).look(look.clone()),
            None => icon_button(Icon::Close, name, Some(message)).density(density),
        })
    }
}
