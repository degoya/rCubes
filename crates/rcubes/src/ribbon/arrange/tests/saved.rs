//! What is read back: of this version, of another one, and damaged.

use super::*;

fn own_tab(key: &str, name: &str) -> TabPlan {
    let mut tab = TabPlan::new(key, []);
    (tab.own, tab.name) = (true, Some(name.to_owned()));
    tab
}

fn own_group(key: &str, name: &str) -> GroupPlan {
    let mut group = GroupPlan::new(key);
    (group.own, group.name) = (true, Some(name.to_owned()));
    group
}

fn hidden(key: &str) -> GroupPlan {
    let mut group = GroupPlan::new(key);
    group.shown = false;
    group
}

/// The key, with a minus in front of a hidden one.
fn mark(shown: bool, key: &str) -> String {
    format!("{}{key}", if shown { "" } else { "-" })
}

#[test]
fn what_is_saved_comes_back() {
    let mut all = arrangement();
    all.add_tab("Mine", 1);
    all.add_group("own1", "G", 0);
    all.fill("own1", "own1", ["cut", "sort"]);
    all.add_group("view", "Often", 1);
    all.show(Part::Group("view", "zoom"), false);
    all.move_to(Part::Tab("view"), 0);
    all.rename(Part::Tab("home"), "Begin");
    let mut quick = QuickPlan::new(["cut", "undo"]);
    (quick.shown, quick.below) = (true, true);
    all.set_quick(quick);
    let again = arrangement().saved(all.tabs().to_vec(), Some(all.quick().clone()));
    assert_eq!(again, all);
    let twice = again
        .clone()
        .saved(again.tabs().to_vec(), Some(again.quick().clone()));
    assert_eq!(twice, all);
}

#[test]
fn an_update_neither_hides_what_is_new_nor_loses_what_is_gone() {
    let keys = |keys: &[&str]| keys.iter().copied().map(GroupPlan::new).collect::<Vec<_>>();
    let program = vec![
        TabPlan::new(
            "home",
            keys(&["new", "delete", "move", "tags", "find", "speech"]),
        ),
        TabPlan::new("send", keys(&["all"])),
        TabPlan::new("folders", keys(&["new"])),
        TabPlan::new("view", keys(&["show"])),
        TabPlan::new("help", keys(&["about"])),
    ];
    // A version without Folders, Tags and Speech, with things that are gone since.
    let home = vec![
        hidden("find"),
        GroupPlan::new("fax"),
        GroupPlan::new("new"),
        hidden("new"),
        GroupPlan::new("delete"),
        GroupPlan::new("move"),
    ];
    let mut send = TabPlan::new("send", []);
    send.shown = false;
    let old = vec![
        TabPlan::new("help", []),
        TabPlan::new("addins", [GroupPlan::new("store")]),
        TabPlan::new("home", home),
        send,
        TabPlan::new("view", []),
    ];
    let mut all = Arrangement::new(program, QuickPlan::default()).saved(old, None);
    let known: Vec<_> = all.known().map(|tab| mark(tab.shown, &tab.key)).collect();
    assert_eq!(known, ["help", "home", "-send", "folders", "view"]);
    let groups = |all: &Arrangement| -> Vec<_> {
        let groups = all.known_groups("home");
        groups.map(|one| mark(one.shown, &one.key)).collect()
    };
    let expected = ["-find", "speech", "new", "delete", "move", "tags"];
    assert_eq!(groups(&all), expected);
    assert_eq!(super::keys(&all)[1], "addins", "it is saved again");
    assert_eq!(all.tabs()[1].groups, [GroupPlan::new("store")]);

    // A place counts only what can be seen: one up is one up, past what nobody sees.
    assert!(all.move_to(Part::Tab("home"), 0));
    let known: Vec<_> = all.known().map(|tab| tab.key.as_str()).collect();
    assert_eq!(known[..2], ["home", "help"]);
    assert!(all.move_to(Part::Group("home", "new"), 1));
    assert_eq!(groups(&all)[..3], ["-find", "new", "speech"]);
    // It cannot be touched, and a reset does not take it along.
    assert!(!all.show(Part::Tab("addins"), false) && !all.remove(Part::Tab("addins")));
    all.reset();
    assert!(!all.changed().is_any());
    assert!(super::keys(&all).contains(&"addins"));
}

#[test]
fn a_tab_that_nobody_knows_does_not_count_as_one_that_shows() {
    let mut tabs = arrangement().tabs().to_vec();
    tabs.iter_mut().for_each(|tab| tab.shown = false);
    tabs.push(TabPlan::new("later", []));
    let mut all = arrangement().saved(tabs, None);
    let shown = all.known().filter(|tab| tab.shown).count();
    assert_eq!((shown, all.chosen("later")), (1, "home"));
    assert!(!all.show(Part::Tab("home"), false));
    assert!(!all.changed().own.iter().any(|name| name == "later"));
}

#[test]
fn what_was_unknown_is_known_again_as_it_was() {
    let mut first = arrangement();
    first.show(Part::Group("view", "zoom"), false);
    first.move_to(Part::Tab("view"), 0);
    let older = Arrangement::new(vec![TabPlan::new("home", [])], QuickPlan::default());
    let mut older = older.saved(first.tabs().to_vec(), None);
    assert_eq!(older.known().count(), 1);
    assert!(older.add_tab("Mine", 9).is_some());
    let again = arrangement().saved(older.tabs().to_vec(), None);
    assert_eq!(keys(&again), ["view", "home", "own1"]);
    assert_eq!(again.tabs()[..2], first.tabs()[..2]);
}

#[test]
fn a_damaged_file_leaves_the_ribbon_of_the_program() {
    let nameless = |name: Option<&str>| {
        let mut tab = own_tab("own1", "");
        tab.name = name.map(str::to_owned);
        tab
    };
    for (tabs, own) in [
        (vec![], 0),
        (vec![nameless(None)], 0),
        (vec![nameless(Some(" \u{202e}\n"))], 0),
        (vec![own_tab("", "x")], 0),
        (vec![own_tab("own\n1", "x")], 0),
        (vec![own_tab(&"k".repeat(5000), "x")], 0),
        // The program's stay the program's.
        (vec![own_tab("home", "\n"), own_tab("view", "")], 0),
        // The first that can be read counts.
        (
            vec![nameless(None), own_tab("own1", "x"), own_tab("own1", "y")],
            1,
        ),
        (
            (0..500)
                .map(|at| own_tab(&format!("own{at}"), "x"))
                .collect(),
            10,
        ),
    ] {
        let all = arrangement().saved(tabs.clone(), None);
        let made = all.tabs().iter().filter(|tab| tab.own);
        assert_eq!(made.count(), own, "{:?}", tabs.first());
        let usual: Vec<_> = all.tabs().iter().filter(|tab| !tab.own).cloned().collect();
        assert_eq!(usual, arrangement().tabs(), "{:?}", tabs.first());
    }
}

#[test]
fn names_groups_and_commands_are_held_to_their_limits() {
    let mut tab = own_tab("own1", &"ä".repeat(5000));
    let mut group = own_group("own1", " a\u{202e}b\r\n c ");
    let more = (0..20).map(|at| format!("c{at}"));
    let names = ["", "sort", "sort", "a\tb"].map(str::to_owned);
    group.commands = names.into_iter().chain(more.clone()).collect();
    tab.groups = (2..30)
        .map(|at| own_group(&format!("own{at}"), "x"))
        .collect();
    tab.groups.insert(0, group);
    let mut quick = QuickPlan::new(["cut", "cut", ""]);
    quick.commands.extend(more);
    let all = arrangement().saved(vec![tab], Some(quick));
    let own = &all.tabs()[2];
    assert_eq!(
        own.key, "own1",
        "what the program has comes first when nothing is before it"
    );
    let name = own.name.as_deref().expect("a name");
    assert_eq!(name.chars().count(), 30);
    assert_eq!(own.groups.len(), 8);
    assert_eq!(own.groups[0].name.as_deref(), Some("ab c"));
    assert_eq!(own.groups[0].commands.len(), 12);
    assert_eq!(own.groups[0].commands[..2], ["sort", "c0"]);
    assert_eq!(all.quick().commands.len(), 16);
    assert_eq!(all.quick().commands[..2], ["cut", "c0"]);
}

#[test]
fn an_emptied_bar_stays_empty_and_without_one_it_is_the_usual() {
    let empty = QuickPlan::new([""; 0]);
    let all = arrangement().saved(Vec::new(), Some(empty));
    assert!(all.quick().commands.is_empty());
    let all = arrangement().saved(Vec::new(), None);
    assert_eq!(all.quick().commands, ["undo"]);
}

#[test]
fn without_a_bar_in_the_file_it_is_the_usual_one() {
    let mut all = arrangement();
    assert!(all.set_quick(QuickPlan::new(["cut"])));
    let all = all.saved(Vec::new(), None);
    assert_eq!(all.quick().commands, ["undo"]);
}

#[test]
fn a_reset_keeps_the_commands_of_another_version_in_the_bar() {
    let bar = QuickPlan::new(["fax", "cut", "pager"]);
    let fresh = arrangement().offering(["cut"]);
    let mut all = fresh.saved(Vec::new(), Some(bar));
    assert!(all.changed().quick);
    all.reset();
    assert_eq!(all.quick().commands, ["fax", "undo", "pager"]);
    assert!(!all.changed().is_any());
    // Whoever does not hand them back takes them out.
    assert!(all.set_quick(QuickPlan::new(["undo"])));
    assert!(!all.changed().is_any());
}
