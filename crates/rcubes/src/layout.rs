//! Dialogs, rows of buttons and pages of settings.
//!
//! - [`dialog`] and [`question`] lie over the page, and [`over`] puts them there without changing
//!   what is below.
//! - [`Buttons`] knows the order of the buttons, so no program has to.
//! - [`beneath`] puts facts below what they are about, as high as they need to be.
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
mod dialog;
mod placed;
mod settings;
#[cfg(test)]
mod tests;

pub(crate) use beneath::beside;
pub use beneath::{beneath, beneath_line};
pub use buttons::Buttons;
pub use dialog::{Dialog, dialog, over, question};
#[cfg(feature = "ribbon")]
pub(crate) use placed::{Lay, Placed, follow};
pub use settings::{Entry, Group, Settings};
