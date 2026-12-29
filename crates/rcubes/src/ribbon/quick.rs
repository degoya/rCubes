//! The quick access bars of a ribbon, and the commands in the row of the tabs.

use iced_core::{Font, Size, text::Renderer};

use super::band::{Band, Kept, Kind, Parts, rectangle};
use super::command::Command;
use super::face::{Maker, Place, Sizes};
use super::fit::{Form, ROW_GAP, Slim};

/// Left and right of what stands in a bar.
pub(super) const SIDE: f32 = 4.0;
/// The number of the first one among all bars that the arrows go through. Below it are the band and what
/// stands beside the tabs.
const FIRST: usize = 2;

/// Where it stands, else in the row of the tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Above,
    Below,
}

/// A bar with commands that are always in sight, for [`Ribbon::quick`](super::Ribbon::quick).
///
/// Each looks as a small one in the band: [`Command::alone`] shows only its icon, which is what most of them
/// should. The bar stays when the ribbon is folded. What has no room is cut off, and only its letters lead
/// there. The [letters](Command::letters) of its commands show together with those of the tabs and act at
/// once, so each has one letter, such as a digit from 1 to 9. Longer ones do not show and lead nowhere.
pub struct Quick<'a, Message> {
    pub(super) label: String,
    pub(super) at: Option<Side>,
    pub(super) commands: Vec<Command<'a, Message>>,
}

impl<'a, Message> Quick<'a, Message> {
    fn new(
        label: impl Into<String>,
        at: Option<Side>,
        commands: impl IntoIterator<Item = Command<'a, Message>>,
    ) -> Self {
        Self {
            label: label.into(),
            at,
            commands: { commands.into_iter() }
                .map(Command::with_one_letter)
                .collect(),
        }
    }

    /// Above the row of the tabs. The label names the bar for whoever cannot see it, such as "Quick
    /// access".
    pub fn above(
        label: impl Into<String>,
        commands: impl IntoIterator<Item = Command<'a, Message>>,
    ) -> Self {
        Self::new(label, Some(Side::Above), commands)
    }

    /// Below the band.
    pub fn below(
        label: impl Into<String>,
        commands: impl IntoIterator<Item = Command<'a, Message>>,
    ) -> Self {
        Self::new(label, Some(Side::Below), commands)
    }

    /// In the row of the tabs, before all of them.
    pub fn in_row(
        label: impl Into<String>,
        commands: impl IntoIterator<Item = Command<'a, Message>>,
    ) -> Self {
        Self::new(label, None, commands)
    }
}

/// The bar with this number among all that the arrows go through.
pub(super) fn with_number<'q, 'a, Message>(
    all: &'q [Quick<'a, Message>],
    number: usize,
) -> Option<&'q Quick<'a, Message>> {
    all.get(number.checked_sub(FIRST)?)
}

impl<'a, T, Message, R> Band<'a, T, Message, R>
where
    T: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// The bars on this side, `top` below the corner. Gives their height.
    pub(super) fn make_quick(
        &self,
        maker: &Maker<'_>,
        parts: &mut Parts<'a, T, Message, R>,
        (kept, font): (&mut Kept, Font),
        side: Side,
        (top, width): (f32, f32),
    ) -> f32 {
        let mut y = top;
        for (number, quick) in self.ribbon.quick.iter().enumerate() {
            if quick.at == Some(side) {
                let high = self.look.quick;
                let line = (y, high);
                self.make_line_of(
                    maker,
                    parts,
                    (kept, font),
                    number,
                    line,
                    (SIDE, width - SIDE),
                );
                y += high;
            }
        }
        y - top
    }

    /// The size that the look has for a command between the tabs.
    fn own_size(&self, quick: &Quick<'a, Message>, command: &Command<'a, Message>) -> Option<Size> {
        let own = self.look.before.filter(|_| quick.at.is_none());
        let own = own.filter(|_| command.form == Form::Icon && command.opens.is_none());
        own.map(|(size, _)| size)
    }

    /// The size of a command in its bar where there is room, and what is free behind it.
    pub(super) fn size_in_line(
        &self,
        quick: &Quick<'a, Message>,
        (command, slim): (&Command<'a, Message>, &Slim),
        sizes: &Sizes,
    ) -> (Size, f32) {
        let own = self.own_size(quick, command);
        let size = own.unwrap_or_else(|| Size::new(slim.width(command.form), sizes.small));
        let own = self.look.before.filter(|_| quick.at.is_none());
        (size, own.map_or(ROW_GAP, |(_, spacing)| spacing))
    }

    /// One bar in a line that begins at this height and is so high, between these two edges. Gives where its
    /// last command ends.
    pub(super) fn make_line_of(
        &self,
        maker: &Maker<'_>,
        parts: &mut Parts<'a, T, Message, R>,
        (kept, font): (&mut Kept, Font),
        number: usize,
        (y, high): (f32, f32),
        (from, to): (f32, f32),
    ) -> f32 {
        let quick = &self.ribbon.quick[number];
        let slims = self.measure(kept, &maker.sizes, font, quick.commands.iter());
        let mut x = from;
        let mut end = from;
        for (command, slim) in quick.commands.iter().zip(slims) {
            let form = command.form;
            let open = self.is_open(command);
            let own = self.own_size(quick, command);
            let (whole, spacing) = self.size_in_line(quick, (command, &slim), &maker.sizes);
            let room = (to - x).max(0.0);
            // One without room still has a place for what opens at it. A look of a program cuts it off where
            // the bar ends, else it is not there.
            let is_whole = whole.width <= room;
            let shows = is_whole || open || !self.look.usual && room > 0.0;
            if shows {
                let size = Size::new(whole.width.min(room), whole.height);
                let panel = self.panel_of(command);
                let part = match own {
                    Some(size) => {
                        maker.command_sign(command, panel, ((command.icon, 16.0), size), open)
                    }
                    None => {
                        let place = Place {
                            form,
                            width: whole.width,
                            under: 0.0,
                            open,
                        };
                        maker.command(command, panel, place)
                    }
                };
                let place = rectangle(x.min(to), y + (high - size.height) / 2.0, size);
                parts.add(Kind::InBar(FIRST + number), command.key(), part, place);
                end = x + size.width;
            }
            x += whole.width + spacing;
        }
        end
    }
}
