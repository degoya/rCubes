//! A ribbon that changes while somebody uses it.

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_runtime::Task;
use iced_widget::{Space, column};
use rcubes_test::{Element, Rig};

use super::*;
use crate::access;
use crate::focus::Window;
use crate::ribbon::{Display, Event, Letters, Quick, Ribbon, State, Words};

struct App {
    all: Arrangement,
    state: State<String>,
    log: Vec<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Ribbon(Event<String>),
    Do(String),
}

fn one(name: &str) -> Option<Command<'static, Message>> {
    let message = Message::Do(name.to_owned());
    let command = Command::new(name.to_owned(), name, Icon::Info, Some(message));
    Some(match name {
        "sort" => command.menu("Sort", || {
            let message = Message::Do("by name".to_owned());
            vec![crate::float::Entry::new("by name", Some(message)).into()]
        }),
        _ => command,
    })
}

fn view(app: &App) -> Element<'_, Message> {
    let all = &app.all;
    let make = |plan: &TabPlan| Some(Tab::new(plan.key.clone(), plan.key.clone()));
    let built_in = |key: &str| Some(Group::new(key).large(one(key)?));
    let groups = all.make_groups(all.chosen(app.state.tab()), built_in, one);
    let words = Words::new("Commands").unfold("Show");
    let tabs = all.make_tabs("", make);
    let ribbon = Ribbon::new(words, &app.state, tabs, groups, Message::Ribbon)
        .quick(Quick::above("Bar", all.make_quick(one)));
    Window::new(column![ribbon, Space::new().height(100)]).into()
}

/// The own tab `own1` with the group `own1` of "cut" and "sort", and a bar with "undo" and "redo".
fn rig(tab: &str) -> Rig<App, Message> {
    rcubes_test::load_font(crate::icon::FONT);
    let mut all = arrangement();
    all.add_tab("Mine", 9);
    all.add_group("own1", "Often", 0);
    all.fill("own1", "own1", ["cut", "sort"]);
    let mut quick = QuickPlan::new(["undo", "redo"]);
    quick.shown = true;
    all.set_quick(quick);
    let update = |app: &mut App, message| {
        match message {
            Message::Ribbon(event) => app.state.update(event),
            Message::Do(what) => app.log.push(what),
        }
        Task::none()
    };
    let app = App {
        all,
        state: State::new(tab.to_owned()),
        log: Vec::new(),
    };
    Rig::new(app, view, update, (1200.0, 500.0))
}

/// What a program does after each change.
fn follow(rig: &mut Rig<App, Message>) {
    let tab = rig.app.all.chosen(rig.app.state.tab()).to_owned();
    rig.app.state.replace(tab);
    rig.frame();
}

/// All that have the keyboard: never more than one.
fn focused(rig: &mut Rig<App, Message>) -> String {
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let found = nodes.into_iter().filter(|node| node.focused);
    let labels: Vec<_> = found.map(|node| node.info.label).collect();
    labels.join(" and ")
}

fn focus(rig: &mut Rig<App, Message>, label: &str) {
    for key in [Named::Tab, Named::ArrowRight] {
        for _ in 0..12 {
            if focused(rig) == label {
                return;
            }
            rig.named(key);
        }
    }
    panic!("{label} never got the keyboard");
}

#[test]
fn a_chosen_tab_that_is_hidden_gives_way_to_the_first() {
    for folded in [false, true] {
        let mut rig = rig("own1");
        rig.app.state.fold(folded);
        focus(&mut rig, "Mine");
        assert!(rig.app.all.show(Part::Tab("own1"), false));
        follow(&mut rig);
        assert_eq!(rig.app.state.tab(), "home");
        assert_eq!(rig.app.state.is_folded(), folded, "it stays as it was");
        assert_eq!(focused(&mut rig), "home");
        rig.named(Named::ArrowRight);
        assert_eq!(focused(&mut rig), "view");
    }
}

#[test]
fn an_open_menu_closes_with_its_group() {
    let mut rig = rig("own1");
    rig.app.state.open("sort");
    rig.frame();
    assert_eq!(rig.app.state.opened(), Some("sort"));
    assert!(rig.app.all.remove(Part::Group("own1", "own1")));
    follow(&mut rig);
    assert_eq!(rig.app.state.opened(), None);
    assert!(!rig.app.state.is_open());

    // It does not go over to another tab that has the same.
    let mut rig = self::rig("own1");
    rig.app.all.add_group("home", "Mine", 0);
    rig.app.all.fill("home", "own1", ["sort"]);
    rig.app.state.open("sort");
    rig.frame();
    assert!(rig.app.all.show(Part::Tab("own1"), false));
    follow(&mut rig);
    assert_eq!(rig.app.state.opened(), None);
}

#[test]
fn letters_lead_to_what_is_there_now() {
    let mut rig = rig("own1");
    rig.app.state.show_letters(Letters::Commands("0".into()));
    rig.frame();
    assert!(rig.app.state.letters().on());
    // One of two goes: the other has its number now.
    assert!(rig.app.all.fill("own1", "own1", ["copy"]));
    follow(&mut rig);
    rig.write("1");
    assert_eq!(rig.app.log, ["copy"]);
    // The last one goes, and with it the letters, so that the keys are free again.
    rig.app.state.show_letters(Letters::Commands("0".into()));
    rig.frame();
    assert!(rig.app.all.remove(Part::Group("own1", "own1")));
    follow(&mut rig);
    assert!(!rig.app.state.is_open());
    // Those of the tabs stay.
    rig.app.state.show_letters(Letters::Tabs);
    rig.frame();
    assert!(rig.app.all.remove(Part::Tab("own1")));
    follow(&mut rig);
    assert_eq!(*rig.app.state.letters(), Letters::Tabs);
    rig.write("1");
    assert_eq!(rig.app.log, ["copy", "undo"]);
}

#[test]
fn the_keyboard_goes_to_the_tabs_when_a_command_goes() {
    for folded in [false, true] {
        let mut rig = rig("own1");
        focus(&mut rig, "sort");
        assert!(rig.app.all.fill("own1", "own1", ["cut"]));
        // Folded at the same time, the button that brings all back is not where it was.
        rig.app.state.fold(folded);
        follow(&mut rig);
        assert_eq!(focused(&mut rig), "Mine");
        // A second Enter that was meant for it runs no other command.
        rig.named(Named::Enter);
        assert!(rig.app.log.is_empty());
    }
}

#[test]
fn another_tab_leaves_the_keyboard_to_one() {
    let mut rig = rig("home");
    focus(&mut rig, "delete");
    rig.app.state.choose("view".to_owned());
    rig.frame();
    assert_eq!(focused(&mut rig), "view");
    rig.named(Named::Enter);
    assert!(rig.app.log.is_empty());

    // By the letters, too.
    let mut rig = self::rig("home");
    focus(&mut rig, "delete");
    rig.press(Key::Named(Named::Alt), Modifiers::ALT);
    rig.write("m");
    rig.named(Named::Escape);
    rig.named(Named::Escape);
    assert_eq!(rig.app.state.tab(), "own1");
    assert_eq!(focused(&mut rig), "Mine");

    // What the other tab has as well keeps it.
    let mut rig = self::rig("home");
    assert!(rig.app.all.add_group("view", "Mine", 0).is_some());
    assert!(rig.app.all.fill("view", "own1", ["delete"]));
    rig.frame();
    focus(&mut rig, "delete");
    rig.app.state.choose("view".to_owned());
    rig.frame();
    assert_eq!(focused(&mut rig), "delete");
}

#[test]
fn a_command_keeps_the_keyboard_while_its_group_moves() {
    let mut rig = rig("home");
    focus(&mut rig, "delete");
    assert!(rig.app.all.move_to(Part::Group("home", "delete"), 0));
    assert!(rig.app.all.rename(Part::Group("home", "delete"), "Away"));
    follow(&mut rig);
    assert_eq!(focused(&mut rig), "delete");
    rig.named(Named::Enter);
    assert_eq!(rig.app.log, ["delete"]);
}

#[test]
fn the_keyboard_stays_in_the_ribbon_when_the_bar_is_emptied() {
    let mut rig = rig("home");
    focus(&mut rig, "undo");
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig), "redo");
    let mut quick = rig.app.all.quick().clone();
    quick.commands = vec!["undo".to_owned()];
    assert!(rig.app.all.set_quick(quick.clone()));
    follow(&mut rig);
    assert_eq!(focused(&mut rig), "home");
    quick.commands.clear();
    assert!(rig.app.all.set_quick(quick));
    follow(&mut rig);
    assert_eq!(focused(&mut rig), "home", "it stays");
    rig.press(Key::Named(Named::Alt), Modifiers::ALT);
    assert_eq!(*rig.app.state.letters(), Letters::Tabs);
}

#[test]
fn a_reset_in_a_ribbon_that_is_away_brings_nothing_back() {
    let mut rig = rig("own1");
    rig.app.state.show(Display::Away);
    rig.frame();
    rig.app.all.reset();
    follow(&mut rig);
    assert!(rig.app.state.is_away());
    assert_eq!(rig.app.state.tab(), "home");
}
