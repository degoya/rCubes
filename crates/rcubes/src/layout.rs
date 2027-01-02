//! Dialogs, cards, rows of buttons and pages of settings.
//!
//! - [`dialog`] and [`question`] lie over the page, and [`over`] puts them there without changing
//!   what is below.
//! - [`Buttons`] knows the order of the buttons, so no program has to.
//! - [`card`] and [`fields`] put a ground or a frame round what belongs together, and a [`Divider`] is
//!   a line between parts.
//! - [`beneath`] puts facts below what they are about, as high as they need to be.
//! - [`wizard`] leads through a task step by step, and [`steps`] alone shows how far it is.
//! - [`columns`] puts cards side by side where there is room, and [`lines`] has a line between its parts.
//! - An [`Entry`] alone is one setting in a line: its name at the left, its control at the right.
//! - [`Settings`] is a list of entries; drawing, keys and search follow from it.
//!
//! ```
//! # use rcubes::layout::{Buttons, over, question};
//! # #[derive(Clone)] enum Message { Delete, Keep }
//! # fn view<'a>(page: rcubes::Element<'a, Message>, asks: bool) -> rcubes::Element<'a, Message> {
//! let buttons = Buttons::new()
//!     .danger("Delete the folder", Some(Message::Delete))
//!     .cancel("Cancel", Message::Keep);
//! let ask = question("Delete “Letters”?", "Its 12 files cannot be brought back.")
//!     .buttons(buttons)
//!     .close("Close", Message::Keep);
//! over(page, asks.then_some(ask))
//! # }
//! ```

mod beneath;
mod buttons;
mod card;
mod columns;
mod dialog;
mod line;
mod placed;
mod settings;
mod steps;
#[cfg(test)]
mod tests;
mod waits;
mod wizard;

pub(crate) use beneath::beside;
pub use beneath::{beneath, beneath_line};
pub use buttons::Buttons;
pub use card::{Card, card, fields};
pub use columns::{Columns, columns, lines};
pub(crate) use dialog::card_style;
pub use dialog::{Dialog, dialog, over, question};
pub use line::Divider;
pub(crate) use placed::follow;
pub(crate) use placed::{Lay, Placed};
pub use settings::{Entry, Group, Settings};
pub use steps::{Step, Steps, steps};
#[cfg(feature = "themes")]
pub(crate) use wizard::pages;
pub use wizard::{Wizard, wizard};
