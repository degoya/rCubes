//! What a program has to say: a bar of messages, a short word with a way back, how far something
//! is, and a pane with nothing in it.
//!
//! What stays until somebody acts belongs into the [`Bar`], what may go unseen into the [`Toasts`].

mod bar;
mod fold;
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
pub use progress::{Amount, Progress};
#[cfg(feature = "ring")]
pub use ring::{Ring, ring, spinner};
pub(crate) use said::{said, told};
pub use toast::{Event, STANDS, Toast, Toasts};

use crate::icon::Icon;
use crate::theme::{Colors, Rgb, Role};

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
