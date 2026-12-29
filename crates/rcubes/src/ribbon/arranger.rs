//! A page on which people arrange a ribbon themselves: its tabs and groups, some of their own among them,
//! and the quick access bar.
//!
//! The program keeps an [`Arrangement`] and a [`State`]. It shows an [`Arranger`] with them, on a page of its
//! settings or in a [dialog](crate::layout::dialog), gives each [`Event`] to [`State::update`], and saves
//! the arrangement when that made another one of it.
//!
//! All words come from the program, see [`Words`], and so do the names of its tabs, its groups and its
//! commands.

mod act;
mod block;
mod keeps;
mod state;
#[cfg(test)]
mod tests;

pub use act::Event;
pub use block::Arranger;
pub use state::State;

#[cfg(doc)]
use super::arrange::Arrangement;

/// The texts of an [`Arranger`], in the language of the program. In some of them `{}` stands for a name.
///
/// A later version may have more of them, and a program that is built with it then has to name those.
#[derive(Debug, Clone)]
pub struct Words {
    /// Above the [picture](Arranger::picture), such as "Preview".
    pub preview: String,
    /// The button that puts all back, such as "Reset ribbon and quick access bar".
    pub reset: String,
    /// The question before that, such as "Put the ribbon and the quick access bar back to the standard?
    /// This is lost:". One of the next three follows, or several.
    pub ask_reset: String,
    /// "Your own tabs and groups: {}"
    pub goes_own: String,
    /// "What you have hidden, moved or renamed in the ribbon"
    pub goes_arranged: String,
    /// "Your settings for the quick access bar"
    pub goes_quick: String,
    /// The answer that does it, such as "Reset".
    pub reset_now: String,
    /// The heading of the first part, such as "Ribbon", which also names its list.
    pub ribbon: String,
    /// What can be done there, below the heading. It may be empty.
    pub ribbon_note: String,
    /// At the edge of a row that shows, such as "shown".
    pub shown: String,
    /// The same for one that does not, such as "hidden".
    pub hidden: String,
    /// The same for a tab or a group that somebody made, such as "own, shown".
    pub own_shown: String,
    /// "own, hidden"
    pub own_hidden: String,
    /// The button that shows the chosen row, "Show".
    pub show: String,
    /// "Hide"
    pub hide: String,
    /// "Move up"
    pub up: String,
    /// "Move down"
    pub down: String,
    /// "Rename"
    pub rename: String,
    /// "Remove"
    pub remove: String,
    /// "New tab"
    pub new_tab: String,
    /// "New group"
    pub new_group: String,
    /// The label of the field, such as "Name of the new tab".
    pub name_tab: String,
    /// "Name of the new group in “{}”"
    pub name_group: String,
    /// "New name"
    pub name_new: String,
    /// "Save"
    pub save: String,
    /// The answer that changes nothing, "Cancel".
    pub cancel: String,
    /// The question before a tab goes, such as "Remove the tab “{}” with its groups? The commands
    /// themselves stay."
    pub ask_tab: String,
    /// "Remove the group “{}”? The commands themselves stay."
    pub ask_group: String,
    /// Above the commands of a group that somebody made, "Commands in “{}”". It also names their list.
    pub commands: String,
    /// Such as "This group is still empty and does not show in the ribbon. Add a command."
    pub commands_none: String,
    /// Beside a command that is none of the program's, such as "not known to this version, stays kept".
    pub unknown: String,
    /// Beside one that has its menu in the same tab already, see [`Arranger::twice`], such as "not shown:
    /// its menu is on this tab already".
    pub twice: String,
    /// The label of the list of all that can be added, "Command".
    pub command: String,
    /// What can be typed there, such as "Type to find a command".
    pub find: String,
    /// "No command has these words."
    pub nothing: String,
    /// "Add"
    pub add: String,
    /// The heading of the second part, "Quick access bar", which also names its list.
    pub quick: String,
    /// "Show the quick access bar"
    pub quick_shown: String,
    /// "Place"
    pub place: String,
    /// "Above the ribbon"
    pub above: String,
    /// "Below the ribbon"
    pub below: String,
}

/// A command of the program that somebody can put into a group or into the quick access bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    name: String,
    label: String,
    reason: Option<String>,
}

impl Offer {
    /// The name is that of the [`Command`](super::Command), and the label is what people read.
    pub fn new(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            reason: None,
        }
    }

    /// It cannot be added now, and does not show where it stands already. The words say why at its edge
    /// there, such as "switched off at present, stays kept".
    #[must_use]
    pub fn off(mut self, words: impl Into<String>) -> Self {
        self.reason = Some(words.into());
        self
    }
}

impl std::fmt::Display for Offer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.label)
    }
}
