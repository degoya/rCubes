//! What somebody can do and what not, and the way back from each change.

use super::*;

fn groups<'a>(all: &'a Arrangement, tab: &str) -> Vec<&'a str> {
    all.known_groups(tab)
        .map(|group| group.key.as_str())
        .collect()
}

fn refused(all: &mut Arrangement, change: impl FnOnce(&mut Arrangement) -> bool, what: &str) {
    let before = all.clone();
    assert!(!change(all), "{what}");
    assert_eq!(*all, before, "{what}: nothing changed");
}

#[test]
fn an_own_tab_is_made_filled_ordered_renamed_and_removed() {
    let mut all = arrangement();
    assert_eq!(all.add_tab("  My\tday ", 1).as_deref(), Some("own1"));
    assert_eq!(all.tabs()[1].name.as_deref(), Some("My day"));
    assert_eq!(all.add_group("own1", "Answers", 0).as_deref(), Some("own1"));
    assert_eq!(all.add_group("own1", "First", 0).as_deref(), Some("own2"));
    assert_eq!(groups(&all, "own1"), ["own2", "own1"]);
    let group = Part::Group("own1", "own1");
    assert!(all.fill("own1", "own1", ["open", "send"]));
    assert!(all.rename(group, "Send on") && all.move_to(group, 0));
    assert!(all.rename(Part::Tab("own1"), "Tour"));
    assert_eq!(all.changed().own, ["Tour"]);
    assert!(!all.changed().arranged, "the program's are as before");
    let own = &all.tabs()[1];
    assert_eq!(own.name.as_deref(), Some("Tour"));
    assert_eq!(own.groups[0].name.as_deref(), Some("Send on"));
    assert_eq!(own.groups[0].commands, ["open", "send"]);
    assert!(all.remove(group));
    assert_eq!(groups(&all, "own1"), ["own2"]);
    assert!(all.remove(Part::Tab("own1")));
    assert_eq!(all, arrangement());
}

#[test]
fn each_change_has_its_way_back() {
    let mut all = arrangement();
    let zoom = Part::Group("view", "zoom");
    let home = Part::Tab("home");
    assert!(all.show(zoom, false) && all.changed().arranged && all.show(zoom, true));
    assert!(all.move_to(zoom, 0) && all.changed().arranged && all.move_to(zoom, 1));
    assert!(all.rename(zoom, "Size") && all.changed().arranged && all.rename(zoom, ""));
    assert!(all.show(home, false) && all.changed().arranged && all.show(home, true));
    assert!(all.move_to(home, 1) && all.changed().arranged && all.move_to(home, 0));
    let mut quick = all.quick().clone();
    quick.below = true;
    assert!(all.set_quick(quick) && all.changed().quick);
    assert!(all.set_quick(QuickPlan::new(["undo"])));
    assert!(!all.changed().is_any());
    assert_eq!(all, arrangement());
}

#[test]
fn what_is_not_there_or_has_no_right_name_is_refused() {
    let mut all = arrangement();
    all.add_tab("A", 9);
    all.add_group("own1", "G", 9);
    let long = "x".repeat(31);
    refused(&mut all, |all| all.add_tab(&long, 0).is_some(), "long");
    refused(
        &mut all,
        |all| all.add_group("own2", "B", 0).is_some(),
        "tab",
    );
    for part in [
        Part::Tab("own2"),
        Part::Group("own1", "own2"),
        Part::Group("home", "own1"),
        Part::Group("home", "zoom"),
    ] {
        refused(&mut all, |all| all.show(part, false), "show");
        refused(&mut all, |all| all.move_to(part, 0), "move");
        refused(&mut all, |all| all.rename(part, "B"), "rename");
        refused(&mut all, |all| all.remove(part), "remove");
    }
    for part in [Part::Tab("own1"), Part::Group("own1", "own1")] {
        refused(&mut all, |all| all.rename(part, &long), "long");
        refused(&mut all, |all| all.rename(part, " \u{200b}\n"), "empty");
    }
    refused(
        &mut all,
        |all| all.rename(Part::Tab("home"), &long),
        "a long name does not take the given one away",
    );
    refused(&mut all, |all| all.fill("own1", "own2", ["a"]), "fill");
}

#[test]
fn the_limits_hold() {
    let mut all = arrangement();
    for _ in 0..10 {
        assert!(all.takes_tab() && all.add_tab("T", 99).is_some());
    }
    assert!(!all.takes_tab() && all.add_tab("T", 0).is_none());
    for _ in 0..8 {
        assert!(all.takes_group("own3") && all.add_group("own3", "G", 99).is_some());
    }
    assert!(!all.takes_group("own3") && all.add_group("own3", "G", 0).is_none());
    assert!(all.takes_group("home") && !all.takes_group("nobody"));
    let names: Vec<_> = (0..17).map(|at| format!("c{at}")).collect();
    assert!(all.fill("own3", "own1", names[..12].to_vec()));
    refused(
        &mut all,
        |all| all.fill("own3", "own1", names[..13].to_vec()),
        "13",
    );
    assert!(all.set_quick(QuickPlan::new(names[..16].to_vec())));
    refused(
        &mut all,
        |all| all.set_quick(QuickPlan::new(names.clone())),
        "17",
    );
}

#[test]
fn a_program_sets_its_own_limits() {
    let mut limits = Limits::default();
    (limits.tabs, limits.groups, limits.commands) = (1, 0, 1);
    (limits.quick, limits.name) = (1, 3);
    let mut all = arrangement().limited(limits);
    assert_eq!(all.limits(), limits);
    assert!(all.add_tab("Four", 0).is_none() && all.add_tab("Äöü", 0).is_some());
    assert!(!all.takes_tab() && !all.takes_group("home"));
    assert!(!all.set_quick(QuickPlan::new(["a", "b"])));
    assert!(all.set_quick(QuickPlan::new(["a", "a"])), "it is only one");
}

#[test]
fn only_what_is_offered_can_be_added_but_nothing_there_is_lost() {
    let mut all = arrangement().offering(["cut", "copy", "paste", "copy"]);
    assert_eq!(all.offers(None), ["cut", "copy", "paste"]);
    all.add_group("home", "Mine", 0);
    let mine = Some(("home", "own1"));
    assert_eq!(all.offers(Some(("home", "new"))), [""; 0], "not own");
    refused(&mut all, |all| all.fill("home", "own1", ["fax"]), "fax");
    assert!(all.fill("home", "own1", ["copy"]));
    assert_eq!(all.offers(mine), ["cut", "paste"]);

    // From another version: it stays, moves with the others and can go.
    let mut tabs = all.tabs().to_vec();
    tabs[0].groups[0].commands.insert(0, "fax".to_owned());
    let mut all = all.saved(tabs, None);
    assert!(all.fill("home", "own1", ["copy", "fax", "cut"]));
    assert!(all.fill("home", "own1", ["copy", "cut"]));
    refused(
        &mut all,
        |all| all.fill("home", "own1", ["copy", "fax"]),
        "again",
    );
    // "undo" stood in the bar before.
    assert!(all.set_quick(QuickPlan::new(["cut", "undo"])));
    refused(
        &mut all,
        |all| all.set_quick(QuickPlan::new(["fax"])),
        "fax",
    );
    let limits = Limits {
        quick: 2,
        ..Limits::default()
    };
    assert!(all.limited(limits).offers(None).is_empty(), "it is full");
}

#[test]
fn what_is_fixed_shows_and_keeps_its_place() {
    let of_home = [GroupPlan::new("a").fixed(), GroupPlan::new("b")];
    let tabs = vec![
        TabPlan::new("file", []).fixed(),
        TabPlan::new("home", of_home),
        TabPlan::new("view", []),
        TabPlan::new("help", []).fixed(),
    ];
    let mut all = Arrangement::new(tabs, QuickPlan::default());
    for part in [
        Part::Tab("file"),
        Part::Tab("help"),
        Part::Group("home", "a"),
    ] {
        refused(&mut all, |all| all.show(part, false), "hide");
        refused(&mut all, |all| all.move_to(part, 1), "move");
        assert!(all.show(part, true), "it does");
    }
    assert!(all.move_to(Part::Tab("view"), 0) && !all.move_to(Part::Tab("home"), 9));
    assert_eq!(keys(&all), ["file", "view", "home", "help"]);
    assert!(all.add_tab("Mine", 0).is_some() && all.add_tab("Yours", 99).is_some());
    assert_eq!(keys(&all), ["file", "own1", "view", "home", "own2", "help"]);
    assert!(all.add_group("home", "Mine", 0).is_some());
    assert_eq!(groups(&all, "home"), ["a", "own1", "b"]);

    // Beside them one shows always.
    assert!(all.remove(Part::Tab("own1")) && all.remove(Part::Tab("own2")));
    assert!(all.show(Part::Tab("home"), false));
    refused(&mut all, |all| all.show(Part::Tab("view"), false), "last");

    // Neither does a file move or hide them.
    let mut tabs = all.tabs().to_vec();
    tabs.reverse();
    for tab in &mut tabs {
        (tab.shown, tab.fixed) = (false, !tab.fixed);
    }
    let all = all.saved(tabs, None);
    assert_eq!(keys(&all), ["file", "home", "view", "help"]);
    let shown: Vec<_> = all.tabs().iter().map(|tab| tab.shown).collect();
    assert_eq!(shown, [true, true, false, true]);
    let fixed: Vec<_> = all.tabs().iter().map(|tab| tab.fixed).collect();
    assert_eq!(fixed, [true, false, false, true]);
}

#[test]
fn switched_off_nothing_own_shows_and_all_of_it_stays() {
    let mut all = arrangement();
    all.add_tab("Customers", 0);
    all.add_group("own1", "G", 0);
    all.fill("own1", "own1", ["open"]);
    all.add_group("home", "Mine", 1);
    let made = all.clone();

    all.allow_own(false);
    assert!(!all.allows_own() && !all.changed().is_any());
    let known: Vec<_> = all.known().map(|tab| tab.key.as_str()).collect();
    assert_eq!(known, ["home", "view"]);
    assert_eq!(groups(&all, "home"), ["new", "delete"]);
    assert_eq!(all.chosen("own1"), "home");
    refused(&mut all, |all| all.add_tab("x", 0).is_some(), "add");
    refused(
        &mut all,
        |all| all.add_group("home", "x", 0).is_some(),
        "add",
    );
    for part in [Part::Tab("own1"), Part::Group("home", "own1")] {
        refused(&mut all, |all| all.rename(part, "x"), "rename");
        refused(&mut all, |all| all.remove(part), "remove");
        refused(&mut all, |all| all.show(part, false), "show");
    }
    refused(&mut all, |all| all.fill("home", "own1", ["open"]), "fill");
    assert_eq!(self::made(&all, "home").len(), 2);

    // Changed and put back in the meantime, what is own is not touched.
    assert!(all.move_to(Part::Group("home", "delete"), 0));
    assert!(all.show(Part::Tab("view"), false) && all.move_to(Part::Tab("view"), 0));
    assert_eq!(all.known().next().map(|tab| tab.key.as_str()), Some("view"));
    all.reset();
    all.allow_own(true);
    assert_eq!(all, made);
}

#[test]
fn switched_off_a_tab_of_the_program_shows_even_when_all_were_hidden() {
    let mut all = arrangement();
    all.add_tab("Only", 9);
    assert!(all.show(Part::Tab("home"), false) && all.show(Part::Tab("view"), false));
    refused(&mut all, |all| all.show(Part::Tab("own1"), false), "last");
    all.allow_own(false);
    assert!(all.known().next().is_some_and(|tab| tab.shown));
}

fn with_fixed(fixed: &[&str], others: &[&str], last: &[&str]) -> Arrangement {
    let some = |keys: &[&str], fixed: bool| -> Vec<TabPlan> {
        let tabs = keys.iter().map(|key| TabPlan::new(*key, []));
        tabs.map(|tab| if fixed { tab.fixed() } else { tab })
            .collect()
    };
    let tabs = [some(fixed, true), some(others, false), some(last, true)].concat();
    Arrangement::new(tabs, QuickPlan::default())
}

#[test]
fn several_fixed_ones_stay_together() {
    let mut all = with_fixed(&["a", "b"], &["x", "y"], &["m", "n"]);
    let before = all.clone();
    assert!(all.move_to(Part::Tab("x"), 9));
    assert_eq!(keys(&all), ["a", "b", "y", "x", "m", "n"]);
    assert!(all.move_to(Part::Tab("x"), 0));
    assert_eq!(all, before);
    for place in 0..8 {
        assert_eq!(all.add_tab("O", place).as_deref(), Some("own1"));
        let own = keys(&all).iter().position(|key| *key == "own1");
        assert_eq!(own, Some(place.clamp(2, 4)));
        assert!(!all.changed().arranged, "{place}");
        all.allow_own(false);
        let known: Vec<_> = all.known().map(|tab| tab.key.as_str()).collect();
        assert_eq!(known, ["a", "b", "x", "y", "m", "n"]);
        all.allow_own(true);
        let again = before.clone().saved(all.tabs().to_vec(), None);
        assert_eq!(again, all, "{place}");
        assert!(all.remove(Part::Tab("own1")));
        assert_eq!(all, before, "{place}");
    }
    refused(&mut all, |all| all.move_to(Part::Tab("nobody"), 0), "none");
}

#[test]
fn a_fixed_one_among_others_is_not_fixed() {
    let tabs = vec![
        TabPlan::new("x", [GroupPlan::new("p"), GroupPlan::new("q").fixed()]),
        TabPlan::new("a", []).fixed(),
        TabPlan::new("b", []).fixed(),
        TabPlan::new("y", []),
        TabPlan::new("x", []),
    ];
    let mut all = Arrangement::new(tabs, QuickPlan::new(["undo", "undo"]));
    assert_eq!(keys(&all), ["x", "a", "b", "y"], "each key once");
    assert_eq!(all.quick().commands, ["undo"]);
    assert!(!all.changed().is_any());
    assert!(all.move_to(Part::Tab("x"), 9) && all.move_to(Part::Tab("a"), 9));
    assert_eq!(keys(&all), ["b", "y", "x", "a"]);
    assert!(!all.move_to(Part::Group("x", "p"), 1), "q is at the end");
    all.reset();
    assert!(!all.changed().is_any());
}

#[test]
fn only_what_changes_the_order_has_moved() {
    let mut all = with_fixed(&["a"], &["x", "y"], &["m"]);
    for (key, place) in [("x", 0), ("x", 1), ("y", 2), ("y", 3), ("y", 9)] {
        refused(&mut all, |all| all.move_to(Part::Tab(key), place), key);
    }
    let mut all = arrangement();
    let new = Part::Group("home", "new");
    refused(&mut all, |all| all.move_to(new, 0), "it is there");
    assert!(all.move_to(new, 1));
}

#[test]
fn a_usual_bar_over_the_limit_can_be_changed() {
    let names: Vec<_> = (0..20).map(|at| format!("c{at}")).collect();
    let usual = QuickPlan::new(names[..17].to_vec());
    let fresh = Arrangement::new(vec![TabPlan::new("home", [])], usual.clone());
    let mut all = fresh.clone();
    let mut shown = usual.clone();
    shown.shown = true;
    assert!(all.set_quick(shown.clone()));
    let again = fresh.saved(Vec::new(), Some(shown));
    assert_eq!(again, all, "a file does not cut it");
    refused(
        &mut all,
        |all| all.set_quick(QuickPlan::new(names[..18].to_vec())),
        "one more",
    );
    assert!(all.set_quick(QuickPlan::new(names[..15].to_vec())));
    refused(&mut all, |all| all.set_quick(usual), "it was over before");
}

#[test]
fn a_program_that_offers_nothing_takes_nothing() {
    let mut all = arrangement().offering([""; 0]);
    all.add_group("home", "Mine", 0);
    refused(&mut all, |all| all.fill("home", "own1", ["cut"]), "cut");
    refused(
        &mut all,
        |all| all.set_quick(QuickPlan::new(["undo", "cut"])),
        "cut",
    );
}

#[test]
fn a_long_name_of_a_command_is_one_as_well() {
    let long = "c".repeat(200);
    for offers in [false, true] {
        let fresh = if offers {
            arrangement().offering([long.clone()])
        } else {
            arrangement()
        };
        let mut all = fresh.clone();
        assert_eq!(all.offers(None).len(), usize::from(offers));
        all.add_group("home", "Mine", 0);
        assert!(all.fill("home", "own1", [long.clone()]));
        assert_eq!(
            all.tabs()[0].groups[0].commands,
            std::slice::from_ref(&long)
        );
        assert!(all.set_quick(QuickPlan::new([long.clone()])));
        let again = fresh.saved(all.tabs().to_vec(), Some(all.quick().clone()));
        assert_eq!(again, all);
        refused(&mut all, |all| all.fill("home", "own1", [""]), "empty");
        refused(&mut all, |all| all.fill("home", "own1", ["a\nb"]), "line");
    }
}

#[test]
fn a_tab_with_a_name_of_somebody_may_be_cut() {
    let mut all = arrangement();
    all.rename(Part::Tab("home"), "A name that is quite long");
    let tabs = all.make_tabs("", |plan| {
        Some(Tab::new(plan.key.clone(), plan.key.clone()))
    });
    let shrinks: Vec<_> = tabs.iter().map(|tab| tab.shrinks).collect();
    assert_eq!(shrinks, [true, false]);
}
