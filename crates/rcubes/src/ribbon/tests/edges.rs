//! What a ribbon does with unusual sizes, places and orders.

use iced_core::keyboard::key::Named;
use iced_core::mouse::{self, Button};
use iced_core::{Event, Length, Point, Rectangle, Size, Theme, touch};
use iced_widget::{Space, column, container, row};
use rcubes_test::Element;

use super::small::{Small, SmallRig, below, click, labels, open};
use super::{Message, Page, command, home, opens, words};
use crate::access::{self, Node, Role};
use crate::focus::Window;
use crate::icon::Icon;
use crate::look;
use crate::ribbon::{Bar, Command, Display, Group, Panel, Quick, Ribbon, Tab, Typing};

fn nodes(rig: &mut SmallRig) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn all_named(rig: &mut SmallRig, label: &str) -> Vec<Node> {
    let mut nodes = nodes(rig);
    nodes.retain(|node| node.info.label == label && node.info.role == Role::Button);
    nodes
}

/// In something that scrolls to the side it is as wide as its widest part, not only as its groups.
#[test]
fn without_an_end_it_is_as_wide_as_its_widest_part() {
    fn view(app: &Small, bars: bool) -> Element<'_, Message> {
        let names = [
            "Home",
            "A longer title",
            "Another long title",
            "The last title",
        ];
        let tabs = names.into_iter().enumerate().map(|(at, name)| {
            let page = if at == 0 { Page::Home } else { Page::View };
            Tab::new(page, name)
        });
        let tabs = if bars { Vec::new() } else { tabs.collect() };
        let groups = vec![Group::new("One").large(command("Cut", Icon::Cut))];
        let mut ribbon = Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon);
        let many = || ["Save the page", "Send the page", "Print the page"];
        if bars {
            let many = many().map(|name| command(name, Icon::Save));
            ribbon = ribbon.quick(Quick::above("Quick access", many));
        } else {
            ribbon = ribbon.beside(many().map(|name| command(name, Icon::Save)));
        }
        let ribbon = container(ribbon).width(Length::Shrink);
        let all = iced_widget::scrollable(row![ribbon]).horizontal();
        Window::new(column![all, Space::new().height(100)]).into()
    }
    let mut rig = open(2000.0, |app| view(app, true));
    let seen = labels(&mut rig);
    assert!(seen.contains(&"Print the page".to_owned()), "{seen:?}");
    let mut rig = open(2000.0, |app| view(app, false));
    let seen = labels(&mut rig);
    assert!(!seen.contains(&"All tabs".to_owned()), "{seen:?}");
    // With its words, not as an icon alone.
    let texts: Vec<_> = rig.texts().into_iter().map(|(text, _)| text).collect();
    assert!(texts.contains(&"Print the page".to_owned()), "{texts:?}");
}

/// Of two bars with the same command the one that was pressed has the menu.
#[test]
fn the_same_command_opens_in_the_lower_bar_too() {
    fn view(app: &Small) -> Element<'_, Message> {
        let sort = || opens("Sort", Icon::Filter, ["By name", "By date"]).alone();
        let ribbon = Ribbon::new(words(), &app.state, Vec::new(), Vec::new(), Message::Ribbon)
            .quick(Quick::above("Above", [sort()]))
            .quick(Quick::below("Below", [sort()]));
        below(ribbon)
    }
    let mut rig = open(600.0, view);
    let expanded = |rig: &mut SmallRig| {
        let all = all_named(rig, "Sort").into_iter();
        all.map(|node| node.info.state.expanded == Some(true))
            .collect::<Vec<_>>()
    };
    click(&mut rig, "Sort", 1);
    assert_eq!(expanded(&mut rig), [false, true]);
    assert_eq!(rig.app.state.opened_in(), Some(Bar::Quick));
    rig.named(Named::Escape);
    click(&mut rig, "Sort", 0);
    assert_eq!(expanded(&mut rig), [true, false]);
}

/// The program saves how much of it shows, so a name that nobody has must not change that.
#[test]
fn only_a_command_of_the_band_unfolds_it() {
    fn view(app: &Small) -> Element<'_, Message> {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let quick = opens("Quick", Icon::Filter, ["By name", "By date"]).alone();
        let ribbon = Ribbon::new(words(), &app.state, tabs, home(), Message::Ribbon)
            .quick(Quick::above("Quick access", [quick]));
        below(ribbon)
    }
    let mut rig = open(900.0, view);
    rig.app.state.show(Display::Tabs);
    rig.app.state.open("unknown");
    rig.frame();
    assert!(rig.app.state.is_folded() && !rig.app.state.is_open());
    rig.app.state.open("Quick");
    rig.frame();
    assert!(rig.app.state.is_folded() && rig.app.state.is_open());
    rig.app.state.close();
    rig.app.state.open("Sort");
    rig.frame();
    assert!(!rig.app.state.is_folded() && rig.app.state.is_open());
}

/// The end of a touch may never come, such as when the system takes it for a gesture.
#[test]
fn a_touch_that_never_ends_does_not_block_the_next() {
    fn view(app: &Small, covered: bool) -> Element<'_, Message> {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let ribbon = Ribbon::new(words(), &app.state, tabs, home(), Message::Ribbon);
        below(ribbon.covered(covered))
    }
    let touched = |rig: &mut SmallRig, id, ends: bool| {
        let position = all_named(rig, "Cut")[0].bounds.center();
        let id = touch::Finger(id);
        rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
        if ends {
            rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
        }
    };
    let mut rig = open(900.0, |app| view(app, false));
    touched(&mut rig, 1, false);
    rig.point(Point::new(600.0, 450.0));
    rig.send(Event::Mouse(mouse::Event::ButtonPressed(Button::Left)));
    rig.send(Event::Mouse(mouse::Event::ButtonReleased(Button::Left)));
    touched(&mut rig, 2, true);
    assert_eq!(rig.app.log, ["Cut"]);
    let mut rig = open(900.0, |app| view(app, !app.text.is_empty()));
    touched(&mut rig, 1, false);
    rig.app.text = "covered".into();
    rig.frame();
    rig.app.text.clear();
    rig.frame();
    touched(&mut rig, 2, true);
    assert_eq!(rig.app.log, ["Cut"]);
}

/// Everything round the band with the usual look and sizes that nobody can draw or hit.
fn odd(app: &Small, size: f32, one_row: bool) -> Element<'_, Message> {
    let both = Size::new(size, size);
    let look = look::Ribbon::default()
        .quick(size)
        .one_row(size)
        .in_row(both, size)
        .beside(both)
        .closer([size], size);
    let tabs = vec![
        Tab::new(Page::Home, "I"),
        Tab::new(Page::View, "View").shrinks(),
    ];
    let one = |name| command(name, Icon::Save).alone();
    let ribbon = Ribbon::new(words(), &app.state, tabs, home(), Message::Ribbon)
        .quick(Quick::above("Above", [one("Above it")]))
        .quick(Quick::in_row("In the row", [one("In it")]))
        .beside([one("Beside it")])
        .one_row(one_row)
        .look(look);
    below(ribbon)
}

#[test]
fn a_look_with_odd_sizes_can_be_drawn() {
    let views: [fn(&Small) -> Element<'_, Message>; 7] = [
        |app| odd(app, f32::NAN, false),
        |app| odd(app, f32::NAN, true),
        |app| odd(app, f32::INFINITY, false),
        |app| odd(app, f32::INFINITY, true),
        |app| odd(app, -5.0, false),
        |app| odd(app, -5.0, true),
        |app| odd(app, 8.0, true),
    ];
    for view in views {
        open(900.0, view).picture(&Theme::Light, 1.0);
    }
}

/// A look that changes only a part keeps the rest, first of all what a finger needs.
#[test]
fn the_usual_look_with_other_sizes_keeps_room_for_a_finger() {
    let mut rig = open(900.0, |app| odd(app, 8.0, false));
    for node in nodes(&mut rig) {
        if matches!(node.info.role, Role::Button | Role::Tab) {
            let Rectangle { width, height, .. } = node.bounds;
            assert!(width >= 24.0 && height >= 24.0, "{node:?}");
        }
    }
}

/// The name of a group shows nowhere in one row. Who cannot see that hears it all the same.
#[test]
fn one_row_has_the_names_of_its_groups_for_a_reader() {
    let mut rig = open(1600.0, |app| {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let ribbon = Ribbon::new(words(), &app.state, tabs, home(), Message::Ribbon);
        below(ribbon.one_row(true))
    });
    let nodes = nodes(&mut rig);
    let at = |label: &str, role| {
        let mut all = nodes.iter();
        all.position(|node| node.info.label == label && node.info.role == role)
            .unwrap_or_else(|| panic!("no {label}: {nodes:?}"))
    };
    let folder = at("Folder", Role::Heading);
    assert!(at("Clipboard", Role::Heading) < at("Cut", Role::Button));
    assert!(at("Cut", Role::Button) < folder && folder < at("Rename", Role::Button));
}

/// The number of the page counts whether it is said before the menu or behind it.
#[test]
fn the_page_of_a_menu_may_be_said_first() {
    let entries = || vec![crate::float::Entry::new("One", Some(Message::Do("One"))).into()];
    let one = || Command::new("more", "More of it", Icon::Info, None);
    assert_eq!(one().page(2).menu("All", entries).page, 2);
    assert_eq!(one().menu("All", entries).page(2).page, 2);
}

/// The arrow that closes a field while somebody types is as large as every button.
#[test]
fn the_arrow_of_a_typed_field_has_room_for_a_finger() {
    fn view(app: &Small) -> Element<'_, Message> {
        let field = |name, plain| {
            let field = opens(name, Icon::Info, ["9", "11"]);
            let typing = Typing::new("11", Message::Typed);
            let field = if plain {
                field.plain_field(80.0, "11")
            } else {
                field.field(80.0, "11")
            };
            field.typing(typing)
        };
        let group = Group::new("Text").rows([[field("Plain", true), field("Signed", false)]]);
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let ribbon = Ribbon::new(words(), &app.state, tabs, vec![group], Message::Ribbon);
        below(ribbon)
    }
    for name in ["Plain", "Signed"] {
        let mut rig = open(600.0, view);
        rig.app.state.open(name);
        rig.frame();
        let nodes = nodes(&mut rig);
        let field = nodes.iter().find(|node| node.info.label == name);
        let field = field.expect("the field").bounds;
        rig.click(Point::new(field.x + field.width - 23.0, field.center_y()));
        assert!(!rig.app.state.is_open(), "{name}");
    }
}

/// A window with too little room for "Rest" and "More", whose menus hang at the button of the list.
fn hidden(app: &Small) -> Ribbon<'_, Page, Message> {
    let tabs = vec![Tab::new(Page::Home, "Home")];
    let wide = |name| command(name, Icon::Info);
    let groups = vec![
        Group::new("First").stack([wide("The first of all commands")]),
        Group::new("Second").stack([
            opens("Sort", Icon::Filter, ["By name", "By date"]),
            opens("Colour", Icon::Info, ["Red", "Blue"]),
            wide("The longest name of all"),
        ]),
    ];
    Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon)
}

fn focused(rig: &mut SmallRig) -> Option<String> {
    let mut nodes = nodes(rig).into_iter();
    let found = nodes.find(|node| node.focused && node.info.role == Role::MenuItem);
    found.map(|node| node.info.label)
}

/// The menus of all commands without room stand at one button. None has anything of the one before.
#[test]
fn a_menu_at_the_button_of_the_list_begins_anew() {
    let mut rig = open(280.0, |app| below(hidden(app)));
    rig.app.state.open("Sort");
    rig.frame();
    rig.named(Named::ArrowDown);
    assert_eq!(focused(&mut rig).as_deref(), Some("By date"));
    rig.app.state.open("Colour");
    rig.frame();
    assert_eq!(
        focused(&mut rig).as_deref(),
        Some("Red"),
        "with the keyboard"
    );
    // The pointer had an entry, and nothing under it may be lit when others come.
    let at = rig.find("Red");
    rig.point(at);
    assert_eq!(focused(&mut rig).as_deref(), Some("Red"));
    rig.app.state.open("Sort");
    rig.frame();
    assert_eq!(focused(&mut rig), None, "with the pointer");
}

/// The bar of a list that is higher than its room stands beside its commands.
#[test]
fn a_list_that_scrolls_is_wider_by_its_bar() {
    let mut wide = [500.0, 160.0].map(|height| {
        let mut rig = open(280.0, |app| below(hidden(app)));
        rig.resize((280.0, height));
        rig.app.state.open_list(true);
        rig.frame();
        let nodes = nodes(&mut rig);
        let mut lists = nodes.iter().filter(|node| node.info.role == Role::Dialog);
        let list = lists.next().expect("the list").bounds;
        let name = "The longest name of all";
        let mut rows = nodes.iter().filter(|node| node.info.label == name);
        let row = rows.next().expect("its last command").bounds;
        (
            list.width,
            row.width,
            list.x + list.width - row.x - row.width,
        )
    });
    let [free, scrolls] = &mut wide;
    assert!(
        (scrolls.0 - free.0 - 12.0).abs() < 0.1,
        "{free:?} {scrolls:?}"
    );
    assert!((scrolls.1 - free.1).abs() < 0.1, "{free:?} {scrolls:?}");
    assert!(
        (scrolls.2 - free.2 - 12.0).abs() < 0.1,
        "{free:?} {scrolls:?}"
    );
}

/// The rows of a list stay where they were as long as the window has the ribbon.
#[test]
fn rows_stay_scrolled_in_every_form_of_the_ribbon() {
    fn view(app: &Small) -> Element<'_, Message> {
        let tabs = vec![Tab::new(Page::Home, "Home"), Tab::new(Page::View, "View")];
        let rows = ["One", "Two", "Three", "Four", "Five"];
        let steps = rows.map(|name| command(name, Icon::Info));
        let steps =
            Group::new("Steps").gallery(command("Run a step", Icon::Info).no_arrow(), steps);
        let groups = match app.state.tab() {
            Page::Home => vec![steps],
            Page::View => vec![Group::new("Zoom").large(command("Larger", Icon::Add))],
        };
        let ribbon = Ribbon::new(
            words().scroll("Rows above", "Rows below"),
            &app.state,
            tabs,
            groups,
            Message::Ribbon,
        );
        below(ribbon.one_row(app.text == "row"))
    }
    let first = |rig: &mut SmallRig| {
        let texts = rig.texts().into_iter().map(|(text, _)| text);
        let mut rows = texts.filter(|text| ["One", "Two", "Three"].contains(&text.as_str()));
        rows.next()
    };
    let mut rig = open(500.0, view);
    assert_eq!(first(&mut rig).as_deref(), Some("One"));
    click(&mut rig, "Rows below", 0);
    click(&mut rig, "Rows below", 0);
    assert_eq!(first(&mut rig).as_deref(), Some("Three"));
    let ways: [fn(&mut Small, bool); 5] = [
        |app, there| {
            app.state
                .choose(if there { Page::View } else { Page::Home })
        },
        |app, there| app.state.fold(there),
        |app, there| app.text = if there { "row" } else { "" }.into(),
        |app, there| {
            app.state
                .show(if there { Display::Away } else { Display::All });
        },
        |app, there| app.state.open_list(there),
    ];
    for (number, way) in ways.into_iter().enumerate() {
        way(&mut rig.app, true);
        rig.frame();
        way(&mut rig.app, false);
        rig.frame();
        assert_eq!(first(&mut rig).as_deref(), Some("Three"), "{number}");
    }
}

/// The button of the rows has words of its own, which stand in the list where the band has no room.
#[test]
fn the_button_of_the_rows_has_its_own_words() {
    fn view(app: &Small) -> Element<'_, Message> {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let rows = ["One", "Two", "Three", "Four"].map(|name| command(name, Icon::Info));
        let all = Command::new("steps", "Steps", Icon::Info, None).listed("Run a much longer step");
        let all = all.menu("All steps", Vec::new);
        let groups = vec![
            Group::new("New").stack([command("The first of all commands", Icon::Add)]),
            Group::new("Steps").gallery(all, rows),
        ];
        below(Ribbon::new(
            words(),
            &app.state,
            tabs,
            groups,
            Message::Ribbon,
        ))
    }
    let mut rig = open(200.0, view);
    rig.app.state.open_list(true);
    rig.frame();
    let row = all_named(&mut rig, "Run a much longer step")[0].bounds;
    let mut wide = open(400.0, view);
    wide.frame();
    assert!(all_named(&mut wide, "Run a much longer step").is_empty());
    assert!(!all_named(&mut wide, "Steps").is_empty(), "in the band");
    let texts = rig.texts().into_iter();
    let in_row = texts.filter(|(_, place)| row.contains(place.center()));
    let words: Vec<_> = in_row.map(|(text, _)| text).collect();
    // The icon and the words, and no arrow behind them.
    assert_eq!(words.len(), 2, "{words:?}");
    assert_eq!(words[1], "Run a much longer step");
}

/// A panel of a command without room hangs at the button of the list, which stays closed.
#[test]
fn a_panel_without_room_in_one_row_hangs_at_the_button_of_the_list() {
    fn view(app: &Small) -> Element<'_, Message> {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let rows = ["One", "Two", "Three", "Four"].map(|name| command(name, Icon::Info));
        let panel = |name| Command::new(name, name, Icon::Info, None).panel(Panel::new(name).led());
        let first = Group::new("New").stack([command("The first of all commands", Icon::Add)]);
        let groups = vec![
            first,
            Group::new("Steps")
                .gallery(panel("Run"), rows)
                .stack([panel("Import")]),
        ];
        let ribbon = Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon);
        let ribbon = ribbon.panel("Run", || iced_widget::text("Which step").into());
        let ribbon = ribbon.panel("Import", || iced_widget::text("Which file").into());
        below(ribbon.one_row(true))
    }
    for (name, words) in [("Run", "Which step"), ("Import", "Which file")] {
        let mut rig = open(280.0, view);
        rig.app.state.open_in(Bar::Band, name);
        rig.frame();
        assert!(rig.app.state.is_open() && !rig.app.state.is_list_open());
        let texts: Vec<_> = rig.texts().into_iter().map(|(text, _)| text).collect();
        assert!(texts.contains(&words.to_owned()), "{texts:?}");
    }
}

/// In the list a command is as wide as the longest one, and its panel may be, too, with any padding.
#[test]
fn a_panel_in_the_list_is_as_wide_as_its_row_where_the_program_wants_it() {
    fn view(app: &Small, padding: f32) -> Element<'_, Message> {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let panel = Panel::new("Sizes").led();
        let panel = if app.text == "wide" {
            panel.as_wide()
        } else {
            panel
        };
        let size = Command::new("size", "Size", Icon::Info, None).panel(panel);
        let long = command("The longest name of all", Icon::Info);
        let groups = vec![
            Group::new("New").stack([command("The first of all commands", Icon::Add)]),
            Group::new("Second").stack([size, long]),
        ];
        let look = look::Popover::default().padding(padding);
        let ribbon = Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon)
            .menus_in_list(true)
            .look(look::Ribbon::default().panel(look))
            .panel("size", || {
                container(Space::new().width(20).height(20)).into()
            });
        below(ribbon)
    }
    let views: [fn(&Small) -> Element<'_, Message>; 2] =
        [|app| view(app, 0.0), |app| view(app, 6.0)];
    for view in views {
        let [narrow, wide] = ["", "wide"].map(|text| {
            let mut rig = open(280.0, view);
            rig.app.text = text.into();
            rig.app.state.open("size");
            rig.frame();
            rig.frame();
            let nodes = nodes(&mut rig);
            let of = |role, label: &str| {
                let mut found = nodes.iter().filter(|node| node.info.role == role);
                let found = found.find(|node| node.info.label == label);
                found.unwrap_or_else(|| panic!("{nodes:?}")).bounds.width
            };
            (of(Role::Button, "Size"), of(Role::Dialog, "Sizes"))
        });
        assert!(narrow.1 < 40.0, "{narrow:?}");
        assert!((wide.1 - wide.0).abs() < 0.1, "{wide:?}");
    }
}
