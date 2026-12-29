use super::*;
use crate::icon::Icon;
use crate::ribbon::{Command, Group, Tab};

mod limits;
mod live;
mod random;
mod saved;

fn arrangement() -> Arrangement {
    let groups = |keys: [&str; 2]| keys.map(GroupPlan::new);
    let tabs = vec![
        TabPlan::new("home", groups(["new", "delete"])),
        TabPlan::new("view", groups(["show", "zoom"])),
    ];
    Arrangement::new(tabs, QuickPlan::new(["undo"]))
}

fn keys(arrangement: &Arrangement) -> Vec<&str> {
    let tabs = arrangement.tabs().iter();
    tabs.map(|tab| tab.key.as_str()).collect()
}

fn command(name: &str) -> Option<Command<'static, ()>> {
    let command = Command::new(name.to_owned(), name, Icon::Info, Some(()));
    match name {
        "unknown" => None,
        "sort" => Some(command.menu("Sort", Vec::new)),
        _ => Some(command),
    }
}

fn made(arrangement: &Arrangement, tab: &str) -> Vec<(String, Vec<(String, String)>)> {
    let built_in = |key: &str| (key != "unknown").then(|| Group::new(key).stack(command("sort")));
    let groups = arrangement.make_groups(tab, built_in, command);
    let commands = |group: Group<'_, ()>| {
        let commands = group.commands.into_iter();
        let commands = commands.map(|one| (one.name.to_string(), one.letters));
        (group.label, commands.collect())
    };
    groups.into_iter().map(commands).collect()
}

fn pair(name: &str, letters: &str) -> (String, String) {
    (name.to_owned(), letters.to_owned())
}

#[test]
fn what_is_new_shows_at_its_place_and_nothing_unknown_is_lost() {
    let mut later = TabPlan::new("later", [GroupPlan::new("unknown")]);
    later.shown = false;
    let mut home = TabPlan::new("home", [GroupPlan::new("delete")]);
    home.groups[0].shown = false;
    let saved = vec![later.clone(), home.clone(), home];
    let arrangement = arrangement().saved(saved, None);
    assert_eq!(keys(&arrangement), ["later", "home", "view"]);
    assert_eq!(arrangement.tabs()[0], later);
    let groups: Vec<_> = arrangement.tabs()[1].groups.iter().collect();
    let groups: Vec<_> = groups
        .iter()
        .map(|one| (one.key.as_str(), one.shown))
        .collect();
    assert_eq!(groups, [("new", true), ("delete", false)]);
}

#[test]
fn one_tab_always_shows() {
    let mut all = arrangement();
    assert!(all.show(Part::Tab("home"), false));
    assert!(!all.show(Part::Tab("view"), false));
    assert_eq!((all.chosen("home"), all.chosen("view")), ("view", "view"));
    let own = all.add_tab("Mine", 0).expect("a tab");
    assert!(all.show(Part::Tab("view"), false));
    assert!(all.remove(Part::Tab(&own)));
    assert!(all.tabs()[0].shown, "{:?}", all.tabs());
}

#[test]
fn only_what_somebody_made_can_go_or_be_filled() {
    let mut all = arrangement();
    assert!(!all.remove(Part::Tab("home")) && !all.fill("home", "new", ["sort"]));
    assert!(!all.remove(Part::Group("home", "new")));
    assert!(!all.move_to(Part::Tab("nobody"), 0) && all.move_to(Part::Tab("home"), 9));
    assert_eq!(keys(&all), ["view", "home"]);
    assert_eq!(all.add_tab(" \u{200b}\n", 0), None);
    for number in 1..=10 {
        assert_eq!(all.add_tab("Mine", 99), Some(format!("own{number}")));
    }
    assert_eq!(all.add_tab("Mine", 0), None);
    assert!(all.remove(Part::Tab("own3")));
    assert_eq!(all.add_tab("Mine", 0).as_deref(), Some("own3"));
}

#[test]
fn a_name_is_one_line_of_what_is_seen() {
    assert_eq!(name(" My\n\u{202e} tab ").as_deref(), Some("My tab"));
    assert_eq!(name(" a\u{202e}b\r\n c\u{ad} ").as_deref(), Some("ab c"));
    assert_eq!(name("\u{feff} \t"), None);
    // What joins others stays between them, and nowhere else.
    let family = "\u{1f468}\u{200d}\u{1f467}";
    let persian = "\u{645}\u{6cc}\u{200c}\u{62e}";
    assert_eq!(name(family).as_deref(), Some(family));
    assert_eq!(name(persian).as_deref(), Some(persian));
    let around = "\u{200d}a\u{200d} \u{200c}b\u{200d}\u{200d}c\u{200c}";
    assert_eq!(name(around).as_deref(), Some("a bc"));
    for empty in ["\u{3164}", "\u{2800} \u{ffa0}", "\u{200d}", "\u{fe0f}"] {
        assert_eq!(name(empty), None, "{empty:?}");
    }
    let mut all = arrangement();
    assert!(all.rename(Part::Tab("home"), "Begin"));
    assert!(all.changed().arranged);
    assert!(all.rename(Part::Tab("home"), ""));
    assert!(!all.changed().is_any());
    let own = all.add_tab("Mine", 0).expect("a tab");
    assert!(!all.rename(Part::Tab(&own), " "));
}

#[test]
fn a_reset_names_what_goes() {
    let mut all = arrangement();
    all.add_tab("Mine", 0);
    all.add_group("home", "Often", 0);
    let mut quick = all.quick().clone();
    quick.shown = true;
    assert!(all.set_quick(quick));
    let changed = all.changed();
    assert_eq!(changed.own, ["Mine", "Often"]);
    assert!(!changed.arranged && changed.quick);
    all.reset();
    assert_eq!(all, arrangement());
}

#[test]
fn own_tabs_have_letters_that_nobody_has_and_keep_them() {
    let mut all = arrangement();
    all.add_tab("Files", 0);
    all.add_tab("Häuser", 0);
    let letters = |all: &Arrangement| {
        let make = |plan: &TabPlan| {
            let tab = Tab::new(plan.key.clone(), plan.key.clone());
            Some(tab.letters(if plan.own { "" } else { &plan.key[..1] }))
        };
        let tabs = all.make_tabs("F", make).into_iter();
        tabs.map(|tab| (tab.title, tab.letters)).collect::<Vec<_>>()
    };
    let own = [pair("Files", "I"), pair("Häuser", "U")];
    assert!(
        own.iter().all(|one| letters(&all).contains(one)),
        "{:?}",
        letters(&all)
    );
    assert!(all.move_to(Part::Tab("own1"), 3) && all.show(Part::Tab("home"), false));
    let expected = [own[1].clone(), pair("view", "V"), own[0].clone()];
    assert_eq!(letters(&all), expected);
}

#[test]
fn own_groups_have_numbers_and_what_opens_stands_once() {
    let mut all = arrangement();
    let group = all.add_group("home", "Often", 0).expect("a group");
    all.add_group("home", "Empty", 9);
    assert!(all.fill("home", &group, ["cut", "unknown", "sort", "copy", "cut"]));
    let own = &all.tabs()[0].groups[0].commands;
    assert_eq!(
        *own,
        ["cut", "unknown", "sort", "copy"],
        "it stays for another version"
    );
    let often = vec![pair("cut", "01"), pair("copy", "02")];
    let built_in = |name: &str| (name.to_owned(), vec![pair("sort", "")]);
    let expected = [
        ("Often".to_owned(), often),
        built_in("new"),
        built_in("delete"),
    ];
    assert_eq!(made(&all, "home"), expected);
    // Hidden, it leaves the command to the own group.
    all.show(Part::Group("home", "new"), false);
    all.show(Part::Group("home", "delete"), false);
    assert_eq!(made(&all, "home")[0].1[1], pair("sort", "02"));
    assert!(made(&all, "nobody").is_empty());
}

#[test]
fn the_quick_access_bar_has_digits() {
    let mut all = arrangement();
    assert!(all.make_quick(command).is_empty());
    let mut quick = all.quick().clone();
    quick.shown = true;
    quick.commands = (0..11).map(|number| format!("c{number}")).collect();
    quick.commands.insert(1, "unknown".to_owned());
    assert!(all.set_quick(quick));
    let commands = all.make_quick(command).into_iter();
    let letters: Vec<_> = commands.map(|one| one.letters).collect();
    assert_eq!(
        letters,
        ["1", "2", "3", "4", "5", "6", "7", "8", "9", "", ""]
    );
}

#[test]
fn an_own_tab_has_a_title_although_no_program_knows_its_key() {
    let usual = |key: &str| (key == "home").then_some("Start");
    let mut tab = TabPlan::new("home", []);
    assert_eq!(tab.title(usual).as_deref(), Some("Start"));
    tab.name = Some("Mine".to_owned());
    assert_eq!(tab.title(usual).as_deref(), Some("Mine"));
    // One of a newer program, whatever somebody called it there.
    tab.key = "later".to_owned();
    assert_eq!(tab.title(usual), None);
    tab.own = true;
    assert_eq!(tab.title(usual).as_deref(), Some("Mine"));
}
