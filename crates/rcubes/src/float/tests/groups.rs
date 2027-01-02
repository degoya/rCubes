//! The choice with a search whose list has groups, pictures and details.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use iced_widget::column;

use super::*;
use crate::float::Combo;

#[derive(Debug, Clone)]
struct Show {
    number: usize,
    group: &'static str,
    name: String,
}

impl PartialEq for Show {
    fn eq(&self, other: &Self) -> bool {
        self.number == other.number
    }
}

impl std::fmt::Display for Show {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(&self.name)
    }
}

fn show(number: usize, group: &'static str, name: &str) -> Show {
    Show {
        number,
        group,
        name: name.to_owned(),
    }
}

struct App {
    all: Vec<Show>,
    chosen: Option<usize>,
    at: Option<&'static str>,
    /// The pictures that somebody asked for.
    asked: Rc<RefCell<Vec<usize>>>,
}

fn view(app: &App) -> Element<'_, Show> {
    let chosen = app.chosen.and_then(|number| {
        let mut all = app.all.iter();
        all.find(|show| show.number == number).cloned()
    });
    let combo = Combo::new("Show", &app.all, chosen, |show| show)
        .empty("Nothing found")
        .groups(|show: &Show| show.group.to_owned())
        .details(|show: &Show| format!("no {}", show.number))
        .pictures((48.0, 27.0), |show: &Show| {
            app.asked.borrow_mut().push(show.number);
            (show.number > 0).then(|| space().width(48).height(27).into())
        })
        .width(260);
    Window::new(column![combo].padding(10)).into()
}

fn rig(all: Vec<Show>, chosen: Option<usize>) -> Rig<App, Show> {
    load_icons();
    let app = App {
        all,
        chosen,
        at: None,
        asked: Rc::default(),
    };
    let update = |app: &mut App, show: Show| {
        (app.chosen, app.at) = (Some(show.number), Some(show.group));
        Task::none()
    };
    let mut rig = Rig::new(app, view, update, (400.0, 420.0));
    rig.named(Named::Tab);
    rig
}

/// The same one stands in two groups.
fn few() -> Vec<Show> {
    vec![
        show(0, "", "Empty"),
        show(3, "Favourites", "Ring"),
        show(1, "Lights", "Nebula"),
        show(3, "Lights", "Ring"),
        show(2, "Tunnels", "Light tunnel"),
    ]
}

/// Whether these words are in sight.
fn shows(rig: &mut Rig<App, Show>, words: &str) -> bool {
    rig.texts().iter().any(|(text, _)| text == words)
}

fn rows(rig: &mut Rig<App, Show>) -> Vec<(String, String)> {
    let rows = of_role(rig, Role::ListItem).into_iter();
    rows.map(|row| (row.info.label, row.info.description.unwrap_or_default()))
        .collect()
}

fn on(rig: &mut Rig<App, Show>) -> Option<(String, Option<(usize, usize)>)> {
    let mut rows = of_role(rig, Role::ListItem).into_iter();
    let row = rows.find(|row| row.focused)?;
    Some((row.info.label, row.info.state.position))
}

#[test]
fn the_rows_say_their_group_and_their_detail() {
    let mut rig = rig(few(), None);
    rig.named(Named::ArrowDown);
    let found = rows(&mut rig);
    let found: Vec<_> = found
        .iter()
        .map(|(name, more)| (&**name, &**more))
        .collect();
    let wanted = [
        ("Empty", "no 0"),
        ("Ring", "Favourites\nno 3"),
        ("Nebula", "Lights\nno 1"),
        ("Ring", "Lights\nno 3"),
        ("Light tunnel", "Tunnels\nno 2"),
    ];
    assert_eq!(found, wanted);
    for words in ["Favourites", "Lights", "Tunnels"] {
        assert!(shows(&mut rig, words), "{words}");
    }
}

#[test]
fn the_keys_pass_the_headings_over_and_count_only_entries() {
    let mut rig = rig(few(), None);
    rig.named(Named::ArrowDown);
    assert_eq!(on(&mut rig), Some(("Empty".into(), Some((1, 5)))));
    rig.named(Named::ArrowDown);
    assert_eq!(on(&mut rig), Some(("Ring".into(), Some((2, 5)))));
    // Past the one of the same name.
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowDown);
    assert_eq!(on(&mut rig), Some(("Ring".into(), Some((4, 5)))));
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowDown);
    assert_eq!(on(&mut rig), Some(("Empty".into(), Some((1, 5)))));
    rig.named(Named::End);
    assert_eq!(on(&mut rig), Some(("Light tunnel".into(), Some((5, 5)))));
    rig.named(Named::Home);
    assert_eq!(on(&mut rig), Some(("Empty".into(), Some((1, 5)))));
    rig.named(Named::PageDown);
    assert_eq!(on(&mut rig), Some(("Light tunnel".into(), Some((5, 5)))));
    rig.named(Named::PageUp);
    assert_eq!(on(&mut rig), Some(("Empty".into(), Some((1, 5)))));
}

#[test]
fn what_is_in_two_groups_is_taken_from_the_one_that_is_lit() {
    let mut rig = rig(few(), None);
    rig.named(Named::ArrowDown);
    for _ in 0..3 {
        rig.named(Named::ArrowDown);
        // Another view changes nothing.
        rig.frame();
    }
    rig.named(Named::Enter);
    assert_eq!((rig.app.chosen, rig.app.at), (Some(3), Some("Lights")));
    // Both have the tick, and it opens on the first.
    rig.named(Named::ArrowDown);
    let ticked = of_role(&mut rig, Role::ListItem).into_iter();
    let ticked = ticked.filter(|row| row.info.state.checked == Some(true));
    assert_eq!(ticked.count(), 2);
    assert_eq!(on(&mut rig), Some(("Ring".into(), Some((2, 5)))));
    rig.named(Named::Escape);
    assert_eq!((rig.app.chosen, rig.app.at), (Some(3), Some("Lights")));
}

#[test]
fn a_search_leaves_only_groups_with_something_in_them() {
    let mut rig = rig(few(), None);
    rig.write("ring");
    let names = |rig: &mut Rig<App, Show>| -> Vec<String> {
        rows(rig).into_iter().map(|(name, _)| name).collect()
    };
    assert_eq!(names(&mut rig), ["Ring", "Ring"]);
    assert!(shows(&mut rig, "Favourites") && shows(&mut rig, "Lights"));
    assert!(!shows(&mut rig, "Tunnels"));
    assert_eq!(on(&mut rig), Some(("Ring".into(), Some((1, 2)))));
    rig.named(Named::Escape);
    // The name of a group finds all of it, and a detail what has it.
    rig.write("tunnels");
    assert_eq!(names(&mut rig), ["Light tunnel"]);
    rig.named(Named::Escape);
    rig.write("no 1");
    assert_eq!(names(&mut rig), ["Nebula"]);
    rig.named(Named::Enter);
    assert_eq!(rig.app.chosen, Some(1));
}

#[test]
fn a_heading_comes_into_sight_with_its_first_entry() {
    let groups = ["A", "B", "C", "D", "E", "F"];
    let of = |(at, group)| (0..4).map(move |by| show(at * 4 + by, group, &format!("{group}{by}")));
    let all = groups.into_iter().enumerate().flat_map(of).collect();
    let mut rig = rig(all, None);
    rig.named(Named::ArrowDown);
    rig.named(Named::End);
    assert!(!shows(&mut rig, "D"));
    for _ in 0..11 {
        rig.named(Named::ArrowUp);
    }
    assert_eq!(on(&mut rig).map(|(name, _)| name).as_deref(), Some("D0"));
    assert!(shows(&mut rig, "D"), "the heading above it");
}

#[test]
fn of_thousands_only_the_pictures_in_sight_are_asked_for() {
    let groups = ["Lights", "Tunnels", "Waves", "Stars"];
    let all = (0..2_000).map(|at| show(at, groups[at / 500], &format!("Effect {at}")));
    let mut rig = rig(all.collect(), None);
    rig.named(Named::ArrowDown);
    rig.app.asked.borrow_mut().clear();
    let start = Instant::now();
    for _ in 0..10 {
        rig.named(Named::ArrowDown);
    }
    let took = start.elapsed() / 10;
    // Far more than it needs, also on a machine with much to do.
    assert!(took.as_millis() < 500);
    let _ = rig.picture(&crate::theme::Colors::DARK.theme("dark"), 1.0);
    let mut asked = rig.app.asked.borrow().clone();
    asked.sort_unstable();
    asked.dedup();
    assert!((5..20).contains(&asked.len()), "{asked:?}");
}

#[test]
fn a_part_without_a_name_has_no_group_and_stops_no_key() {
    let mut all = few();
    // The favourites are followed by a part without a name.
    all[2].group = "";
    all[3].group = "";
    let mut rig = rig(all, None);
    rig.named(Named::ArrowDown);
    let found = rows(&mut rig);
    assert_eq!(found[1], ("Ring".into(), "Favourites\nno 3".into()));
    assert_eq!(found[2], ("Nebula".into(), "no 1".into()));
    assert_eq!(found[4], ("Light tunnel".into(), "Tunnels\nno 2".into()));
    let mut before = None;
    for _ in 0..5 {
        rig.named(Named::PageDown);
        let now = on(&mut rig);
        if now.as_ref().is_some_and(|(name, _)| name == "Light tunnel") {
            return;
        }
        assert_ne!(now, before, "it goes on");
        before = now;
    }
    panic!("the end was not reached");
}

#[test]
fn page_down_passes_a_line_that_it_meets() {
    let all = (0..40).map(|at| {
        let group = if at % 2 == 0 { "" } else { "Odd" };
        show(at, group, &format!("Number {at}"))
    });
    let mut rig = rig(all.collect(), None);
    rig.named(Named::ArrowDown);
    let mut before = on(&mut rig);
    while before.as_ref().is_some_and(|(name, _)| name != "Number 39") {
        rig.named(Named::PageDown);
        let now = on(&mut rig);
        assert_ne!(now, before, "it goes on");
        before = now;
    }
}

#[test]
fn the_keyboard_stays_in_its_group_when_options_come() {
    let mut rig = rig(few(), None);
    for _ in 0..4 {
        rig.named(Named::ArrowDown);
    }
    assert_eq!(on(&mut rig), Some(("Ring".into(), Some((4, 5)))));
    rig.app.all.insert(1, show(9, "New", "Comet"));
    rig.frame();
    assert_eq!(on(&mut rig), Some(("Ring".into(), Some((5, 6)))));
    rig.named(Named::Enter);
    assert_eq!(rig.app.at, Some("Lights"));
}
