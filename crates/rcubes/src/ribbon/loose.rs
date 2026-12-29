//! One command of a ribbon outside of a ribbon.

use iced_core::{Font, Size, text::Renderer};

use super::band::{Band, Kept, Kind, Parts, rectangle};
use super::command::Command;
use super::face::{Maker, Place};
use super::quick::Quick;
use super::state::{Event, State};
use super::{Ribbon, Words};
use crate::Element;
use crate::look;

/// A command that stands alone and looks and acts as in a ribbon, such as in a row of buttons above a
/// field. It is small, or what [`Command::alone`], [`Command::check`] and [`Command::field`] make of it.
///
/// It has no letters after Alt. Several share one [`State`], and only what the command with the name opens
/// is open. The state of a ribbon is another one.
pub struct Loose<'a, Message, R = iced_widget::Renderer> {
    ribbon: Ribbon<'a, (), Message, R>,
}

impl<'a, Message, R> Loose<'a, Message, R> {
    /// `on_event` brings what [`State::update`] wants to hear.
    pub fn new(
        command: Command<'a, Message>,
        state: &State<()>,
        on_event: impl Fn(Event<()>) -> Message + 'a,
    ) -> Self {
        let label = command.label.clone();
        let words = Words::new(label.clone());
        let mut ribbon = Ribbon::new(words, state, Vec::new(), Vec::new(), on_event);
        ribbon = ribbon.quick(Quick::above(label, [command.letters("")]));
        ribbon.loose = true;
        Self { ribbon }
    }

    /// What stands in its [panel](Command::panel), asked only while it is open.
    #[must_use]
    pub fn panel(mut self, content: impl Fn() -> Element<'a, Message, R> + 'a) -> Self {
        let name = self.ribbon.quick[0].commands[0].name.clone();
        self.ribbon = self.ribbon.panel(name, content);
        self
    }

    /// Whether something of the program lies above it, such as a dialog. Then no hint shows.
    #[must_use]
    pub fn covered(mut self, covered: bool) -> Self {
        self.ribbon.covered = covered;
        self
    }

    /// Draws it as the program draws its ribbons.
    #[must_use]
    pub fn look(mut self, look: look::Ribbon) -> Self {
        self.ribbon.look = Some(look);
        self
    }
}

impl<'a, T, Message, R> Band<'a, T, Message, R>
where
    T: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// The only command. Gives its size.
    pub(super) fn make_loose(
        &self,
        maker: &Maker<'_>,
        parts: &mut Parts<'a, T, Message, R>,
        (kept, font): (&mut Kept, Font),
    ) -> Size {
        let mut commands = self.ribbon.quick.iter().flat_map(|quick| &quick.commands);
        let Some(command) = commands.next() else {
            return Size::ZERO;
        };
        let slims = self.measure(kept, &maker.sizes, font, std::iter::once(command));
        let place = Place {
            form: command.form,
            width: slims[0].width(command.form),
            under: 0.0,
            open: self.is_open(command),
        };
        let size = Size::new(place.width, maker.sizes.small);
        let part = maker.command(command, self.panel_of(command), place);
        parts.add(Kind::Loose, command.key(), part, rectangle(0.0, 0.0, size));
        size
    }
}

impl<'a, Message, R> From<Loose<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(loose: Loose<'a, Message, R>) -> Self {
        loose.ribbon.into()
    }
}
