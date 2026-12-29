//! What stands in the panel of a command.

use iced_core::{Font, text::Renderer};

use super::Content;
use super::band::Band;
use super::command::{Command, Opens};
use super::face::{Act, Made};

/// The content of the panel of this command that the program gave, if it has one.
pub(super) fn find<'c, 'a, Message, R>(
    panels: &'c [(super::Name, Content<'a, Message, R>)],
    command: &Command<'_, Message>,
) -> Option<&'c Content<'a, Message, R>> {
    let Some(Opens::Panel(_)) = command.opens else {
        return None;
    };
    let mut panels = panels.iter();
    let found = panels.find(|(name, _)| *name == command.name);
    found.map(|(_, content)| content)
}

impl<'a, T, Message, R> Band<'a, T, Message, R>
where
    T: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// What stands in the panel of a command, while that is open.
    pub(super) fn panel_of(
        &self,
        command: &Command<'a, Message>,
    ) -> Option<Made<'a, T, Message, R>> {
        if !self.is_open(command) {
            return None;
        }
        let content = find(&self.ribbon.panels, command)?;
        Some(content().map(Act::Keep))
    }
}
