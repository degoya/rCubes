//! The row of the tabs with what stands beside them.

use iced_core::text::{LineHeight, Wrapping};
use iced_core::{Font, Length, Pixels, Size, text::Renderer};
use iced_widget::{Text, container};

use super::band::{Band, Kept, Kind, Parts, TAB_GAP, TAB_ROW, UNFOLD, rectangle};
use super::command::Command;
use super::face::after;
use super::face::{Act, Lit, Made, Maker, Place, Sizes, TARGET, act};
use super::fit::{Form, ROW_GAP, Slim};
use super::quick::SIDE;
use super::state::{Change, Display};
use crate::float::paint;
use crate::tabs::{self, Tabs};

/// Between the tabs and what stands beside them.
const APART: f32 = 12.0;
/// What the button that unfolds takes with its room. The tabs leave it free, whether it is there or not,
/// so that none changes when the ribbon folds.
const FREE: f32 = 28.0;
/// The narrowest that a tab is cut to, and the most that one takes where the others alone have no room.
const LEAST: f32 = 36.0;
const READABLE: f32 = 100.0;
/// The room at each side of a title that is cut.
const CUT_SIDE: f32 = 6.0;
/// Above and below, and left and right of the words of a command beside the tabs.
const AROUND: [f32; 2] = [4.0, 8.0];

/// The width at which tabs of these widths fit into `room` together. The narrow ones stay whole.
fn share(mut widths: Vec<f32>, room: f32) -> f32 {
    // A title cut to its first letter would bring nothing back.
    if room <= 0.0 && !widths.is_empty() {
        return READABLE;
    }
    widths.sort_by(f32::total_cmp);
    let mut left = room;
    let mut count = widths.len();
    for width in widths {
        let each = left / count as f32;
        if width > each {
            return each.max(LEAST);
        }
        left -= width;
        count -= 1;
    }
    f32::INFINITY
}

/// The titles in the row, so wide, first that of the command before the tabs. Where the font of the chosen
/// tab is another one, each has a little room for it.
struct Titles(Vec<f32>);

impl Titles {
    /// How wide a tab is with this room at each side.
    fn tab(title: f32, side: f32) -> f32 {
        title + 2.0 * side + 2.0
    }

    fn all(&self, side: f32) -> f32 {
        self.0.iter().map(|title| Self::tab(*title, side)).sum()
    }
}

impl<'a, T, Message, R> Band<'a, T, Message, R>
where
    T: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    pub(super) fn has_row(&self) -> bool {
        let ribbon = &self.ribbon;
        let quick = ribbon.quick.iter().any(|quick| quick.at.is_none());
        !ribbon.tabs.is_empty() || ribbon.first.is_some() || !ribbon.beside.is_empty() || quick
    }

    /// How wide the row of the tabs and the bars are where nothing gives way.
    pub(super) fn whole_width(&self, kept: &mut Kept, sizes: Sizes, font: Font) -> f32 {
        let maker = Maker {
            look: &self.look,
            sizes,
            quiet: true,
            led_list: false,
            alt: ("", ""),
        };
        let mut row = 0.0;
        let mut widest: f32 = 0.0;
        for quick in &self.ribbon.quick {
            let slims = self.measure(kept, &sizes, font, quick.commands.iter());
            let all = quick.commands.iter().zip(slims);
            let widths = all.map(|(command, slim)| {
                let (size, spacing) = self.size_in_line(quick, (command, &slim), &sizes);
                size.width + spacing
            });
            let bar: f32 = widths.sum();
            if quick.at.is_none() {
                row += bar + self.look.tabs.spacing;
            } else {
                widest = widest.max(bar + 2.0 * SIDE);
            }
        }
        let titles = self.titles(kept, &maker, font);
        row += titles.all(self.look.tabs.padding.left);
        row += titles.0.len() as f32 * self.look.tabs.spacing;
        let slims = self.measure(kept, &sizes, font, self.ribbon.beside.iter());
        for one in self.ribbon.beside.iter().zip(&slims) {
            row += self.size_beside(&maker, font, one, true).width + ROW_GAP;
        }
        if self.has_row() {
            // Rounded up, and with the button that unfolds.
            row = (row + 2.0 * APART + FREE).ceil();
        }
        widest.max(row)
    }

    /// The row, `top` below the corner. The places of the tabs are found when they are laid out, between
    /// what stands before and behind them.
    pub(super) fn make_top(
        &mut self,
        maker: &Maker<'_>,
        parts: &mut Parts<'a, T, Message, R>,
        (kept, font): (&mut Kept, Font),
        (top, width): (f32, f32),
    ) {
        let mut before = 0.0;
        for (number, quick) in self.ribbon.quick.iter().enumerate() {
            if quick.at.is_none() {
                let edges = (before, width);
                let line = (top, TAB_ROW);
                before = self.make_line_of(maker, parts, (&mut *kept, font), number, line, edges);
            }
        }
        let state = &self.ribbon.state;
        let words = &self.ribbon.words;
        let back = if state.is_folded() {
            Some((&words.unfold, false, Change::Display(Display::All)))
        } else {
            let hides = (&words.hide, true, Change::Peek(false));
            state.is_peeking().then_some(hides)
        };

        // What stands behind the tabs, with its words and without.
        let slims = self.measure(kept, &maker.sizes, font, self.ribbon.beside.iter());
        let beside = self.ribbon.beside.iter().zip(&slims);
        let beside: Vec<_> = beside
            .map(|(command, slim)| {
                let size = |worded| self.size_beside(maker, font, (command, slim), worded);
                (size(true), size(false))
            })
            .collect();
        let gap = if self.look.behind.is_some() {
            0.0
        } else {
            ROW_GAP
        };
        let (rooms, words_until) = &self.look.closer;
        let apart = match beside.is_empty() && rooms.is_empty() {
            true => TAB_GAP,
            false => APART,
        };
        // What it all takes while so many of them have their words, which count like the titles.
        let more = self.words_beside(maker).0 / maker.sizes.words.0;
        let counted: Vec<_> = self
            .ribbon
            .beside
            .iter()
            .zip(&beside)
            .map(|(command, (whole, sign))| {
                if self.look.behind.is_none() || command.form == Form::Icon {
                    return (whole.width, sign.width);
                }
                let words = Self::width_of(kept, &maker.sizes, font, &command.label);
                (words * more + 2.0 * AROUND[1], sign.width)
            })
            .collect();
        let behind = |worded: usize| {
            let sizes = counted.iter().enumerate();
            let sizes = sizes.map(|(at, (whole, sign))| if at < worded { whole } else { sign });
            let own: f32 = sizes.map(|width| width + gap).sum();
            if beside.is_empty() {
                0.0
            } else {
                own - gap + APART
            }
        };
        let unfold = if back.is_some() { UNFOLD.width } else { 0.0 };
        let room = |worded| width - before - behind(worded) - unfold - apart;
        let titles = self.titles(kept, maker, font);
        let own_side = self.look.tabs.padding.left;
        let until = if rooms.is_empty() {
            own_side
        } else {
            *words_until
        };
        let needs = titles.all(until);
        let worded = (1..=beside.len())
            .rev()
            .find(|worded| needs <= room(*worded));
        let worded = worded.unwrap_or(0);
        let side = rooms.iter().find(|side| titles.all(**side) <= room(worded));
        let side = side.or(rooms.last()).map(|side| {
            // The shortest title has to stay wide enough for a finger, too.
            let short = titles.0.iter().copied().fold(TARGET, f32::min);
            let least = if self.look.usual {
                (TARGET + 1.0 - short) / 2.0
            } else {
                0.0
            };
            side.max(least)
        });

        let mut look = self.look.clone();
        if let Some(side) = side {
            (look.tabs.padding.left, look.tabs.padding.right) = (side, side);
        }
        let row = rectangle(0.0, top, Size::new(width, TAB_ROW));
        if let Some(first) = &self.ribbon.first {
            let maker = Maker {
                look: &look,
                sizes: maker.sizes,
                quiet: maker.quiet,
                led_list: maker.led_list,
                alt: maker.alt,
            };
            let part = maker.first(first, self.panel_of(first), self.is_open(first));
            // It takes as much as a tab with the mark that it never has.
            let part = match look.tabs.mark_words {
                Some((_, more)) if look.cuts_tabs => {
                    let size = look.tabs.text.unwrap_or(maker.sizes.body);
                    let words = paint::width::<R>(&first.label, (size, font, look.shaping));
                    let mark = Self::width_of(kept, &maker.sizes, font, &first.label) + more;
                    let sides = look.tabs.padding.left + look.tabs.padding.right;
                    let over = (mark - words - sides).max(0.0);
                    container(part).padding([0.0, over / 2.0]).into()
                }
                _ => part,
            };
            parts.add(Kind::Top, first.key(), part, row);
        }
        let side = look.tabs.padding.left;
        let most = self.widest(&titles, side, width - before - behind(worded) - FREE);
        let first = usize::from(self.ribbon.first.is_some());
        let all = self.ribbon.tabs.iter().zip(&titles.0[first..]);
        let all = all.map(|(tab, title)| {
            let one = tabs::Tab::new(tab.key.clone(), tab.title.clone());
            let is_led = !words.alt.is_empty() && !tab.letters.is_empty();
            let one = one.letters(is_led.then(|| after(&words.alt, &tab.letters)));
            if tab.shrinks && Titles::tab(*title, side) > most {
                one.cut_to(most, CUT_SIDE)
            } else {
                one
            }
        });
        let chosen = self.ribbon.state.tab.clone();
        let choose = |tab| Act::Change(Change::Tab(tab));
        let tabs = Tabs::new(words.tabs.clone(), all.collect(), chosen, choose);
        let tabs = if self.look.cuts_tabs {
            tabs.ends()
        } else {
            tabs.more(words.all_tabs.clone())
        };
        // A hint in the row is like those of the commands.
        let look = look.tabs.tip(self.look.tip.clone());
        parts.add(Kind::Top, "tabs", tabs.look(look).into(), row);

        let y = |height: f32| top + (TAB_ROW - height) / 2.0;
        let mut to = width;
        let all = self
            .ribbon
            .beside
            .iter()
            .zip(&slims)
            .zip(&beside)
            .enumerate();
        for (at, ((command, slim), (whole, sign))) in all.rev() {
            let has_words = at < worded;
            let size = if has_words { *whole } else { *sign };
            to -= size.width;
            let part = self.make_beside(maker, (command, slim), has_words, size);
            let place = rectangle(to, y(size.height), size);
            parts.add(Kind::InBar(1), command.key(), part, place);
            to -= gap;
        }
        if !beside.is_empty() {
            to -= APART - gap;
        }
        if let Some((words, less, change)) = back {
            let part = maker.fold(words, less, UNFOLD, change);
            to = (to - UNFOLD.width).max(0.0);
            parts.add(
                Kind::Placed,
                "unfold",
                part,
                rectangle(to, y(UNFOLD.height), UNFOLD),
            );
            to -= apart;
        }
        let from = if before > 0.0 {
            before + self.look.tabs.spacing
        } else {
            0.0
        };
        self.row = (from, to);
    }

    /// How wide the titles in the row are in their size, first that of the command before the tabs.
    fn titles(&self, kept: &mut Kept, maker: &Maker<'_>, font: Font) -> Titles {
        let look = &self.look.tabs;
        let size = look.text.unwrap_or(maker.sizes.body);
        let first = self.ribbon.first.iter().map(|first| &first.label);
        let tabs = self.ribbon.tabs.iter().map(|tab| &tab.title);
        let more = if look.chosen.is_some() { 1.04 } else { 1.0 };
        let titles = first.chain(tabs).map(|title| {
            let words = Self::width_of(kept, &maker.sizes, font, title);
            (words * size.0 / maker.sizes.words.0 * more).min(look.widest)
        });
        Titles(titles.collect())
    }

    /// The most that a tab takes whose title may be cut, in a row so wide.
    fn widest(&self, titles: &Titles, side: f32, width: f32) -> f32 {
        let (mut own, mut room) = (Vec::new(), width);
        let first = usize::from(self.ribbon.first.is_some());
        for (at, title) in titles.0.iter().enumerate() {
            room -= self.look.tabs.spacing;
            let wide = Titles::tab(*title, side);
            let tab = at.checked_sub(first).map(|at| &self.ribbon.tabs[at]);
            if tab.is_some_and(|tab| tab.shrinks) {
                own.push(wide);
            } else {
                room -= wide;
            }
        }
        share(own, room)
    }

    /// The size of the words of the commands beside the tabs, where the look has them without an icon.
    fn words_beside(&self, maker: &Maker<'_>) -> Pixels {
        self.look.tabs.text.unwrap_or(maker.sizes.body)
    }

    fn size_beside(
        &self,
        maker: &Maker<'_>,
        font: Font,
        (command, slim): (&Command<'a, Message>, &Slim),
        worded: bool,
    ) -> Size {
        let is_alone = command.form == Form::Icon || !worded;
        match self.look.behind {
            Some(sign) if is_alone => sign,
            Some(_) => {
                let size = self.words_beside(maker);
                let words = paint::width::<R>(&command.label, (size, font, self.look.shaping));
                let [above, beside] = AROUND;
                let high = LineHeight::default().to_absolute(size).0;
                Size::new(words + 2.0 * beside, high + 2.0 * above)
            }
            None => {
                let form = if is_alone { Form::Icon } else { Form::Small };
                Size::new(slim.width(form), maker.sizes.small)
            }
        }
    }

    fn make_beside(
        &self,
        maker: &Maker<'_>,
        (command, slim): (&Command<'a, Message>, &Slim),
        worded: bool,
        size: Size,
    ) -> Made<'a, T, Message, R> {
        let (panel, open) = (self.panel_of(command), self.is_open(command));
        let is_alone = command.form == Form::Icon || !worded;
        if self.look.behind.is_none() {
            let form = if is_alone { Form::Icon } else { Form::Small };
            let place = Place {
                form,
                width: slim.width(form),
                under: 0.0,
                open,
            };
            return maker.command(command, panel, place);
        }
        if is_alone {
            return maker.command_sign(command, panel, ((command.icon, 16.0), size), open);
        }
        let words = Text::new(command.label.clone())
            .size(self.words_beside(maker))
            .shaping(self.look.shaping)
            .wrapping(Wrapping::None);
        let shrinks = Size::new(Length::Shrink, Length::Shrink);
        let face = maker.pressed(words, shrinks, AROUND, Lit::of(command, open), act(command));
        let face = maker.stop(face, command, open);
        let face = maker.hint(face, &command.words(Form::Small), 0.0);
        maker.hung(face, Some((command, panel)), open)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_fits_stays_whole_and_the_long_titles_give_first() {
        assert_eq!(share(Vec::new(), -50.0), f32::INFINITY);
        assert_eq!(share(vec![80.0, 60.0], 140.0), f32::INFINITY);
        // 40 stays whole; the two long ones share the 160 that are left.
        assert_eq!(share(vec![200.0, 40.0, 120.0], 200.0), 80.0);
        assert_eq!(share(vec![200.0, 40.0, 120.0], 10.0), LEAST);
        // Where the others alone have no room, a short title is not cut for nothing.
        assert_eq!(share(vec![66.0], -40.0), READABLE);
    }
}
