//! What opens above the rest of a window: words that explain, any content, menus and lists.
//!
//! - [`Tooltip`] explains what the pointer or the focus is on, and shows the whole words of a
//!   shortened text.
//! - [`Popover`] opens any content at a control and keeps the focus inside.
//! - [`Menu`] opens entries at a button, or with a right click or a finger that rests at the
//!   pointer.
//! - [`Select`] shows the chosen one of a list and opens the list.
//! - [`Mentions`] proposes names after a sign such as `@` while somebody writes.
//! - [`Combo`] is the same for long lists: what is typed into it finds an entry.
//!
//! All of them stand at their control, turn to its other side where the window ends, and stay
//! inside the window. They move nothing and leave the shape of the view as it is, open or closed.
//! While something is open the pointer reaches nothing below it. The window needs a
//! [`focus::Window`](crate::focus::Window), or the focus does not go into a popover.

mod at;
mod below;
mod combo;
mod item;
mod keys;
mod mentions;
mod menu;
mod open;
mod over;
pub(crate) mod paint;
mod place;
pub(crate) mod popover;
mod seek;
mod select;
mod several;
mod state;
mod suggest;
#[cfg(test)]
mod tests;
mod tooltip;
pub(crate) mod typing;

pub(crate) use below::Below;
pub use combo::Combo;
pub(crate) use combo::arrow;
pub use item::{Entry, Item};
pub(crate) use item::{finish, in_place, round};
pub(crate) use keys::next;
#[cfg(feature = "rich")]
pub(crate) use mentions::wants_blank;
pub(crate) use mentions::{Here, Wants};
pub use mentions::{Mention, Mentions};
pub use menu::Menu;
pub(crate) use open::{Open, Shape};
pub use popover::Popover;
pub use seek::Typed;
pub use select::Select;
pub use several::Several;
pub(crate) use state::{ClosedBy, State as Listed};
pub(crate) use suggest::Face;
pub use suggest::{Suggest, Suggestions};
pub use tooltip::{EXPLAINED, TOOLTIP, Tooltip};

use iced_core::{Event, mouse, touch};

/// A finger that moves less than this still rests: no finger is ever quite still.
pub(crate) const REACH: f32 = 8.0;

/// Whether a button or a finger goes down. iced keeps the pointer where the last finger was.
pub(crate) fn is_press(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. })
    )
}
