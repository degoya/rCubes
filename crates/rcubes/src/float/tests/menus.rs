use iced_widget::column;

use super::*;
use crate::icon::Pictures;
use crate::look;

#[derive(Default)]
pub(super) struct App {
    open: bool,
    /// The row whose own menu is open.
    row: Option<usize>,
    /// More entries at the top of the menu.
    more: usize,
    done: Vec<String>,
}

#[derive(Debug, Clone)]
pub(super) enum Message {
    Open,
    Row(usize),
    Close,
    Do(String),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Open => app.open = true,
        Message::Row(row) => app.row = Some(row),
        Message::Close => (app.open, app.row) = (false, None),
        Message::Do(what) => app.done.push(what),
    }
    Task::none()
}

fn entry(label: &str) -> Entry<Message> {
    Entry::new(label, Some(Message::Do(label.to_owned())))
}

fn items(app: &App) -> Vec<Item<Message>> {
    let more = (0..app.more).map(|at| entry(&format!("Extra {at}")).into());
    let mut items: Vec<Item<Message>> = more.collect();
    items.extend([
        entry("Copy").shortcut("Ctrl+C").into(),
        Entry::new("Paste", None).into(),
        Item::Line,
        Entry::submenu(
            "Move",
            vec![
                entry("Up").into(),
                Entry::submenu("Far", vec![entry("Home").into(), entry("End").into()]).into(),
            ],
        )
        .into(),
        Entry::submenu("Sort", vec![entry("Name").checked(true).into()]).into(),
        entry("Delete").into(),
    ]);
    items
}

fn view(app: &App) -> Element<'_, Message> {
    let menu = Menu::new(
        plain("Edit", Message::Open),
        "Edit menu",
        app.open.then(|| items(app)),
        Message::Close,
    );
    let rows = ["One", "Two"].iter().enumerate().map(|(at, name)| {
        let items = (app.row == Some(at)).then(|| {
            vec![
                entry(&format!("Open {name}")).into(),
                entry(&format!("Drop {name}")).into(),
            ]
        });
        let row = stack![
            space().width(300).height(40),
            plain(name, Message::Do(format!("press {name}")))
        ];
        let (open, close) = (Message::Row(at), Message::Close);
        Menu::context(row, format!("Menu of {name}"), items, open, close).into()
    });
    Window::new(column![menu, column(rows)].spacing(8)).into()
}

fn rig() -> Rig<App, Message> {
    load_icons();
    Rig::new(App::default(), view, update, (600.0, 400.0))
}

/// Opened with the keyboard.
pub(super) fn open() -> Rig<App, Message> {
    let mut rig = rig();
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(rig.app.open);
    rig
}

fn labels(rig: &mut Rig<App, Message>) -> Vec<String> {
    let entries = of_role(rig, Role::MenuItem).into_iter();
    entries.map(|node| node.info.label).collect()
}

const FIRST: [&str; 5] = ["Copy", "Paste", "Move", "Sort", "Delete"];

#[test]
fn it_is_worked_with_the_arrows() {
    let mut rig = open();
    assert_eq!(labels(&mut rig), FIRST);
    assert_eq!(focused(&mut rig), "Copy");
    rig.named(Named::ArrowDown);
    assert_eq!(focused(&mut rig), "Move", "past the disabled one");
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig), "Up");
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "Home", "a third one");
    assert_eq!(of_role(&mut rig, Role::Menu).len(), 3);
    rig.named(Named::ArrowLeft);
    assert_eq!(focused(&mut rig), "Far");
    rig.named(Named::ArrowLeft);
    assert_eq!(focused(&mut rig), "Move");
    rig.named(Named::ArrowLeft);
    assert_eq!(focused(&mut rig), "Move", "the first one stays");
    rig.named(Named::ArrowUp);
    rig.named(Named::Enter);
    assert_eq!(rig.app.done, ["Copy"]);
    assert!(!rig.app.open);
    assert_eq!(focused(&mut rig), "Edit", "the focus never left");
}

#[test]
fn escape_closes_all_and_does_nothing() {
    let mut rig = open();
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowRight);
    rig.named(Named::Escape);
    assert!(!rig.app.open && rig.app.done.is_empty());
    rig.named(Named::Enter);
    assert_eq!(labels(&mut rig), FIRST, "opened anew without the submenu");
}

#[test]
fn a_letter_chooses() {
    let mut rig = open();
    typed(&mut rig, "p", Modifiers::empty());
    assert!(rig.app.open, "disabled");
    typed(&mut rig, "m", Modifiers::empty());
    assert_eq!(focused(&mut rig), "Up");
    typed(&mut rig, "u", Modifiers::empty());
    assert_eq!(rig.app.done, ["Up"]);
}

#[test]
fn every_part_says_what_it_is() {
    let mut rig = open();
    let copy = node(&mut rig, "Copy").info;
    assert_eq!(copy.description.as_deref(), Some("Ctrl+C"));
    assert!(node(&mut rig, "Paste").info.state.disabled);
    assert_eq!(node(&mut rig, "Move").info.state.expanded, Some(false));
    typed(&mut rig, "s", Modifiers::empty());
    assert_eq!(node(&mut rig, "Sort").info.state.expanded, Some(true));
    assert_eq!(node(&mut rig, "Name").info.state.checked, Some(true));
    assert_eq!(node(&mut rig, "Edit menu").info.role, Role::Menu);
}

#[test]
fn the_pointer_opens_a_submenu_by_resting() {
    let mut rig = open();
    let at = rig.find("Move");
    rig.point(at);
    assert!(matches!(rig.frame(), RedrawRequest::At(_)));
    assert_eq!(labels(&mut rig).len(), 5);
    assert_eq!(wait(&mut rig, 250), RedrawRequest::Wait);
    assert_eq!(labels(&mut rig).len(), 7);
    assert_eq!(rig.restless(), None);
    // On its way into the submenu the pointer passes another entry.
    let on_the_way = rig.find("Sort");
    rig.point(on_the_way);
    wait(&mut rig, 100);
    let up = rig.find("Up");
    rig.point(up);
    wait(&mut rig, 300);
    assert_eq!(labels(&mut rig).len(), 7, "still the same one");
    rig.click(up);
    assert_eq!(rig.app.done, ["Up"]);
}

#[test]
fn resting_elsewhere_closes_the_submenu_and_a_click_opens_one_at_once() {
    let mut rig = open();
    let at = rig.find("Move");
    rig.click(at);
    assert_eq!(labels(&mut rig).len(), 7);
    rig.click(at);
    assert_eq!(labels(&mut rig).len(), 7, "a second click changes nothing");
    let at = rig.find("Copy");
    rig.point(at);
    wait(&mut rig, 0);
    wait(&mut rig, 250);
    assert_eq!(labels(&mut rig), FIRST);
    let at = rig.find("Sort");
    rig.click(at);
    assert_eq!(labels(&mut rig).len(), 6);
    assert!(rig.app.open && rig.app.done.is_empty());
}

#[test]
fn a_click_beside_only_closes_and_a_disabled_entry_does_nothing() {
    let mut rig = open();
    let at = rig.find("Paste");
    rig.click(at);
    assert!(rig.app.open && rig.app.done.is_empty());
    let row = node(&mut rig, "Two").bounds;
    rig.click(Point::new(row.x + 290.0, row.center_y()));
    assert!(!rig.app.open && rig.app.done.is_empty());
}

/// The rows move on between the press and the release: nothing happens.
#[test]
fn a_click_never_hits_what_moved_under_the_pointer() {
    let mut rig = open();
    let copy = rig.find("Copy");
    rig.hold(copy, Button::Left);
    rig.app.more = 1;
    rig.frame();
    rig.let_go(Button::Left);
    assert!(rig.app.open && rig.app.done.is_empty(), "another entry");
    // Also when the entry comes back before the button is let go.
    let extra = rig.find("Extra 0");
    rig.hold(extra, Button::Left);
    rig.app.more = 0;
    rig.frame();
    rig.app.more = 1;
    rig.frame();
    rig.let_go(Button::Left);
    assert!(rig.app.done.is_empty());
    // The wheel moves the rows as well.
    rig.app.more = 30;
    rig.frame();
    let extra = rig.find("Extra 3");
    rig.hold(extra, Button::Left);
    rig.wheel(extra, -1.0);
    rig.let_go(Button::Left);
    assert!(rig.app.done.is_empty());
    // Another entry than the one below the press.
    let (one, two) = (rig.find("Extra 5"), rig.find("Extra 6"));
    rig.hold(one, Button::Left);
    rig.point(two);
    rig.let_go(Button::Left);
    assert!(rig.app.done.is_empty());
    rig.click(two);
    assert_eq!(rig.app.done, ["Extra 6"]);
}

/// A menu that opens under a pressed button does not take the release for a click.
#[test]
fn the_click_that_opens_it_hits_nothing_in_it() {
    let mut rig = rig();
    let at = node(&mut rig, "One").bounds.center();
    rig.hold(at, Button::Right);
    assert_eq!(labels(&mut rig), ["Open One", "Drop One"]);
    let open = rig.find("Open One");
    rig.point(open);
    rig.let_go(Button::Right);
    assert!(rig.app.done.is_empty() && rig.app.row == Some(0));
    assert_eq!(rig.restless(), None);
}

#[test]
fn a_right_click_elsewhere_opens_the_menu_there() {
    let mut rig = rig();
    let one = node(&mut rig, "One").bounds.center();
    // Beside the first menu, on the second row.
    let row = node(&mut rig, "Two").bounds;
    let two = Point::new(row.x + 20.0, row.center_y());
    rig.hold(one, Button::Right);
    rig.let_go(Button::Right);
    let menu = of_role(&mut rig, Role::Menu)[0].bounds;
    assert_eq!(menu.position(), Point::new(one.x, one.y + 4.0));
    rig.hold(two, Button::Right);
    rig.let_go(Button::Right);
    assert_eq!(rig.app.row, Some(1));
    let menu = of_role(&mut rig, Role::Menu)[0].bounds;
    assert_eq!(menu.position(), Point::new(two.x, two.y + 4.0));
    rig.click(Point::new(590.0, 390.0));
    assert_eq!(rig.app.row, None);
}

#[test]
fn the_menu_key_opens_it_at_the_focus() {
    let mut rig = rig();
    rig.named(Named::ContextMenu);
    assert_eq!(rig.app.row, None, "without the focus there is no row");
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "One");
    let control = node(&mut rig, "One").bounds;
    rig.press(Key::Named(Named::F10), Modifiers::SHIFT);
    assert_eq!(rig.app.row, Some(0));
    assert_eq!(focused(&mut rig), "Open One");
    let menu = of_role(&mut rig, Role::Menu)[0].bounds;
    assert_eq!(
        menu.position(),
        Point::new(4.0, control.y + control.height + 4.0)
    );
    rig.named(Named::ContextMenu);
    assert_eq!(rig.app.row, None, "the same key closes it");
}

#[test]
fn a_long_menu_scrolls_and_stays_in_the_window() {
    let mut rig = open();
    rig.app.more = 60;
    rig.frame();
    rig.named(Named::End);
    assert_eq!(focused(&mut rig), "Delete");
    let window = Rectangle::with_size(rig.size());
    let menu = of_role(&mut rig, Role::Menu)[0].bounds;
    assert!(menu.is_within(&window));
    assert!(node(&mut rig, "Delete").bounds.is_within(&menu));
    rig.named(Named::Home);
    assert!(node(&mut rig, "Extra 0").bounds.is_within(&menu));
}

#[test]
fn every_submenu_stays_in_a_narrow_window() {
    let mut rig = open();
    rig.resize((330.0, 200.0));
    typed(&mut rig, "m", Modifiers::empty());
    typed(&mut rig, "f", Modifiers::empty());
    let window = Rectangle::with_size(rig.size());
    let menus = of_role(&mut rig, Role::Menu);
    assert_eq!(menus.len(), 3);
    assert!(menus.iter().all(|menu| menu.bounds.is_within(&window)));
    assert_eq!(rig.misfits(&Theme::Light), Vec::<String>::new());
}

#[test]
fn a_finger_chooses() {
    let mut rig = open();
    let at = rig.find("Copy");
    touch(&mut rig, at);
    // It is never quite still.
    let near = Point::new(at.x + 3.0, at.y + 3.0);
    slide(&mut rig, near);
    lift(&mut rig, near);
    assert_eq!(rig.app.done, ["Copy"]);
}

#[test]
fn a_finger_scrolls_a_long_menu_and_chooses_nothing() {
    let mut rig = open();
    rig.app.more = 60;
    rig.frame();
    let from = rig.find("Extra 8");
    let row = |rig: &mut Rig<App, Message>| node(rig, "Extra 8").bounds.y;
    let before = row(&mut rig);
    touch(&mut rig, from);
    for far in [20.0, 60.0, 100.0] {
        slide(&mut rig, Point::new(from.x, from.y - far));
    }
    assert!((before - row(&mut rig) - 100.0).abs() < 0.5, "it follows");
    // Back over the entry that it went down on.
    slide(&mut rig, from);
    assert!((before - row(&mut rig)).abs() < 0.5);
    lift(&mut rig, from);
    assert!(rig.app.open && rig.app.done.is_empty());
    // Past the end nothing moves, and nothing is chosen either.
    touch(&mut rig, from);
    let same_row = Point::new(from.x, from.y + 12.0);
    slide(&mut rig, same_row);
    lift(&mut rig, same_row);
    assert!(rig.app.open && rig.app.done.is_empty());
    assert_eq!(rig.restless(), None);
    touch(&mut rig, from);
    lift(&mut rig, from);
    assert_eq!(rig.app.done, ["Extra 8"], "a tap still chooses");
}

#[test]
fn a_finger_that_rests_opens_the_menu_of_a_thing() {
    let mut rig = rig();
    let at = node(&mut rig, "One").bounds.center();
    touch(&mut rig, at);
    assert!(matches!(rig.frame(), RedrawRequest::At(_)));
    wait(&mut rig, 499);
    assert_eq!(rig.app.row, None);
    wait(&mut rig, 1);
    assert_eq!(rig.app.row, Some(0));
    let menu = of_role(&mut rig, Role::Menu)[0].bounds;
    assert_eq!(menu.position(), Point::new(at.x, at.y + 4.0));
    // It goes up where it is, or on an entry: neither the row nor the entry is pressed.
    let entry = rig.find("Open One");
    slide(&mut rig, entry);
    lift(&mut rig, entry);
    assert!(rig.app.row == Some(0) && rig.app.done.is_empty());
    assert_eq!(rig.restless(), None);
    touch(&mut rig, entry);
    lift(&mut rig, entry);
    assert_eq!(rig.app.done, ["Open One"]);
}

#[test]
fn a_finger_that_taps_or_moves_opens_no_menu() {
    let mut rig = rig();
    let at = node(&mut rig, "One").bounds.center();
    touch(&mut rig, at);
    wait(&mut rig, 300);
    lift(&mut rig, at);
    wait(&mut rig, 900);
    assert_eq!(rig.app.row, None);
    assert_eq!(rig.app.done, ["press One"], "a tap presses the row");
    touch(&mut rig, at);
    slide(&mut rig, Point::new(at.x, at.y + 12.0));
    wait(&mut rig, 900);
    assert_eq!(rig.app.row, None);
    lift(&mut rig, at);
    // Two fingers want something else.
    touch(&mut rig, at);
    let id = touch::Finger(2);
    let position = Point::new(at.x + 5.0, at.y);
    rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
    wait(&mut rig, 900);
    assert_eq!(rig.app.row, None);
}

#[test]
fn of_two_things_inside_each_other_the_inner_one_opens() {
    struct Sent(Vec<&'static str>);
    fn view(_: &Sent) -> Element<'_, &'static str> {
        let inner = Menu::context(space().width(50).height(50), "in", None, "inner", "close");
        let outer = Menu::context(container(inner).padding(50), "out", None, "outer", "close");
        Window::new(outer).into()
    }
    let update = |sent: &mut Sent, message| {
        sent.0.push(message);
        Task::none()
    };
    let mut rig = Rig::new(Sent(Vec::new()), view, update, (300.0, 300.0));
    for at in [75.0, 20.0] {
        touch(&mut rig, Point::new(at, at));
        wait(&mut rig, 500);
        wait(&mut rig, 500);
        lift(&mut rig, Point::new(at, at));
    }
    assert_eq!(rig.app.0, ["inner", "outer"]);
}

/// Not by its colour alone: the edge has dots, so there are more colours at its left edge.
#[test]
fn a_disabled_entry_has_a_dotted_edge() {
    let mut rig = open();
    let mut edge = |label: &str| {
        let place = node(&mut rig, label).bounds;
        let (size, dots) = rig.picture(&Theme::Light, 1.0);
        // The second column of the row, away from its corners.
        let x = place.x as usize + 1;
        let rows = place.y as usize + 8..(place.y + place.height) as usize - 8;
        let dot = |y: usize| {
            let at = 4 * (y * size.width as usize + x);
            [dots[at], dots[at + 1], dots[at + 2]]
        };
        let mut colours: Vec<_> = rows.map(dot).collect();
        colours.sort_unstable();
        colours.dedup();
        colours.len()
    };
    assert!(edge("Paste") > 1);
    assert_eq!(edge("Delete"), 1);
}

#[test]
fn below_an_open_menu_the_pointer_reaches_nothing() {
    let mut rig = open();
    let at = node(&mut rig, "Two").bounds.center();
    rig.point(at);
    rig.send(Event::Mouse(mouse::Event::CursorLeft));
    let edit = rig.find("Edit");
    rig.click(edit);
    assert!(!rig.app.open, "a click on its own button closes it");
}

#[test]
fn a_long_menu_of_a_fixed_width_measures_only_what_is_seen() {
    fn view<const TENTH: u8>(_: &()) -> Element<'_, ()> {
        let entry = |at: usize| {
            let long = if at == 3 {
                " with a name that is far too long"
            } else {
                ""
            };
            let keys = if at == 1 { "Ctrl+B" } else { "" };
            let entry = Entry::new(format!("Font {at}{long}"), Some(()));
            entry.shortcut(keys).into()
        };
        let items = (0..300).map(entry).collect::<Vec<_>>();
        let look = look::Menu::usual(crate::theme::Density::default())
            .width(200.0, 200.0 + f32::from(TENTH) / 1000.0);
        let menu = Menu::new(plain("Fonts", ()), "Fonts", Some(items), ());
        Window::new(menu.look(look)).into()
    }
    load_icons();
    let shown = |view| {
        let mut rig = Rig::new((), view, |(), ()| Task::none(), (400.0, 300.0));
        rig.frame();
        let picture = rig.picture(&Theme::Light, 1.0).1;
        let measured = crate::float::paint::MEASURED.take();
        let fonts = measured.iter().filter(|words| words.starts_with("Font "));
        (fonts.count(), picture)
    };
    let (some, fixed) = shown(view::<0>);
    let (all, free) = shown(view::<1>);
    assert!(all >= 300, "{all}");
    assert!((1..60).contains(&some), "{some}");
    assert!(fixed == free, "it looks as before");
}

/// A picture of its own size takes nothing from the ticks and nothing where there is none.
#[test]
fn pictures_have_their_own_size_and_ticks_keep_theirs() {
    let open = |large: bool| {
        fn view(large: &bool) -> Element<'_, Message> {
            let items = vec![
                entry("Wide").picture(1).checked(true).into(),
                entry("Flat").checked(false).into(),
                Entry::submenu("More", vec![entry("Words").checked(true).into()]).into(),
            ];
            let mut look = look::Menu::usual(crate::theme::Density::default()).icon(14, 8.0);
            if *large {
                look = look.pictures((60.0, 40.0));
            }
            let menu = Menu::new(
                plain("Edit", Message::Open),
                "Edit",
                Some(items),
                Message::Close,
            )
            .pictures(Pictures::new(|_, _| space().width(60).height(40).into()))
            .look(look);
            Window::new(column![menu]).into()
        }
        let mut rig = Rig::new(large, view, |_, _| Task::none(), (600.0, 400.0));
        rig.write("m");
        let nodes = rig.result(access::tree()).expect("the controls");
        ["Wide", "Flat", "Words"].map(|name| {
            let node = nodes.iter().find(|node| node.info.label == name);
            node.expect("open").bounds
        })
    };
    let (usual, large) = (open(false), open(true));
    assert!((large[0].height - 40.0 - crate::theme::space::TINY).abs() < 0.1);
    assert!((large[1].height - usual[1].height).abs() < 0.1);
    assert_eq!(large[2].size(), usual[2].size(), "no picture there");
}
