//! The tabs, the groups and the commands of a view.

use std::collections::HashSet;

use super::{Arrangement, TabPlan};
use crate::ribbon::command::Command;
use crate::ribbon::group::{Group, Tab};

/// A letter for each of these names that no other has: the first of the name that is free, else the first
/// of the alphabet. `taken` are those of the other tabs and of what stands beside them. An empty text is for
/// one that gets none.
pub fn letters<'n>(names: impl IntoIterator<Item = &'n str>, taken: &str) -> Vec<String> {
    let mut taken: HashSet<char> = taken
        .chars()
        .map(|char| char.to_ascii_uppercase())
        .collect();
    let mut free = |name: &str| {
        let own = name.chars().map(|char| char.to_ascii_uppercase());
        let own = own.filter(char::is_ascii_uppercase);
        let found = own.chain('A'..='Z').find(|char| !taken.contains(char));
        taken.extend(found);
        found.map_or_else(String::new, String::from)
    };
    names.into_iter().map(&mut free).collect()
}

impl Arrangement {
    /// The tabs that show, in their order. An own tab gets a letter that no other has. It keeps it while tabs
    /// move and hide. A title that somebody gave may be cut where the tabs have no room. `taken` are the
    /// letters of what stands beside the tabs.
    ///
    /// `make` is asked for each tab, for the hidden ones and for the own ones as well. **A tab for which it
    /// gives none does not show.** That is right for a key that the program does not know, but an own tab
    /// has a key that the program never knows ([`TabPlan::own`]). [`TabPlan::title`] minds that:
    ///
    /// ```
    /// use rcubes::ribbon::Tab;
    /// use rcubes::ribbon::arrange::{Arrangement, QuickPlan, TabPlan};
    ///
    /// /// The names of the program's own tabs.
    /// fn title(key: &str) -> Option<&'static str> {
    ///     match key {
    ///         "start" => Some("Start"),
    ///         "view" => Some("View"),
    ///         _ => None,
    ///     }
    /// }
    ///
    /// let tabs = ["start", "view"].map(|key| TabPlan::new(key, []));
    /// let mut all = Arrangement::new(tabs.into(), QuickPlan::default());
    /// all.add_tab("My day", 1);
    /// let tabs = all.make_tabs("", |plan| {
    ///     Some(Tab::new(plan.key.clone(), plan.title(title)?))
    /// });
    /// assert_eq!(tabs.len(), 3);
    /// ```
    pub fn make_tabs<T>(
        &self,
        taken: &str,
        mut make: impl FnMut(&TabPlan) -> Option<Tab<T>>,
    ) -> Vec<Tab<T>> {
        let made = self.known().map(|plan| (plan, make(plan)));
        let mut made: Vec<_> = made.collect();
        let mut taken = taken.to_owned();
        for (plan, tab) in &made {
            if let Some(tab) = tab.as_ref().filter(|_| !plan.own) {
                taken.push_str(&tab.letters);
            }
        }
        let mut own: Vec<_> = made.iter_mut().filter(|(plan, _)| plan.own).collect();
        own.sort_by_key(|(plan, _)| (plan.key.len(), plan.key.as_str()));
        let names = own.iter().map(|(plan, _)| plan.name.as_deref());
        let free = letters(names.map(Option::unwrap_or_default), &taken);
        for ((_, tab), letters) in own.into_iter().zip(free) {
            *tab = tab.take().map(|tab| tab.letters(letters));
        }
        let shown = made.into_iter().filter(|(plan, _)| plan.shown);
        let named = shown.filter_map(|(plan, tab)| {
            let mut tab = tab?;
            if let Some(name) = &plan.name {
                tab.title.clone_from(name);
                tab = tab.shrinks();
            }
            Some(tab)
        });
        named.collect()
    }

    /// The groups of a tab that show, in their order. `built_in` gives a group of the program for its key,
    /// `command` a command for its name, both none for what the program does not know. `built_in` is never
    /// asked for an own group.
    ///
    /// The commands of an own group are large, with the letters 01, 02 and so on through the tab. One that
    /// opens something stands only once in a tab, and where the program has it, there, see
    /// [`twice`](Self::twice). An own group without a command does not show.
    pub fn make_groups<'a, Message>(
        &self,
        tab: &str,
        built_in: impl FnMut(&str) -> Option<Group<'a, Message>>,
        command: impl FnMut(&str) -> Option<Command<'a, Message>>,
    ) -> Vec<Group<'a, Message>> {
        self.made(tab, built_in, command).0
    }

    /// The commands of own groups that [`make_groups`](Self::make_groups) leaves out, because the tab has
    /// what they open already: the key of the group and the name of the command.
    pub fn twice<'a, Message>(
        &self,
        tab: &str,
        built_in: impl FnMut(&str) -> Option<Group<'a, Message>>,
        command: impl FnMut(&str) -> Option<Command<'a, Message>>,
    ) -> Vec<(String, String)> {
        self.made(tab, built_in, command).1
    }

    fn made<'a, Message>(
        &self,
        tab: &str,
        mut built_in: impl FnMut(&str) -> Option<Group<'a, Message>>,
        mut command: impl FnMut(&str) -> Option<Command<'a, Message>>,
    ) -> (Vec<Group<'a, Message>>, Vec<(String, String)>) {
        let mut opens = HashSet::new();
        let shown = self.known_groups(tab).filter(|plan| plan.shown);
        let all = shown.map(|plan| {
            let made = (!plan.own).then(|| built_in(&plan.key)).flatten();
            for one in made.iter().flat_map(|group| &group.commands) {
                if one.opens.is_some() {
                    opens.insert(one.name.clone());
                }
            }
            (plan, made)
        });
        // First all of them, because an own group may stand before that of the program.
        let all: Vec<_> = all.collect();
        let mut number = 0;
        let mut groups = Vec::new();
        let mut twice = Vec::new();
        for (plan, made) in all {
            if !plan.own {
                let Some(mut group) = made else {
                    continue;
                };
                if let Some(name) = &plan.name {
                    group.label.clone_from(name);
                }
                groups.push(group);
                continue;
            }
            let mut group = Group::new(plan.name.clone().unwrap_or_default());
            for name in &plan.commands {
                let Some(one) = command(name) else {
                    continue;
                };
                if one.opens.is_some() && !opens.insert(one.name.clone()) {
                    twice.push((plan.key.clone(), name.clone()));
                    continue;
                }
                number += 1;
                // A third digit could not be typed: the first two lead somewhere already.
                let letters = if number < 100 {
                    format!("{number:02}")
                } else {
                    String::new()
                };
                group = group.large(one.letters(letters));
            }
            if !group.commands.is_empty() {
                groups.push(group);
            }
        }
        (groups, twice)
    }

    /// The commands of the quick access bar with the letters 1 to 9, for [`Quick`](crate::ribbon::Quick). Nothing
    /// while the bar is hidden.
    pub fn make_quick<'a, Message>(
        &self,
        mut command: impl FnMut(&str) -> Option<Command<'a, Message>>,
    ) -> Vec<Command<'a, Message>> {
        let names = self.quick.commands.iter().filter(|_| self.quick.shown);
        let commands = names.filter_map(|name| command(name));
        let digits = (1..).map(|number| {
            if number < 10 {
                number.to_string()
            } else {
                String::new()
            }
        });
        let numbered = commands.zip(digits);
        numbered.map(|(one, digit)| one.letters(digit)).collect()
    }
}
