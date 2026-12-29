use std::time::Duration;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::touch::{self, Finger};
use iced_core::{Event as Input, Length, Point, Theme};
use iced_runtime::Task;
use iced_widget::{container, scrollable};
use rcubes_test::{Element, Rig};

use super::state::rows;
use super::{Arranger, Event, Offer, State, Words};
use crate::access::{self, Node, Role};
use crate::focus::Window;
use crate::icon::Icon;
use crate::layout::{Buttons, dialog, over};
use crate::look;
use crate::ribbon::arrange::{Arrangement, GroupPlan, Part, QuickPlan, TabPlan};
use crate::ribbon::{self, Command, Group, Ribbon, Tab};

pub(super) fn words() -> Words {
    let say = str::to_owned;
    Words {
        preview: say("Preview"),
        reset: say("Reset all"),
        ask_reset: say("Put it back? This is lost:"),
        goes_own: say("Your own: {}"),
        goes_arranged: say("What you have hidden or moved"),
        goes_quick: say("Your bar"),
        reset_now: say("Reset now"),
        ribbon: say("Ribbon"),
        ribbon_note: say("Choose a tab or a group."),
        shown: say("shown"),
        hidden: say("hidden"),
        own_shown: say("own, shown"),
        own_hidden: say("own, hidden"),
        show: say("Show"),
        hide: say("Hide"),
        up: say("Up"),
        down: say("Down"),
        rename: say("Rename"),
        remove: say("Remove"),
        new_tab: say("New tab"),
        new_group: say("New group"),
        name_tab: say("Name of the tab"),
        name_group: say("Name of the group in “{}”"),
        name_new: say("New name"),
        save: say("Save"),
        cancel: say("Cancel"),
        ask_tab: say("Remove the tab “{}”?"),
        ask_group: say("Remove the group “{}”?"),
        commands: say("Commands in “{}”"),
        commands_none: say("Still empty."),
        unknown: say("not known"),
        twice: say("twice"),
        command: say("Command"),
        find: say("Type"),
        nothing: say("Nothing found"),
        add: say("Add"),
        quick: say("Quick access"),
        quick_shown: say("Show the bar"),
        place: say("Place"),
        above: say("Above"),
        below: say("Below"),
    }
}

const NAMES: [(&str, &str); 6] = [
    ("copy", "Copy"),
    ("cut", "Cut"),
    ("paste", "Paste"),
    ("print", "Print"),
    ("sort", "Sort"),
    ("undo", "Undo"),
];

fn arrangement() -> Arrangement {
    let groups = |keys: &[&str]| keys.iter().copied().map(GroupPlan::new).collect::<Vec<_>>();
    let tabs = vec![
        TabPlan::new("home", groups(&["new", "delete"])),
        TabPlan::new("view", groups(&["show", "zoom", "sort"])),
        TabPlan::new("help", groups(&[])),
    ];
    Arrangement::new(tabs, QuickPlan::new(["undo"])).offering(NAMES.map(|(name, _)| name))
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Page,
    Fills,
    Dialog,
}

struct App {
    arrangement: Arrangement,
    page: State,
    shape: Shape,
    /// Commands that are switched off.
    off: Vec<&'static str>,
    closed: bool,
    look: look::Arranger,
}

#[derive(Debug, Clone)]
enum Message {
    Page(Event),
    Ribbon,
    Close,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Page(event) => return app.page.update(event, &mut app.arrangement),
        Message::Ribbon => panic!("only a picture"),
        Message::Close => app.closed = true,
    }
    Task::none()
}

fn command(name: &str) -> Option<Command<'static, Message>> {
    let (name, label) = NAMES.into_iter().find(|(one, _)| *one == name)?;
    let command = Command::new(name, label, Icon::Info, Some(Message::Ribbon));
    Some(if name == "sort" {
        command.menu("Sort", Vec::new)
    } else {
        command
    })
}

fn named(part: Part<'_>) -> String {
    match part {
        Part::Tab(key) => format!("Tab {key}"),
        Part::Group(_, key) => format!("Group {key}"),
    }
}

fn picture(app: &App) -> Element<'_, Message> {
    let plan = &app.arrangement;
    let key = plan.chosen(app.page.tab().unwrap_or_default()).to_owned();
    let tab = |plan: &TabPlan| Some(Tab::new(plan.key.clone(), named(Part::Tab(&plan.key))));
    let tabs = plan.make_tabs("", tab);
    let built_in = |key: &str| {
        let name = if key == "sort" { "sort" } else { "copy" };
        Some(Group::new(named(Part::Group("", key))).stack(command(name)))
    };
    let groups = plan.make_groups(&key, built_in, command);
    let state = ribbon::State::new(key);
    let words = ribbon::Words::new("Commands");
    Ribbon::new(words, &state, tabs, groups, |_| Message::Ribbon)
        .still()
        .into()
}

fn view(app: &App) -> Element<'_, Message> {
    let offers = NAMES.map(|(name, label)| {
        let offer = Offer::new(name, label);
        if app.off.contains(&name) {
            offer.off("switched off")
        } else {
            offer
        }
    });
    let tab = app.page.tab().unwrap_or_default();
    let built_in = |key: &str| (key == "sort").then(|| Group::new("Sort").stack(command("sort")));
    let twice = app.arrangement.twice(tab, built_in, command);
    let page = Arranger::new(
        words(),
        &app.page,
        &app.arrangement,
        named,
        offers.to_vec(),
        Message::Page,
    )
    .twice(twice)
    .look(app.look.clone())
    .picture(picture(app));
    match app.shape {
        Shape::Page => Window::new(scrollable(container(page).padding(8))).into(),
        Shape::Fills => Window::new(container(page.fills()).padding(8)).into(),
        Shape::Dialog => {
            let buttons = Buttons::new().cancel("Close it", Message::Close);
            let page = dialog("Arrange", page).buttons(buttons);
            let below = container("Page").width(Length::Fill).height(Length::Fill);
            Window::new(over(below, [page])).into()
        }
    }
}

fn rig_in(shape: Shape, size: (f32, f32)) -> Rig<App, Message> {
    rcubes_test::load_font(crate::icon::FONT);
    let arrangement = arrangement();
    let app = App {
        page: State::new(&arrangement),
        arrangement,
        shape,
        off: Vec::new(),
        closed: false,
        look: look::Arranger::default(),
    };
    Rig::new(app, view, update, size)
}

/// High enough for all of it.
fn rig() -> Rig<App, Message> {
    rig_in(Shape::Page, (700.0, 1600.0))
}

fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(access::tree()).expect("a tree")
}

/// What has the keyboard, without the row in a list.
fn focused(rig: &mut Rig<App, Message>) -> String {
    let nodes = nodes(rig).into_iter();
    let mut nodes = nodes.filter(|node| node.focused && node.info.role != Role::Row);
    nodes.next().map(|node| node.info.label).unwrap_or_default()
}

/// The control with this name, the last of them.
fn node(rig: &mut Rig<App, Message>, label: &str) -> Option<Node> {
    let is_text = |role| matches!(role, Role::Heading | Role::Row | Role::Status);
    let mut nodes = nodes(rig).into_iter();
    nodes.rfind(|node| node.info.label == label && !is_text(node.info.role))
}

fn can(rig: &mut Rig<App, Message>, label: &str) -> bool {
    node(rig, label).is_some_and(|node| !node.info.state.disabled)
}

/// Tab until the keyboard is there.
fn walk_to(rig: &mut Rig<App, Message>, label: &str) {
    for _ in 0..40 {
        if focused(rig) == label {
            return;
        }
        rig.named(Named::Tab);
    }
    panic!("Tab never reaches {label}");
}

fn press(rig: &mut Rig<App, Message>, label: &str) {
    walk_to(rig, label);
    rig.named(Named::Enter);
}

/// The first button with this name, which is that of the rows.
fn first(rig: &mut Rig<App, Message>, label: &str) {
    let mut nodes = nodes(rig).into_iter();
    let node = nodes.find(|node| node.info.label == label && node.info.role == Role::Button);
    rig.click(node.expect(label).bounds.center());
}

/// The rows of the list with this name: what they say, and whether they are chosen.
fn list(rig: &mut Rig<App, Message>, label: &str) -> Vec<(String, bool)> {
    let nodes = nodes(rig).into_iter();
    let is_list = |node: &Node| node.info.role == Role::List;
    let own = nodes.skip_while(|node| !(is_list(node) && node.info.label == label));
    let rows = own.skip(1).take_while(|node| !is_list(node));
    let rows = rows.filter(|node| node.info.role == Role::Row);
    let row = |node: Node| (node.info.label, node.info.state.checked == Some(true));
    rows.map(row).collect()
}

fn chosen(rig: &mut Rig<App, Message>) -> String {
    let rows = list(rig, "Ribbon").into_iter();
    let mut rows = rows.filter(|(_, chosen)| *chosen);
    let (row, _) = rows.next().expect("a row");
    assert!(rows.next().is_none(), "only one");
    row
}

fn row(rig: &mut Rig<App, Message>, begins: &str) -> Point {
    let mut nodes = nodes(rig).into_iter();
    let is = |node: &Node| node.info.role == Role::Row && node.info.label.starts_with(begins);
    nodes.find(is).expect(begins).bounds.center()
}

fn tabs(rig: &Rig<App, Message>) -> Vec<&str> {
    let tabs = rig.app.arrangement.known();
    tabs.map(|tab| tab.name.as_deref().unwrap_or(&tab.key))
        .collect()
}

fn groups<'r>(rig: &'r Rig<App, Message>, tab: &'r str) -> Vec<&'r str> {
    let groups = rig.app.arrangement.known_groups(tab);
    groups
        .map(|group| group.name.as_deref().unwrap_or(&group.key))
        .collect()
}

fn commands(rig: &Rig<App, Message>, tab: &str, name: &str) -> Vec<String> {
    let mut groups = rig.app.arrangement.known_groups(tab);
    let group = groups.find(|group| group.name.as_deref() == Some(name));
    group.expect(name).commands.clone()
}

/// A click soon after a question opened counts for nothing.
fn wait() {
    crate::clock::pass(Duration::from_secs(1));
}

#[test]
fn the_keyboard_alone_makes_fills_orders_renames_and_removes() {
    let mut rig = rig();
    press(&mut rig, "New tab");
    assert_eq!(focused(&mut rig), "Name of the tab");
    rig.write("Customers");
    rig.named(Named::Enter);
    assert_eq!(chosen(&mut rig), "Customers, own, shown");
    assert_eq!(tabs(&rig), ["home", "Customers", "view", "help"]);
    assert_eq!(focused(&mut rig), "Ribbon");

    for name in ["First", "Second"] {
        press(&mut rig, "New group");
        assert_eq!(focused(&mut rig), "Name of the group in “Customers”");
        rig.write(name);
        press(&mut rig, "Save");
        assert_eq!(chosen(&mut rig), format!("{name}, Customers, own, shown"));
        assert_eq!(focused(&mut rig), "Command", "filled next");
    }
    let own = "own1";
    for typed in ["cop", "pri"] {
        rig.write(typed);
        rig.named(Named::Enter);
        press(&mut rig, "Add");
        assert_eq!(focused(&mut rig), "Command", "and another one");
    }
    assert_eq!(commands(&rig, own, "Second"), ["copy", "print"]);
    let title = "Commands in “Second”";
    walk_to(&mut rig, title);
    assert_eq!(
        list(&mut rig, title),
        [("Copy".to_owned(), false), ("Print".to_owned(), true)]
    );
    press(&mut rig, "Up");
    assert_eq!(commands(&rig, own, "Second"), ["print", "copy"]);
    press(&mut rig, "Remove");
    assert_eq!(commands(&rig, own, "Second"), ["copy"]);

    // The group before the other one, the tab first of all.
    walk_to(&mut rig, "Ribbon");
    press(&mut rig, "Up");
    assert_eq!(groups(&rig, own), ["Second", "First"]);
    assert_eq!(chosen(&mut rig), "Second, Customers, own, shown");
    press(&mut rig, "Rename");
    rig.press(Key::Character("a".into()), Modifiers::COMMAND);
    rig.write("Answers");
    rig.named(Named::Enter);
    assert_eq!(groups(&rig, own), ["Answers", "First"]);
    assert_eq!(focused(&mut rig), "Ribbon");
    rig.named(Named::ArrowUp);
    press(&mut rig, "Up");
    assert_eq!(tabs(&rig)[0], "Customers");

    walk_to(&mut rig, "Ribbon");
    press(&mut rig, "Remove");
    assert_eq!(focused(&mut rig), "Cancel", "nothing goes yet");
    rig.named(Named::Enter);
    assert_eq!(tabs(&rig)[0], "Customers", "it was kept");
    assert_eq!(focused(&mut rig), "Ribbon");
    press(&mut rig, "Remove");
    // In the question it is the last one with this name.
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Remove");
    rig.named(Named::Enter);
    assert_eq!(tabs(&rig), ["home", "view", "help"]);
    assert_eq!(focused(&mut rig), "Ribbon");
    assert!(!rig.app.arrangement.changed().is_any());
}

#[test]
fn a_step_leads_the_keyboard_off_a_button_that_is_of_no_use_any_more() {
    let mut rig = rig();
    press(&mut rig, "Down");
    assert_eq!(tabs(&rig), ["view", "home", "help"]);
    assert_eq!(focused(&mut rig), "Down");
    rig.named(Named::Enter);
    assert_eq!(tabs(&rig), ["view", "help", "home"]);
    assert_eq!(focused(&mut rig), "Up");
    assert_eq!(chosen(&mut rig), "Tab home, shown", "the choice went along");
}

#[test]
fn escape_and_another_row_put_the_name_and_the_question_away() {
    let mut rig = rig();
    press(&mut rig, "New tab");
    rig.named(Named::Escape);
    assert!(!rig.app.page.is_open());
    assert_eq!(focused(&mut rig), "Ribbon");
    press(&mut rig, "New group");
    let other = row(&mut rig, "Tab view");
    rig.click(other);
    assert!(!rig.app.page.is_open());
    // An empty name is not taken, and a long one ends.
    press(&mut rig, "New tab");
    rig.write("  ");
    rig.named(Named::Enter);
    assert!(rig.app.page.is_open() && !can(&mut rig, "Save"));
    rig.write(&"x".repeat(100));
    rig.named(Named::Enter);
    let most = rig.app.arrangement.limits().name;
    let own = rig.app.arrangement.known().find(|tab| tab.own);
    let name = own.and_then(|tab| tab.name.clone()).expect("a name");
    assert!(name.chars().count() <= most && name.chars().count() > most - 3);
    first(&mut rig, "Remove");
    assert!(rig.app.page.is_open());
    // The keyboard may be anywhere on the page, also in a field.
    for label in ["Ribbon", "Command"] {
        first(&mut rig, "Remove");
        walk_to(&mut rig, label);
        rig.named(Named::Escape);
        assert!(!rig.app.page.is_open(), "{label}");
    }
    assert!(!rig.app.page.close(), "nothing is open");
}

#[test]
fn a_reset_asks_and_names_what_goes() {
    let mut rig = rig();
    assert!(!can(&mut rig, "Reset all"), "nothing goes with it");
    let plan = &mut rig.app.arrangement;
    plan.add_tab("Customers", 1);
    plan.add_group("home", "Mine", 0);
    rig.frame();
    press(&mut rig, "Reset all");
    let said = |rig: &mut Rig<App, Message>| {
        let mut nodes = nodes(rig).into_iter();
        let node = nodes.find(|node| node.info.role == Role::Status);
        node.expect("a question").info.label
    };
    assert_eq!(
        said(&mut rig),
        "Put it back? This is lost:\nYour own: Mine, Customers"
    );
    assert_eq!(focused(&mut rig), "Cancel");
    rig.named(Named::Enter);
    assert_eq!(rig.app.arrangement.changed().own.len(), 2, "all is kept");
    assert_eq!(focused(&mut rig), "Reset all");

    let plan = &mut rig.app.arrangement;
    plan.show(Part::Tab("view"), false);
    let mut quick = plan.quick().clone();
    quick.shown = true;
    plan.set_quick(quick);
    rig.frame();
    rig.named(Named::Enter);
    let all = said(&mut rig);
    assert!(all.ends_with("What you have hidden or moved\nYour bar"));
    press(&mut rig, "Reset now");
    assert!(!rig.app.arrangement.changed().is_any());
    assert_eq!(focused(&mut rig), "Ribbon");
}

#[test]
fn what_the_program_has_cannot_go_and_the_limits_disable() {
    let mut rig = rig();
    for at in 0..rows(&rig.app.arrangement).len() {
        let name = list(&mut rig, "Ribbon").swap_remove(at).0;
        let row = row(&mut rig, &name);
        rig.click(row);
        assert!(can(&mut rig, "Rename"));
        let nodes = nodes(&mut rig).into_iter();
        let removes = nodes.filter(|node| node.info.label == "Remove");
        assert_eq!(removes.count(), 1, "only that of the bar: {name}");
    }
    let limits = rig.app.arrangement.limits();
    for at in 0..limits.tabs {
        assert!(can(&mut rig, "New tab"));
        let plan = &mut rig.app.arrangement;
        plan.add_tab(&format!("T{at}"), 9).expect("a tab");
        rig.frame();
    }
    assert!(!can(&mut rig, "New tab"));
    let home = row(&mut rig, "Tab home");
    rig.click(home);
    for at in 0..limits.groups {
        assert!(can(&mut rig, "New group"));
        let plan = &mut rig.app.arrangement;
        plan.add_group("home", &format!("G{at}"), 9)
            .expect("a group");
        rig.frame();
    }
    assert!(!can(&mut rig, "New group"));
}

#[test]
fn a_tab_of_the_program_gets_its_own_name_back() {
    let mut rig = rig();
    press(&mut rig, "Rename");
    rig.write("!");
    rig.named(Named::Enter);
    assert_eq!(tabs(&rig)[0], "Tab home!");
    for typed in ["", "Tab home"] {
        press(&mut rig, "Rename");
        rig.press(Key::Character("a".into()), Modifiers::COMMAND);
        rig.named(Named::Backspace);
        rig.write(typed);
        rig.named(Named::Enter);
        assert!(!rig.app.arrangement.changed().is_any(), "{typed:?}");
        rig.app.arrangement.rename(Part::Tab("home"), "Start");
        rig.frame();
    }
}

#[test]
fn one_tab_always_shows_and_a_hidden_one_says_so() {
    let mut rig = rig();
    press(&mut rig, "Hide");
    assert_eq!(chosen(&mut rig), "Tab home, hidden");
    assert_eq!(focused(&mut rig), "Show", "the same button");
    rig.app.arrangement.show(Part::Tab("view"), false);
    let help = row(&mut rig, "Tab help");
    rig.click(help);
    assert!(!can(&mut rig, "Hide"));
}

#[test]
fn a_command_that_does_not_show_says_why() {
    let mut rig = rig();
    let plan = &mut rig.app.arrangement;
    let mut group = GroupPlan::new("own1");
    (group.own, group.name) = (true, Some("Mine".to_owned()));
    group.commands = ["fax", "sort", "copy", "print"].map(str::to_owned).into();
    let mut tab = plan.tabs()[1].clone();
    tab.groups.push(group);
    *plan = arrangement().saved(vec![tab], None);
    rig.app.off = vec!["print"];
    rig.frame();
    let mine = row(&mut rig, "Mine");
    rig.click(mine);
    let title = "Commands in “Mine”";
    let says = |rig: &mut Rig<App, Message>| -> Vec<String> {
        list(rig, title).into_iter().map(|(row, _)| row).collect()
    };
    let want = [
        "fax, not known",
        "Sort, twice",
        "Copy",
        "Print, switched off",
    ];
    assert_eq!(says(&mut rig), want);
    // It is kept, and can go.
    let nodes = nodes(&mut rig).into_iter();
    let up = nodes.filter(|node| node.info.label == "Down").nth(1);
    rig.click(up.expect("a button").bounds.center());
    assert_eq!(says(&mut rig)[..2], ["Sort, twice", "fax, not known"]);
    walk_to(&mut rig, title);
    press(&mut rig, "Remove");
    assert_eq!(says(&mut rig)[..2], ["Sort, twice", "Copy"]);
}

#[test]
fn the_quick_access_bar_is_filled_ordered_and_emptied() {
    let mut rig = rig();
    walk_to(&mut rig, "Show the bar");
    rig.named(Named::Space);
    assert!(rig.app.arrangement.quick().shown);
    walk_to(&mut rig, "Place");
    rig.named(Named::ArrowDown);
    assert!(rig.app.arrangement.quick().below);
    walk_to(&mut rig, "Command");
    rig.write("print");
    rig.named(Named::Enter);
    press(&mut rig, "Add");
    let quick = |rig: &Rig<App, Message>| rig.app.arrangement.quick().commands.clone();
    assert_eq!(quick(&rig), ["undo", "print"]);
    walk_to(&mut rig, "Quick access");
    press(&mut rig, "Up");
    assert_eq!(quick(&rig), ["print", "undo"]);
    walk_to(&mut rig, "Quick access");
    press(&mut rig, "Remove");
    assert_eq!(quick(&rig), ["undo"]);
    assert_eq!(focused(&mut rig), "Remove");
    rig.named(Named::Enter);
    assert!(quick(&rig).is_empty());
    assert_eq!(focused(&mut rig), "Command", "its buttons are gone");
}

/// Presses, moves in small steps and lets go.
fn drag(rig: &mut Rig<App, Message>, from: Point, to: Point) {
    rig.hold(from, Button::Left);
    for step in 1..=8 {
        let part = f32::from(step as u8) / 8.0;
        rig.point(Point::new(from.x, from.y + (to.y - from.y) * part));
    }
    rig.let_go(Button::Left);
}

#[test]
fn rows_are_dragged_and_a_group_stays_in_its_tab() {
    let mut rig = rig();
    let below = |mut at: Point, by: f32| {
        at.y += by;
        at
    };
    let (from, to) = (row(&mut rig, "Group show"), row(&mut rig, "Group sort"));
    drag(&mut rig, from, below(to, 6.0));
    assert_eq!(groups(&rig, "view"), ["zoom", "sort", "show"]);
    // Beyond its tab it goes to the end that is nearer.
    let (from, to) = (row(&mut rig, "Group show"), row(&mut rig, "Group new"));
    drag(&mut rig, from, to);
    assert_eq!(groups(&rig, "view"), ["show", "zoom", "sort"]);
    assert_eq!(groups(&rig, "home"), ["new", "delete"]);
    // A tab goes past a whole one, wherever it is let go in that.
    let (from, to) = (row(&mut rig, "Tab home"), row(&mut rig, "Group zoom"));
    drag(&mut rig, from, to);
    assert_eq!(tabs(&rig), ["view", "home", "help"]);
    let (from, to) = (row(&mut rig, "Tab home"), row(&mut rig, "Tab view"));
    drag(&mut rig, from, below(to, -6.0));
    assert_eq!(tabs(&rig), ["home", "view", "help"]);
    assert_eq!(chosen(&mut rig), "Tab home, shown");
}

#[test]
fn alt_and_an_arrow_move_a_row_one_place() {
    let mut rig = rig();
    walk_to(&mut rig, "Ribbon");
    let alt = |rig: &mut Rig<App, Message>, key| rig.press(Key::Named(key), Modifiers::ALT);
    let mut seen = Vec::new();
    for key in [Named::ArrowDown, Named::ArrowDown, Named::ArrowDown] {
        alt(&mut rig, key);
        seen.push(tabs(&rig).join(" "));
    }
    assert_eq!(seen, ["view home help", "view help home", "view help home"]);
    for _ in 0..3 {
        alt(&mut rig, Named::ArrowUp);
    }
    assert_eq!(tabs(&rig), ["home", "view", "help"]);
    rig.named(Named::ArrowDown);
    alt(&mut rig, Named::ArrowDown);
    alt(&mut rig, Named::ArrowDown);
    assert_eq!(groups(&rig, "home"), ["delete", "new"]);
    alt(&mut rig, Named::ArrowUp);
    alt(&mut rig, Named::ArrowUp);
    assert_eq!(groups(&rig, "home"), ["new", "delete"]);
}

#[test]
fn a_question_takes_no_click_that_was_meant_for_what_stood_there() {
    let mut rig = rig();
    rig.app.arrangement.add_tab("Mine", 0);
    let mine = row(&mut rig, "Mine");
    rig.click(mine);
    first(&mut rig, "Remove");
    let yes = node(&mut rig, "Remove");
    let nodes = nodes(&mut rig).into_iter();
    let removes = nodes.filter(|node| node.info.label == "Remove");
    let yes = removes
        .map(|node| node.bounds.center())
        .nth(1)
        .or(yes.map(|yes| yes.bounds.center()));
    rig.click(yes.expect("an answer"));
    assert!(tabs(&rig).contains(&"Mine"), "too early");
    wait();
    rig.click(yes.expect("an answer"));
    assert!(!tabs(&rig).contains(&"Mine"));
}

#[test]
fn one_finger_does_all_and_a_second_one_changes_nothing() {
    let mut rig = rig();
    let tap = |rig: &mut Rig<App, Message>, at: Point, finger: u64| {
        let id = Finger(finger);
        rig.send(Input::Touch(touch::Event::FingerPressed {
            id,
            position: at,
        }));
        rig.send(Input::Touch(touch::Event::FingerLifted {
            id,
            position: at,
        }));
    };
    let view = row(&mut rig, "Tab view");
    tap(&mut rig, view, 1);
    assert_eq!(chosen(&mut rig), "Tab view, shown");
    let hide = node(&mut rig, "Hide").expect("a button").bounds.center();
    tap(&mut rig, hide, 1);
    assert_eq!(chosen(&mut rig), "Tab view, hidden");
    // One finger holds a row, and another one taps the next.
    let (id, position) = (Finger(1), row(&mut rig, "Tab home"));
    rig.send(Input::Touch(touch::Event::FingerPressed { id, position }));
    let help = row(&mut rig, "Tab help");
    tap(&mut rig, help, 2);
    rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(chosen(&mut rig), "Tab view, hidden");
}

#[test]
fn nothing_to_click_is_too_small_and_all_words_are_whole() {
    for (width, height) in [(320.0, 480.0), (320.0, 1600.0), (700.0, 300.0)] {
        for shape in [Shape::Page, Shape::Fills, Shape::Dialog] {
            let mut rig = rig_in(shape, (width, height));
            let plan = &mut rig.app.arrangement;
            plan.add_group("home", "A group with a name as long", 0);
            let row = rows(plan).swap_remove(1);
            let part = row.part();
            let Part::Group(tab, group) = part else {
                panic!("a group")
            };
            plan.fill(tab, group, ["copy", "gone"]);
            rig.app.page.rows = crate::list::Chosen::one(row);
            rig.frame();
            for node in nodes(&mut rig) {
                let size = node.bounds.size();
                let is_words = matches!(
                    node.info.role,
                    Role::Heading | Role::Status | Role::Dialog | Role::Region | Role::List
                );
                assert!(
                    is_words || size.width >= 24.0 && size.height >= 24.0,
                    "{node:?}"
                );
            }
            let misfits = rig.misfits(&Theme::Light);
            assert!(misfits.is_empty(), "{width} {height}: {misfits:?}");
        }
    }
}

#[test]
fn the_picture_stays_in_sight_while_there_is_room() {
    let seen = |height: f32| {
        let mut rig = rig_in(Shape::Fills, (600.0, height));
        rig.wheel(Point::new(300.0, height - 40.0), -50.0);
        let texts = rig.texts().into_iter();
        let mut at = texts.filter(|(words, _)| words == "Preview");
        at.next()
            .is_some_and(|(_, at)| at.y > 0.0 && at.y + at.height < height)
    };
    assert!(seen(700.0) && !seen(260.0));
    let mut low = rig_in(Shape::Fills, (600.0, 260.0));
    press(&mut low, "Hide");
    assert!(!low.app.arrangement.known().next().expect("a tab").shown);
}

#[test]
fn the_keyboard_scrolls_what_it_goes_to_into_sight() {
    for shape in [Shape::Page, Shape::Fills, Shape::Dialog] {
        let mut rig = rig_in(shape, (500.0, 330.0));
        walk_to(&mut rig, "Ribbon");
        for _ in 0..7 {
            rig.named(Named::ArrowDown);
            rig.frame();
        }
        assert_eq!(chosen(&mut rig), "Tab help, shown");
        // The ribbon is a picture, so this is the row.
        let _ = rig.find("Tab help");
        walk_to(&mut rig, "Command");
        let _ = rig.find("Command");
    }
}

#[test]
fn in_a_dialog_escape_closes_the_question_first() {
    let mut rig = rig_in(Shape::Dialog, (600.0, 800.0));
    wait();
    press(&mut rig, "New tab");
    rig.named(Named::Escape);
    assert!(!rig.app.page.is_open() && !rig.app.closed);
    rig.named(Named::Escape);
    assert!(rig.app.closed);
}

#[test]
fn what_is_chosen_is_always_there() {
    let mut rig = rig();
    press(&mut rig, "Down");
    let mut other = arrangement();
    other.allow_own(false);
    rig.app.arrangement = other;
    rig.frame();
    assert!(node(&mut rig, "New tab").is_none(), "switched off");
    press(&mut rig, "Down");
    assert_eq!(chosen(&mut rig), "Tab home, shown");
}

#[test]
fn the_picture_shows_every_change_at_once_and_does_nothing() {
    let mut rig = rig();
    // Below its caption and above the first button.
    let bottom = node(&mut rig, "Reset all").expect("a button").bounds.y;
    let seen = |rig: &mut Rig<App, Message>| {
        let (size, dots) = rig.picture(&Theme::Light, 1.0);
        dots[..(bottom as usize - 8) * size.width as usize * 4].to_vec()
    };
    let mut last = seen(&mut rig);
    for act in ["Down", "Hide", "Show"] {
        first(&mut rig, act);
        let now = seen(&mut rig);
        assert!(now != last, "{act}");
        last = now;
    }
    let view = row(&mut rig, "Tab view");
    rig.click(view);
    assert!(seen(&mut rig) != last, "the tab of the chosen row");
    let before = tabs(&rig).join(" ");
    for x in (10..690u16).step_by(20) {
        for y in (30..bottom as u16).step_by(20) {
            rig.click(Point::new(f32::from(x), f32::from(y)));
        }
    }
    assert_eq!(tabs(&rig).join(" "), before);
    assert_eq!(chosen(&mut rig), "Tab view, shown");
}

#[test]
fn beside_something_fixed_no_button_promises_what_it_cannot_do() {
    let mut rig = rig();
    let group = |key: &str| GroupPlan::new(key);
    let tabs = vec![
        TabPlan::new("file", []).fixed(),
        TabPlan::new(
            "home",
            [group("new").fixed(), group("delete"), group("sort")],
        ),
        TabPlan::new("view", []),
    ];
    rig.app.arrangement = Arrangement::new(tabs, QuickPlan::default());
    let mut buttons = |begins: &str| {
        let row = row(&mut rig, begins);
        rig.click(row);
        let mut nodes = nodes(&mut rig);
        nodes.retain(|node| node.info.role == Role::Button);
        let can = |label: &str| {
            let button = nodes.iter().find(|node| node.info.label == label);
            button.is_some_and(|button| !button.info.state.disabled)
        };
        ["Hide", "Up", "Down"].map(can)
    };
    assert_eq!(buttons("Tab file"), [false, false, false]);
    assert_eq!(buttons("Tab home"), [true, false, true]);
    assert_eq!(buttons("Group new"), [false, false, false]);
    assert_eq!(buttons("Group delete"), [true, false, true]);
    assert_eq!(buttons("Group sort"), [true, true, false]);
    // The fixed one is no reason to hide all others.
    assert!(rig.app.arrangement.show(Part::Tab("view"), false));
    let home = row(&mut rig, "Tab home");
    rig.click(home);
    assert!(!can(&mut rig, "Hide"));
}

#[test]
fn whatever_somebody_presses_the_keyboard_has_its_place() {
    let mut rig = rig_in(Shape::Dialog, (420.0, 520.0));
    wait();
    rig.named(Named::Tab);
    let keys = [
        Named::Tab,
        Named::Enter,
        Named::ArrowDown,
        Named::ArrowUp,
        Named::Space,
        Named::Backspace,
        Named::Escape,
        Named::End,
    ];
    let mut dice = 7_u32;
    for step in 0..800 {
        dice = dice.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        match dice >> 16 & 15 {
            at @ 0..8 => rig.named(keys[at as usize]),
            8 => rig.press(Key::Named(Named::Tab), Modifiers::SHIFT),
            9 => rig.press(Key::Named(Named::ArrowDown), Modifiers::ALT),
            10 => rig.write("co"),
            _ => rig.named(Named::Tab),
        };
        rig.frame();
        assert_ne!(focused(&mut rig), "", "after step {step}");
        let rows = rows(&rig.app.arrangement);
        let row = rig.app.page.rows.cursor().expect("a row");
        assert!(rows.contains(row), "after step {step}");
    }
}

#[test]
fn all_words_have_the_size_of_the_look() {
    let mut rig = rig();
    let height = |rig: &mut Rig<App, Message>, words: &str| {
        let mut texts = rig.texts().into_iter();
        let (_, at) = texts.find(|(text, _)| text == words).expect(words);
        at.height
    };
    let usual = height(&mut rig, "Tab home");
    let tick = |theme: &Theme, status| iced_widget::checkbox::primary(theme, status);
    rig.app.look = look::Arranger::default().tick(look::Tick::checkbox(tick).text(13));
    rig.frame();
    let small = height(&mut rig, "Show the bar");
    assert!(small < usual);
    // The words of the page count for all that has no size of its own.
    rig.app.look = look::Arranger::default().text(13, 12);
    rig.frame();
    for words in ["Tab home", "Command", "Place", "Above", "Below"] {
        let height = height(&mut rig, words);
        assert!((height - small).abs() < 0.1, "{words}: {height}");
    }
}

/// Only with tabs that somebody made.
fn without_tabs() -> Arrangement {
    Arrangement::new(Vec::new(), QuickPlan::default()).offering(NAMES.map(|(name, _)| name))
}

#[test]
fn a_new_tab_can_be_named_where_there_is_no_row_yet() {
    let make = |rig: &mut Rig<App, Message>, name: &str| {
        press(rig, "New tab");
        assert!(rig.app.page.is_open(), "{name}");
        assert_eq!(focused(rig), "Name of the tab");
        rig.write(name);
        rig.named(Named::Enter);
        assert_eq!(chosen(rig), format!("{name}, own, shown"));
        assert_eq!(focused(rig), "Ribbon");
    };
    let mut rig = rig();
    rig.app.arrangement = without_tabs();
    rig.app.page = State::new(&rig.app.arrangement);
    rig.frame();
    make(&mut rig, "First");
    // The last one goes, and the next one comes.
    press(&mut rig, "Remove");
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(tabs(&rig).is_empty());
    assert_eq!(focused(&mut rig), "Ribbon");
    make(&mut rig, "Again");
    // A state that knows nothing yet.
    rig.app.page = State::default();
    rig.app.arrangement = arrangement();
    rig.frame();
    press(&mut rig, "New tab");
    assert!(rig.app.page.is_open(), "the first press on the page");
    // Another arrangement from outside, without the row that was chosen.
    rig.app.arrangement = without_tabs();
    rig.app.page.close();
    rig.frame();
    make(&mut rig, "Second");
}

#[test]
fn the_row_of_a_long_list_stays_in_sight() {
    for shape in [Shape::Page, Shape::Fills, Shape::Dialog] {
        let mut rig = rig_in(shape, (600.0, 300.0));
        let tabs = (0..30).map(|at| TabPlan::new(format!("t{at}"), []));
        rig.app.arrangement = Arrangement::new(tabs.collect(), QuickPlan::default());
        rig.frame();
        walk_to(&mut rig, "Ribbon");
        rig.named(Named::Home);
        for at in 1..30 {
            rig.named(Named::ArrowDown);
            assert_eq!(chosen(&mut rig), format!("Tab t{at}, shown"));
            // The ribbon is a picture that comes first, so this is the row.
            let words = format!("Tab t{at}");
            let texts = rig.texts().into_iter().rev();
            let mut row = texts.filter(|(text, place)| *text == words && place.height > 12.0);
            assert!(row.next().is_some(), "{words}");
        }
    }
}

#[test]
fn a_long_list_is_as_high_as_the_look_says() {
    let mut rig = rig();
    let mut height = |count: usize, highest: Option<f32>| {
        let tabs = (0..count).map(|at| TabPlan::new(format!("t{at}"), []));
        rig.app.arrangement = Arrangement::new(tabs.collect(), QuickPlan::default());
        let look = look::Arranger::default();
        rig.app.look = highest.map_or(look.clone(), |highest| look.highest(highest));
        rig.frame();
        let mut nodes = nodes(&mut rig).into_iter();
        let list = nodes.find(|node| node.info.role == Role::List);
        list.expect("a list").bounds.height
    };
    let row = height(1, None);
    assert_eq!(height(10, None), 10.0 * row);
    assert_eq!(height(11, None), 11.0 * row, "no reason to scroll");
    for count in [12, 30] {
        assert_eq!(height(count, None), 10.5 * row, "{count}");
        assert_eq!(height(count, Some(100.0)), 100.0);
        assert_eq!(height(count, Some(f32::INFINITY)), count as f32 * row);
    }
    assert_eq!(height(5, Some(100.0)), 100.0);
}

#[test]
fn the_keyboard_has_its_place_when_nothing_is_left_to_add() {
    // Only two commands can be added.
    let all_but = |names: &[&str]| -> Vec<&'static str> {
        let all = NAMES.into_iter().map(|(name, _)| name);
        all.filter(|name| !names.contains(name)).collect()
    };
    let mut rig = rig();
    rig.app.off = all_but(&["copy", "cut"]);
    rig.app.arrangement.add_tab("Mine", 0);
    rig.frame();
    rig.named(Named::Tab);
    let mine = row(&mut rig, "Mine");
    rig.click(mine);
    let group = |rig: &mut Rig<App, Message>, name: &str| {
        press(rig, "New group");
        rig.write(name);
        rig.named(Named::Enter);
    };
    group(&mut rig, "Often");
    for typed in ["cop", "cut"] {
        assert_eq!(focused(&mut rig), "Command");
        rig.write(typed);
        rig.named(Named::Enter);
        press(&mut rig, "Add");
    }
    assert_eq!(focused(&mut rig), "Commands in “Often”", "all are there");
    // Taken out while it is off, it is nothing to choose either.
    rig.app.off = all_but(&[]);
    rig.frame();
    for left in ["Remove", "Ribbon"] {
        press(&mut rig, "Remove");
        assert_eq!(focused(&mut rig), left);
    }
    group(&mut rig, "Rare");
    assert_eq!(focused(&mut rig), "Ribbon", "nothing to fill it with");
    walk_to(&mut rig, "Quick access");
    press(&mut rig, "Remove");
    assert_eq!(focused(&mut rig), "Place");
    // A program may offer a name that the arrangement does not know.
    rig.app.arrangement = arrangement().offering(["copy"]);
    rig.app.off = all_but(&["copy", "cut"]);
    rig.frame();
    walk_to(&mut rig, "Command");
    rig.write("cop");
    rig.named(Named::Enter);
    press(&mut rig, "Add");
    assert_eq!(focused(&mut rig), "Quick access");
}

#[test]
fn a_tab_let_go_among_its_own_groups_stays() {
    let mut rig = rig();
    let from = row(&mut rig, "Tab view");
    for (group, by) in [
        ("Group show", -6.0),
        ("Group show", 6.0),
        ("Group zoom", 6.0),
        ("Group sort", 6.0),
    ] {
        let mut to = row(&mut rig, group);
        to.y += by;
        drag(&mut rig, from, to);
        assert_eq!(tabs(&rig), ["home", "view", "help"], "{group} {by}");
    }
    let alt = |rig: &mut Rig<App, Message>, key| rig.press(Key::Named(key), Modifiers::ALT);
    for (key, now) in [
        (Named::ArrowDown, ["home", "help", "view"]),
        (Named::Home, ["view", "home", "help"]),
        (Named::ArrowUp, ["view", "home", "help"]),
        (Named::End, ["home", "help", "view"]),
    ] {
        alt(&mut rig, key);
        assert_eq!(tabs(&rig), now, "{key:?}");
        assert_eq!(chosen(&mut rig), "Tab view, shown");
    }
}

#[test]
fn what_stands_there_twice_says_what_it_is_for() {
    let mut rig = rig();
    rig.app.arrangement.add_group("home", "Mine", 0);
    rig.frame();
    let mine = row(&mut rig, "Mine");
    rig.click(mine);
    walk_to(&mut rig, "Command");
    rig.write("cop");
    rig.named(Named::Enter);
    press(&mut rig, "Add");
    let nodes = nodes(&mut rig);
    let lists = ["Ribbon", "Commands in “Mine”", "Quick access"];
    let says = |label: &str| -> Vec<_> {
        let is = |node: &&Node| node.info.label == label && node.info.role != Role::Row;
        let nodes = nodes.iter().filter(is);
        nodes
            .filter_map(|node| node.info.description.as_deref())
            .collect()
    };
    for label in ["Up", "Down", "Remove"] {
        assert_eq!(says(label), lists, "{label}");
    }
    for label in ["Command", "Add"] {
        assert_eq!(says(label), lists[1..], "{label}");
    }
}
