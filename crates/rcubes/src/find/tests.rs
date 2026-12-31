use iced_core::keyboard::key::Named;
use iced_core::{Point, Theme};
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::{Event, Find, Words, find_bar};
use crate::code::Code;
use crate::focus::Window;

/// In the first field. The second one is below it.
const FIND: Point = Point::new(100.0, 15.0);

struct App {
    code: Code,
    find: Find,
    with: Option<String>,
    open: bool,
}

fn words() -> Words {
    Words {
        find: "Find".into(),
        with: "Replace with".into(),
        previous: "Previous".into(),
        next: "Next".into(),
        replace: "Replace".into(),
        all: "Replace all".into(),
        case: "Match case".into(),
        whole: "Whole words".into(),
        close: "Close".into(),
    }
}

fn view(app: &App) -> Element<'_, Event> {
    let mut bar = find_bar(&app.find, words(), |event| event).found("2 of 5");
    if let Some(with) = &app.with {
        bar = bar.replace(with);
    }
    Window::new(app.open.then_some(bar)).into()
}

fn rig(with: Option<&str>) -> Rig<App, Event> {
    let app = App {
        code: Code::new("a bed, a Bed, a bedroom"),
        find: Find::default(),
        with: with.map(Into::into),
        open: true,
    };
    let update = |app: &mut App, event| {
        let App {
            code, find, with, ..
        } = app;
        let new = with.clone().unwrap_or_default();
        match event {
            Event::Text(text) => find.text = text,
            Event::With(text) => *with = Some(text),
            Event::Case(case) => find.case = case,
            Event::Whole(whole) => find.words = whole,
            Event::Next => _ = code.find(find, false),
            Event::Previous => _ = code.find(find, true),
            Event::Replace => _ = code.replace_next(find, &new),
            Event::All => _ = code.replace_all(find, &new),
            Event::Close => app.open = false,
        }
        Task::none()
    };
    Rig::new(app, view, update, (700.0, 100.0))
}

fn press(rig: &mut Rig<App, Event>, words: &str) {
    let at = rig.find(words);
    rig.click(at);
}

#[test]
fn it_finds_with_the_keyboard_alone() {
    let mut rig = rig(None);
    rig.named(Named::Tab);
    rig.write("bed");
    rig.named(Named::Enter);
    rig.named(Named::Enter);
    assert_eq!(rig.app.code.caret().byte, 12);
    press(&mut rig, "Previous");
    assert_eq!(rig.app.code.caret().byte, 5);
    press(&mut rig, "Match case");
    press(&mut rig, "Whole words");
    press(&mut rig, "Next");
    assert_eq!(rig.app.code.caret().byte, 5, "it is the only one");
    rig.named(Named::Escape);
    assert!(rig.app.open, "the keyboard is in no field");
    rig.click(FIND);
    rig.named(Named::Escape);
    assert!(!rig.app.open);
}

#[test]
fn it_replaces_one_and_all() {
    let mut rig = rig(Some(""));
    rig.click(FIND);
    rig.write("bed");
    rig.click(Point::new(100.0, 54.0));
    rig.write("pot");
    rig.named(Named::Enter);
    rig.named(Named::Enter);
    assert_eq!(rig.app.code.text(), "a pot, a Bed, a bedroom");
    press(&mut rig, "Replace all");
    assert_eq!(rig.app.code.text(), "a pot, a pot, a potroom");
}

#[test]
fn it_has_room_in_a_narrow_window() {
    for with in [None, Some("")] {
        let mut rig = rig(with);
        let sizes = [(1400.0, 200.0), (560.0, 700.0)];
        assert_eq!(rig.misfits_in(&Theme::Light, &sizes), [""; 0]);
        assert_eq!(rig.restless(), None);
    }
}
