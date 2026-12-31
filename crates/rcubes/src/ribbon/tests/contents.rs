//! What the program puts into a ribbon, and commands outside of one.

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::{Color, Font, Point, Theme};
use iced_widget::row;
use rcubes_test::Element;

use super::small::{Small, below, click, labels, open};
use super::{Message, Page, command, home, opens, words};
use crate::float::Entry;
use crate::focus::Window;
use crate::icon::Icon;
use crate::input;
use crate::ribbon::{Command, Gives, Group, Loose, Panel, Quick, Ribbon, State, Tab, Typing};

fn with_panel(app: &Small) -> Element<'_, Message> {
    let color = || Command::new("color", "Colour", Icon::Info, None).panel("Colours");
    let tabs = vec![Tab::new(Page::Home, "Home")];
    let groups = vec![Group::new("Text").large(color())];
    let ribbon = Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon)
        .quick(Quick::above("Quick access", [color()]))
        .panel("color", || {
            input::button("Red", Some(Message::Do("Red"))).into()
        });
    below(ribbon)
}

#[test]
fn a_panel_stays_open_until_the_program_closes_it() {
    let mut rig = open(600.0, with_panel);
    for number in 0..2 {
        click(&mut rig, "Colour", number);
        click(&mut rig, "Red", 0);
        click(&mut rig, "Red", 0);
        assert_eq!(std::mem::take(&mut rig.app.log), ["Red", "Red"]);
        assert_eq!(rig.app.state.opened(), Some("color"));
        rig.app.state.close();
        rig.frame();
        assert!(!labels(&mut rig).contains(&"Red".to_owned()));
    }
}

#[test]
fn a_panel_opens_in_the_list_and_at_the_end() {
    fn view(app: &Small) -> Ribbon<'_, Page, Message> {
        let panel = |name| Command::new(name, name, Icon::Info, None).panel("Colours");
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let groups = vec![
            Group::new("Text").large(command("Paste", Icon::Paste)),
            Group::new("More").large(panel("Colour")),
        ];
        Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon)
            .first(panel("File"))
            .end(panel("Display"))
            .panel("Colour", || {
                input::button("Red", Some(Message::Do("Red"))).into()
            })
            .panel("Display", || {
                input::button("Wide", Some(Message::Do("Wide"))).into()
            })
            .panel("File", || {
                input::button("New", Some(Message::Do("New"))).into()
            })
    }
    let mut rig = open(110.0, |app| below(view(app)));
    for (command, inside) in [("File", "New"), ("Display", "Wide"), ("Colour", "Red")] {
        if command == "Colour" {
            assert!(!labels(&mut rig).contains(&command.to_owned()), "no room");
            click(&mut rig, "More commands", 0);
        }
        click(&mut rig, command, 0);
        assert_eq!(rig.app.state.opened(), Some(command));
        click(&mut rig, inside, 0);
        assert_eq!(std::mem::take(&mut rig.app.log), [inside]);
        assert!(labels(&mut rig).contains(&inside.to_owned()), "it stays");
        rig.named(Named::Escape);
        assert!(!labels(&mut rig).contains(&inside.to_owned()));
    }
}

/// A panel and a menu, and in a narrow window nothing but the list for them.
fn without_room(app: &Small) -> Ribbon<'_, Page, Message> {
    let tabs = vec![Tab::new(Page::Home, "Home")];
    let paste = opens("Paste", Icon::Paste, ["As text", "As picture"]);
    let color = Command::new("Colour", "Colour", Icon::Info, None).panel("Colours");
    let sort = opens("Sort", Icon::Filter, ["By name", "By date"]);
    let groups = vec![
        Group::new("Text").large(paste),
        Group::new("More").large(color).large(sort),
    ];
    Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon).panel("Colour", || {
        input::button("Red", Some(Message::Do("Red"))).into()
    })
}

#[test]
fn what_has_no_room_opens_at_the_button_of_the_list() {
    let mut rig = open(110.0, |app| below(without_room(app)));
    for (command, inside) in [("Colour", "Red"), ("Sort", "By name")] {
        rig.app.state.open(command);
        rig.frame();
        assert!(!rig.app.state.is_list_open());
        click(&mut rig, inside, 0);
        assert_eq!(std::mem::take(&mut rig.app.log), [inside]);
        rig.app.state.close();
        rig.frame();
    }
}

#[test]
fn what_has_no_room_opens_in_the_list_where_the_program_wants_it() {
    let mut rig = open(110.0, |app| below(without_room(app).menus_in_list(true)));
    for (command, inside) in [("Colour", "Red"), ("Sort", "By name")] {
        rig.app.state.open(command);
        rig.frame();
        assert!(rig.app.state.is_list_open());
        assert!(labels(&mut rig).contains(&command.to_owned()));
        click(&mut rig, inside, 0);
        assert_eq!(std::mem::take(&mut rig.app.log), [inside]);
        rig.app.state.close();
        rig.frame();
    }
}

#[test]
fn a_field_whose_keys_the_program_leads_opens_at_the_button_of_the_list() {
    fn view(app: &Small) -> Element<'_, Message> {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let paste = Group::new("Text").large(command("Paste", Icon::Paste));
        let font = Command::new("Font", "Font", Icon::Info, None).plain_field(60.0, "Serif");
        let font = font.panel(Panel::new("Fonts").led());
        let font = font.typing(Typing::new("Se", Message::Typed));
        let groups = vec![paste, Group::new("Font").rows([[font]])];
        let ribbon = Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon);
        below(ribbon.panel("Font", || {
            input::button("Sans", Some(Message::Do("Sans"))).into()
        }))
    }
    let mut rig = open(110.0, view);
    rig.app.state.open("Font");
    rig.frame();
    assert!(!rig.app.state.is_list_open());
    click(&mut rig, "Sans", 0);
    assert_eq!(rig.app.log, ["Sans"]);
}

#[test]
fn the_button_at_which_something_hangs_says_so() {
    fn view(app: &Small) -> Ribbon<'_, Page, Message> {
        let sort = opens("Sort", Icon::Filter, ["By name", "By date"]);
        // It has no place in the list.
        let first = opens("First", Icon::Filter, ["One", "Two"]).gives(Gives::First);
        let paste = Group::new("Text").large(command("Paste", Icon::Paste));
        let groups = vec![paste.large(first), Group::new("More").large(sort)];
        let tabs = vec![Tab::new(Page::Home, "Home")];
        Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon)
            .end(command("Display", Icon::Info))
    }
    let mut rig = open(110.0, |app| below(view(app)));
    let mut expanded = |name: &'static str| {
        rig.app.state.close();
        if !name.is_empty() {
            rig.app.state.open(name);
        }
        rig.frame();
        assert!(!rig.app.state.is_list_open());
        let nodes = rig.result(crate::access::tree()).unwrap_or_default();
        ["More commands", "Display"].map(|label| {
            let node = nodes.iter().find(|node| node.info.label == label);
            node.unwrap().info.state.expanded.unwrap_or_default()
        })
    };
    assert_eq!(expanded(""), [false, false]);
    assert_eq!(expanded("Sort"), [true, false]);
    assert_eq!(expanded("First"), [false, true]);
}

#[test]
fn a_menu_in_the_band_closes_the_list() {
    let mut rig = open(110.0, |app| below(without_room(app)));
    click(&mut rig, "More commands", 0);
    assert!(rig.app.state.is_list_open());
    rig.app.state.open("Paste");
    rig.frame();
    assert!(!rig.app.state.is_list_open());
    let all = labels(&mut rig);
    assert!(all.contains(&"As text".to_owned()) && !all.contains(&"Sort".to_owned()));
}

#[test]
fn a_command_stands_outside_of_a_ribbon() {
    fn view(app: &Small) -> Element<'_, Message> {
        let mut state = State::new(());
        if let Some(name) = app.state.opened() {
            state.open(name.to_owned());
        }
        let quiet = |_| Message::Panel;
        let loose = |command| -> Element<'_, Message> { Loose::new(command, &state, quiet).into() };
        let sort = opens("Sort", Icon::Filter, ["By name", "By date"]);
        let row = row![loose(command("Bold", Icon::Info).alone()), loose(sort)];
        Window::new(row).into()
    }
    let mut rig = open(600.0, view);
    click(&mut rig, "Bold", 0);
    assert_eq!(rig.app.log, ["Bold"]);
    rig.app.state.open("Sort");
    rig.frame();
    click(&mut rig, "By name", 0);
    assert_eq!(rig.app.log, ["Bold", "By name"]);
}

#[test]
fn a_picture_of_a_ribbon_takes_nothing() {
    fn ribbon(app: &Small) -> Ribbon<'static, Page, Message> {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        Ribbon::new(words(), &app.state, tabs, home(), Message::Ribbon)
    }
    // On the icon of "Paste".
    let at = Point::new(30.0, 60.0);
    let mut real = open(1200.0, |app| below(ribbon(app)));
    real.click(at);
    assert_eq!(real.app.log, ["Paste"]);
    let mut still = open(1200.0, |app| below(ribbon(app).still()));
    still.click(at);
    assert!(still.app.log.is_empty() && labels(&mut still).is_empty());
}

#[test]
fn it_says_what_a_width_comes_to() {
    let measured = |width: f32| {
        let state = State::new(Page::Home);
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let ribbon: Ribbon<'_, _, _> = Ribbon::new(words(), &state, tabs, home(), Message::Ribbon);
        ribbon.measured(width, 14.0, Font::DEFAULT)
    };
    assert!(measured(1500.0).left_out.is_empty());
    let narrow = measured(300.0);
    assert!(narrow.left_out.contains(&"Sort".to_owned()));
    assert!((narrow.height - measured(1500.0).height).abs() < 0.1);
}

#[test]
fn a_disabled_command_says_why() {
    let command: Command<'_, Message> = Command::new("a", "Send", Icon::Info, None);
    let command = command.hint("Sends it").reason("There is no recipient");
    let both = Some("Sends it\nThere is no recipient".to_owned());
    assert_eq!(command.description(), both);
    let on = Command {
        on_press: Some(Message::Do("Send")),
        ..command
    };
    assert_eq!(on.description(), Some("Sends it".to_owned()));
}

/// A size that can be typed, with the usual ones in a menu.
fn size(app: &Small) -> Command<'static, Message> {
    let typed = if app.text.is_empty() {
        "11"
    } else {
        app.text.as_str()
    };
    Command::new("size", "Size", Icon::Info, None)
        .menu("Sizes", || {
            let entry = |words: &'static str| {
                Entry::new(words, Some(Message::Do(words))).checked(words == "11")
            };
            ["9", "11", "12", "14"]
                .map(|words| entry(words).into())
                .into()
        })
        .plain_field(60.0, "11")
        .typing(Typing::new(typed, Message::Typed).on_submit(|_| Message::Do("typed")))
}

fn sizes(app: &Small) -> Element<'_, Message> {
    let field = crate::input::field("Body", "").on_input(|_| Message::Do("wrong field"));
    let tabs = vec![Tab::new(Page::Home, "Home")];
    let groups = vec![Group::new("Text").rows([[size(app)]])];
    let ribbon = Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon);
    Window::new(iced_widget::column![
        ribbon,
        field,
        iced_widget::Space::new().height(300)
    ])
    .into()
}

fn focused(rig: &mut super::small::SmallRig) -> Option<String> {
    let nodes = rig.result(crate::access::tree()).unwrap_or_default();
    // The entry that the arrows are on says so, too, as in every menu.
    let is_entry = |node: &crate::access::Node| node.info.role == crate::access::Role::MenuItem;
    let focused = nodes
        .into_iter()
        .filter(|node| node.focused && !is_entry(node));
    let mut focused: Vec<_> = focused.map(|node| node.info.label).collect();
    assert!(focused.len() < 2, "only one has the keyboard: {focused:?}");
    focused.pop()
}

#[test]
fn a_field_can_be_typed_in_while_its_menu_is_open() {
    let mut rig = open(600.0, sizes);
    // Somebody writes elsewhere.
    click(&mut rig, "Body", 0);
    assert_eq!(focused(&mut rig).as_deref(), Some("Body"));
    rig.app.state.open("size");
    rig.frame();
    assert_eq!(focused(&mut rig).as_deref(), Some("Size"));
    // Everything in it was chosen, so the first letter takes its place.
    rig.write("1");
    assert_eq!(rig.app.text, "1");
    rig.write("4");
    assert_eq!(rig.app.text, "14");
    assert!(rig.app.state.is_open() && rig.app.log.is_empty());
    rig.named(Named::Enter);
    assert_eq!(rig.app.log, ["typed"]);
    assert!(!rig.app.state.is_open());
    assert_eq!(
        focused(&mut rig).as_deref(),
        Some("Body"),
        "back where it was"
    );
}

#[test]
fn the_arrows_go_through_the_menu_of_a_field() {
    let mut rig = open(600.0, sizes);
    // From the value that is chosen.
    for (keys, chosen) in [
        (&[Named::ArrowDown, Named::Enter][..], "12"),
        (&[Named::ArrowUp, Named::Tab], "9"),
        (&[Named::Enter], "11"),
    ] {
        rig.app.state.open("size");
        rig.frame();
        for key in keys {
            rig.named(*key);
        }
        assert_eq!(std::mem::take(&mut rig.app.log), [chosen]);
        assert!(!rig.app.state.is_open());
    }
    // An arrow after typing leads on from what was typed.
    rig.app.state.open("size");
    rig.frame();
    rig.write("12");
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(rig.app.log, ["14"]);
}

#[test]
fn a_field_without_room_is_typed_in_in_the_list() {
    fn narrow(app: &Small) -> Element<'_, Message> {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let paste = Group::new("Paste").large(command("Paste", Icon::Paste));
        let groups = vec![paste, Group::new("Text").rows([[size(app)]])];
        below(Ribbon::new(
            words(),
            &app.state,
            tabs,
            groups,
            Message::Ribbon,
        ))
    }
    let mut rig = open(110.0, narrow);
    click(&mut rig, "More commands", 0);
    click(&mut rig, "Size", 0);
    assert!(rig.app.state.is_list_open());
    rig.write("12");
    assert_eq!(rig.app.text, "12");
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(std::mem::take(&mut rig.app.log), ["14"]);
    assert!(!rig.app.state.is_open());
    // The program opens it, and the list opens with it.
    rig.app.state.open("size");
    rig.frame();
    assert!(rig.app.state.is_list_open());
    rig.write("9");
    assert_eq!(rig.app.text, "9");
    rig.named(Named::Escape);
    assert_eq!(
        (rig.app.state.opened(), rig.app.state.is_list_open()),
        (None, true)
    );
    rig.named(Named::Escape);
    assert!(!rig.app.state.is_open());
}

#[test]
fn the_keyboard_comes_back_to_a_field_that_was_opened_with_it() {
    let mut rig = open(600.0, sizes);
    let nodes = rig.result(crate::access::tree()).unwrap_or_default();
    for _ in 0..nodes.len() {
        rig.named(Named::Tab);
        if focused(&mut rig).as_deref() == Some("Size") {
            break;
        }
    }
    for (typed, key, chosen) in [
        ("7", Named::Escape, None),
        ("8", Named::Enter, Some("typed")),
    ] {
        rig.named(Named::Enter);
        assert_eq!(rig.app.state.opened(), Some("size"));
        rig.write(typed);
        assert_eq!(rig.app.text, typed);
        assert_eq!(focused(&mut rig).as_deref(), Some("Size"));
        rig.named(key);
        assert!(!rig.app.state.is_open());
        assert_eq!(std::mem::take(&mut rig.app.log).pop(), chosen);
        assert_eq!(focused(&mut rig).as_deref(), Some("Size"));
    }
}

#[test]
fn escape_and_the_arrow_of_a_field_close_it() {
    let mut rig = open(600.0, sizes);
    click(&mut rig, "Size", 0);
    assert_eq!(rig.app.state.opened(), Some("size"));
    rig.write("x");
    rig.named(Named::Escape);
    assert!(!rig.app.state.is_open() && rig.app.log.is_empty());
    click(&mut rig, "Size", 0);
    let nodes = rig.result(crate::access::tree()).unwrap_or_default();
    let field = nodes
        .iter()
        .find(|node| node.info.label == "Size")
        .unwrap()
        .bounds;
    // The caret goes to where the click is.
    rig.click(field.center());
    assert!(rig.app.state.is_open());
    rig.click(Point::new(field.x + field.width - 8.0, field.center_y()));
    assert!(!rig.app.state.is_open());
}

#[test]
fn a_field_without_a_menu_can_always_be_typed_in() {
    fn view(app: &Small) -> Element<'_, Message> {
        let find = Command::new("find", "Find", Icon::Search, None)
            .field(120.0, "")
            .typing(
                Typing::new(app.text.clone(), Message::Typed).on_submit(|_| Message::Do("find")),
            );
        let state = State::new(());
        Window::new(Loose::new(find, &state, |_| Message::Panel)).into()
    }
    let mut rig = open(600.0, view);
    click(&mut rig, "Find", 0);
    rig.write("ab");
    assert_eq!(rig.app.text, "ab");
    rig.named(Named::Enter);
    assert_eq!(rig.app.log, ["find"]);
}

#[test]
fn whoever_cannot_see_the_letters_hears_them() {
    fn view(app: &Small) -> Element<'_, Message> {
        let tabs = vec![Tab::new(Page::Home, "Home").letters("H")];
        let send = command("Send", Icon::Info).letters("SN").keys("Ctrl+Enter");
        let paste = |act: bool| {
            let paste = command(if act { "Now" } else { "Paste" }, Icon::Paste);
            let paste = paste.menu("Paste as", Vec::new).letters("V");
            if act { paste.letters_act() } else { paste }
        };
        let groups = vec![
            Group::new("All")
                .large(send)
                .large(paste(false))
                .large(paste(true)),
        ];
        let quick = Quick::above("Quick access", [command("Print", Icon::Print).letters("1")]);
        let words = words().alt("Alt");
        below(Ribbon::new(words, &app.state, tabs, groups, Message::Ribbon).quick(quick))
    }
    let mut rig = open(600.0, view);
    let nodes = rig.result(crate::access::tree()).unwrap_or_default();
    let of = |label: &str, number: usize| {
        let mut nodes = nodes.iter().filter(|node| node.info.label == label);
        nodes.nth(number).unwrap().info.state.letters.as_deref()
    };
    assert_eq!(of("Home", 0), Some("Alt, H"));
    assert_eq!(of("Send", 0), Some("Alt, H, S, N"));
    assert_eq!(of("Print", 0), Some("Alt, 1"));
    // Of two parts it is the one that they reach.
    assert_eq!(
        (of("Paste", 0), of("Paste as", 0)),
        (None, Some("Alt, H, V"))
    );
    assert_eq!((of("Now", 0), of("Paste as", 1)), (Some("Alt, H, V"), None));
}

#[test]
fn no_hint_shows_while_something_is_open_or_above() {
    fn hinted(app: &Small) -> Ribbon<'static, Page, Message> {
        let tabs = vec![Tab::new(Page::Home, "Home").letters("H")];
        let cut = command("Cut", Icon::Cut).hint("Takes it away");
        let groups =
            vec![
                Group::new("All")
                    .large(cut)
                    .large(opens("Sort", Icon::Filter, ["A", "B"])),
            ];
        Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon)
    }
    let shows = |rig: &mut super::small::SmallRig| {
        let at = rig.find("Cut");
        rig.point(Point::new(1.0, 1.0));
        rig.point(at);
        rig.now += std::time::Duration::from_secs(5);
        rig.frame();
        let texts = rig.texts();
        texts.iter().any(|(words, _)| words == "Takes it away")
    };
    let mut rig = open(600.0, |app| below(hinted(app)));
    assert!(shows(&mut rig));
    rig.app.state.open("Sort");
    rig.frame();
    assert!(!shows(&mut rig));
    let mut rig = open(600.0, |app| below(hinted(app).covered(true)));
    assert!(!shows(&mut rig));
    let mut rig = open(600.0, |app| below(hinted(app).hints(false)));
    assert!(!shows(&mut rig));
    rig.named(Named::F10);
    assert!(rig.app.state.letters().on(), "only the hints are gone");
}

/// How wide and how high something red is.
fn red(rig: &mut super::small::SmallRig) -> (usize, usize) {
    let (size, picture) = rig.picture(&Theme::Light, 1.0);
    let width = size.width as usize;
    let all = picture.chunks(4).enumerate();
    let all = all.filter(|(_, dot)| dot[0] > 150 && dot[1] < 60 && dot[2] < 60);
    let places: Vec<_> = all.map(|(at, _)| (at % width, at / width)).collect();
    let count = |all: Vec<usize>| {
        let least = all.iter().min().copied().unwrap_or_default();
        all.iter().max().map_or(0, |most| most - least + 1)
    };
    (
        count(places.iter().map(|place| place.0).collect()),
        count(places.iter().map(|place| place.1).collect()),
    )
}

#[test]
fn a_stroke_shows_the_colour_that_a_command_gives() {
    const RED: Color = Color::from_rgb8(200, 10, 10);
    let small: fn(&Small) -> Element<'_, Message> = |app| {
        let color = command("Colour", Icon::Info).stroke(RED);
        let quick = Quick::above("Quick access", [color]);
        let ribbon = Ribbon::new(words(), &app.state, Vec::new(), Vec::new(), Message::Ribbon);
        below(ribbon.quick(quick))
    };
    let large: fn(&Small) -> Element<'_, Message> = |app| {
        let color = command("Colour", Icon::Info)
            .menu("Colours", Vec::new)
            .stroke(RED);
        let groups = vec![Group::new("Text").large(color)];
        let tabs = vec![Tab::new(Page::Home, "Home")];
        below(Ribbon::new(
            words(),
            &app.state,
            tabs,
            groups,
            Message::Ribbon,
        ))
    };
    for (view, wide) in [(small, 16), (large, 32)] {
        let mut rig = open(600.0, view);
        let (width, height) = red(&mut rig);
        // Without the fine edge.
        assert!((wide - 2..=wide).contains(&width), "{width} of {wide}");
        assert!((1..=3).contains(&height), "{height}");
    }
}

#[test]
fn a_command_opens_something_without_an_arrow() {
    fn view(app: &Small) -> Element<'_, Message> {
        let quiet = |command: Command<'static, Message>| {
            command.menu("Which", || vec![Entry::new("A", None).into()])
        };
        let bare = |name| quiet(Command::new(name, "Delete", Icon::Info, None)).no_arrow();
        let plain = Command::new("plain", "Delete", Icon::Info, Some(Message::Do("no")));
        let split = quiet(command("Paste", Icon::Paste));
        let groups = vec![
            Group::new("All").large(bare("large")).large(plain.clone()),
            Group::new("Small").stack([bare("small"), plain]),
            Group::new("Split")
                .large(split.clone())
                .large(split.no_arrow()),
        ];
        let tabs = vec![Tab::new(Page::Home, "Home")];
        below(Ribbon::new(
            words(),
            &app.state,
            tabs,
            groups,
            Message::Ribbon,
        ))
    }
    let mut rig = open(900.0, view);
    let nodes = rig.result(crate::access::tree()).unwrap_or_default();
    let of = |label: &str| {
        let nodes = nodes.iter().filter(|node| node.info.label == label);
        nodes.map(|node| node.bounds.width).collect::<Vec<_>>()
    };
    // The large ones, and the two in the stack.
    let same = of("Delete");
    assert_eq!(same.len(), 4);
    assert!(same[0] == same[1] && same[2] == same[3], "{same:?}");
    let split = of("Paste");
    assert_eq!(split[0], split[1], "two parts need the arrow");
    click(&mut rig, "Delete", 0);
    assert_eq!(rig.app.state.opened(), Some("large"));
}

#[test]
fn a_program_that_makes_the_state_anew_has_all_of_it() {
    use iced_core::keyboard::{Key, Location, Modifiers, key};
    let key = Key::Named(Named::Alt);
    let physical = key::Physical::Code(key::Code::AltLeft);
    let down = keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key.clone(),
        physical_key: physical,
        location: Location::Left,
        modifiers: Modifiers::ALT,
        text: None,
        repeat: false,
    };
    let up = keyboard::Event::KeyReleased {
        key: key.clone(),
        modified_key: key,
        physical_key: physical,
        location: Location::Left,
        modifiers: Modifiers::empty(),
    };
    let mut state = State::new(Page::Home);
    for event in [down, up] {
        let mut anew = State::new(Page::Home);
        anew.hold_alt(state.is_alt_down());
        state = anew;
        let tabs = vec![Tab::new(Page::Home, "Home").letters("H")];
        let ribbon: Ribbon<'_, _, _> =
            Ribbon::new(words(), &state, tabs, home(), Message::Ribbon).led();
        for message in ribbon.press(&event).messages {
            if let Message::Ribbon(event) = message {
                assert_eq!(event.tab(), None);
                state.update(event);
            }
        }
    }
    assert!(state.letters().on());
}

#[test]
fn a_click_on_the_chosen_tab_says_so() {
    fn view(app: &Small) -> Element<'_, Message> {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let on_event = |event: crate::ribbon::Event<Page>| match event.tab() {
            Some(Page::Home) => Message::Do("tab"),
            _ => Message::Ribbon(event),
        };
        below(Ribbon::new(words(), &app.state, tabs, home(), on_event))
    }
    let mut rig = open(900.0, view);
    click(&mut rig, "Home", 0);
    assert_eq!(rig.app.log, ["tab"]);
}

#[test]
fn a_menu_begins_anew_with_another_page() {
    fn view(app: &Small) -> Element<'_, Message> {
        let page = usize::from(!app.log.is_empty());
        let entry = |words: &str| Entry::new(words, Some(Message::Do("entry")));
        let more = entry("More").stays();
        let load = Command::new("load", "Load", Icon::Info, None).page(page);
        let load = load.menu("Load", move || {
            vec![entry("A").stays().into(), more.clone().into()]
        });
        let groups = vec![Group::new("All").large(load.page(page))];
        let tabs = vec![Tab::new(Page::Home, "Home")];
        below(Ribbon::new(
            words(),
            &app.state,
            tabs,
            groups,
            Message::Ribbon,
        ))
    }
    let mut rig = open(600.0, view);
    click(&mut rig, "Load", 0);
    let marked = |rig: &mut super::small::SmallRig| {
        let nodes = rig.result(crate::access::tree()).unwrap_or_default();
        let is_entry = |node: &crate::access::Node| node.info.role == crate::access::Role::MenuItem;
        let mut marked = nodes
            .into_iter()
            .filter(|node| is_entry(node) && node.focused);
        marked.next().map(|node| node.info.label)
    };
    rig.named(Named::ArrowDown);
    rig.frame();
    let first = marked(&mut rig);
    rig.named(Named::ArrowDown);
    rig.frame();
    assert_ne!(marked(&mut rig), first);
    rig.app.log.push("loaded");
    rig.frame();
    assert_eq!(rig.app.state.opened(), Some("load"));
    assert_eq!(marked(&mut rig), first);
}

#[test]
fn the_program_leads_a_field_and_the_panel_below_it() {
    fn view(app: &Small) -> Element<'_, Message> {
        let font = Command::new("font", "Font", Icon::Info, None)
            .panel(Panel::new("Fonts").led())
            .plain_field(100.0, "Serif")
            .typing(Typing::new(app.text.clone(), Message::Typed))
            .id("font");
        let groups = vec![Group::new("Text").rows([[font]])];
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let ribbon = Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon);
        below(ribbon.panel("font", || {
            input::button("Mono", Some(Message::Do("Mono"))).into()
        }))
    }
    let mut rig = open(600.0, view);
    click(&mut rig, "Font", 0);
    rig.app.text = "Serif".to_owned();
    rig.frame();
    let focus = iced_core::widget::operation::focusable::focus::<()>("font".into());
    rig.operate(&mut { focus });
    rig.frame();
    assert_eq!(focused(&mut rig).as_deref(), Some("Font"));
    // Everything was chosen.
    rig.write("M");
    assert_eq!(rig.app.text, "M");
    // The program does with these what it wants.
    rig.named(Named::ArrowDown);
    rig.named(Named::Escape);
    assert_eq!(rig.app.state.opened(), Some("font"));
    click(&mut rig, "Mono", 0);
    assert_eq!(rig.app.log, ["Mono"]);
    assert_eq!(rig.app.state.opened(), Some("font"));
    rig.click(Point::new(500.0, 400.0));
    assert!(!rig.app.state.is_open());
}

#[test]
fn a_picture_of_a_ribbon_looks_as_the_real_one() {
    fn view(app: &Small, still: bool) -> Element<'_, Message> {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let ribbon = Ribbon::new(words(), &app.state, tabs, home(), Message::Ribbon);
        below(if still { ribbon.still() } else { ribbon })
    }
    let look = |view: fn(&Small) -> Element<'_, Message>| {
        let mut rig = open(1200.0, view);
        rig.frame();
        rig.picture(&Theme::Light, 1.0)
    };
    assert!(look(|app| view(app, false)) == look(|app| view(app, true)));
}

/// The entries of the menu for the right mouse button, and whether they can be chosen.
fn edits(rig: &mut super::small::SmallRig) -> Vec<(String, bool)> {
    let names = [
        "Undo",
        "Redo",
        "Cut",
        "Copy",
        "Paste",
        "Delete",
        "Select all",
    ];
    let nodes = rig.result(crate::access::tree()).unwrap_or_default();
    let nodes = nodes
        .into_iter()
        .filter(|node| names.contains(&&*node.info.label));
    nodes
        .map(|node| (node.info.label, !node.info.state.disabled))
        .collect()
}

fn right(rig: &mut super::small::SmallRig, label: &str) {
    let nodes = rig.result(crate::access::tree()).unwrap_or_default();
    let node = nodes.iter().find(|node| node.info.label == label);
    let at = node.expect("a field").bounds.center();
    rig.hold(at, iced_core::mouse::Button::Right);
    rig.let_go(iced_core::mouse::Button::Right);
}

fn undo(rig: &mut super::small::SmallRig) {
    rig.press(Key::Character("z".into()), Modifiers::COMMAND);
}

#[test]
fn a_field_with_a_menu_takes_back_and_has_the_menu_of_fields() {
    fn view(app: &Small) -> Element<'_, Message> {
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let groups = vec![Group::new("Text").rows([[size(app)]])];
        let ribbon = Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon);
        let all = iced_widget::column![ribbon, iced_widget::Space::new().height(300)];
        Window::new(all)
            .field_menu(&crate::input::edit_menu::english())
            .into()
    }
    let mut rig = open(600.0, view);
    rig.app.state.open("size");
    rig.frame();
    rig.write("12");
    undo(&mut rig);
    assert_eq!(rig.app.text, "11", "what stood there");
    rig.write("9");
    assert_eq!(rig.app.text, "9", "and all of it was marked again");

    right(&mut rig, "Size");
    assert_eq!(edits(&mut rig).len(), 7);
    assert_eq!(rig.app.state.opened(), Some("size"));
    assert!(
        labels(&mut rig).contains(&"14".to_owned()),
        "the sizes stay"
    );
    // Beside the menu it opens anew, and nothing else closes.
    let nodes = rig.result(crate::access::tree()).unwrap_or_default();
    let field = nodes.iter().find(|node| node.info.label == "Size");
    let field = field.expect("the field").bounds;
    // Also on what the frame has round the letters.
    for beside in [
        field.center() - iced_core::Vector::new(8.0, 0.0),
        Point::new(field.x + 4.0, field.center_y()),
        Point::new(field.x + 12.0, field.y + 2.0),
    ] {
        rig.hold(beside, iced_core::mouse::Button::Right);
        rig.let_go(iced_core::mouse::Button::Right);
        assert_eq!(edits(&mut rig).len(), 7, "{beside:?}");
        assert_eq!(rig.app.state.opened(), Some("size"));
        assert_eq!(rig.app.text, "9");
    }
    for event in crate::input::edit_menu::kept_down(Named::Escape) {
        rig.send(event);
    }
    assert!(edits(&mut rig).is_empty());
    assert_eq!(
        rig.app.state.opened(),
        Some("size"),
        "Escape was for the menu, also while it is held"
    );
    rig.named(Named::ContextMenu);
    click(&mut rig, "Undo", 0);
    assert_eq!(rig.app.text, "11");
    // The keys of the sizes are as before.
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(rig.app.log, ["12"]);
    assert!(!rig.app.state.is_open());
}

#[test]
fn a_field_with_a_panel_takes_back_and_has_the_menu_of_fields() {
    fn view(app: &Small) -> Element<'_, Message> {
        let font = Command::new("font", "Font", Icon::Info, None)
            .panel(Panel::new("Fonts").led())
            .plain_field(100.0, "Serif")
            .typing(Typing::new(app.text.clone(), Message::Typed))
            .id("font");
        let groups = vec![Group::new("Text").rows([[font]])];
        let tabs = vec![Tab::new(Page::Home, "Home")];
        let ribbon = Ribbon::new(words(), &app.state, tabs, groups, Message::Ribbon);
        let ribbon = ribbon.panel("font", || {
            input::button("Mono", Some(Message::Do("Mono"))).into()
        });
        let all = iced_widget::column![ribbon, iced_widget::Space::new().height(300)];
        Window::new(all)
            .field_menu(&crate::input::edit_menu::english())
            .into()
    }
    let mut rig = open(600.0, view);
    rig.app.state.open("font");
    rig.frame();
    let focus = iced_core::widget::operation::focusable::focus::<()>("font".into());
    rig.operate(&mut { focus });
    rig.frame();
    rig.write("Se x");
    undo(&mut rig);
    assert_eq!(rig.app.text, "Se ");
    rig.named(Named::ContextMenu);
    assert_eq!(edits(&mut rig).len(), 7);
    rig.named(Named::Escape);
    assert!(edits(&mut rig).is_empty());
    assert_eq!(rig.app.state.opened(), Some("font"));
    assert_eq!(focused(&mut rig).as_deref(), Some("Font"));
    assert!(labels(&mut rig).contains(&"Mono".to_owned()));
    rig.named(Named::ContextMenu);
    click(&mut rig, "Undo", 0);
    assert_eq!(rig.app.text, "");
    assert!(labels(&mut rig).contains(&"Mono".to_owned()));
}

#[test]
fn a_field_alone_takes_back_and_has_the_menu_of_fields() {
    fn view(app: &Small) -> Element<'_, Message> {
        let find = Command::new("find", "Find", Icon::Search, None)
            .field(120.0, "")
            .typing(Typing::new(app.text.clone(), Message::Typed));
        let state = State::new(());
        Window::new(Loose::new(find, &state, |_| Message::Panel))
            .field_menu(&crate::input::edit_menu::english())
            .into()
    }
    let mut rig = open(600.0, view);
    click(&mut rig, "Find", 0);
    rig.write("ab cd");
    undo(&mut rig);
    assert_eq!(rig.app.text, "ab ");
    right(&mut rig, "Find");
    click(&mut rig, "Undo", 0);
    assert_eq!(rig.app.text, "");
    // The icon in the frame belongs to the field.
    let nodes = rig.result(crate::access::tree()).unwrap_or_default();
    let field = nodes.iter().find(|node| node.info.label == "Find");
    let field = field.expect("the field").bounds;
    let icon = Point::new(field.x + 10.0, field.center_y());
    rig.hold(icon, iced_core::mouse::Button::Right);
    rig.let_go(iced_core::mouse::Button::Right);
    assert_eq!(edits(&mut rig).len(), 7);
}
