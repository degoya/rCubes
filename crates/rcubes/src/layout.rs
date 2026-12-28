//! Dialogs, rows of buttons and pages of settings.
//!
//! - [`dialog`] and [`question`] lie over the page, and [`over`] puts them there without changing
//!   what is below.
//! - [`Buttons`] knows the order of the buttons, so no program has to.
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

mod buttons;
mod dialog;
mod placed;
mod search;
mod settings;
#[cfg(test)]
mod tests;

pub use buttons::Buttons;
pub use dialog::{Dialog, dialog, over, question};
pub use settings::{Entry, Group, Settings};
