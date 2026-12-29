//! What somebody made of a ribbon: other tabs and groups in another order, some hidden or with another
//! name, some of their own, and what stands in the quick access bar.
//!
//! An [`Arrangement`] knows only the keys of the program. With each view it makes the tabs, the groups and
//! the commands of the bar from what the program gives for a key.
//!
//! Saving is the program's: after each change it writes the fields of [`tabs`](Arrangement::tabs) and
//! [`quick`](Arrangement::quick) in its own way, and at the next start it gives them back to
//! [`saved`](Arrangement::saved), which takes whatever stood in the file. A key that this version of the
//! program does not know stays in [`tabs`](Arrangement::tabs), because a newer one may have it;
//! [`known`](Arrangement::known) leaves it out.

mod made;
mod plan;
#[cfg(test)]
mod tests;

use std::collections::HashSet;

pub use made::letters;
pub use plan::{Changed, GroupPlan, Limits, Part, QuickPlan, TabPlan};

/// The longest key and the longest name of a command, in bytes, that is taken from a file when the program
/// does not know it.
const KEY: usize = 128;

/// The order of the tabs, the groups and the quick access bar, see the [module](self).
///
/// Whatever is done, one tab always shows beside the [fixed](TabPlan::fixed()) ones. Functions that cannot
/// do what they are asked change nothing and say so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arrangement {
    standard: (Vec<TabPlan>, QuickPlan),
    tabs: Vec<TabPlan>,
    quick: QuickPlan,
    limits: Limits,
    /// `None` while the program did not say what there is.
    offered: Option<Vec<String>>,
    own: bool,
}

/// Something with a key in a list with an order.
trait Keyed: Clone {
    fn key(&self) -> &str;
    fn is_own(&self) -> bool;
    fn is_fixed(&self) -> bool;
    /// As it is after it was saved, `usual` being what the program has under this key.
    fn read(self, usual: Option<&Self>, reader: Reader<'_>) -> Self;
    /// As the program has it.
    fn into_usual(self, is_fixed: bool) -> Self;
    fn has_name(&self) -> bool;
}

/// What counts while something is read that was saved.
#[derive(Clone, Copy)]
struct Reader<'s> {
    limits: Limits,
    offered: Option<&'s [String]>,
}

impl Reader<'_> {
    fn name(self, saved: Option<String>) -> Option<String> {
        let cut: String = name(&saved?)?.chars().take(self.limits.name).collect();
        name(&cut)
    }

    /// The names of commands, each once, without what cannot be one.
    fn commands(self, saved: Vec<String>, usual: &[String]) -> Vec<String> {
        let is_one = |name: &String| {
            let is_offered = self.offered.is_none_or(|all| all.contains(name));
            is_name(name) && (name.len() <= KEY || is_offered || usual.contains(name))
        };
        once(saved.into_iter().filter(is_one))
    }
}

impl Keyed for GroupPlan {
    fn key(&self) -> &str {
        &self.key
    }

    fn is_own(&self) -> bool {
        self.own
    }

    fn is_fixed(&self) -> bool {
        self.fixed
    }

    fn read(mut self, usual: Option<&Self>, reader: Reader<'_>) -> Self {
        self.own &= usual.is_none();
        self.fixed = usual.is_some_and(|usual| usual.fixed);
        self.shown |= self.fixed;
        self.name = reader.name(self.name);
        self.commands = match usual {
            Some(usual) => usual.commands.clone(),
            None => reader.commands(self.commands, &[]),
        };
        if self.own {
            self.commands.truncate(reader.limits.commands);
        }
        self
    }

    fn into_usual(self, is_fixed: bool) -> Self {
        Self {
            own: false,
            fixed: is_fixed,
            shown: self.shown || is_fixed,
            ..self
        }
    }

    fn has_name(&self) -> bool {
        self.name.is_some()
    }
}

impl Keyed for TabPlan {
    fn key(&self) -> &str {
        &self.key
    }

    fn is_own(&self) -> bool {
        self.own
    }

    fn is_fixed(&self) -> bool {
        self.fixed
    }

    fn read(mut self, usual: Option<&Self>, reader: Reader<'_>) -> Self {
        self.own &= usual.is_none();
        self.fixed = usual.is_some_and(|usual| usual.fixed);
        self.shown |= self.fixed;
        self.name = reader.name(self.name);
        let groups = usual.map_or(&[][..], |usual| &usual.groups);
        self.groups = merged(groups, self.groups, reader.limits.groups, reader);
        self
    }

    fn into_usual(self, is_fixed: bool) -> Self {
        Self {
            own: false,
            fixed: is_fixed,
            shown: self.shown || is_fixed,
            groups: standard(self.groups),
            ..self
        }
    }

    fn has_name(&self) -> bool {
        self.name.is_some()
    }
}

fn is_name(name: &str) -> bool {
    !name.is_empty() && !name.chars().any(char::is_control)
}

/// Each once.
fn once(names: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let names = names.into_iter();
    names.filter(|name| seen.insert(name.clone())).collect()
}

/// What the program has: each key once, and fixed only what has nothing else before it or behind it.
fn standard<One: Keyed>(mut all: Vec<One>) -> Vec<One> {
    let mut seen = HashSet::new();
    all.retain(|one| seen.insert(one.key().to_owned()));
    let first = all.iter().take_while(|one| one.is_fixed()).count();
    let last = all.iter().rev().take_while(|one| one.is_fixed()).count();
    let end = all.len() - last;
    let places = all.into_iter().enumerate();
    let usual = places.map(|(at, one)| one.into_usual(at < first || at >= end));
    usual.collect()
}

fn usual<'s, One: Keyed>(standard: &'s [One], key: &str) -> Option<&'s One> {
    standard.iter().find(|one| one.key() == key)
}

/// What was saved, each key once and at most `own` that somebody made, and what is new in the standard
/// behind what it follows there.
fn merged<One: Keyed>(
    standard: &[One],
    saved: Vec<One>,
    own: usize,
    reader: Reader<'_>,
) -> Vec<One> {
    let mut seen = HashSet::new();
    let mut left = own;
    let mut all = Vec::new();
    for one in saved {
        let usual = usual(standard, one.key());
        let one = one.read(usual, reader);
        // Something own without a name could not be told from others.
        let is_key = is_name(one.key()) && one.key().len() <= KEY;
        let is_read = usual.is_some() || is_key && (one.has_name() || !one.is_own());
        if !is_read || seen.contains(one.key()) || one.is_own() && left == 0 {
            continue;
        }
        left -= usize::from(one.is_own());
        seen.insert(one.key().to_owned());
        all.push(one);
    }
    for (at, one) in standard.iter().enumerate() {
        if seen.contains(one.key()) {
            continue;
        }
        let place = at.checked_sub(1).map_or(0, |before| {
            let before = standard[before].key();
            let found = all.iter().position(|one: &One| one.key() == before);
            found.map_or(all.len(), |found| found + 1)
        });
        all.insert(place, one.clone());
    }
    change(standard, true, &mut all, |_| ());
    all
}

/// Whether it is there for who uses this version now, `own` saying whether anything own is.
fn knows<One: Keyed>(standard: &[One], own: bool, one: &One) -> bool {
    usual(standard, one.key()).is_some() || one.is_own() && own
}

/// Changes those that are [known](knows). All others keep their places, and what is
/// fixed stays at the beginning and at the end as in the standard.
fn change<One: Keyed, Answer>(
    standard: &[One],
    own: bool,
    all: &mut Vec<One>,
    how: impl FnOnce(&mut Vec<One>) -> Answer,
) -> Answer {
    let places = std::mem::take(all).into_iter().enumerate();
    let (known, others): (Vec<_>, Vec<_>) = places.partition(|(_, one)| knows(standard, own, one));
    all.extend(known.into_iter().map(|(_, one)| one));
    let answer = how(all);
    let (mut fixed, free): (Vec<_>, Vec<_>) =
        std::mem::take(all).into_iter().partition(Keyed::is_fixed);
    let place = |one: &One| standard.iter().position(|usual| usual.key() == one.key());
    fixed.sort_by_key(place);
    let first = standard.iter().take_while(|one| one.is_fixed()).count();
    let last = fixed.split_off(first.min(fixed.len()));
    all.extend(fixed.into_iter().chain(free).chain(last));
    for (place, one) in others {
        all.insert(place.min(all.len()), one);
    }
    answer
}

/// Puts it at another place, and says whether that is one.
fn put<One: Keyed>(
    standard: &[One],
    own: bool,
    all: &mut Vec<One>,
    key: &str,
    place: usize,
) -> bool {
    let from = all.iter().position(|one| one.key() == key);
    change(standard, own, all, |all| {
        let from = all.iter().position(|one| one.key() == key);
        if let Some(from) = from.filter(|from| !all[*from].is_fixed()) {
            let one = all.remove(from);
            all.insert(place.min(all.len()), one);
        }
    });
    from != all.iter().position(|one| one.key() == key)
}

/// The first key of its kind that nobody has.
fn free_key<'k>(taken: impl Iterator<Item = &'k str>) -> String {
    let taken: HashSet<_> = taken.collect();
    let mut keys = (1..=taken.len() + 1).map(|number| format!("own{number}"));
    let free = keys.find(|key| !taken.contains(key.as_str()));
    free.unwrap_or_default()
}

/// A name as it is kept: one line without characters that nobody sees, blanks as one. `None` when
/// nothing is left to see. What joins two characters, as in some emoji and in Persian, stays between them.
/// It does not cut: how long a name may be say the [`Limits`].
pub fn name(typed: &str) -> Option<String> {
    let joins = |char: char| matches!(char, '\u{200c}' | '\u{200d}');
    let is_seen = |char: &char| {
        !matches!(
            *char,
            '\u{ad}'
                | '\u{61c}'
                | '\u{200b}'
                | '\u{200e}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{feff}'
        )
    };
    // They stand for something in a text, but alone they show nothing.
    let is_empty = |char: char| {
        let fills = matches!(
            char,
            '\u{34f}' | '\u{115f}' | '\u{1160}' | '\u{2800}' | '\u{3164}' | '\u{ffa0}'
        );
        fills || char.is_whitespace() || joins(char) || ('\u{fe00}'..='\u{fe0f}').contains(&char)
    };
    let blank = |char: char| if char.is_control() { ' ' } else { char };
    let typed: Vec<_> = typed.chars().filter(is_seen).map(blank).collect();
    let is_part = |at: usize| {
        let char = typed.get(at);
        char.is_some_and(|char| !char.is_whitespace() && !joins(*char))
    };
    let kept = typed.iter().enumerate().filter(|(at, char)| {
        !joins(**char) || at.checked_sub(1).is_some_and(is_part) && is_part(at + 1)
    });
    let kept: String = kept.map(|(_, char)| *char).collect();
    let words: Vec<_> = kept.split_whitespace().collect();
    kept.chars()
        .any(|char| !is_empty(char))
        .then(|| words.join(" "))
}

impl Arrangement {
    /// As the program has it, until somebody changes something. The program's keys do not begin with
    /// `own`: an own tab or group gets `own1`, `own2` and so on. Of two with the same key the first counts,
    /// and of a command that stands twice in the bar as well.
    pub fn new(tabs: Vec<TabPlan>, mut quick: QuickPlan) -> Self {
        let tabs = standard(tabs);
        quick.commands = once(quick.commands);
        quick.commands.retain(|name| is_name(name));
        let mut new = Self {
            standard: (tabs.clone(), quick.clone()),
            tabs,
            quick,
            limits: Limits::default(),
            offered: None,
            own: true,
        };
        new.one_shows();
        new
    }

    /// Other limits. They come before [`saved`](Self::saved), which leaves out what is more.
    #[must_use]
    pub fn limited(mut self, limits: Limits) -> Self {
        self.limits = limits;
        self
    }

    /// The names of the commands that somebody can choose from. From now on no other gets into a group or
    /// the bar. Without this any name does. An empty one, or one with a control character, is none.
    #[must_use]
    pub fn offering<Name: Into<String>>(mut self, names: impl IntoIterator<Item = Name>) -> Self {
        let names = names.into_iter().map(Into::into);
        self.offered = Some(once(names.filter(|name: &String| is_name(name))));
        self
    }

    /// The same as it was saved the last time. A tab or a group that came with this version shows at its
    /// usual place. What cannot be read is left out: a second one with the same key, an own one without a
    /// name, and what is over the [limits](Self::limited). The program's own bar may be longer than they
    /// say, and then a saved one, too. Without `quick` the bar is the usual one.
    #[must_use]
    pub fn saved(mut self, tabs: Vec<TabPlan>, quick: Option<QuickPlan>) -> Self {
        let reader = Reader {
            limits: self.limits,
            offered: self.offered.as_deref(),
        };
        let (standard, usual) = &self.standard;
        self.tabs = merged(standard, tabs, self.limits.tabs, reader);
        self.quick = quick.map_or_else(
            || usual.clone(),
            |mut quick| {
                quick.commands = reader.commands(quick.commands, &usual.commands);
                quick.commands.truncate(self.most_quick());
                quick
            },
        );
        self.one_shows();
        self
    }

    /// All tabs in their order, to save them: also the hidden ones, and those of another version of the
    /// program.
    pub fn tabs(&self) -> &[TabPlan] {
        &self.tabs
    }

    /// The tabs that this version of the program knows, in their order, also the hidden ones. Their groups
    /// come from [`known_groups`](Self::known_groups).
    pub fn known(&self) -> impl Iterator<Item = &TabPlan> + Clone {
        self.tabs.iter().filter(|tab| self.knows(tab))
    }

    /// The groups of a tab in the same way.
    pub fn known_groups<'s>(
        &'s self,
        tab: &str,
    ) -> impl Iterator<Item = &'s GroupPlan> + Clone + use<'s> {
        let standard = self.usual_groups(tab);
        let tab = self.known().find(|one| one.key == tab);
        let groups = tab.map_or(&[][..], |tab| &tab.groups);
        let own = self.own;
        let is_known = move |group: &&GroupPlan| knows(standard, own, *group);
        groups.iter().filter(is_known)
    }

    fn knows(&self, tab: &TabPlan) -> bool {
        knows(&self.standard.0, self.own, tab)
    }

    fn usual_groups(&self, tab: &str) -> &[GroupPlan] {
        usual(&self.standard.0, tab).map_or(&[], |tab| &tab.groups)
    }

    /// The quick access bar.
    pub fn quick(&self) -> &QuickPlan {
        &self.quick
    }

    /// The most commands that the bar has: a usual one is not cut.
    fn most_quick(&self) -> usize {
        self.limits.quick.max(self.standard.1.commands.len())
    }

    /// Another quick access bar, each command once. Not one with a command that is not
    /// [offered](Self::offering) and was not in it, and not one over the limit, unless it was longer before.
    ///
    /// Whatever is not among its commands is gone from the bar. So one that the program does not know,
    /// from another version of it, has to be handed back with the others, else it is lost.
    pub fn set_quick(&mut self, quick: QuickPlan) -> bool {
        let commands = self.taken(&self.quick.commands, quick.commands, self.limits.quick);
        let is_taken = commands.is_some();
        if let Some(commands) = commands {
            self.quick = QuickPlan { commands, ..quick };
        }
        is_taken
    }

    /// How much somebody can make.
    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// Whether there can be own tabs and groups.
    pub fn allows_own(&self) -> bool {
        self.own
    }

    /// Whether there can be own tabs and groups, for a program where that can be switched off. Then they
    /// stay where they are and are saved, but do not show, and nothing changes them. When no other tab
    /// shows then, the first one that is not fixed does, and it goes on showing when they are back.
    pub fn allow_own(&mut self, own: bool) {
        self.own = own;
        self.one_shows();
    }

    /// The commands that can still be added to an own group, given with its tab, or with `None` to the
    /// quick access bar: those [offered](Self::offering) without what is there. None when it is full.
    pub fn offers(&self, group: Option<(&str, &str)>) -> Vec<&str> {
        let (there, most) = match group {
            None => (&self.quick.commands, self.limits.quick),
            Some((tab, key)) => {
                let mut own = self.known_groups(tab).filter(|group| group.own);
                let Some(group) = own.find(|group| group.key == key) else {
                    return Vec::new();
                };
                (&group.commands, self.limits.commands)
            }
        };
        let offered = self.offered.iter().flatten();
        let offered = offered.filter(|_| there.len() < most);
        let left = offered.filter(|name| !there.contains(name));
        left.map(String::as_str).collect()
    }

    fn taken(&self, before: &[String], new: Vec<String>, most: usize) -> Option<Vec<String>> {
        let is_offered = |name: &String| {
            let offered = self.offered.as_ref();
            is_name(name) && offered.is_none_or(|all| all.contains(name)) || before.contains(name)
        };
        let new = once(new);
        let most = most.max(before.len());
        (new.len() <= most && new.iter().all(is_offered)).then_some(new)
    }

    fn one_shows(&mut self) {
        let places = self.tabs.iter().enumerate();
        let mut free = places.filter(|(_, tab)| self.knows(tab) && !tab.fixed);
        let first = free.clone().next().map(|(at, _)| at);
        if free.all(|(_, tab)| !tab.shown)
            && let Some(first) = first
        {
            self.tabs[first].shown = true;
        }
    }

    /// One that can be changed.
    fn tab_mut(&mut self, key: &str) -> Option<&mut TabPlan> {
        self.known().find(|tab| tab.key == key)?;
        self.tabs.iter_mut().find(|tab| tab.key == key)
    }

    fn group_mut(&mut self, tab: &str, key: &str) -> Option<&mut GroupPlan> {
        self.known_groups(tab).find(|group| group.key == key)?;
        let groups = &mut self.tab_mut(tab)?.groups;
        groups.iter_mut().find(|group| group.key == key)
    }

    /// Changes the known tabs, see [`change`].
    fn change<Answer>(&mut self, how: impl FnOnce(&mut Vec<TabPlan>) -> Answer) -> Answer {
        change(&self.standard.0, self.own, &mut self.tabs, how)
    }

    /// The same for the groups of a known tab.
    fn change_groups<Answer>(
        &mut self,
        tab: &str,
        how: impl FnOnce(&mut Vec<GroupPlan>) -> Answer,
    ) -> Option<Answer> {
        self.tab_mut(tab)?;
        let standard = usual(&self.standard.0, tab).map_or(&[][..], |tab| &tab.groups);
        let tab = self.tabs.iter_mut().find(|one| one.key == tab)?;
        Some(change(standard, self.own, &mut tab.groups, how))
    }

    /// Shows or hides it. The last tab that shows cannot be hidden, and nothing that is fixed.
    pub fn show(&mut self, part: Part<'_>, shown: bool) -> bool {
        let is_other = |tab: &TabPlan| tab.shown && !tab.fixed && part != Part::Tab(&tab.key);
        let is_last = !shown && !self.known().any(is_other);
        let place = match part {
            Part::Tab(_) if is_last => None,
            Part::Tab(key) => self.tab_mut(key).map(|tab| (tab.fixed, &mut tab.shown)),
            Part::Group(tab, key) => {
                let group = self.group_mut(tab, key);
                group.map(|group| (group.fixed, &mut group.shown))
            }
        };
        let place = place.filter(|(is_fixed, _)| shown || !is_fixed);
        place.map(|(_, place)| *place = shown).is_some()
    }

    /// Puts it at this place among all of its kind that are [known](Self::known), the hidden ones too.
    /// Nothing that is fixed, and nothing past what is fixed. Says whether the order is another one now.
    pub fn move_to(&mut self, part: Part<'_>, place: usize) -> bool {
        match part {
            Part::Tab(key) => put(&self.standard.0, self.own, &mut self.tabs, key, place),
            Part::Group(tab, key) => {
                self.known().any(|one| one.key == tab) && {
                    let standard = usual(&self.standard.0, tab);
                    let standard = standard.map_or(&[][..], |tab| &tab.groups);
                    let mut tabs = self.tabs.iter_mut();
                    let tab = tabs.find(|one| one.key == tab);
                    tab.is_some_and(|tab| put(standard, self.own, &mut tab.groups, key, place))
                }
            }
        }
    }

    fn taken_name(&self, typed: &str) -> Option<String> {
        name(typed).filter(|name| name.chars().count() <= self.limits.name)
    }

    /// Gives it a [name](name()), not one that is too long. An empty one gives something of the program its
    /// own back.
    pub fn rename(&mut self, part: Part<'_>, typed: &str) -> bool {
        let new = self.taken_name(typed);
        let is_empty = name(typed).is_none();
        let place = match part {
            Part::Tab(key) => self.tab_mut(key).map(|tab| (tab.own, &mut tab.name)),
            Part::Group(tab, key) => {
                let group = self.group_mut(tab, key);
                group.map(|group| (group.own, &mut group.name))
            }
        };
        match place {
            Some((own, place)) if new.is_some() || !own && is_empty => {
                *place = new;
                true
            }
            _ => false,
        }
    }

    /// Whether there is room for one more own tab.
    pub fn takes_tab(&self) -> bool {
        self.own && self.tabs.iter().filter(|tab| tab.own).count() < self.limits.tabs
    }

    /// Whether there is room for one more own group in this tab.
    pub fn takes_group(&self, tab: &str) -> bool {
        let own = self.known_groups(tab).filter(|group| group.own).count();
        self.own && own < self.limits.groups && self.known().any(|one| one.key == tab)
    }

    /// A new tab with this name at this place among the [known](Self::known) ones. Gives its key, `None`
    /// without a name, with one that is too long, or when there are too many.
    pub fn add_tab(&mut self, typed: &str, place: usize) -> Option<String> {
        let name = self.taken_name(typed).filter(|_| self.takes_tab())?;
        let key = free_key(self.tabs.iter().map(|tab| tab.key.as_str()));
        let tab = TabPlan {
            name: Some(name),
            own: true,
            ..TabPlan::new(key.clone(), [])
        };
        self.change(|tabs| tabs.insert(place.min(tabs.len()), tab));
        Some(key)
    }

    /// A new group with this name in a tab, at this place among the [known](Self::known_groups) ones. Gives
    /// its key, `None` for the same reasons.
    pub fn add_group(&mut self, tab: &str, typed: &str, place: usize) -> Option<String> {
        let name = self.taken_name(typed).filter(|_| self.takes_group(tab))?;
        let groups = &self.known().find(|one| one.key == tab)?.groups;
        let key = free_key(groups.iter().map(|group| group.key.as_str()));
        let group = GroupPlan {
            name: Some(name),
            own: true,
            ..GroupPlan::new(key.clone())
        };
        self.change_groups(tab, |groups| groups.insert(place.min(groups.len()), group));
        Some(key)
    }

    /// Takes away what somebody made.
    pub fn remove(&mut self, part: Part<'_>) -> bool {
        let is_own = match part {
            Part::Tab(key) => self.tab_mut(key).is_some_and(|tab| tab.own),
            Part::Group(tab, key) => self.group_mut(tab, key).is_some_and(|group| group.own),
        };
        match part {
            _ if !is_own => {}
            Part::Tab(key) => {
                self.change(|tabs| tabs.retain(|tab| tab.key != key));
                self.one_shows();
            }
            Part::Group(tab, key) => {
                self.change_groups(tab, |groups| groups.retain(|group| group.key != key));
            }
        }
        is_own
    }

    /// The names of the commands of an own group from now on, each once. Not too many, and none that is not
    /// [offered](Self::offering) and was not in it. As in [`set_quick`](Self::set_quick) one that the
    /// program does not know has to be handed back, else it is lost.
    pub fn fill<Name: Into<String>>(
        &mut self,
        tab: &str,
        group: &str,
        commands: impl IntoIterator<Item = Name>,
    ) -> bool {
        let new = commands.into_iter().map(Into::into).collect();
        let before = self
            .known_groups(tab)
            .find(|one| one.own && one.key == group);
        let new = before.and_then(|one| self.taken(&one.commands, new, self.limits.commands));
        let filled = new.and_then(|new| Some((self.group_mut(tab, group)?, new)));
        filled.map(|(group, new)| group.commands = new).is_some()
    }

    /// Everything as the program has it. Only what this version does not know and what is
    /// [switched off](Self::allow_own) stays, also in the quick access bar as far as there is room. Which
    /// commands are known there says [`offering`](Self::offering); without that none stays.
    pub fn reset(&mut self) {
        let standard = self.standard.0.clone();
        for usual in &standard {
            self.change_groups(&usual.key, |groups| groups.clone_from(&usual.groups));
        }
        self.change(|tabs| {
            let as_usual = |plan: &TabPlan| {
                let now = usual(tabs, &plan.key).map(|now| now.groups.clone());
                TabPlan {
                    groups: now.unwrap_or_default(),
                    ..plan.clone()
                }
            };
            *tabs = standard.iter().map(as_usual).collect();
        });
        let mut quick = self.standard.1.clone();
        let mut room = self.most_quick() - quick.commands.len();
        let now = std::mem::take(&mut self.quick.commands);
        for (place, name) in now.into_iter().enumerate() {
            if room > 0 && !self.knows_command(&name) {
                quick.commands.insert(place.min(quick.commands.len()), name);
                room -= 1;
            }
        }
        self.quick = quick;
        self.one_shows();
    }

    /// Whether a command of the bar is one of this version.
    fn knows_command(&self, name: &String) -> bool {
        let offered = self.offered.as_ref();
        offered.is_none_or(|all| all.contains(name)) || self.standard.1.commands.contains(name)
    }

    /// What a [`reset`](Self::reset) would take away.
    pub fn changed(&self) -> Changed {
        let mut own = Vec::new();
        let mut rest = Vec::new();
        for tab in self.known() {
            if tab.own {
                own.extend(tab.name.clone());
                continue;
            }
            let mut tab = tab.clone();
            tab.groups = Vec::new();
            for group in self.known_groups(&tab.key) {
                if group.own {
                    own.extend(group.name.clone());
                } else {
                    tab.groups.push(group.clone());
                }
            }
            rest.push(tab);
        }
        let mut quick = self.quick.clone();
        quick.commands.retain(|name| self.knows_command(name));
        Changed {
            own,
            arranged: rest != Self::new(self.standard.0.clone(), QuickPlan::default()).tabs,
            quick: quick != self.standard.1,
        }
    }

    /// The key of the tab that shows when the program has this one chosen: it, or the first when it is
    /// hidden or gone. After a change it goes to [`State::replace`](super::State::replace).
    pub fn chosen<'s>(&'s self, key: &'s str) -> &'s str {
        let mut shown = self.known().filter(|tab| tab.shown);
        let first = shown.clone().next().map_or(key, |tab| &tab.key);
        shown
            .find(|tab| tab.key == key)
            .map_or(first, |tab| &tab.key)
    }
}
