//! What somebody sees while something is dragged: what it is, what letting go does, where it goes, and that it
//! cannot go here.
//!
//! [`focus::Window`](crate::focus::Window) shows all of that in one sign at the pointer, above everything in the
//! window. A program says only three things:
//!
//! - what is dragged, and what may be done with it: [`Hand`]
//! - where it can go: [`goal`](crate::list::goal), a [`List`](crate::list::List) and the other blocks that take it
//! - the words, if there are to be any: [`Words`]
//!
//! For what the program drags itself it says with [`Window::drags`](crate::focus::Window::drags) what is in the hand and,
//! if it knows that, what letting go does there: [`There`].
//!
//! What somebody asks for with Shift and Ctrl shows at once. The program hears of it with
//! [`Window::on_effect`](crate::focus::Window::on_effect) before something is put down, and does just that.
//!
//! ```
//! use rcubes::carry::{Effect, Words};
//! use rcubes::icon::Icon;
//! use rcubes::list::Hand;
//!
//! // Files are copied, and with Shift they are moved.
//! let hand = Hand::new("Lake.png")
//!     .icon(Icon::Picture)
//!     .count(3)
//!     .effects([Effect::Copy, Effect::Move]);
//! assert_eq!(Words::default().what(&hand), "3 items");
//! ```

use iced_core::keyboard::Modifiers;

use crate::icon::Icon;
use crate::list::Hand;

pub(crate) mod sign;
#[cfg(test)]
mod tests;
mod there;
mod top;
mod watch;

pub(crate) use sign::Sign;
#[cfg(test)]
pub(crate) use tests::told;
pub use there::There;
pub(crate) use top::Top;
pub(crate) use watch::{Here, Report, Watch, is_report};

/// What letting go does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Effect {
    /// It goes there and is no longer where it was.
    Move,
    /// It is in both places then.
    Copy,
    /// Only a link to it goes there.
    Link,
    /// It stays where it is, at another place among the others.
    Order,
}

impl Effect {
    /// The effect that somebody asks for with these keys, which are those of the system: on Windows and Linux
    /// Shift moves, Ctrl copies and both make a link; on a Mac Command moves, Option copies and both make a link.
    pub fn asked(modifiers: Modifiers) -> Option<Self> {
        let (moves, copies) = if cfg!(target_os = "macos") {
            (modifiers.logo(), modifiers.alt())
        } else {
            (modifiers.shift(), modifiers.control())
        };
        match (moves, copies) {
            (true, true) => Some(Self::Link),
            (true, false) => Some(Self::Move),
            (false, true) => Some(Self::Copy),
            (false, false) => None,
        }
    }

    /// What happens with these keys, of what may be done with the thing and of what the goal does. Without a
    /// list there, the goal does all of it. The first one is the usual one, and that of the goal goes first. `None`
    /// when nobody has said what happens, or when nothing is left.
    pub(crate) fn chosen(of: &[Self], goal: &[Self], modifiers: Modifiers) -> Option<Self> {
        let may = |one: &Self| {
            (of.is_empty() || of.contains(one)) && (goal.is_empty() || goal.contains(one))
        };
        let asked = Self::asked(modifiers).filter(|one| {
            // Who says nothing of it does not do it either.
            !(of.is_empty() && goal.is_empty()) && may(one)
        });
        asked.or_else(|| goal.iter().chain(of).copied().find(may))
    }

    /// Whether a goal can do anything of what may be done. Who says nothing of it can.
    pub(crate) fn fits(of: &[Self], goal: &[Self]) -> bool {
        of.is_empty() || goal.is_empty() || goal.iter().any(|one| of.contains(one))
    }

    pub(crate) fn icon(self) -> Icon {
        match self {
            Self::Move | Self::Order => Icon::Move,
            Self::Copy => Icon::Copy,
            Self::Link => Icon::Link,
        }
    }
}

/// The words in the sign, in the language of the program. `{goal}` stands for the name of the goal and `{count}`
/// for how many things there are.
///
/// Without words the sign shows pictures and names alone. With the feature `words` a
/// `Language` has them ready.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Words {
    /// Several things.
    pub several: String,
    /// It is moved, to a goal without a name.
    pub moves: String,
    /// It is moved.
    pub moves_to: String,
    /// It is copied, to a goal without a name.
    pub copies: String,
    /// It is copied.
    pub copies_to: String,
    /// It is linked, from a goal without a name.
    pub links: String,
    /// It is linked.
    pub links_to: String,
    /// It gets another place among the others.
    pub orders: String,
    /// It cannot go here.
    pub nowhere: String,
}

impl Default for Words {
    /// In English.
    fn default() -> Self {
        Self {
            several: "{count} items".to_owned(),
            moves: "Move here".to_owned(),
            moves_to: "Move to {goal}".to_owned(),
            copies: "Copy here".to_owned(),
            copies_to: "Copy to {goal}".to_owned(),
            links: "Link here".to_owned(),
            links_to: "Link in {goal}".to_owned(),
            orders: "Put it here".to_owned(),
            nowhere: "Not possible here".to_owned(),
        }
    }
}

impl Words {
    /// What is dragged: the name, or how many things.
    pub fn what(&self, hand: &Hand) -> String {
        match hand.how_many() {
            0 | 1 => hand.name().to_owned(),
            count => self.several.replace("{count}", &count.to_string()),
        }
    }

    /// What happens there.
    pub(crate) fn does(&self, effect: Effect, goal: Option<&str>) -> String {
        let (alone, to) = match effect {
            Effect::Move => (&self.moves, &self.moves_to),
            Effect::Copy => (&self.copies, &self.copies_to),
            Effect::Link => (&self.links, &self.links_to),
            Effect::Order => (&self.orders, &self.orders),
        };
        goal.map_or_else(|| alone.clone(), |goal| to.replace("{goal}", goal))
    }
}
