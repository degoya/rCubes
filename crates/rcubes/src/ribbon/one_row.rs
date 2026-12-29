//! The commands of a tab in one row.

use iced_core::{Font, Size, text::Renderer};
use iced_widget::Space;

use super::band::{Band, Kept, Kind, PAD, Parts, rectangle};
use super::command::Command;
use super::face::{self, Maker, Place};
use super::fit::{DIVIDER, GAP, MORE, Room, Shown, Simple};

/// The line between two groups.
const LINE: f32 = 22.0;

impl<'a, T, Message, R> Band<'a, T, Message, R>
where
    T: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// All commands as they stand in one row where there is room.
    pub(super) fn in_one_row(&self, room: &Room<'_>) -> Vec<Simple> {
        // One that can only be typed in would be nothing as an icon.
        let stays = |command: &Command<'_, Message>| {
            command.plain || command.typing.is_some() && command.opens.is_none()
        };
        room.in_one_row(&|at| stays(&self.commands[at]))
    }

    /// The row, `top` below the corner. Gives its height.
    pub(super) fn make_one_row(
        &mut self,
        maker: &Maker<'_>,
        parts: &mut Parts<'a, T, Message, R>,
        (kept, font): (&mut Kept, Font),
        (top, width): (f32, f32),
    ) -> f32 {
        let small = maker.sizes.small;
        let high = self.look.one_row.unwrap_or(small + 8.0).max(small);
        let slims = self.measure(kept, &maker.sizes, font, self.commands.iter());
        let slabs = self.measure_groups(kept, &maker.sizes, font);
        let room = Room {
            commands: &slims,
            groups: &slabs,
        };
        self.ground = Some(rectangle(0.0, top, Size::new(width, high)));
        let y = |height: f32| top + (high - height) / 2.0;
        let (shown, left) = room.row(self.in_one_row(&room), width - 2.0 * PAD);
        let mut x = PAD;
        let mut last = None;
        for Simple { group, at, form } in &shown {
            if last.is_some_and(|last| last != group) {
                x += self.short_line(x, y(LINE));
            }
            if last != Some(group) {
                // The name does not show, but who cannot see it hears what follows it.
                let place = rectangle(x, y(small), Size::new(0.0, small));
                let name = Space::new().width(0).height(small);
                parts.add(Kind::Caption(*group), ("group", group), name.into(), place);
            }
            last = Some(group);
            let command = &self.commands[*at];
            let place = Place {
                form: *form,
                width: slims[*at].width(*form),
                under: 0.0,
                open: self.open == Some(*at),
            };
            let part = maker.command(command, self.panel_of(command), place);
            let place = rectangle(x, y(small), Size::new(place.width, small));
            parts.add(Kind::Command(false), command.key(), part, place);
            // A box is only as wide as it needs.
            x += room.drawn_width(&Shown::Stack(vec![(*at, *form)])) + GAP;
        }
        let mut away = self.open.filter(|at| shown.iter().all(|one| one.at != *at));
        if left.is_empty() && std::mem::take(&mut self.ribbon.state.more) {
            self.gone.more = true;
        }
        if !left.is_empty() {
            x += self.short_line(x, y(LINE));
            let left: Vec<_> = left.iter().map(|one| (one.group, one.at)).collect();
            let more = self.make_more(maker, &room, &left, &mut away);
            let place = rectangle(x, y(face::MORE.height), face::MORE);
            parts.add(Kind::Command(false), "more", more, place);
            x += MORE;
        }
        self.out = left.iter().map(|one| one.at).collect();
        let mut end = face::end(&self.look);
        let part = self.make_end(maker, away);
        let right = width - PAD;
        if self.look.usual {
            // The plan takes it for a little too narrow. It may then go a little into the edge.
            x = x.max(right - end.width);
        } else {
            x = (x + GAP).max(right - end.width);
            end.width = end.width.min(right - x).max(0.0);
        }
        self.is_cut = x + end.width > width;
        let place = rectangle(x, y(end.height), end);
        parts.add(Kind::Command(false), "end", part, place);
        high
    }

    /// The line before a group. Gives what it takes.
    fn short_line(&mut self, x: f32, y: f32) -> f32 {
        let beside = (DIVIDER - 1.0) / 2.0;
        let line = rectangle(x + beside, y, Size::new(1.0, LINE));
        self.lines.push(line);
        DIVIDER + GAP
    }
}
