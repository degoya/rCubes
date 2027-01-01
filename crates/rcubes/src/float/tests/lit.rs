//! A menu whose program has the keyboard and says which entry that is on.

use iced_widget::column;

use super::*;
use crate::look;

#[derive(Default)]
struct App {
    open: bool,
    /// Where the program has the keyboard.
    way: Vec<usize>,
    /// It goes on from where the pointer went.
    follows: bool,
    /// It hears of the pointer and says other places than that, in turns.
    stubborn: bool,
    middle: bool,
    /// So many entries behind the others, else a menu with submenus.
    many: usize,
    /// The menu stands at a field.
    field: bool,
    typed: String,
    told: Vec<Vec<usize>>,
    done: Vec<String>,
    keys: Vec<Named>,
    quiet: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Open,
    Close,
    Do(String),
    Lit(Vec<usize>),
    Key(Named),
    Typed(String),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Open => app.open = true,
        Message::Close => app.open = false,
        Message::Do(what) => app.done.push(what),
        Message::Lit(way) => {
            if app.stubborn {
                app.way = vec![if app.way == [1] { 3 } else { 1 }];
            } else if app.follows {
                app.way.clone_from(&way);
            }
            app.told.push(way);
        }
        Message::Key(key) => app.keys.push(key),
        Message::Typed(typed) => app.typed = typed,
    }
    Task::none()
}

fn entry(label: &str) -> Entry<Message> {
    Entry::new(label, Some(Message::Do(label.to_owned())))
}

/// Their places are 1 to 5: the line at the top is left out, but it counts.
fn items() -> Vec<Item<Message>> {
    let inside = vec![
        Item::Heading("To".to_owned()),
        entry("Up").into(),
        entry("Down").into(),
    ];
    vec![
        Item::Line,
        entry("Copy").into(),
        Entry::new("Paste", None).into(),
        Entry::submenu("Move", inside).into(),
        Item::Heading("More".to_owned()),
        entry("Delete").into(),
    ]
}

fn view(app: &App) -> Element<'_, Message> {
    let items = app.open.then(|| match app.many {
        0 => items(),
        many => (0..many)
            .map(|at| entry(&format!("Entry {at}")).into())
            .collect(),
    });
    let control: Element<'_, Message> = if app.field {
        let field = text_input("", &app.typed).on_input(Message::Typed);
        Stop::field(field.width(200), "Size").into()
    } else {
        plain("Edit", Message::Open).into()
    };
    let menu = Menu::new(control, "Edit menu", items, Message::Close).lit(app.way.clone());
    let menu = if app.follows {
        menu.on_lit(|way| Message::Lit(way.to_vec()))
    } else {
        menu
    };
    let menu = if app.middle {
        menu.lit_in_middle()
    } else {
        menu
    };
    let menu = if app.quiet {
        // The look comes last and says nothing about the keyboard.
        menu.look(look::Menu::new(look::MenuStyle::of))
    } else {
        menu
    };
    Window::new(column![menu, space().height(300)]).into()
}

fn rig(change: impl FnOnce(&mut App)) -> Rig<App, Message> {
    load_icons();
    let mut app = App {
        open: true,
        ..App::default()
    };
    change(&mut app);
    let rig = Rig::new(app, view, update, (500.0, 260.0));
    let mut rig = rig.unused(|event| match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(key),
            ..
        }) => Some(Message::Key(*key)),
        _ => None,
    });
    rig.frame();
    rig
}

/// The program puts the keyboard there.
fn go(rig: &mut Rig<App, Message>, way: &[usize]) {
    rig.app.way = way.to_vec();
    rig.frame();
}

fn labels(rig: &mut Rig<App, Message>) -> Vec<String> {
    let entries = of_role(rig, Role::MenuItem).into_iter();
    entries.map(|node| node.info.label).collect()
}

/// Whether all of an entry shows in the menu.
fn shows(rig: &mut Rig<App, Message>, label: &str) -> bool {
    let menu = of_role(rig, Role::Menu)[0].bounds;
    node(rig, label).bounds.is_within(&menu)
}

#[test]
fn every_key_is_the_programs_and_the_lit_entry_has_the_keyboard() {
    for quiet in [false, true] {
        let mut rig = rig(|app| (app.way, app.quiet) = (vec![1], quiet));
        assert_eq!(focused(&mut rig), "Copy");
        let keys = [Named::ArrowDown, Named::Enter, Named::Escape];
        for key in keys {
            rig.named(key);
        }
        assert_eq!(rig.app.keys, keys);
        assert!(rig.app.open && rig.app.done.is_empty());
        assert_eq!(
            focused(&mut rig),
            "Copy",
            "until the program says another one"
        );
        go(&mut rig, &[5]);
        assert_eq!(focused(&mut rig), "Delete");
    }
}

#[test]
fn what_cannot_be_chosen_is_not_lit() {
    let mut rig = rig(|_| {});
    let nothing = rig.picture(&Theme::Light, 1.0);
    for way in [&[0][..], &[2], &[4], &[9], &[4, 1]] {
        go(&mut rig, way);
        assert_eq!(focused(&mut rig), "", "{way:?}");
        assert!(rig.picture(&Theme::Light, 1.0) == nothing, "{way:?}");
    }
    go(&mut rig, &[1]);
    assert!(rig.picture(&Theme::Light, 1.0) != nothing);
}

#[test]
fn the_way_leads_into_submenus_and_back() {
    let mut rig = rig(|app| app.way = vec![3]);
    assert_eq!(focused(&mut rig), "Move");
    assert_eq!(of_role(&mut rig, Role::Menu).len(), 1);
    go(&mut rig, &[3, 1]);
    assert_eq!(of_role(&mut rig, Role::Menu).len(), 2);
    assert_eq!(focused(&mut rig), "Up");
    go(&mut rig, &[3, 2]);
    assert_eq!(focused(&mut rig), "Down");
    go(&mut rig, &[3]);
    assert_eq!(of_role(&mut rig, Role::Menu).len(), 1);
    assert_eq!(focused(&mut rig), "Move");
}

#[test]
fn it_opens_with_a_submenu_that_the_program_is_in() {
    let mut rig = rig(|app| app.way = vec![3, 2]);
    assert_eq!(focused(&mut rig), "Down");
    assert_eq!(labels(&mut rig).len(), 6);
}

#[test]
fn the_lit_entry_comes_into_sight() {
    for middle in [false, true] {
        let mut rig = rig(|app| (app.many, app.middle, app.way) = (60, middle, vec![0]));
        assert!(shows(&mut rig, "Entry 0") && !shows(&mut rig, "Entry 30"));
        go(&mut rig, &[30]);
        assert!(shows(&mut rig, "Entry 30"));
        // At the lower edge, or with others below it.
        assert_eq!(shows(&mut rig, "Entry 32"), middle);
        let before = node(&mut rig, "Entry 30").bounds;
        go(&mut rig, &[29]);
        assert_eq!(node(&mut rig, "Entry 30").bounds, before, "it was in sight");
        go(&mut rig, &[59]);
        assert!(shows(&mut rig, "Entry 59"));
        go(&mut rig, &[0]);
        assert!(shows(&mut rig, "Entry 0"));
    }
}

#[test]
fn scrolling_away_stays_until_the_program_goes_on() {
    let mut rig = rig(|app| (app.many, app.way) = (60, vec![0]));
    let at = node(&mut rig, "Entry 2").bounds.center();
    rig.wheel(at, -5.0);
    assert!(!shows(&mut rig, "Entry 0"));
    rig.frame();
    assert!(!shows(&mut rig, "Entry 0"), "the view was only built anew");
    // Others stand there now, and the first one of them is lit.
    rig.app.many = 50;
    rig.frame();
    assert!(shows(&mut rig, "Entry 0"));
}

#[test]
fn the_program_hears_where_the_pointer_goes() {
    let mut rig = rig(|app| (app.follows, app.way) = (true, vec![1]));
    let to = |rig: &mut Rig<App, Message>, label: &str| {
        let at = node(rig, label).bounds.center();
        rig.point(at);
        rig.point(at + iced_core::Vector::new(3.0, 0.0));
    };
    to(&mut rig, "Delete");
    assert_eq!(rig.app.told, [[5]], "once");
    assert_eq!(focused(&mut rig), "Delete");
    to(&mut rig, "Paste");
    assert_eq!(rig.app.told.last(), Some(&vec![]), "a disabled one");
    assert_eq!(focused(&mut rig), "");
    to(&mut rig, "Move");
    wait(&mut rig, 10);
    wait(&mut rig, 300);
    assert_eq!(of_role(&mut rig, Role::Menu).len(), 2, "it rested there");
    to(&mut rig, "Down");
    assert_eq!(rig.app.told.last(), Some(&vec![3, 2]));
    assert_eq!(focused(&mut rig), "Down");
    // The arrows of the program go on from there, and the pointer leads again when it moves.
    go(&mut rig, &[3]);
    assert_eq!(of_role(&mut rig, Role::Menu).len(), 1);
    to(&mut rig, "Copy");
    go(&mut rig, &[5]);
    let told = rig.app.told.len();
    to(&mut rig, "Copy");
    assert_eq!(rig.app.told.len(), told + 1);
    assert_eq!(focused(&mut rig), "Copy");
}

#[test]
fn the_pointer_scrolls_nothing_when_the_program_follows_it() {
    let mut rig = rig(|app| (app.many, app.follows, app.middle) = (60, true, true));
    let menu = of_role(&mut rig, Role::Menu)[0].bounds;
    let before = node(&mut rig, "Entry 3").bounds;
    // Of the last one only a part shows.
    let at = Point::new(menu.center_x(), menu.y + menu.height - 6.0);
    rig.point(at);
    let last = rig.app.told[0][0];
    assert!(!shows(&mut rig, &format!("Entry {last}")));
    assert_eq!(focused(&mut rig), format!("Entry {last}"));
    assert_eq!(node(&mut rig, "Entry 3").bounds, before);
}

#[test]
fn the_entry_under_the_pointer_is_paler_than_the_lit_one() {
    let mut rig = rig(|app| (app.way, app.quiet) = (vec![1], true));
    let color = |rig: &mut Rig<App, Message>, label: &str| {
        let place = node(rig, label).bounds;
        let (size, dots) = rig.picture(&Theme::Light, 1.0);
        let at = (place.y as usize + 4) * size.width as usize + place.x as usize + 30;
        dots.as_chunks::<4>().0[at]
    };
    let (lit, plain) = (color(&mut rig, "Copy"), color(&mut rig, "Delete"));
    assert_ne!(lit, plain);
    let at = node(&mut rig, "Delete").bounds.center();
    rig.point(at);
    assert_eq!(color(&mut rig, "Copy"), lit, "it stays");
    let pale = color(&mut rig, "Delete");
    assert!(pale != lit && pale != plain, "{pale:?}");
    assert_eq!(focused(&mut rig), "Copy");
    // Only one of both when the program follows.
    rig.app.follows = true;
    rig.frame();
    rig.point(at + iced_core::Vector::new(2.0, 0.0));
    rig.app.way = vec![5];
    rig.frame();
    assert_eq!(color(&mut rig, "Delete"), lit);
    assert_eq!(color(&mut rig, "Copy"), plain);
    go(&mut rig, &[1]);
    assert_eq!(color(&mut rig, "Delete"), plain, "the arrows lead now");
}

/// Its answers to a message bring no further message.
#[test]
fn a_program_that_goes_elsewhere_hears_once_of_each_move() {
    let mut rig = rig(|app| (app.follows, app.stubborn, app.way) = (true, true, vec![1]));
    let at = node(&mut rig, "Delete").bounds.center();
    for moves in 1..4 {
        rig.point(at);
        for _ in 0..3 {
            rig.frame();
        }
        assert_eq!(rig.app.told, vec![vec![5]; moves]);
    }
}

/// A program that does not go there is not told again and again.
#[test]
fn a_program_that_stays_where_it_was_hears_once_of_an_entry() {
    #[expect(clippy::ptr_arg, reason = "the rig lends what it keeps")]
    fn view(told: &Vec<Vec<usize>>) -> Element<'_, Vec<usize>> {
        let entry = |words| Entry::new(words, Some(Vec::new())).into();
        let items = vec![entry("One"), entry("Two")];
        let control = space().width(60).height(20);
        let menu = Menu::new(
            control,
            format!("Told {}", told.len()),
            Some(items),
            Vec::new(),
        );
        Window::new(menu.lit(Some(0)).on_lit(<[usize]>::to_vec)).into()
    }
    load_icons();
    let update = |told: &mut Vec<Vec<usize>>, way| {
        told.push(way);
        Task::none()
    };
    let mut rig = Rig::new(Vec::new(), view, update, (300.0, 300.0));
    let at = node(&mut rig, "Two").bounds.center();
    for by in [0.0, 2.0, 4.0] {
        rig.point(at + iced_core::Vector::new(by, 0.0));
    }
    assert_eq!(rig.app, [[1]]);
    assert_eq!(focused(&mut rig), "One");
}

#[test]
fn only_the_keyboard_has_a_ring() {
    let mut rig = rig(|app| (app.follows, app.way) = (true, vec![1]));
    let at = node(&mut rig, "Delete").bounds.center();
    rig.point(at);
    let hovered = rig.picture(&Theme::Light, 1.0);
    go(&mut rig, &[1]);
    go(&mut rig, &[5]);
    assert_eq!(focused(&mut rig), "Delete");
    assert!(rig.picture(&Theme::Light, 1.0) != hovered);
}

#[test]
fn pointer_and_finger_choose_as_ever() {
    let mut rig = rig(|app| (app.follows, app.way) = (true, vec![1]));
    let at = node(&mut rig, "Move").bounds.center();
    touch(&mut rig, at);
    lift(&mut rig, at);
    assert_eq!(rig.app.told.last(), Some(&vec![3]), "it opened its submenu");
    let at = node(&mut rig, "Up").bounds.center();
    touch(&mut rig, at);
    lift(&mut rig, at);
    assert_eq!(
        (&*rig.app.done, rig.app.open),
        (&["Up".to_owned()][..], false)
    );
    rig.app.open = true;
    go(&mut rig, &[1]);
    let at = node(&mut rig, "Delete").bounds.center();
    rig.click(at);
    assert_eq!(rig.app.done, ["Up", "Delete"]);
    rig.app.open = true;
    rig.frame();
    rig.click(Point::new(490.0, 10.0));
    assert!(!rig.app.open, "beside it");
}

/// A key that the program uses while a button is down does not take the click away.
#[test]
fn a_click_under_way_counts_when_the_program_lights_another_one() {
    let mut rig = rig(|app| app.way = vec![1]);
    let at = node(&mut rig, "Copy").bounds.center();
    rig.hold(at, Button::Left);
    go(&mut rig, &[5]);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.done, ["Copy"]);
}

#[test]
fn at_a_field_somebody_types_on() {
    let mut rig = rig(|app| (app.field, app.many, app.way) = (true, 3, vec![1]));
    let field = node(&mut rig, "Size").bounds.center();
    rig.click(field);
    assert!(rig.app.open, "the caret goes there");
    rig.write("12");
    assert_eq!(rig.app.typed, "12");
    assert_eq!(focused(&mut rig), "Entry 1", "the last one that is told");
    let at = node(&mut rig, "Entry 2").bounds.center();
    rig.click(at);
    assert_eq!(rig.app.done, ["Entry 2"]);
}

#[test]
fn a_menu_that_is_no_longer_led_lights_nothing() {
    fn view(led: &bool) -> Element<'_, Message> {
        let look = look::Menu::new(look::MenuStyle::of).focus(look::Focus::Program);
        let menu = Menu::new(
            space().width(60).height(20),
            "Edit",
            Some(items()),
            Message::Close,
        );
        let menu = menu.look(look);
        Window::new(if *led { menu.lit(Some(1)) } else { menu }).into()
    }
    load_icons();
    let mut rig = Rig::new(true, view, |_, _| Task::none(), (300.0, 300.0));
    assert_eq!(focused(&mut rig), "Copy");
    rig.app = false;
    rig.frame();
    assert_eq!(focused(&mut rig), "");
}
