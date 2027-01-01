//! Messages of two sides below each other, and what somebody writes to them: with another person, with
//! several, or with an assistant.
//!
//! The program keeps the messages and says for each one that is in sight what it looks like. [`Chat`] shows
//! them and stays at the end while somebody is there. [`Entry`] is the field below, with its buttons. Nothing
//! here sends anything anywhere.
//!
//! ```
//! use iced_widget::column;
//! use rcubes::Element;
//! use rcubes::chat::{Chat, Entry, Post, Side};
//! use rcubes::input::text_editor::{Action, Content};
//! use rcubes::list::Keys;
//!
//! #[derive(Clone)]
//! enum Message {
//!     Edit(Action),
//!     Send,
//! }
//!
//! struct Talk {
//!     posts: Vec<(Side, String)>,
//!     draft: Content,
//! }
//!
//! fn view(talk: &Talk) -> Element<'_, Message> {
//!     let posts = Chat::new("Messages", Keys::new(talk.posts.len(), |at| at), |at| {
//!         let (side, words) = &talk.posts[at];
//!         let from = if *side == Side::Own { "You" } else { "Mara" };
//!         Post::text(*side, from, words)
//!     });
//!     let entry = Entry::new("Message", "Send", &talk.draft)
//!         .on_action(Message::Edit)
//!         .on_send(Message::Send);
//!     column![posts.to_end("To the newest"), entry].into()
//! }
//! ```

mod entry;
mod flow;
mod post;
mod stand;
#[cfg(test)]
mod tests;

pub use entry::Entry;
pub use flow::Chat;
#[cfg(feature = "rich")]
pub use post::reading;
pub use post::{Post, Side};
