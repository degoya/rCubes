//! What the program says of the place under the pointer.

use super::{Effect, Here};
use crate::icon::Icon;

/// What letting go does where the pointer is, for something that the program
/// [drags itself](crate::focus::Window::drags).
///
/// ```
/// use rcubes::carry::{Effect, There};
/// use rcubes::icon::Icon;
///
/// // "Move to Pictures", "Make a note of it" and why it does not go.
/// let folder = There::new(Effect::Move).named("Pictures");
/// let notes = There::says(Icon::Add, "Make a note of it");
/// let locked = There::refuses("It can only be read");
/// # assert!(folder != notes && notes != locked);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct There(pub(super) Here);

impl There {
    /// This happens there.
    pub fn new(effect: Effect) -> Self {
        Self(Here::does(effect))
    }

    /// Something else happens there. The words say what it is, and the icon stands where that of an effect would.
    pub fn says(icon: Icon, words: impl Into<String>) -> Self {
        Self(Here {
            says: Some((icon, words.into())),
            ..Here::default()
        })
    }

    /// It cannot go there, and why. Without a reason, which is an empty one, the sign has the
    /// [words](super::Words::nowhere) for it.
    pub fn refuses(reason: impl Into<String>) -> Self {
        let reason = Some(reason.into()).filter(|reason| !reason.is_empty());
        Self(Here {
            refused: Some(reason),
            ..Here::default()
        })
    }

    /// It is where it was, and letting go changes nothing.
    pub fn rests() -> Self {
        Self(Here {
            rests: true,
            ..Here::default()
        })
    }

    /// What the goal is called, for "Move to Pictures".
    #[must_use]
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.0.name = Some(name.into()).filter(|name| !name.is_empty());
        self
    }
}
