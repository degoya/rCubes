use iced_core::keyboard::{self, key::Physical};
use iced_core::touch::Finger;
use iced_core::widget::operation::focusable::Focusable;
use iced_runtime::Task;
use iced_widget::{column, text};
use rcubes_test::{Element, Rig};

use super::super::{Arrows, Chosen, Keys};
use super::*;
use crate::access;
use crate::clock;
use crate::focus::Window;
use crate::layout::{dialog, over};
use crate::table::{Column, Table, Width};
use crate::tree::{Level, Tree as Folders};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Kind {
    #[default]
    List,
    Tree,
    Table,
    Dialog,
}

#[derive(Default)]
struct App {
    kind: Kind,
    rows: Vec<u32>,
    chosen: Chosen<u32>,
    typed: Option<(u32, String)>,
    /// The program keeps the field when somebody leaves it: the name cannot be taken.
    keeps: bool,
    /// The fields have a menu.
    menu: bool,
    search: String,
    said: Vec<Naming>,
    heard: Vec<Event<u32>>,
    closed: usize,
}

#[derive(Debug, Clone)]
enum Message {
    List(Event<u32>),
    Name(Naming),
    Search(String),
    Close,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::List(event) => {
            let keys = Keys::from(&app.rows[..]);
            app.chosen.follow(&event, Arrows::Choose, &keys);
            app.heard.push(event);
        }
        Message::Name(naming) => {
            match &naming {
                Naming::Typed(name) => {
                    if let Some((_, typed)) = &mut app.typed {
                        typed.clone_from(name);
                    }
                    return Task::none();
                }
                Naming::Left if app.keeps => {}
                Naming::Gone => {}
                _ => app.typed = None,
            }
            app.said.push(naming);
        }
        Message::Search(search) => app.search = search,
        Message::Close => app.closed += 1,
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let keys = Keys::from(&app.rows[..]);
    let name = |at: usize| format!("row {}", app.rows[at]);
    let line = |at: usize| text(format!("row {}", app.rows[at])).size(12).into();
    let rename = app
        .typed
        .as_ref()
        .map(|(key, typed)| Rename::new(*key, "New name", typed, Message::Name).marks(stem(typed)));
    let search = input::field("Search", &app.search).on_input(Message::Search);
    let list: Element<'_, Message> = match app.kind {
        Kind::List | Kind::Dialog => List::new("Rows", keys, &app.chosen, name, line)
            .on_event(Message::List)
            .slow_clicks()
            .rename(rename.map(|rename| rename.after(20.0)))
            .into(),
        Kind::Tree => {
            let level = |at: usize| Level {
                depth: at.min(2),
                open: None,
            };
            Folders::new("Rows", keys, &app.chosen, level, name, line)
                .on_event(Message::List)
                .slow_clicks()
                .rename(rename)
                .into()
        }
        Kind::Table => {
            let columns = vec![
                Column::new("Kind", "Kind", Width::fixed(60.0)),
                Column::new("Name", "Name", Width::fixed(100.0)),
                Column::new("Size", "Size", Width::REST),
            ];
            let cell = |at: usize, id: &&'static str| text(format!("{id} {at}")).size(12).into();
            Table::new("Rows", keys, &app.chosen, columns, name, cell)
                .on_event(Message::List)
                .slow_clicks()
                .rename("Name", rename.map(|rename| rename.after(20.0)))
                .into()
        }
    };
    if app.kind == Kind::Dialog {
        let page = text("Page");
        let dialog = dialog("Rows", column![list].height(160)).close("Close", Message::Close);
        return Window::new(over(page, Some(dialog))).into();
    }
    let mut window = Window::new(column![search, list]);
    if app.menu {
        window = window.field_menu(&input::edit_menu::english());
    }
    window.into()
}

fn rig(kind: Kind) -> Rig<App, Message> {
    let app = App {
        kind,
        rows: (0..100).collect(),
        chosen: Chosen::one(2),
        ..App::default()
    };
    let mut rig = Rig::new(app, view, update, (300.0, 260.0));
    // A dialog begins with the list.
    if kind != Kind::Dialog {
        rig.named(Named::Tab);
        rig.named(Named::Tab);
    }
    rig
}

/// Somebody begins to rename this row, whose name is `plan.pdf`.
fn begin(rig: &mut Rig<App, Message>, key: u32) {
    rig.app.typed = Some((key, "plan.pdf".into()));
    rig.frame();
}

/// The bounds of all that have the keyboard.
fn focused(rig: &mut Rig<App, Message>) -> Vec<Rectangle> {
    struct Find(Vec<Rectangle>);
    impl Operation for Find {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
            visit(self);
        }
        fn focusable(&mut self, _: Option<&Id>, at: Rectangle, state: &mut dyn Focusable) {
            if state.is_focused() {
                self.0.push(at);
            }
        }
    }
    let mut find = Find(Vec::new());
    rig.operate(&mut find);
    find.0
}

fn typed(rig: &Rig<App, Message>) -> &str {
    &rig.app.typed.as_ref().expect("a field").1
}

#[test]
fn the_stem_of_a_name_ends_before_its_ending() {
    let of = [
        "plan.pdf",
        "a.tar.gz",
        ".profile",
        "letters",
        "über.txt",
        "",
    ];
    assert_eq!(of.map(stem), [4, 5, 8, 7, 4, 0]);
}

#[test]
fn the_field_gets_the_keyboard_and_only_the_name_before_its_ending_is_marked() {
    for kind in [Kind::List, Kind::Tree, Kind::Table, Kind::Dialog] {
        let mut rig = rig(kind);
        let before = focused(&mut rig);
        assert_eq!(before.len(), 1, "{kind:?}");
        begin(&mut rig, 2);
        let now = focused(&mut rig);
        assert_eq!(now.len(), 1, "{kind:?}: one part has the focus: {now:?}");
        assert_ne!(now, before, "{kind:?}");
        rig.write("map");
        assert_eq!(typed(&rig), "map.pdf", "{kind:?}");
        // The ends of the name and not of the list.
        rig.named(Named::Home);
        rig.write("a");
        rig.named(Named::End);
        rig.write("z");
        rig.named(Named::ArrowDown);
        rig.named(Named::PageDown);
        rig.named(Named::ArrowLeft);
        rig.write(" ");
        assert_eq!(typed(&rig), "amap.pdf z", "{kind:?}");
        assert_eq!(rig.app.chosen, Chosen::one(2), "{kind:?}");
        assert_eq!(rig.app.heard, [], "{kind:?}: nothing came to the list");

        rig.named(Named::Enter);
        assert_eq!(rig.app.said, [Naming::Take], "{kind:?}");
        assert_eq!(focused(&mut rig), before, "{kind:?}: as before");
        rig.named(Named::ArrowDown);
        assert_eq!(rig.app.chosen, Chosen::one(3), "{kind:?}");
    }
}

#[test]
fn escape_drops_it_and_the_dialog_around_stays() {
    for kind in [Kind::List, Kind::Tree, Kind::Table, Kind::Dialog] {
        let mut rig = rig(kind);
        let before = focused(&mut rig);
        begin(&mut rig, 2);
        rig.named(Named::Escape);
        assert_eq!(rig.app.said, [Naming::Drop], "{kind:?}");
        assert_eq!(rig.app.closed, 0, "{kind:?}");
        assert_eq!(focused(&mut rig), before, "{kind:?}");
        if kind == Kind::Dialog {
            rig.named(Named::Escape);
            assert_eq!(rig.app.closed, 1);
        }
    }
}

#[test]
fn a_key_that_is_held_since_before_ends_nothing() {
    let mut rig = rig(Kind::List);
    begin(&mut rig, 2);
    rig.send(Input::Keyboard(keyboard::Event::KeyPressed {
        key: Pressed::Named(Named::Enter),
        modified_key: Pressed::Named(Named::Enter),
        physical_key: Physical::Code(keyboard::key::Code::Enter),
        location: keyboard::Location::Standard,
        modifiers: Modifiers::empty(),
        text: None,
        repeat: true,
    }));
    assert_eq!(rig.app.said, []);
}

#[test]
fn the_field_stands_where_the_name_is() {
    // The room for the icon; two levels of the tree; the first column, its gap and the icon.
    let places = [Kind::List, Kind::Tree, Kind::Table].map(|kind| {
        let mut rig = rig(kind);
        begin(&mut rig, 2);
        let field = focused(&mut rig)[0];
        (field.x, field.width, field.height)
    });
    assert!(
        places.iter().all(|(.., height)| *height <= 32.0),
        "{places:?}"
    );
    let [list, tree, table] = places;
    assert!((20.0..40.0).contains(&list.0), "{list:?}");
    assert!((36.0..80.0).contains(&tree.0), "{tree:?}");
    assert!((80.0..110.0).contains(&table.0), "{table:?}");
    assert!(
        (60.0..=80.0).contains(&table.1),
        "as wide as the column: {table:?}"
    );
}

#[test]
fn whoever_goes_elsewhere_leaves_it_once_and_the_program_decides() {
    // A press on another row, on a field, and Tab.
    for (keeps, way) in [
        (false, 0),
        (false, 1),
        (false, 2),
        (true, 0),
        (true, 1),
        (true, 2),
    ] {
        let mut rig = rig(Kind::List);
        begin(&mut rig, 2);
        rig.app.keeps = keeps;
        match way {
            0 => click(&mut rig, 4),
            1 => rig.click(Point::new(150.0, 40.0)),
            _ => rig.named(Named::Tab),
        }
        assert_eq!(rig.app.said, [Naming::Left], "{keeps} {way}");
        assert_eq!(focused(&mut rig).len(), 1, "{keeps} {way}");
        rig.write("x");
        if keeps {
            assert!(
                typed(&rig).contains('x'),
                "{way}: it has the keyboard again"
            );
            assert_eq!(rig.app.said, [Naming::Left], "{way}");
        } else {
            assert_eq!(rig.app.typed, None);
            let is_search = rig.app.search == "x";
            assert_eq!(
                is_search,
                way == 1,
                "{way}: what was pressed has the keyboard"
            );
        }
    }
}

#[test]
fn a_right_click_elsewhere_leaves_it_once_too() {
    for (keeps, menu, on_row) in [
        (false, true, false),
        (true, true, false),
        (false, false, true),
        (true, false, true),
    ] {
        let mut rig = rig(Kind::List);
        rig.app.menu = menu;
        begin(&mut rig, 2);
        rig.app.keeps = keeps;
        let place = if on_row {
            row(&mut rig, 4)
        } else {
            Point::new(150.0, 40.0)
        };
        rig.hold(place, mouse::Button::Right);
        rig.let_go(mouse::Button::Right);
        rig.frame();
        assert_eq!(rig.app.said, [Naming::Left], "{keeps} {on_row}");
        assert_eq!(focused(&mut rig).len(), 1, "{keeps} {on_row}");
        assert_eq!(rig.app.typed.is_some(), keeps, "{keeps} {on_row}");
    }
}

#[test]
fn a_click_in_the_field_is_its_own() {
    let mut rig = rig(Kind::List);
    begin(&mut rig, 2);
    let field = focused(&mut rig)[0];
    rig.click(field.center());
    assert_eq!((&rig.app.said[..], &rig.app.heard[..]), (&[][..], &[][..]));
    rig.write("x");
    assert!(typed(&rig).contains('x'));
}

#[test]
fn a_row_out_of_sight_is_shown_and_the_list_stays_there() {
    let mut rig = rig(Kind::List);
    begin(&mut rig, 50);
    let field = focused(&mut rig);
    assert_eq!(field.len(), 1, "{field:?}");
    assert!((40.0..260.0).contains(&field[0].center_y()), "{field:?}");
    let rows = |rig: &mut Rig<App, Message>| {
        let mut rows = rig.texts();
        rows.retain(|(words, _)| words.starts_with("row"));
        rows
    };
    let before = rows(&mut rig);
    rig.named(Named::Escape);
    assert_eq!(rows(&mut rig), before);
}

#[test]
fn a_field_that_is_scrolled_away_or_whose_row_vanishes_says_so_once() {
    let mut scrolled = rig(Kind::List);
    begin(&mut scrolled, 2);
    scrolled.wheel(Point::new(150.0, 150.0), -30.0);
    scrolled.frame();
    assert_eq!(scrolled.app.said, [Naming::Gone]);
    assert_eq!(focused(&mut scrolled).len(), 1, "the list has the keyboard");
    scrolled.wheel(Point::new(150.0, 150.0), 30.0);
    scrolled.frame();
    assert_eq!(scrolled.app.said, [Naming::Gone]);
    let back = focused(&mut scrolled);
    assert_eq!(back.len(), 1);
    scrolled.write("x");
    assert!(typed(&scrolled).contains('x'), "it goes on in it");

    let mut vanished = rig(Kind::List);
    begin(&mut vanished, 2);
    vanished.app.rows.remove(2);
    vanished.frame();
    vanished.frame();
    assert_eq!(vanished.app.said, [Naming::Gone]);
    assert_eq!(focused(&mut vanished).len(), 1);
}

#[test]
fn others_that_come_above_do_not_disturb_whoever_types() {
    let mut rig = rig(Kind::List);
    begin(&mut rig, 2);
    rig.write("m");
    rig.app.rows.splice(0..0, [200, 201]);
    rig.frame();
    rig.write("ap");
    assert_eq!(typed(&rig), "map.pdf");
    assert_eq!(rig.app.said, []);
}

/// Where the row of this number stands.
fn row(rig: &mut Rig<App, Message>, at: u32) -> Point {
    let nodes = rig.result(access::tree()).expect("a tree");
    let is = |node: &access::Node| {
        node.info.role == access::Role::Row && node.info.label == format!("row {at}")
    };
    let row = nodes.iter().find(|node| is(node)).expect("a row").bounds;
    Point::new(180.0, row.center_y())
}

fn pause() {
    clock::pass(Duration::from_millis(600));
}

fn renames(rig: &Rig<App, Message>) -> Vec<u32> {
    let heard = rig.app.heard.iter().filter_map(|event| match event {
        Event::Rename(key) => Some(*key),
        _ => None,
    });
    heard.collect()
}

fn click(rig: &mut Rig<App, Message>, at: u32) {
    let place = row(rig, at);
    rig.click(place);
}

/// A click that only chooses this row.
fn choose(rig: &mut Rig<App, Message>, at: u32) {
    click(rig, at);
    assert_eq!(rig.app.chosen, Chosen::one(at));
}

#[test]
fn two_slow_clicks_begin_to_rename_and_nothing_else_does() {
    for kind in [Kind::List, Kind::Tree, Kind::Table] {
        let mut slow = rig(kind);
        choose(&mut slow, 4);
        pause();
        slow.frame();
        assert_eq!(
            renames(&slow),
            Vec::<u32>::new(),
            "{kind:?}: one click only chooses"
        );
        click(&mut slow, 4);
        slow.frame();
        assert_eq!(
            renames(&slow),
            Vec::<u32>::new(),
            "{kind:?}: a second one might follow"
        );
        pause();
        slow.frame();
        slow.frame();
        assert_eq!(renames(&slow), [4], "{kind:?}");
    }

    let mut double = rig(Kind::List);
    choose(&mut double, 4);
    pause();
    click(&mut double, 4);
    click(&mut double, 4);
    pause();
    double.frame();
    assert_eq!(renames(&double), Vec::<u32>::new(), "a double click opens");
    assert!(matches!(double.app.heard.last(), Some(Event::Open(_))));

    let mut quick = rig(Kind::List);
    choose(&mut quick, 4);
    clock::pass(Duration::from_millis(400));
    click(&mut quick, 4);
    pause();
    quick.frame();
    assert_eq!(
        renames(&quick),
        Vec::<u32>::new(),
        "too soon after the first"
    );

    let mut other = rig(Kind::List);
    choose(&mut other, 4);
    pause();
    choose(&mut other, 5);
    pause();
    other.frame();
    assert_eq!(renames(&other), Vec::<u32>::new(), "another row");

    let mut dragged = rig(Kind::List);
    choose(&mut dragged, 4);
    pause();
    let from = row(&mut dragged, 4);
    dragged.hold(from, Button::Left);
    dragged.point(from + iced_core::Vector::new(8.0, 0.0));
    dragged.let_go(Button::Left);
    pause();
    dragged.frame();
    assert_eq!(renames(&dragged), Vec::<u32>::new(), "dragged");

    let mut key = rig(Kind::List);
    choose(&mut key, 4);
    pause();
    click(&mut key, 4);
    key.named(Named::ArrowDown);
    pause();
    key.frame();
    assert_eq!(renames(&key), Vec::<u32>::new(), "a key came between");

    let mut away = rig(Kind::List);
    choose(&mut away, 4);
    away.click(Point::new(150.0, 40.0));
    pause();
    click(&mut away, 4);
    pause();
    away.frame();
    assert_eq!(
        renames(&away),
        Vec::<u32>::new(),
        "the click only came back to the list"
    );
}

#[test]
fn a_finger_puts_the_cursor_into_the_field() {
    let mut rig = rig(Kind::List);
    begin(&mut rig, 2);
    let at = focused(&mut rig)[0].center();
    let id = Finger(1);
    for event in [
        touch::Event::FingerPressed { id, position: at },
        touch::Event::FingerLifted { id, position: at },
    ] {
        rig.send(Input::Touch(event));
    }
    rig.write("x");
    assert!(typed(&rig).contains('x'));
    assert_eq!(rig.app.said, []);
    // And one elsewhere leaves it.
    let position = row(&mut rig, 4);
    for event in [
        touch::Event::FingerPressed { id, position },
        touch::Event::FingerLifted { id, position },
    ] {
        rig.send(Input::Touch(event));
    }
    assert_eq!(rig.app.said, [Naming::Left]);
}
