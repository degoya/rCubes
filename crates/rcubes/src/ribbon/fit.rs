//! What a ribbon gives up when it gets narrower.
//!
//! It goes in stages, each only while the room is still too small: what goes [first](Gives::First)
//! goes, the quiet commands lose their words from the left, whole groups get small from the right
//! where that saves room, what goes [late](Gives::Late) moves into the list, and at last whole groups
//! do, from the right. The first group always stays.
//!
//! In one row the commands stand in their order as small ones. What goes first is there only with room for
//! all; then what goes late goes into the list one by one, from the right, and at last the end of the row.
//!
//! Only numbers go in and out, the widths of the words are measured before. The view draws with the
//! same ones, so the plan and the picture agree.

/// So many small commands are as high as a large one.
pub(super) const ROWS: usize = 3;

/// Between two items of a group.
pub(super) const GAP: f32 = 4.0;
/// Between two commands of a row.
pub(super) const ROW_GAP: f32 = GAP / 2.0;
/// Inside of a group, at each side.
pub(super) const GROUP_PAD: f32 = 6.0;
/// The line between two groups with its room.
pub(super) const DIVIDER: f32 = 9.0;
/// A list in the band with its buttons as the plan takes it, and as it is drawn.
const GALLERY: f32 = 196.0;
pub(super) const GALLERY_DRAWN: f32 = GALLERY - 2.0;
/// The button of the list.
pub(super) const MORE: f32 = 36.0;
/// What is kept free at the end of the band, for its last button.
pub(super) const END: f32 = 32.0;
/// What the two buttons themselves take.
pub(super) const MORE_DRAWN: f32 = MORE - 4.0;
const END_DRAWN: f32 = END - 8.0;
/// The icon of a small command, the gap to its words and its padding.
const SMALL_CHROME: f32 = 16.0 + 6.0 + 16.0;
/// Left and right of the words of a large command, in all.
const LARGE_CHROME: f32 = 14.0;
/// The narrowest a large command gets.
const LARGE_LEAST: f32 = 52.0;
/// The same with a box, which is only as wide as it needs. The plan takes it for as wide as the others.
const CHECK_CHROME: f32 = 16.0 + 8.0 + 12.0;
/// The arrow of a command with a menu.
const ARROW: f32 = 14.0;
/// An icon alone, and what the arrow adds to it.
const ICON: (f32, f32) = (28.0, 12.0);

/// Between the words and the value of a field in the list.
const VALUE_GAP: f32 = 16.0;

/// When a command gives way in a ribbon that is too narrow for all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Gives {
    /// With its whole group.
    #[default]
    WithGroup,
    /// Before anything else, and it is not in the list either: another tab has it, too.
    First,
    /// Into the list, before a whole group goes there.
    Late,
}

/// How a command is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Form {
    /// A large icon above words in at most two lines.
    Large,
    /// A small icon before the words.
    Small,
    /// The small icon alone.
    Icon,
    /// A box before the words.
    Check,
    /// A field of this width with its value.
    Field(f32),
    /// In the list: a small one with the value of its field behind the words.
    Valued,
}

/// What counts of a command.
#[derive(Debug, Clone, Copy)]
pub(super) struct Slim {
    /// How it is drawn where there is room.
    pub form: Form,
    pub gives: Gives,
    /// It has an arrow.
    pub menu: bool,
    /// Of a command with two parts: what its arrow takes more than others.
    pub split: Option<f32>,
    /// The width of the words that it has only in the list.
    pub listed: f32,
    /// The width of its words in one line.
    pub words: f32,
    /// The width of each of its two lines.
    pub lines: [f32; 2],
    /// The width of the words beside a box as they are drawn, not in whole dots.
    pub beside_box: f32,
    /// The width of the value of a field.
    pub value: f32,
}

impl Slim {
    /// A row of a list in the band. The list has its own width.
    pub const ROW: Self = Self {
        form: Form::Small,
        gives: Gives::WithGroup,
        menu: false,
        split: None,
        listed: 0.0,
        words: 0.0,
        lines: [0.0; 2],
        beside_box: 0.0,
        value: 0.0,
    };

    /// How wide it is.
    pub fn width(&self, form: Form) -> f32 {
        let arrow = if self.menu { ARROW } else { 0.0 };
        let split = self.split.unwrap_or(0.0);
        match form {
            // The one with two parts has its arrow below the words, so they have only one line.
            Form::Large if self.split.is_some() => (self.words + LARGE_CHROME).max(LARGE_LEAST),
            Form::Large => {
                let [first, second] = self.lines;
                (first.max(second + arrow) + LARGE_CHROME).max(LARGE_LEAST)
            }
            Form::Small | Form::Check => SMALL_CHROME + self.words + arrow + split,
            Form::Valued => SMALL_CHROME + self.words + arrow + VALUE_GAP + self.value,
            Form::Icon => ICON.0 + if self.menu { ICON.1 } else { 0.0 } + split,
            Form::Field(width) => width,
        }
    }
}

/// What stands beside each other in a group. The numbers are those of the commands.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Item {
    One(usize),
    Stack(Vec<usize>),
    /// A stack whose words are the first to go.
    Quiet(Vec<usize>),
    Rows(Vec<Vec<usize>>),
    /// A list, and the command that opens all of it.
    Gallery {
        all: usize,
        rows: Vec<usize>,
    },
}

impl Item {
    /// The same when `by` commands stand before those of the group.
    pub fn moved(&self, by: usize) -> Self {
        let all = |all: &Vec<usize>| all.iter().map(|at| at + by).collect::<Vec<_>>();
        match self {
            Self::One(at) => Self::One(at + by),
            Self::Stack(one) => Self::Stack(all(one)),
            Self::Quiet(one) => Self::Quiet(all(one)),
            Self::Rows(rows) => Self::Rows(rows.iter().map(all).collect()),
            Self::Gallery { all: at, rows } => Self::Gallery {
                all: at + by,
                rows: all(rows),
            },
        }
    }
}

/// What counts of a group.
#[derive(Debug, Clone, Default)]
pub(super) struct Slab {
    pub items: Vec<Item>,
    pub launcher: Option<usize>,
    /// The width of its name with the launcher beside it.
    pub caption: f32,
}

impl Slab {
    /// All its commands, the launcher last.
    pub fn commands(&self) -> impl Iterator<Item = usize> {
        let items = self.items.iter().flat_map(|item| match item {
            Item::One(at) => vec![*at],
            Item::Stack(all) | Item::Quiet(all) => all.clone(),
            Item::Rows(rows) => rows.concat(),
            // The rows are in what it opens.
            Item::Gallery { all, .. } => vec![*all],
        });
        items.chain(self.launcher)
    }

    fn is_empty(&self) -> bool {
        self.commands().next().is_none()
    }
}

/// How much a group has given up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Fit {
    Full,
    /// Without the commands that go first.
    Spare,
    /// The quiet commands without their words.
    Bare,
    /// The large commands small.
    Small,
    /// Small, and what goes late is in the list.
    Lean,
    /// All of it is in the list.
    Hidden,
}

/// One item of a group as it is drawn.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Shown {
    Large(usize),
    /// Below each other, all as wide as the widest.
    Stack(Vec<(usize, Form)>),
    /// Rows below each other, each command as wide as it is.
    Rows(Vec<Vec<(usize, Form)>>),
    /// A list with these rows, and the command that opens all of it.
    Gallery(usize, Vec<usize>),
}

/// A command of the band in one row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Simple {
    pub group: usize,
    pub at: usize,
    pub form: Form,
}

/// The words of a large command in two lines, broken at the space or behind the slash that is
/// nearest to the middle. Short ones stay in one, then the second line is empty.
pub(super) fn two_lines(words: &str) -> (&str, &str) {
    if words.chars().count() <= 9 {
        return (words, "");
    }
    let middle = words.len() / 2;
    let breaks = words
        .char_indices()
        .filter(|(_, char)| matches!(char, ' ' | '/'));
    match breaks.min_by_key(|(at, _)| at.abs_diff(middle)) {
        Some((at, char)) => {
            let (first, second) = words.split_at(at + usize::from(char == '/'));
            (first, second.trim_start())
        }
        None => (words, ""),
    }
}

/// The first group where it alone is too wide.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Alone {
    /// The columns that stay.
    pub shown: Vec<Shown>,
    /// The commands of the others, which go into the list, each with the number of the group.
    pub out: Vec<(usize, usize)>,
    pub width: f32,
}

/// All commands and groups of a tab.
#[derive(Debug, Clone, Copy)]
pub(super) struct Room<'a> {
    pub commands: &'a [Slim],
    pub groups: &'a [Slab],
}

impl Room<'_> {
    /// The items of a group at a stage.
    pub fn arrange(&self, group: &Slab, fit: Fit) -> Vec<Shown> {
        fn flush(run: &mut Vec<(usize, Form)>, shown: &mut Vec<Shown>) {
            shown.extend(run.chunks(ROWS).map(|three| Shown::Stack(three.to_vec())));
            run.clear();
        }
        let stays = |at: &usize| match self.commands[*at].gives {
            Gives::WithGroup => true,
            Gives::First => fit == Fit::Full,
            Gives::Late => fit < Fit::Lean,
        };
        let own = |at: usize| (at, self.commands[at].form);
        let mut shown = Vec::new();
        let mut run = Vec::new();
        for item in &group.items {
            match item {
                Item::One(at) | Item::Gallery { all: at, .. } if !stays(at) => {}
                Item::One(at) if fit <= Fit::Bare => shown.push(Shown::Large(*at)),
                Item::One(at) => run.push((*at, Form::Small)),
                Item::Gallery { all, rows } if fit <= Fit::Bare => {
                    shown.push(Shown::Gallery(*all, rows.clone()));
                }
                Item::Gallery { all, .. } => {
                    flush(&mut run, &mut shown);
                    shown.push(Shown::Large(*all));
                }
                Item::Stack(all) | Item::Quiet(all) => {
                    let bare = matches!(item, Item::Quiet(_)) && fit >= Fit::Bare;
                    let one = |at: usize| if bare { (at, Form::Icon) } else { own(at) };
                    let all: Vec<_> = all.iter().copied().filter(stays).map(one).collect();
                    if !all.is_empty() {
                        flush(&mut run, &mut shown);
                        shown.push(Shown::Stack(all));
                    }
                }
                Item::Rows(rows) => {
                    let row = |row: &Vec<usize>| {
                        let row = row.iter().copied().filter(stays);
                        row.map(own).collect()
                    };
                    let rows: Vec<Vec<_>> = rows.iter().map(row).collect();
                    if !rows.iter().all(Vec::is_empty) {
                        flush(&mut run, &mut shown);
                        shown.push(Shown::Rows(rows));
                    }
                }
            }
        }
        flush(&mut run, &mut shown);
        shown
    }

    pub fn shown_width(&self, shown: &Shown) -> f32 {
        let width = |(at, form): &(usize, Form)| self.commands[*at].width(*form);
        match shown {
            Shown::Large(at) => self.commands[*at].width(Form::Large),
            Shown::Stack(all) => all.iter().map(width).fold(0.0, f32::max),
            Shown::Gallery(..) => GALLERY,
            Shown::Rows(rows) => {
                let row = |row: &Vec<(usize, Form)>| {
                    let gaps = ROW_GAP * row.len().saturating_sub(1) as f32;
                    row.iter().map(width).sum::<f32>() + gaps
                };
                rows.iter().map(row).fold(0.0, f32::max)
            }
        }
    }

    /// The same as it is drawn: commands with a box alone are narrower than the plan.
    pub fn drawn_width(&self, shown: &Shown) -> f32 {
        let is_check = |(_, form): &(usize, Form)| *form == Form::Check;
        match shown {
            Shown::Stack(all) if all.iter().all(is_check) => {
                let words = all.iter().map(|(at, _)| self.commands[*at].beside_box);
                words.fold(0.0, f32::max) + CHECK_CHROME
            }
            Shown::Gallery(..) => GALLERY_DRAWN,
            _ => self.shown_width(shown),
        }
    }

    /// The width of a group with its name, 0 when it does not show.
    pub fn group_width(&self, group: &Slab, fit: Fit, shown: &[Shown]) -> f32 {
        if fit == Fit::Hidden || shown.is_empty() {
            return 0.0;
        }
        let gaps = GAP * (shown.len() - 1) as f32;
        let items = shown.iter().map(|item| self.shown_width(item)).sum::<f32>() + gaps;
        items.max(group.caption) + 2.0 * GROUP_PAD
    }

    fn width_at(&self, group: &Slab, fit: Fit) -> f32 {
        self.group_width(group, fit, &self.arrange(group, fit))
    }

    /// The first group where it is still too wide. It keeps at least one column.
    pub fn first_alone(&self, fits: &[Fit], width: f32) -> Option<Alone> {
        let mut shows = fits
            .iter()
            .enumerate()
            .filter(|(_, fit)| **fit != Fit::Hidden);
        // Only when it does not fit as it is drawn: the last button stands lower than the one of the list
        // and shares its room.
        let is_too_wide = self.drawn(fits) > width;
        let (at, fit) = shows.find(|(at, _)| is_too_wide && !self.groups[*at].is_empty())?;
        let group = &self.groups[at];
        let mut shown = self.arrange(group, *fit);
        let most = width - (DIVIDER + MORE_DRAWN);
        let mut out = Vec::new();
        while shown.len() > 1 && self.group_width(group, *fit, &shown) > most {
            match shown.pop() {
                Some(Shown::Large(one) | Shown::Gallery(one, _)) => out.push((at, one)),
                Some(Shown::Stack(all)) => out.extend(all.iter().map(|(one, _)| (at, *one))),
                Some(Shown::Rows(rows)) => {
                    out.extend(rows.iter().flatten().map(|(one, _)| (at, *one)));
                }
                None => {}
            }
        }
        // Its name is cut off before a column is.
        let bare = Slab {
            caption: 0.0,
            ..group.clone()
        };
        let least = self.group_width(&bare, *fit, &shown);
        let width = self.group_width(group, *fit, &shown).min(most.max(least));
        Some(Alone { shown, out, width })
    }

    /// The commands that are in the list, with their groups.
    pub fn left_out(&self, fits: &[Fit]) -> Vec<(usize, usize)> {
        let mut left = Vec::new();
        for (group, (slab, fit)) in self.groups.iter().zip(fits).enumerate() {
            let is_out = |at: &usize| match fit {
                Fit::Hidden => true,
                Fit::Lean => self.commands[*at].gives == Gives::Late,
                _ => false,
            };
            left.extend(slab.commands().filter(is_out).map(|at| (group, at)));
        }
        left
    }

    /// The width of the whole band with what is kept free at its end.
    pub fn width(&self, fits: &[Fit]) -> f32 {
        let groups = self.groups.iter().zip(fits);
        let widths = groups.map(|(group, fit)| self.width_at(group, *fit));
        let shown: Vec<_> = widths.filter(|width| *width > 0.0).collect();
        let dividers = DIVIDER * shown.len().saturating_sub(1) as f32;
        let more = if self.left_out(fits).is_empty() {
            0.0
        } else {
            MORE + DIVIDER
        };
        shown.iter().sum::<f32>() + dividers + more + END
    }

    /// How far to the right anything of it stands.
    fn drawn(&self, fits: &[Fit]) -> f32 {
        let (kept, takes) = if self.left_out(fits).is_empty() {
            (END, END_DRAWN)
        } else {
            (MORE + DIVIDER + END, DIVIDER + MORE_DRAWN)
        };
        self.width(fits) - kept + takes
    }

    /// The stage of each group in this width.
    pub fn fits(&self, width: f32) -> Vec<Fit> {
        let count = self.groups.len();
        let mut fits = vec![Fit::Full; count];
        let first = self.groups.iter().position(|group| !group.is_empty());
        for stage in [Fit::Spare, Fit::Bare, Fit::Small, Fit::Lean, Fit::Hidden] {
            for at in 0..count {
                // The best known commands stand at the left, so they lose their words first.
                let at = if stage == Fit::Bare {
                    at
                } else {
                    count - 1 - at
                };
                if self.width(&fits) <= width {
                    return fits;
                }
                if let Some(fit) = self.next(at, fits[at], stage, first == Some(at)) {
                    fits[at] = fit;
                }
            }
        }
        fits
    }

    /// Where a group goes from `now` at this stage, `None` when that brings nothing.
    fn next(&self, at: usize, now: Fit, stage: Fit, is_first: bool) -> Option<Fit> {
        let group = &self.groups[at];
        if group.is_empty() {
            return None;
        }
        let gives = |at: usize| self.commands[at].gives;
        match stage {
            Fit::Spare => {
                let any = group.commands().any(|at| gives(at) == Gives::First);
                any.then_some(stage)
            }
            Fit::Bare => {
                let is_quiet = |item: &Item| matches!(item, Item::Quiet(_));
                group.items.iter().any(is_quiet).then_some(stage)
            }
            Fit::Small => {
                let narrower = self.width_at(group, stage) < self.width_at(group, now);
                narrower.then_some(stage)
            }
            Fit::Lean => {
                let is_late = |at: usize| gives(at) == Gives::Late;
                if group.commands().all(is_late) {
                    Some(Fit::Hidden)
                } else {
                    group.commands().any(is_late).then_some(stage)
                }
            }
            Fit::Hidden => (!is_first).then_some(stage),
            Fit::Full => None,
        }
    }

    /// All commands in one row, without the launchers. Which ones are known by their icon the groups say,
    /// whatever they are in the high band. `is_plain` is for a field that stays one, such as
    /// one that shows its value and nothing else.
    pub fn in_one_row(&self, is_plain: &dyn Fn(usize) -> bool) -> Vec<Simple> {
        let mut all = Vec::new();
        for (group, slab) in self.groups.iter().enumerate() {
            for item in &slab.items {
                let (commands, named) = match item {
                    Item::One(at) | Item::Gallery { all: at, .. } => (vec![*at], true),
                    Item::Stack(all) => (all.clone(), true),
                    Item::Quiet(all) => (all.clone(), false),
                    Item::Rows(rows) => (rows.concat(), false),
                };
                all.extend(commands.into_iter().map(|at| {
                    let form = match self.commands[at].form {
                        Form::Field(width) if is_plain(at) => Form::Field(width),
                        Form::Check => Form::Check,
                        Form::Field(_) => Form::Icon,
                        _ if named => Form::Small,
                        _ => Form::Icon,
                    };
                    Simple { group, at, form }
                }));
            }
        }
        all
    }

    /// What each takes in one row, with the line before a new group and the gaps.
    fn row_widths(&self, all: &[Simple]) -> Vec<f32> {
        let width = |(number, one): (usize, &Simple)| {
            let parted = number > 0 && all[number - 1].group != one.group;
            let line = if parted { DIVIDER + GAP } else { 0.0 };
            self.commands[one.at].width(one.form) + GAP + line
        };
        all.iter().enumerate().map(width).collect()
    }

    /// The width of one row with all of them and what is kept free at its end.
    pub fn row_width(&self, all: &[Simple]) -> f32 {
        self.row_widths(all).iter().sum::<f32>() + END
    }

    /// How many stand beside the button of the list.
    fn beside_list(&self, all: &[Simple], width: f32) -> usize {
        let room = width - END - MORE;
        let mut used = 0.0;
        let widths = self.row_widths(all);
        let fits = widths.iter().take_while(|width| {
            used += **width;
            used <= room
        });
        fits.count()
    }

    /// Which of them stand in one row of this width, and which are in the list.
    pub fn row(&self, mut all: Vec<Simple>, width: f32) -> (Vec<Simple>, Vec<Simple>) {
        if self.row_width(&all) <= width {
            return (all, Vec::new());
        }
        let gives = |one: &Simple| self.commands[one.at].gives;
        all.retain(|one| gives(one) != Gives::First);
        let mut out = Vec::new();
        if self.row_width(&all) > width {
            loop {
                let visible = self.beside_list(&all, width);
                if visible == all.len() {
                    break;
                }
                let Some(at) = all.iter().rposition(|one| gives(one) == Gives::Late) else {
                    out.splice(0..0, all.split_off(visible));
                    break;
                };
                out.insert(0, all.remove(at));
            }
        }
        out.sort_by_key(|one| one.group);
        (all, out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_words_break_near_their_middle() {
        for (words, lines) in [
            ("Delete", ("Delete", "")),
            ("Reply all", ("Reply all", "")),
            ("Junk mail settings", ("Junk mail", "settings")),
            ("Unread/Read", ("Unread/", "Read")),
            ("Weiterleiten", ("Weiterleiten", "")),
            ("Größe der Schrift", ("Größe", "der Schrift")),
            ("", ("", "")),
        ] {
            assert_eq!(two_lines(words), lines);
        }
    }

    /// A command with words of this width.
    fn slim(form: Form, words: f32) -> Slim {
        Slim {
            form,
            gives: Gives::WithGroup,
            menu: false,
            split: None,
            value: 0.0,
            listed: 0.0,
            words,
            lines: [words, 0.0],
            beside_box: words,
        }
    }

    fn slab(items: Vec<Item>) -> Slab {
        Slab {
            items,
            launcher: None,
            caption: 40.0,
        }
    }

    /// Two large ones and a quiet stack; four large ones; rows with one that goes first and one that
    /// goes late; one large one; nothing.
    fn tab() -> (Vec<Slim>, Vec<Slab>) {
        let mut commands = vec![slim(Form::Large, 60.0); 2];
        commands.extend([slim(Form::Small, 70.0); 3]);
        commands.extend([slim(Form::Large, 50.0); 4]);
        commands.extend([slim(Form::Icon, 0.0); 5]);
        commands[10].gives = Gives::First;
        commands[12].gives = Gives::Late;
        commands.push(slim(Form::Large, 50.0));
        let groups = vec![
            slab(vec![Item::One(0), Item::One(1), Item::Quiet(vec![2, 3, 4])]),
            slab((5..9).map(Item::One).collect()),
            slab(vec![Item::Rows(vec![vec![9, 10, 11], vec![12, 13]])]),
            slab(vec![Item::One(14)]),
            slab(Vec::new()),
        ];
        (commands, groups)
    }

    #[test]
    fn it_gives_way_step_by_step() {
        let (commands, groups) = tab();
        let room = Room {
            commands: &commands,
            groups: &groups,
        };
        let mut before = vec![Fit::Full; groups.len()];
        let mut steps = vec![before.clone()];
        for width in (0..1200).rev() {
            let width = width as f32;
            let fits = room.fits(width);
            let is_least = fits[1..4].iter().all(|fit| *fit == Fit::Hidden);
            assert!(is_least || room.width(&fits) <= width, "{width}: {fits:?}");
            for (fit, last) in fits.iter().zip(&before) {
                assert!(fit >= last, "{width}: nothing comes back");
            }
            if fits != before {
                steps.push(fits.clone());
            }
            before = fits;
        }
        use Fit::{Bare, Full, Hidden, Lean, Small, Spare};
        // Large ones get narrower as small ones, a single one does not.
        let expected = [
            [Full, Full, Full, Full, Full],
            [Full, Full, Spare, Full, Full],
            [Bare, Full, Spare, Full, Full],
            [Bare, Small, Spare, Full, Full],
        ];
        assert_eq!(steps[..4], expected.map(Vec::from));
        assert!(
            steps.contains(&vec![Small, Small, Lean, Hidden, Full]),
            "{steps:?}"
        );
        let last = steps.last().expect("a step");
        assert_eq!(*last, [Small, Hidden, Hidden, Hidden, Full]);
    }

    #[test]
    fn every_command_is_shown_or_in_the_list_but_what_goes_first() {
        let (commands, groups) = tab();
        let room = Room {
            commands: &commands,
            groups: &groups,
        };
        for width in 0..1200 {
            let fits = room.fits(width as f32);
            let mut there = Vec::new();
            for (group, fit) in groups.iter().zip(&fits) {
                if *fit == Fit::Hidden {
                    continue;
                }
                for shown in room.arrange(group, *fit) {
                    match shown {
                        Shown::Large(at) => there.push(at),
                        Shown::Stack(all) => there.extend(all.iter().map(|(at, _)| *at)),
                        Shown::Rows(rows) => there.extend(rows.concat().iter().map(|(at, _)| *at)),
                        Shown::Gallery(all, _) => there.push(all),
                    }
                }
            }
            there.extend(room.left_out(&fits).iter().map(|(_, at)| *at));
            there.sort_unstable();
            // The one that goes first is nowhere in between.
            there.retain(|at| *at != 10);
            let all: Vec<_> = (0..15).filter(|at| *at != 10).collect();
            assert_eq!(there, all, "{width}");
        }
    }

    #[test]
    fn small_ones_stand_three_to_a_column() {
        let (commands, groups) = tab();
        let room = Room {
            commands: &commands,
            groups: &groups,
        };
        let shown = room.arrange(&groups[1], Fit::Small);
        let small = |at| (at, Form::Small);
        let columns = [
            Shown::Stack(vec![small(5), small(6), small(7)]),
            Shown::Stack(vec![small(8)]),
        ];
        assert_eq!(shown, columns);
        let width = 2.0 * (SMALL_CHROME + 50.0) + GAP;
        assert_eq!(
            room.width_at(&groups[1], Fit::Small),
            width + 2.0 * GROUP_PAD
        );
    }

    #[test]
    fn what_does_not_show_takes_no_room() {
        let (commands, groups) = tab();
        let room = Room {
            commands: &commands,
            groups: &groups,
        };
        assert_eq!(room.width_at(&groups[4], Fit::Full), 0.0);
        assert_eq!(room.width_at(&groups[0], Fit::Hidden), 0.0);
        let one = Room {
            commands: &commands,
            groups: &groups[..1],
        };
        let own = one.width_at(&groups[0], Fit::Full);
        assert_eq!(one.width(&[Fit::Full]), own + END);
    }

    /// The first group keeps its first column and gives the rest to the list.
    #[test]
    fn the_first_group_loses_columns_at_last() {
        let (commands, groups) = tab();
        let room = Room {
            commands: &commands,
            groups: &groups,
        };
        assert_eq!(room.first_alone(&room.fits(700.0), 700.0), None);
        let fits = room.fits(160.0);
        let alone = room.first_alone(&fits, 160.0).expect("it is too narrow");
        let small = |at| (at, Form::Small);
        assert_eq!(alone.shown, [Shown::Stack(vec![small(0), small(1)])]);
        let mut out: Vec<_> = alone.out.into_iter().map(|(_, at)| at).collect();
        out.sort_unstable();
        assert_eq!(out, [2, 3, 4]);
    }

    /// The two buttons at the end share their room, so a column stays as long as all is in sight.
    #[test]
    fn the_first_group_keeps_a_column_that_fits() {
        let (commands, groups) = tab();
        let groups = &groups[..1];
        let room = Room {
            commands: &commands,
            groups,
        };
        let least = [Fit::Small];
        let whole = room.drawn(&least);
        assert_eq!(room.first_alone(&least, whole), None);
        assert!(room.first_alone(&least, whole - 1.0).is_some());
    }

    /// A list, as wide as it always is, then one large command, and all of it in the list at last.
    #[test]
    fn a_list_becomes_one_command() {
        let (mut commands, mut groups) = tab();
        commands.extend([slim(Form::Small, 60.0); 9]);
        let rows = (16..24).collect();
        groups[1] = slab(vec![Item::Gallery { all: 15, rows }]);
        let room = Room {
            commands: &commands,
            groups: &groups,
        };
        let rows = (16..24).collect();
        let list = vec![Shown::Gallery(15, rows)];
        assert_eq!(room.arrange(&groups[1], Fit::Bare), list);
        assert_eq!(
            room.width_at(&groups[1], Fit::Full),
            GALLERY + 2.0 * GROUP_PAD
        );
        assert_eq!(room.arrange(&groups[1], Fit::Small), [Shown::Large(15)]);
        let left = room.left_out(&[Fit::Full, Fit::Hidden]);
        assert_eq!(left, [(1, 15)], "the rows are in what it opens");
    }

    /// Which go, in one row: first what goes first, then what goes late, then the end.
    #[test]
    fn one_row_gives_way_one_by_one() {
        let (commands, groups) = tab();
        let room = Room {
            commands: &commands,
            groups: &groups,
        };
        let all = room.in_one_row(&|_| false);
        let whole = room.row_width(&all);
        let at = |row: &[Simple]| row.iter().map(|one| one.at).collect::<Vec<_>>();
        assert_eq!(at(&all), (0..15).collect::<Vec<_>>());
        let forms = |form| all.iter().filter(move |one| one.form == form).count();
        assert_eq!((forms(Form::Small), forms(Form::Icon)), (7, 8));
        assert_eq!(room.row(all.clone(), whole), (all.clone(), Vec::new()));
        // The one that goes first is nowhere then.
        let (shown, out) = room.row(all.clone(), whole - 1.0);
        assert!(!at(&shown).contains(&10) && out.is_empty());
        let mut before = shown.len();
        for width in (0..whole as usize - 1).rev() {
            let (shown, out) = room.row(all.clone(), width as f32);
            let mut there = [at(&shown), at(&out)].concat();
            there.sort_unstable();
            assert_eq!(
                there,
                at(&all)
                    .into_iter()
                    .filter(|at| *at != 10)
                    .collect::<Vec<_>>()
            );
            assert!(shown.len() <= before, "{width}: nothing comes back");
            assert!(out.is_sorted_by_key(|one| one.group));
            if !out.is_empty() {
                assert!(at(&out).contains(&12), "{width}: it goes before all others");
                assert!(shown.is_empty() || room.row_width(&shown) + MORE <= width as f32);
            }
            before = shown.len();
        }
        assert_eq!(before, 0);
    }

    /// A field with nothing but its value stays one, and a box as well.
    #[test]
    fn fields_and_boxes_in_one_row() {
        let commands = [
            slim(Form::Field(90.0), 50.0),
            slim(Form::Field(90.0), 50.0),
            slim(Form::Check, 50.0),
            slim(Form::Icon, 50.0),
        ];
        let groups = [slab(vec![Item::Stack(vec![0, 1, 2]), Item::Stack(vec![3])])];
        let room = Room {
            commands: &commands,
            groups: &groups,
        };
        let row = room.in_one_row(&|at| at == 0);
        let forms: Vec<_> = row.iter().map(|one| one.form).collect();
        // One known by its icon only beside large ones has words here.
        let expected = [Form::Field(90.0), Form::Icon, Form::Check, Form::Small];
        assert_eq!(forms, expected);
    }
}
