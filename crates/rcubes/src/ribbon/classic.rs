//! The band with its groups.

use iced_core::{Font, Point, Rectangle, Size, text::Renderer};

use super::band::{Band, Kept, Kind, PAD, Parts, rectangle};
use super::face::{self, Act, Maker, Place};
use super::fit::{DIVIDER, Form, GAP, GROUP_PAD, ROW_GAP, ROWS, Room, Shown, Slab, Slim};
use crate::Element;

/// Between the commands of a group and its name.
const ABOVE_CAPTION: f32 = 6.0;
/// Between two rows of commands.
const BETWEEN_ROWS: f32 = 4.0;
/// Left and right of the line between two groups.
const BESIDE_LINE: f32 = 4.0;

impl<'a, T, Message, R> Band<'a, T, Message, R>
where
    T: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// The band with its groups, `top` below the corner. Gives its height.
    pub(super) fn make_band(
        &mut self,
        maker: &Maker<'_>,
        parts: &mut Parts<'a, T, Message, R>,
        (kept, font): (&mut Kept, Font),
        (top, width): (f32, f32),
    ) -> f32 {
        let sizes = maker.sizes;
        let slims = self.measure(kept, &sizes, font, self.commands.iter());
        let slabs = self.measure_groups(kept, &sizes, font);
        let room = Room {
            commands: &slims,
            groups: &slabs,
        };
        let inner = width - 2.0 * PAD;
        let fits = room.fits(inner);
        // Where even the first group is too wide, its last columns go into the list, too.
        let own = room.first_alone(&fits, inner);
        let below = ABOVE_CAPTION + sizes.line;
        let inner = sizes.large() + below;
        let height = inner + 2.0 * PAD;
        self.ground = Some(rectangle(0.0, top, Size::new(width, height)));
        let top = top + PAD;
        let mut x = PAD;
        let mut seen = vec![false; slims.len()];
        let mut drawn = false;
        for (group, (slab, fit)) in slabs.iter().zip(&fits).enumerate() {
            let shown = room.arrange(slab, *fit);
            let wide = room.group_width(slab, *fit, &shown);
            let (shown, wide) = match &own {
                Some(own) if wide > 0.0 => (own.shown.clone(), own.width),
                _ => (shown, wide),
            };
            if wide <= 0.0 {
                continue;
            }
            if drawn {
                x += self.line(x, top, inner);
            }
            drawn = true;
            let place = rectangle(x, top, Size::new(wide, 0.0));
            let group = (group, slab, shown.as_slice());
            let set = (&mut *kept, seen.as_mut_slice());
            self.make_group(maker, parts, &room, group, place, set);
            x += wide;
        }
        let mut left = room.left_out(&fits);
        if let Some(own) = own {
            left.extend(own.out);
            left.sort_unstable();
        }
        self.out = left.iter().map(|(_, at)| *at).collect();
        // One that went first has its menu at the last button.
        let mut away = self.open.filter(|at| !seen[*at]);
        if left.is_empty() && std::mem::take(&mut self.ribbon.state.more) {
            self.gone.more = true;
        }
        if !left.is_empty() {
            x += self.line(x, top, inner);
            let more = self.make_more(maker, &room, &left, &mut away);
            parts.add(
                Kind::Command(false),
                "more",
                more,
                rectangle(x, top, face::MORE),
            );
        }
        let size = face::end(&self.look);
        let part = self.make_end(maker, away);
        self.is_cut = x > width - PAD;
        let x = (width - PAD - size.width).max(x);
        let y = top + inner - size.height;
        parts.add(Kind::Command(false), "end", part, rectangle(x, y, size));
        height
    }

    /// The last button of the band. Also the place of the menu or the panel of a command that shows
    /// nowhere.
    pub(super) fn make_end(
        &self,
        maker: &Maker<'_>,
        away: Option<usize>,
    ) -> Element<'a, Act<T, Message>, R> {
        let part = match &self.ribbon.end {
            Some(end) => maker.end(end, self.panel_of(end), self.is_open(end), away.is_some()),
            None => maker.folds(&self.ribbon.words.fold),
        };
        // Always, so that the button stays what it is.
        let away = away.map(|at| &self.commands[at]);
        maker.hung(part, away.map(|one| (one, self.panel_of(one))), true)
    }

    /// The line before a group. Gives what it takes.
    fn line(&mut self, x: f32, top: f32, height: f32) -> f32 {
        let line = rectangle(x + BESIDE_LINE, top, Size::new(1.0, height));
        self.lines.push(line);
        DIVIDER
    }

    fn make_group(
        &self,
        maker: &Maker<'_>,
        parts: &mut Parts<'a, T, Message, R>,
        room: &Room<'_>,
        (group, slab, shown): (usize, &Slab, &[Shown]),
        place: Rectangle,
        (kept, seen): (&mut Kept, &mut [bool]),
    ) {
        let sizes = maker.sizes;
        let below = ABOVE_CAPTION + sizes.line;
        let corner = face::corner(&self.look);
        let corner = slab.launcher.map_or(Size::ZERO, |_| corner);
        // First, so that it names what follows it.
        let label = &self.groups[group].0;
        let line = Size::new((place.width - corner.width).max(0.0), sizes.line);
        let y = place.y + sizes.large() + ABOVE_CAPTION;
        let caption = rectangle(place.x, y, line);
        parts.add(
            Kind::Caption(group),
            ("group", group),
            maker.caption(label, slab.caption + 2.0 * GROUP_PAD > place.width),
            caption,
        );
        let add = |seen: &mut [bool],
                   parts: &mut Parts<'a, T, Message, R>,
                   at: usize,
                   form: Form,
                   corner: Point,
                   width: f32,
                   rows: usize| {
            seen[at] = true;
            let command = &self.commands[at];
            let open = self.open == Some(at);
            let height = if form == Form::Large {
                sizes.large()
            } else {
                sizes.small
            };
            let part = maker.command(
                command,
                self.panel_of(command),
                Place {
                    form,
                    width,
                    // The hint stands clear of the name.
                    under: below + 2.0 + rows as f32 * sizes.small,
                    open,
                },
            );
            let place = Rectangle::new(corner, Size::new(width, height));
            let kind = Kind::Command(form == Form::Large);
            parts.add(kind, command.key(), part, place);
        };
        let widths: Vec<_> = shown.iter().map(|item| room.drawn_width(item)).collect();
        let all = widths.iter().sum::<f32>() + GAP * shown.len().saturating_sub(1) as f32;
        let mut x = place.x + (place.width - all) / 2.0;
        for (item, wide) in shown.iter().zip(widths) {
            match item {
                Shown::Large(at) => add(
                    seen,
                    parts,
                    *at,
                    Form::Large,
                    Point::new(x, place.y),
                    wide,
                    0,
                ),
                Shown::Gallery(all, rows) => {
                    let place = (Point::new(x, place.y), below + 2.0);
                    self.make_gallery(maker, parts, (*all, rows), place, (&mut *kept, &mut *seen));
                }
                Shown::Stack(all) => {
                    for (row, (at, form)) in all.iter().enumerate() {
                        let y = place.y + row as f32 * sizes.small;
                        let under = ROWS.saturating_sub(row + 1);
                        add(seen, parts, *at, *form, Point::new(x, y), wide, under);
                    }
                }
                Shown::Rows(rows) => {
                    for (row, line) in rows.iter().enumerate() {
                        let y = place.y + row as f32 * (sizes.small + BETWEEN_ROWS);
                        let under = ROWS.saturating_sub(row + 1);
                        let mut x = x;
                        for (at, form) in line {
                            let wide = room.commands[*at].width(*form);
                            add(seen, parts, *at, *form, Point::new(x, y), wide, under);
                            x += wide + ROW_GAP;
                        }
                    }
                }
            }
            x += wide + GAP;
        }
        if let Some(at) = slab.launcher {
            seen[at] = true;
            let command = &self.commands[at];
            let part = maker.launcher(command, self.panel_of(command), self.open == Some(at));
            let x = place.x + place.width - corner.width;
            let y = y + (sizes.line - corner.height) / 2.0;
            let place = rectangle(x, y, corner);
            parts.add(Kind::Command(false), command.key(), part, place);
        }
    }

    /// The button of the list with the list, which also shows for the menu of a command that is in it.
    pub(super) fn make_more(
        &mut self,
        maker: &Maker<'_>,
        room: &Room<'_>,
        left: &[(usize, usize)],
        away: &mut Option<usize>,
    ) -> Element<'a, Act<T, Message>, R> {
        let form = |at: usize| match self.commands[at].form {
            Form::Check => Form::Check,
            Form::Field(width) if self.commands[at].plain || self.commands[at].typing.is_some() => {
                Form::Field(width)
            }
            Form::Field(_) if !self.look.labels_only && !self.commands[at].value.is_empty() => {
                Form::Valued
            }
            _ => Form::Small,
        };
        let is_in = |at: &usize| left.iter().any(|(_, one)| one == at);
        // What opens stands at its place in the list.
        let here = away.take_if(|at| is_in(at)).map(|at| &self.commands[at]);
        // Only in the list there is a field to type in, unless the program leads the keys.
        let with_it = here.is_some_and(|one| self.ribbon.menus_in_list || one.needs_its_field());
        let mut more = self.ribbon.state.more;
        if more && here.is_none() && self.open.is_some() {
            // Of two things that are open, the one that somebody asked for.
            (more, self.gone.more) = (false, true);
        } else if !more && with_it {
            more = true;
            self.gone.listed.clone_from(&self.ribbon.state.menu);
        }
        let here = here.filter(|_| !more);
        let words = &self.ribbon.words.more;
        let button = maker.more_button(words, more, here.is_some());
        let button = maker.hung(button, here.map(|one| (one, self.panel_of(one))), true);
        let list = more.then(|| {
            let own: Vec<_> = left
                .iter()
                .map(|(_, at)| self.commands[*at].as_listed())
                .collect();
            let widths = left.iter().zip(&own).map(|((_, at), own)| {
                let slim = room.commands[*at];
                let slim = own.as_ref().map_or(slim, |own| Slim {
                    menu: own.has_arrow(),
                    words: slim.listed,
                    ..slim
                });
                slim.width(form(*at))
            });
            let width = widths.fold(0.0, f32::max);
            let entries = left.iter().zip(&own).map(|((group, at), own)| {
                let place = Place {
                    form: form(*at),
                    width,
                    under: 0.0,
                    open: self.open == Some(*at),
                };
                let command = own.as_ref().unwrap_or(&self.commands[*at]);
                (
                    *group,
                    maker.command(command, self.panel_of(command), place),
                )
            });
            (entries.collect(), width)
        });
        maker.more(words, button, list)
    }
}
