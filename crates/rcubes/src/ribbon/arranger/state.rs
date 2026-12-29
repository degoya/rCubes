//! What is chosen on the page, and what is done to the arrangement.

use std::collections::BTreeSet;

use iced_core::widget::Id;
use iced_core::widget::operation::focusable::focus;
use iced_core::window;
use iced_runtime::Task;

use super::Event;
use super::act::{Act, Usable, Which};
use crate::focus::within;
use crate::list::{self, Arrows, Chosen, Keys, Place};
use crate::ribbon::arrange::{self, Arrangement, Part};

/// The names of what the focus goes to.
pub(super) const ROWS: Id = Id::new("rcubes.arranger.rows");
pub(super) const NAME: Id = Id::new("rcubes.arranger.name");
pub(super) const KEEP: Id = Id::new("rcubes.arranger.keep");
pub(super) const COMMANDS: Id = Id::new("rcubes.arranger.commands");
pub(super) const QUICK: Id = Id::new("rcubes.arranger.quick");
pub(super) const RESET: Id = Id::new("rcubes.arranger.reset");
pub(super) const PLACE: Id = Id::new("rcubes.arranger.place");

/// The list to choose a command to add from.
pub(super) fn pick(which: Which) -> Id {
    Id::new(match which {
        Which::Quick => "rcubes.arranger.pick_quick",
        _ => "rcubes.arranger.pick",
    })
}

/// The button that moves up, or down.
pub(super) fn mover(which: Which, up: bool) -> Id {
    Id::new(match (which, up) {
        (Which::Rows, true) => "rcubes.arranger.up",
        (Which::Rows, false) => "rcubes.arranger.down",
        (Which::Commands, true) => "rcubes.arranger.command_up",
        (Which::Commands, false) => "rcubes.arranger.command_down",
        (Which::Quick, true) => "rcubes.arranger.quick_up",
        (Which::Quick, false) => "rcubes.arranger.quick_down",
    })
}

/// A row of the first list, by the keys of the arrangement.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Row {
    Tab(String),
    Group(String, String),
}

impl Row {
    pub fn part(&self) -> Part<'_> {
        match self {
            Self::Tab(tab) => Part::Tab(tab),
            Self::Group(tab, group) => Part::Group(tab, group),
        }
    }

    pub fn tab(&self) -> &str {
        match self {
            Self::Tab(tab) | Self::Group(tab, _) => tab,
        }
    }
}

/// What there is to say about a row.
#[derive(Debug, Clone, Copy)]
pub(super) struct About<'p> {
    pub shown: bool,
    pub own: bool,
    pub name: Option<&'p str>,
    /// Its place among those of its kind, and how many there are.
    pub place: (usize, usize),
}

/// The rows: each tab, and its groups below it.
pub(super) fn rows(arrangement: &Arrangement) -> Vec<Row> {
    let tabs = arrangement.known();
    let rows = tabs.flat_map(|tab| {
        let groups = arrangement.known_groups(&tab.key);
        let groups = groups.map(|group| Row::Group(tab.key.clone(), group.key.clone()));
        std::iter::once(Row::Tab(tab.key.clone())).chain(groups.collect::<Vec<_>>())
    });
    rows.collect()
}

/// Whether a change would do something: next to a fixed one, or with the last tab, it does not.
pub(super) fn can(
    arrangement: &Arrangement,
    change: impl FnOnce(&mut Arrangement) -> bool,
) -> bool {
    let mut copy = arrangement.clone();
    change(&mut copy) && copy != *arrangement
}

/// Whether a row can go one place on, and which place that is.
pub(super) fn beside(arrangement: &Arrangement, row: &Row, up: bool) -> Option<usize> {
    let (at, count) = about(arrangement, row)?.place;
    let to = if up { at.checked_sub(1)? } else { at + 1 };
    let goes = to < count && can(arrangement, |all| all.move_to(row.part(), to));
    goes.then_some(to)
}

pub(super) fn about<'p>(arrangement: &'p Arrangement, row: &Row) -> Option<About<'p>> {
    match row {
        Row::Tab(key) => {
            let at = arrangement.known().position(|tab| tab.key == *key)?;
            let tab = arrangement.known().nth(at)?;
            Some(About {
                shown: tab.shown,
                own: tab.own,
                name: tab.name.as_deref(),
                place: (at, arrangement.known().count()),
            })
        }
        Row::Group(tab, key) => {
            let groups = || arrangement.known_groups(tab);
            let at = groups().position(|group| group.key == *key)?;
            let group = groups().nth(at)?;
            Some(About {
                shown: group.shown,
                own: group.own,
                name: group.name.as_deref(),
                place: (at, groups().count()),
            })
        }
    }
}

/// The commands of a group that somebody made.
pub(super) fn commands<'p>(
    arrangement: &'p Arrangement,
    row: Option<&Row>,
) -> Option<&'p [String]> {
    let Some(Row::Group(tab, key)) = row else {
        return None;
    };
    let mut groups = arrangement.known_groups(tab);
    let group = groups.find(|group| group.key == *key && group.own)?;
    Some(&group.commands)
}

/// The place among those of its kind that a row gets when it is let go. A tab goes past whole tabs, and a
/// group stays in its tab.
fn target(rows: &[Row], row: &Row, place: &Place<Row>) -> Option<usize> {
    let from = rows.iter().position(|one| one == row)?;
    let gap = place.index(rows, Row::clone);
    match row {
        Row::Tab(_) => {
            let is_tab = |row: &Row| matches!(row, Row::Tab(_));
            let before = |end: usize| rows[..end].iter().filter(|row| is_tab(row)).count();
            let own = before(from);
            let is_between = rows.get(gap).is_none_or(is_tab);
            let to = if gap <= from {
                before(gap) - usize::from(!is_between)
            } else {
                // Among its own groups, too, it stays.
                before(gap) - 1
            };
            (to != own && to < before(rows.len())).then_some(to)
        }
        Row::Group(tab, _) => {
            let is_sister = |row: &Row| matches!(row, Row::Group(other, _) if other == tab);
            let first = rows.iter().position(is_sister)?;
            let count = rows.iter().filter(|row| is_sister(row)).count();
            let own = from - first;
            let to = gap.clamp(first, first + count) - first;
            let to = to - usize::from(to > own);
            (to != own).then_some(to)
        }
    }
}

/// What a name is given to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Naming {
    /// A new tab at this place.
    Tab(usize),
    /// A new group in this tab at this place.
    Group(String, usize),
    /// What is there. The program has this name for it, or none.
    Row(Row, String),
}

/// What stands below the list, instead of the commands of the group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Open {
    Name(Naming, String),
    Remove(Row),
    Reset,
}

/// What the program keeps of an [`Arranger`](super::Arranger) while it shows: what is chosen in it, and the
/// name that is typed. It is not saved.
#[derive(Debug, Clone, Default)]
pub struct State {
    pub(super) rows: Chosen<Row>,
    pub(super) commands: Chosen<String>,
    pub(super) quick: Chosen<String>,
    /// The commands to add to the group and to the bar.
    pub(super) add: Option<String>,
    pub(super) add_quick: Option<String>,
    pub(super) open: Option<Open>,
    window: Option<window::Id>,
}

impl State {
    /// With the first row chosen.
    pub fn new(arrangement: &Arrangement) -> Self {
        let mut state = Self::default();
        state.settle(arrangement);
        state
    }

    /// The window that it shows in, for a program with several. Without it the focus goes to a page in any
    /// of them. That window needs a [`focus::Window::id`](crate::focus::Window::id).
    #[must_use]
    pub fn window(mut self, window: window::Id) -> Self {
        self.window = Some(window);
        self
    }

    /// The key of the tab that the chosen row is about, for the picture of the ribbon.
    /// [`Arrangement::chosen`] says which one shows instead while it is hidden.
    pub fn tab(&self) -> Option<&str> {
        self.rows.cursor().map(Row::tab)
    }

    /// Whether a name is being typed or something is asked. Escape closes that, see [`close`](Self::close).
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Puts the name or the question away, such as when the program shows another page. Whether there was
    /// one.
    pub fn close(&mut self) -> bool {
        self.open.take().is_some()
    }

    /// Does what somebody did, and leads the focus on. Give the task to iced.
    ///
    /// Not each event changes the arrangement. Compare it with what it was to know whether to save it:
    ///
    /// ```
    /// # use iced_runtime::Task;
    /// # use rcubes::ribbon::arrange::Arrangement;
    /// # use rcubes::ribbon::arranger::{Event, State};
    /// # struct App { page: State, arrangement: Arrangement }
    /// # impl App {
    /// # fn save(&self) {}
    /// fn update(&mut self, event: Event) -> Task<Event> {
    ///     let before = self.arrangement.clone();
    ///     let task = self.page.update(event, &mut self.arrangement);
    ///     if self.arrangement != before {
    ///         self.save();
    ///     }
    ///     task
    /// }
    /// # }
    /// ```
    pub fn update<T: Send + 'static>(
        &mut self,
        event: Event,
        arrangement: &mut Arrangement,
    ) -> Task<T> {
        // The arrangement may be another one than the last time. What is opened now stays open.
        self.settle(arrangement);
        let focused = self.act(event.0, arrangement);
        self.settle(arrangement);
        let Some(id) = focused else {
            return Task::none();
        };
        match self.window {
            Some(window) => within(window, focus(id)),
            None => iced_runtime::widget::operation::focus(id),
        }
    }

    /// Another row was gone to, so what was begun for the one before ends.
    fn other_row(&mut self) {
        self.open = None;
        self.add = None;
        self.commands = Chosen::default();
    }

    /// What is chosen is there, whatever became of the arrangement.
    fn settle(&mut self, arrangement: &Arrangement) {
        let rows = rows(arrangement);
        let cursor = self.rows.cursor();
        if !cursor.is_some_and(|row| rows.contains(row)) {
            let had = cursor.is_some();
            self.rows = rows.into_iter().next().map(Chosen::one).unwrap_or_default();
            if had || self.rows.cursor().is_some() {
                self.other_row();
            }
        }
        let commands = commands(arrangement, self.rows.cursor()).unwrap_or_default();
        among(&mut self.commands, commands);
        among(&mut self.quick, &arrangement.quick().commands);
    }

    /// Gives where the focus goes, if it leaves its place.
    fn act(&mut self, act: Act, arrangement: &mut Arrangement) -> Option<Id> {
        match act {
            Act::Row(event) => {
                self.on_row(&event, arrangement);
                None
            }
            Act::Shift { up, to_edge } => {
                self.shift(up, to_edge, arrangement);
                None
            }
            Act::Command(which, event) => {
                self.on_command(which, &event, arrangement);
                None
            }
            Act::Show(shown) => {
                arrangement.show(self.rows.cursor()?.part(), shown);
                None
            }
            Act::Step(which, up) => self.step(which, up, arrangement),
            Act::NewTab => {
                let row = self.rows.cursor().cloned();
                let tab = row.map(|row| Row::Tab(row.tab().to_owned()));
                let about = tab.and_then(|tab| about(arrangement, &tab));
                let place = about.map_or(0, |about| about.place.0 + 1);
                self.name(Naming::Tab(place), "")
            }
            Act::NewGroup => {
                let row = self.rows.cursor()?;
                let place = match row {
                    Row::Tab(tab) => arrangement.known_groups(tab).count(),
                    Row::Group(..) => about(arrangement, row)?.place.0 + 1,
                };
                self.name(Naming::Group(row.tab().to_owned(), place), "")
            }
            Act::Rename(usual) => {
                let row = self.rows.cursor()?.clone();
                let now = about(arrangement, &row)?.name.map(str::to_owned);
                let now = now.unwrap_or_else(|| usual.clone());
                self.name(Naming::Row(row, usual), &now)
            }
            Act::Typed(typed) => {
                if let Some(Open::Name(_, name)) = &mut self.open {
                    *name = typed.chars().take(arrangement.limits().name).collect();
                }
                None
            }
            Act::Save(usable) => self.save(arrangement, &usable),
            Act::Cancel => {
                let was_reset = self.open.take() == Some(Open::Reset);
                Some(if was_reset { RESET } else { ROWS })
            }
            Act::AskRemove => self.ask(Open::Remove(self.rows.cursor()?.clone())),
            Act::AskReset => self.ask(Open::Reset),
            Act::Yes => {
                match self.open.take()? {
                    Open::Remove(row) => self.remove(&row, arrangement),
                    Open::Reset => {
                        arrangement.reset();
                        *self = Self {
                            window: self.window,
                            ..Self::default()
                        };
                    }
                    Open::Name(..) => {}
                }
                Some(ROWS)
            }
            Act::Pick(which, name) => {
                *self.adding(which) = Some(name);
                None
            }
            Act::Add(which, usable) => {
                let name = self.adding(which).take()?;
                let mut all = self.list(which, arrangement)?;
                all.push(name.clone());
                if self.set(which, all, arrangement) {
                    *self.chosen(which) = Chosen::one(name);
                }
                // Another one is added next, as long as there is room.
                Some(self.next(which, arrangement, &usable))
            }
            Act::Take(which, usable) => {
                let mut all = self.list(which, arrangement)?;
                let chosen = self.chosen(which);
                let name = chosen.cursor()?.clone();
                chosen.without(&BTreeSet::from([name.clone()]), &Keys::from(&all[..]));
                all.retain(|one| *one != name);
                let is_empty = all.is_empty();
                self.set(which, all, arrangement);
                is_empty.then(|| self.next(which, arrangement, &usable))
            }
            Act::QuickShown(shown) => {
                let mut quick = arrangement.quick().clone();
                quick.shown = shown;
                arrangement.set_quick(quick);
                None
            }
            Act::QuickBelow(below) => {
                let mut quick = arrangement.quick().clone();
                quick.below = below;
                arrangement.set_quick(quick);
                None
            }
        }
    }

    fn on_row(&mut self, event: &list::Event<Row>, arrangement: &mut Arrangement) {
        let rows = rows(arrangement);
        let before = self.rows.cursor().cloned();
        self.rows
            .follow(event, Arrows::Choose, &Keys::from(&rows[..]));
        if self.rows.cursor() != before.as_ref() {
            self.other_row();
        }
        if let list::Event::Move { keys, place } = event
            && let [row] = &keys[..]
            && let Some(to) = target(&rows, row, place)
        {
            self.open = None;
            arrangement.move_to(row.part(), to);
        }
    }

    /// The chosen row goes one place on, or as far as it goes.
    fn shift(&mut self, up: bool, to_edge: bool, arrangement: &mut Arrangement) {
        let Some(row) = self.rows.cursor() else {
            return;
        };
        let to = if to_edge {
            let about = about(arrangement, row);
            about.map(|about| if up { 0 } else { about.place.1 - 1 })
        } else {
            beside(arrangement, row, up)
        };
        if let Some(to) = to
            && arrangement.move_to(row.part(), to)
        {
            self.open = None;
        }
    }

    fn on_command(
        &mut self,
        which: Which,
        event: &list::Event<String>,
        arrangement: &mut Arrangement,
    ) {
        let Some(mut all) = self.list(which, arrangement) else {
            return;
        };
        let chosen = self.chosen(which);
        chosen.follow(event, Arrows::Choose, &Keys::from(&all[..]));
        if let list::Event::Move { keys, place } = event {
            place.bring(&mut all, keys, String::clone);
            self.set(which, all, arrangement);
        }
    }

    /// What is chosen in the list goes one place on. The focus leaves a button that is of no use then.
    fn step(&mut self, which: Which, up: bool, arrangement: &mut Arrangement) -> Option<Id> {
        let is_last = if which == Which::Rows {
            // The place of a new one was meant beside this one as it stood.
            self.open = None;
            let row = self.rows.cursor()?;
            let to = beside(arrangement, row, up)?;
            arrangement.move_to(row.part(), to);
            beside(arrangement, row, up).is_none()
        } else {
            let mut all = self.list(which, arrangement)?;
            let name = self.chosen(which).cursor()?;
            let at = all.iter().position(|one| one == name)?;
            let to = if up { at.checked_sub(1)? } else { at + 1 };
            let end = if up { 0 } else { all.len() - 1 };
            if to >= all.len() {
                return None;
            }
            all.swap(at, to);
            self.set(which, all, arrangement);
            to == end
        };
        is_last.then(|| mover(which, !up))
    }

    fn name(&mut self, what: Naming, name: &str) -> Option<Id> {
        self.open = Some(Open::Name(what, name.to_owned()));
        Some(NAME)
    }

    /// The keyboard begins on the answer that changes nothing.
    fn ask(&mut self, what: Open) -> Option<Id> {
        self.open = Some(what);
        Some(KEEP)
    }

    /// Whether what is typed can be saved. One of the program gets its own name back without any.
    pub(super) fn can_save(&self) -> bool {
        match &self.open {
            Some(Open::Name(Naming::Row(_, usual), typed)) if !usual.is_empty() => {
                typed.trim().is_empty() || arrange::name(typed).is_some()
            }
            Some(Open::Name(_, typed)) => arrange::name(typed).is_some(),
            _ => false,
        }
    }

    /// Gives the name that was typed. What is refused stays in its field.
    fn save(&mut self, arrangement: &mut Arrangement, usable: &Usable) -> Option<Id> {
        if !self.can_save() {
            return None;
        }
        let Some(Open::Name(what, typed)) = &self.open else {
            return None;
        };
        let row = match what {
            Naming::Tab(place) => Row::Tab(arrangement.add_tab(typed, *place)?),
            Naming::Group(tab, place) => {
                let group = arrangement.add_group(tab, typed, *place)?;
                Row::Group(tab.clone(), group)
            }
            Naming::Row(row, usual) => {
                let is_usual = arrange::name(typed) == arrange::name(usual);
                let typed = if is_usual { "" } else { typed };
                if !arrangement.rename(row.part(), typed) {
                    return None;
                }
                self.open = None;
                return Some(ROWS);
            }
        };
        let is_group = matches!(row, Row::Group(..));
        self.rows = Chosen::one(row);
        self.other_row();
        // A new group is filled next.
        Some(if is_group {
            self.next(Which::Commands, arrangement, usable)
        } else {
            ROWS
        })
    }

    /// The row before it is chosen then.
    fn remove(&mut self, row: &Row, arrangement: &mut Arrangement) {
        let rows = rows(arrangement);
        let at = rows.iter().position(|one| one == row);
        if arrangement.remove(row.part()) {
            let before = at.and_then(|at| rows.into_iter().nth(at.checked_sub(1)?));
            self.rows = before.map(Chosen::one).unwrap_or_default();
            self.other_row();
        }
    }

    fn adding(&mut self, which: Which) -> &mut Option<String> {
        match which {
            Which::Quick => &mut self.add_quick,
            _ => &mut self.add,
        }
    }

    fn chosen(&mut self, which: Which) -> &mut Chosen<String> {
        match which {
            Which::Quick => &mut self.quick,
            _ => &mut self.commands,
        }
    }

    /// Where the focus goes to add the next one. When nothing can be added, to the list, and when that is
    /// empty, to something beside it that a second press does not change.
    fn next(&self, which: Which, arrangement: &Arrangement, usable: &Usable) -> Id {
        let has_list = |all: Vec<String>| !all.is_empty();
        let has_list = self.list(which, arrangement).is_some_and(has_list);
        match (which, has_list) {
            _ if self.offers(which, arrangement, usable) => pick(which),
            (Which::Quick, true) => QUICK,
            (Which::Quick, false) => PLACE,
            (_, true) => COMMANDS,
            (_, false) => ROWS,
        }
    }

    /// Whether there is anything to add.
    fn offers(&self, which: Which, arrangement: &Arrangement, usable: &Usable) -> bool {
        let group = match (which, self.rows.cursor()) {
            (Which::Quick, _) => None,
            (_, Some(Row::Group(tab, group))) => Some((tab.as_str(), group.as_str())),
            _ => return false,
        };
        let left = arrangement.offers(group);
        usable.iter().any(|name| left.contains(&name.as_str()))
    }

    fn list(&self, which: Which, arrangement: &Arrangement) -> Option<Vec<String>> {
        match which {
            Which::Quick => Some(arrangement.quick().commands.clone()),
            _ => commands(arrangement, self.rows.cursor()).map(<[String]>::to_vec),
        }
    }

    fn set(&self, which: Which, commands: Vec<String>, arrangement: &mut Arrangement) -> bool {
        match (which, self.rows.cursor()) {
            (Which::Quick, _) => {
                let mut quick = arrangement.quick().clone();
                quick.commands = commands;
                arrangement.set_quick(quick)
            }
            (_, Some(Row::Group(tab, group))) => arrangement.fill(tab, group, commands),
            _ => false,
        }
    }
}

fn among(chosen: &mut Chosen<String>, all: &[String]) {
    if !chosen.cursor().is_some_and(|name| all.contains(name)) {
        *chosen = all.first().cloned().map(Chosen::one).unwrap_or_default();
    }
}
