//! Many files and changes that nobody thought of, the same in each run.

use super::*;

struct Numbers(u64);

impl Numbers {
    fn below(&mut self, most: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 33).unwrap_or(0) % most
    }

    fn is(&mut self) -> bool {
        self.below(2) == 0
    }

    fn one<'k>(&mut self, all: &[&'k str]) -> &'k str {
        all[self.below(all.len())]
    }
}

const TABS: [&str; 10] = [
    "file", "start", "home", "view", "help", "about", "later", "own1", "own2", "",
];
const GROUPS: [&str; 8] = ["a", "b", "c", "d", "gone", "own1", "own2", "own\n3"];
const NAMES: [&str; 6] = [
    "",
    "\u{3164}",
    "Mine",
    " a \u{200d}b ",
    "\u{202e}",
    "a name that is too long",
];
const COMMANDS: [&str; 7] = ["cut", "copy", "paste", "undo", "fax", "", "a\tb"];

fn fresh(numbers: &mut Numbers) -> Arrangement {
    let groups = || {
        let [a, b, c, d] = ["a", "b", "c", "d"].map(GroupPlan::new);
        [a.fixed(), b, c, d.fixed()]
    };
    let mut view = TabPlan::new("view", groups());
    view.shown = numbers.is();
    let tabs = vec![
        TabPlan::new("file", []).fixed(),
        TabPlan::new("start", groups()).fixed(),
        TabPlan::new("home", groups()),
        view,
        TabPlan::new("help", []).fixed(),
        TabPlan::new("about", []).fixed(),
    ];
    let usual = QuickPlan::new(
        ["undo", "copy", "cut", "paste"]
            .into_iter()
            .take(numbers.below(5)),
    );
    let all = Arrangement::new(tabs, usual).limited(Limits {
        tabs: 3,
        groups: 2,
        commands: 3,
        quick: 3,
        name: 6,
    });
    if numbers.is() {
        all.offering(["cut", "copy", "paste"])
    } else {
        all
    }
}

fn commands(numbers: &mut Numbers) -> Vec<String> {
    let count = numbers.below(6);
    (0..count)
        .map(|_| numbers.one(&COMMANDS).to_owned())
        .collect()
}

fn a_name(numbers: &mut Numbers) -> Option<String> {
    numbers.is().then(|| numbers.one(&NAMES).to_owned())
}

fn file(numbers: &mut Numbers) -> (Vec<TabPlan>, Option<QuickPlan>) {
    let mut tabs = Vec::new();
    for _ in 0..numbers.below(12) {
        let mut tab = TabPlan::new(numbers.one(&TABS), []);
        for _ in 0..numbers.below(8) {
            let mut group = GroupPlan::new(numbers.one(&GROUPS));
            (group.shown, group.own, group.fixed) = (numbers.is(), numbers.is(), numbers.is());
            (group.name, group.commands) = (a_name(numbers), commands(numbers));
            tab.groups.push(group);
        }
        (tab.shown, tab.own, tab.fixed) = (numbers.is(), numbers.is(), numbers.is());
        tab.name = a_name(numbers);
        tabs.push(tab);
    }
    let mut quick = QuickPlan::new(commands(numbers));
    (quick.shown, quick.below) = (numbers.is(), numbers.is());
    (tabs, numbers.is().then_some(quick))
}

fn order(all: &Arrangement) -> Vec<(&str, Vec<&str>)> {
    let tabs = all.tabs().iter();
    tabs.map(|tab| {
        let groups = tab.groups.iter().map(|group| group.key.as_str());
        (tab.key.as_str(), groups.collect())
    })
    .collect()
}

/// Does something, and says whether that was taken.
fn act(all: &mut Arrangement, numbers: &mut Numbers) -> bool {
    let (tab, group) = (numbers.one(&TABS), numbers.one(&GROUPS));
    let part = if numbers.is() {
        Part::Tab(tab)
    } else {
        Part::Group(tab, group)
    };
    let place = numbers.below(10);
    match numbers.below(9) {
        0 => all.show(part, numbers.is()),
        1 => {
            let before = all.clone();
            let is_moved = all.move_to(part, place);
            assert_eq!(is_moved, order(&before) != order(all), "{part:?} {place}");
            is_moved
        }
        2 => all.rename(part, numbers.one(&NAMES)),
        3 => all.add_tab(numbers.one(&NAMES), place).is_some(),
        4 => all.add_group(tab, numbers.one(&NAMES), place).is_some(),
        5 => all.remove(part),
        6 => all.fill(tab, group, commands(numbers)),
        7 => {
            let mut quick = QuickPlan::new(commands(numbers));
            quick.shown = numbers.is();
            all.set_quick(quick)
        }
        _ => {
            all.allow_own(numbers.is());
            true
        }
    }
}

fn is_whole(all: &Arrangement) {
    let mut seen = HashSet::new();
    assert!(all.tabs().iter().all(|tab| seen.insert(&tab.key)));
    for tab in all.tabs() {
        let mut seen = HashSet::new();
        assert!(tab.groups.iter().all(|group| seen.insert(&group.key)));
    }
    let known: Vec<_> = all.known().collect();
    assert!(known.iter().any(|tab| tab.shown && !tab.fixed));
    assert!(known.iter().all(|tab| tab.shown || !tab.fixed));
    let keys: Vec<_> = known.iter().map(|tab| tab.key.as_str()).collect();
    assert_eq!(keys[..2], ["file", "start"]);
    assert_eq!(keys[keys.len() - 2..], ["help", "about"]);
    for tab in ["start", "home", "view"] {
        let groups: Vec<_> = all.known_groups(tab).collect();
        assert_eq!(groups[0].key, "a");
        assert_eq!(groups[groups.len() - 1].key, "d");
        assert!(groups.iter().all(|group| group.shown || !group.fixed));
    }
}

#[test]
fn whatever_is_in_a_file_and_whatever_is_done_it_stays_whole() {
    let mut numbers = Numbers(0x5eed);
    let mut taken = 0;
    for _ in 0..500 {
        let fresh = fresh(&mut numbers);
        let (tabs, quick) = file(&mut numbers);
        let mut all = fresh.clone().saved(tabs, quick);
        is_whole(&all);
        for _ in 0..12 {
            let before = all.clone();
            let is_taken = act(&mut all, &mut numbers);
            taken += usize::from(is_taken);
            assert!(is_taken || all == before, "refused, it changes nothing");
            is_whole(&all);
            let mut again = fresh
                .clone()
                .saved(all.tabs().to_vec(), Some(all.quick().clone()));
            again.allow_own(all.allows_own());
            assert_eq!(again, all, "saved and read");
        }
        all.reset();
        is_whole(&all);
        assert!(!all.changed().is_any(), "{:?}", all.changed());
    }
    assert!(taken > 1000, "{taken}: most is refused");
}
