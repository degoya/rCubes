//! What stands round the band: the row of the tabs, the quick access bars, and the line of a ribbon that
//! is away.

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::{Event, Point, Rectangle, keyboard, touch};
use iced_runtime::Task;
use iced_widget::{Space, column};
use rcubes_test::{Element, Rig};

use super::small::{Small, SmallRig, below, click, labels, open};
use super::{Message, Page, command, home, opens, words};
use crate::access::{self, Node, Role};
use crate::focus::Window;
use crate::icon::Icon;
use crate::look;
use crate::ribbon::{self, Bar, Command, Display, Group, Quick, Ribbon, State, Tab, Words};

fn view(app: &Small) -> Element<'_, Message> {
    let tabs = vec![
        Tab::new(Page::Home, "Home").letters("H"),
        Tab::new(Page::View, "View").letters("W"),
    ];
    let sort = opens("Sort", Icon::Filter, ["By name", "By date"]).alone();
    let save = command("Save", Icon::Save).alone().letters("1");
    let quick = Quick::above("Quick access", [save, sort.letters("2")]);
    let row = Quick::in_row("This page", [command("Back", Icon::Undo).alone()]);
    let words = words().show("Show the ribbon").hide("Hide the ribbon");
    let ribbon = Ribbon::new(words, &app.state, tabs, home(), Message::Ribbon)
        .quick(quick)
        .quick(row)
        .beside([
            command("Window", Icon::Folder),
            command("Close", Icon::Close).alone(),
        ]);
    below(ribbon)
}

fn focused(rig: &mut SmallRig) -> String {
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let found = nodes.into_iter().find(|node| node.focused);
    found.map_or_else(String::new, |node| node.info.label)
}

/// Goes on with Tab until this has the keyboard.
fn focus(rig: &mut SmallRig, label: &str) {
    for _ in 0..20 {
        if focused(rig) == label {
            return;
        }
        rig.named(Named::Tab);
    }
    panic!("{label} never got the keyboard");
}

#[test]
fn what_stands_round_the_tabs_acts() {
    let mut rig = open(1200.0, view);
    for name in ["Save", "Back", "Window", "Close"] {
        click(&mut rig, name, 0);
        assert_eq!(std::mem::take(&mut rig.app.log), [name]);
    }
    assert!(labels(&mut rig).contains(&"Quick access".to_owned()));
}

#[test]
fn the_same_command_opens_at_the_bar_where_it_was_pressed() {
    let mut rig = open(1200.0, view);
    click(&mut rig, "Sort", 0);
    assert_eq!(rig.app.state.opened_in(), Some(Bar::Quick));
    click(&mut rig, "By date", 0);
    assert_eq!(rig.app.log, ["By date"]);
    click(&mut rig, "Sort", 1);
    assert_eq!(rig.app.state.opened_in(), Some(Bar::Band));
}

#[test]
fn a_ribbon_that_is_away_comes_back_for_now() {
    let mut rig = open(1200.0, view);
    rig.app.state.show(Display::Away);
    rig.frame();
    assert_eq!(labels(&mut rig), ["Show the ribbon"]);
    click(&mut rig, "Show the ribbon", 0);
    assert!(rig.app.state.is_peeking());
    assert!(labels(&mut rig).contains(&"Paste".to_owned()));
    // It stays while one works with it.
    click(&mut rig, "Cut", 0);
    assert!(rig.app.state.is_peeking());
    click(&mut rig, "Hide the ribbon", 0);
    assert_eq!(labels(&mut rig), ["Show the ribbon"]);
}

fn escape(repeat: bool) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(Named::Escape),
        modified_key: Key::Named(Named::Escape),
        physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Escape),
        location: keyboard::Location::Standard,
        modifiers: Modifiers::empty(),
        text: None,
        repeat,
    })
}

#[test]
fn escape_puts_it_away_again_after_what_is_open() {
    let mut rig = open(1200.0, view);
    rig.app.state.show(Display::Away);
    rig.app.state.peek(true);
    rig.app.state.open_in(Bar::Band, "Sort");
    rig.frame();
    rig.send(escape(false));
    assert_eq!(rig.app.state.opened(), None);
    // Held, it goes no further.
    rig.send(escape(true));
    assert!(rig.app.state.is_peeking());
    rig.send(escape(false));
    assert!(rig.app.state.is_away());
    // It never ends the mode.
    rig.send(escape(false));
    assert_eq!(rig.app.state.display(), Display::Away);
}

#[test]
fn alt_brings_it_back_until_the_command_ran() {
    let mut rig = open(1200.0, view);
    rig.app.state.show(Display::Away);
    rig.frame();
    rig.press(Key::Named(Named::Alt), Modifiers::ALT);
    assert!(labels(&mut rig).contains(&"Home".to_owned()));
    rig.write("h");
    rig.write("x");
    assert_eq!(rig.app.log, ["Cut"]);
    assert_eq!(labels(&mut rig), ["Show the ribbon"]);
}

/// In the look of a program.
fn painted(app: &Small) -> Element<'_, Message> {
    let look = look::Ribbon::new(
        |_, _| Default::default(),
        |_, _| Default::default(),
        look::RibbonStyle::of,
    );
    let tabs = vec![Tab::new(Page::Home, "Home")];
    let words = words().show("Show the ribbon");
    below(Ribbon::new(words, &app.state, tabs, home(), Message::Ribbon).look(look))
}

#[test]
fn a_finger_brings_it_back() {
    // In the look of a program the button stands at the end, but all of the line acts.
    for (usual, x) in [(true, 600.0), (false, 30.0), (false, 1180.0)] {
        let mut rig = open(1200.0, if usual { view } else { painted });
        rig.app.state.show(Display::Away);
        rig.frame();
        let (id, position) = (touch::Finger(1), Point::new(x, 8.0));
        rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
        rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
        assert!(rig.app.state.is_peeking(), "{x}");
    }
}

#[test]
fn the_keyboard_stays_in_a_ribbon_that_goes_away_and_comes_back() {
    let mut rig = open(1200.0, view);
    focus(&mut rig, "Paste");
    rig.app.state.show(Display::Away);
    rig.frame();
    assert_eq!(focused(&mut rig), "Show the ribbon");
    rig.named(Named::Enter);
    assert!(rig.app.state.is_peeking());
    assert_eq!(focused(&mut rig), "Hide the ribbon");
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "Show the ribbon");
    rig.app.state.show(Display::All);
    rig.frame();
    assert_eq!(focused(&mut rig), "Hide the commands");
}

#[test]
fn a_digit_runs_a_command_of_the_quick_access_bar() {
    let mut rig = open(1200.0, view);
    rig.app.state.fold(true);
    rig.frame();
    rig.press(Key::Named(Named::Alt), Modifiers::ALT);
    rig.write("1");
    assert_eq!(rig.app.log, ["Save"]);
    assert!(!rig.app.state.is_open());
    rig.press(Key::Named(Named::Alt), Modifiers::ALT);
    rig.write("2");
    assert_eq!(rig.app.state.opened_in(), Some(Bar::Quick));
    assert!(rig.app.state.is_folded(), "the bar shows all the same");
}

#[test]
fn a_command_without_room_in_the_bar_opens_at_its_end() {
    // Room for the first and not for the second.
    let mut rig = open(60.0, view);
    let count = |rig: &mut SmallRig| labels(rig).iter().filter(|one| *one == "Sort").count();
    let before = count(&mut rig);
    rig.app.state.open_in(Bar::Quick, "Sort");
    rig.frame();
    rig.named(Named::Enter);
    assert_eq!(rig.app.log, ["By name"]);
    assert_eq!(count(&mut rig), before);
}

#[test]
fn the_keyboard_goes_to_the_command_before_one_that_has_no_room_any_more() {
    let mut rig = open(1200.0, view);
    focus(&mut rig, "Save");
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig), "Sort");
    rig.resize((60.0, 500.0));
    assert_eq!(focused(&mut rig), "Save");
}

/// A ribbon with tabs of the user among those of the program.
struct Own {
    state: State<usize>,
    look: look::Ribbon,
    beside: bool,
}

#[derive(Debug, Clone)]
enum Said {
    Ribbon(ribbon::Event<usize>),
    Nothing,
}

const TITLES: [(&str, bool); 5] = [
    ("Home", false),
    ("Send and receive", false),
    ("Work", true),
    ("Everything for the customers in the north", true),
    ("Travel and invoices", true),
];

fn own_view(app: &Own) -> Element<'_, Said> {
    let tabs = TITLES.iter().enumerate().map(|(at, (title, own))| {
        let tab = Tab::new(at, *title);
        if *own { tab.shrinks() } else { tab }
    });
    let one = |name, icon| Command::new(name, name, icon, Some(Said::Nothing));
    let words = Words::new("Commands").all_tabs("All tabs").unfold("Show");
    let groups = vec![Group::new("Group").large(one("Large", Icon::Add))];
    let mut ribbon = Ribbon::new(words, &app.state, tabs.collect(), groups, Said::Ribbon)
        .first(one("File", Icon::File))
        .look(app.look.clone());
    if app.beside {
        ribbon = ribbon.beside([
            one("In a window", Icon::Folder),
            one("Close", Icon::Close).alone(),
        ]);
    }
    Window::new(column![ribbon, Space::new().height(100)]).into()
}

fn own(width: f32, look: look::Ribbon, beside: bool) -> Rig<Own, Said> {
    rcubes_test::load_font(crate::icon::FONT);
    let update = |app: &mut Own, said| {
        if let Said::Ribbon(event) = said {
            app.state.update(event);
        }
        Task::none()
    };
    let app = Own {
        state: State::new(0),
        look,
        beside,
    };
    Rig::new(app, own_view, update, (width, 500.0))
}

fn nodes(rig: &mut Rig<Own, Said>) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

/// The tabs that show.
fn tabs(rig: &mut Rig<Own, Said>) -> Vec<(String, Rectangle)> {
    let nodes = nodes(rig).into_iter();
    let tabs = nodes.filter(|node| node.info.role == Role::Tab);
    tabs.map(|node| (node.info.label, node.bounds)).collect()
}

fn place(rig: &mut Rig<Own, Said>, label: &str) -> Option<Rectangle> {
    let mut nodes = nodes(rig).into_iter();
    let found = nodes.find(|node| node.info.label == label);
    found.map(|node| node.bounds)
}

#[test]
fn only_the_tabs_of_the_user_are_cut_and_the_longest_first() {
    let mut rig = own(1600.0, look::Ribbon::usual(), false);
    let whole = tabs(&mut rig);
    let mut last: Vec<f32> = whole.iter().map(|(_, at)| at.width).collect();
    let mut cut = false;
    for width in (460..1600).rev().step_by(7) {
        rig.resize((width as f32, 500.0));
        let now = tabs(&mut rig);
        assert_eq!(now.len(), TITLES.len(), "{width}");
        assert!(place(&mut rig, "All tabs").is_none(), "{width}");
        let end = now[4].1;
        assert!(end.x + end.width <= width as f32, "{width}");
        for (at, (_, place)) in now.iter().enumerate() {
            let full = whole[at].1.width;
            // What is calculated for a title is a little more than it takes.
            assert!(place.width <= last[at] + 4.0, "{width} {at}");
            if at < 2 {
                assert!((place.width - full).abs() < 0.01, "{width} {at}");
            }
            last[at] = place.width;
        }
        let is_cut = |at: usize| now[at].1.width < whole[at].1.width - 0.5;
        // The longest is always cut before a shorter one, and then they are as wide as each other.
        assert!(!is_cut(4) || is_cut(3), "{width}");
        assert!(!is_cut(2) || is_cut(4), "{width}");
        assert!(!is_cut(4) || (now[3].1.width - now[4].1.width).abs() < 0.01);
        cut |= is_cut(3);
    }
    assert!(cut);
}

#[test]
fn a_hint_has_the_whole_title_of_a_tab_that_is_cut() {
    let mut rig = own(620.0, look::Ribbon::usual(), false);
    let whole = TITLES[3].0;
    let at = place(&mut rig, whole).expect("the tab").center();
    rig.point(at);
    rig.frame();
    rig.now += std::time::Duration::from_secs(1);
    rig.frame();
    let nodes = nodes(&mut rig).into_iter();
    let mut hints = nodes.filter(|node| node.info.role == Role::Tooltip);
    assert_eq!(hints.next().expect("a hint").info.label, whole);
}

#[test]
fn folding_changes_no_tab() {
    let mut rig = own(620.0, look::Ribbon::usual(), false);
    let before = tabs(&mut rig);
    rig.app.state.fold(true);
    rig.frame();
    assert_eq!(tabs(&mut rig), before);
    let end = before[4].1;
    let button = place(&mut rig, "Show").expect("the button");
    assert!(end.x + end.width <= button.x);
}

#[test]
fn tabs_that_still_have_no_room_are_in_a_list_or_end_at_the_edge() {
    let mut rig = own(300.0, look::Ribbon::usual(), false);
    assert!(place(&mut rig, "All tabs").is_some());
    let mut rig = own(300.0, look::Ribbon::usual().cuts_tabs(), false);
    assert!(place(&mut rig, "All tabs").is_none());
    let all = tabs(&mut rig);
    assert_eq!(
        all.len(),
        TITLES.len(),
        "whoever cannot see them hears of all"
    );
    for (title, at) in all {
        assert!(at.x + at.width <= 300.0, "{title} {at:?}");
    }
}

#[test]
fn the_row_gets_narrower_in_steps_and_the_words_beside_the_tabs_go_between() {
    let look = look::Ribbon::usual().closer([10.0, 8.0, 6.0, 4.0, 2.0], 6.0);
    let mut rig = own(1600.0, look, true);
    let wide = |rig: &mut Rig<Own, Said>| {
        let home = &tabs(rig)[0].1;
        home.width
    };
    let first = wide(&mut rig);
    let words = place(&mut rig, "In a window").expect("the command").width;
    let mut steps = vec![0.0];
    let mut lost_at = None;
    for width in (300..1600).rev() {
        rig.resize((width as f32, 500.0));
        let less = (first - wide(&mut rig)).round();
        if steps.last() != Some(&less) {
            steps.push(less);
        }
        let window = place(&mut rig, "In a window").expect("the command");
        if window.width < words && lost_at.is_none() {
            lost_at = Some(less);
        }
        assert!(lost_at.is_none() || window.width < words, "{width}: once");
        let end = tabs(&mut rig).last().expect("a tab").1;
        assert!(end.x + end.width <= window.x, "{width}");
    }
    // Each step takes the room at both sides. With the words gone there is room for wide ones again.
    assert_eq!(steps, [0.0, 4.0, 8.0, 0.0, 4.0, 8.0, 12.0, 16.0]);
    assert_eq!(lost_at, Some(0.0));
}
