//! A popover whose keyboard the program leads: a field with a list below it, a button, and a panel
//! that has a field of its own.

use iced_widget::column;

use super::*;
use crate::look;

#[derive(Default)]
struct App {
    open: bool,
    /// The panel is open at the field, else at the button.
    field: bool,
    led: bool,
    typed: String,
    sought: String,
    done: Vec<&'static str>,
    keys: usize,
}

#[derive(Debug, Clone)]
enum Message {
    Open,
    Close,
    Typed(String),
    Sought(String),
    Do(&'static str),
    Key,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Open => app.open = true,
        Message::Close => app.open = false,
        Message::Typed(typed) => app.typed = typed,
        Message::Sought(sought) => app.sought = sought,
        Message::Do(what) => app.done.push(what),
        Message::Key => app.keys += 1,
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let panel = || {
        let field = text_input("", &app.sought)
            .id("sought")
            .on_input(Message::Sought);
        let row = plain("Row", Message::Do("row"));
        let rows = scrollable(column![space().height(200), row]).height(60);
        let inside = column![
            Stop::field(field, "Search"),
            plain("First", Message::Do("first")),
            rows
        ];
        inside.spacing(8).width(200).into()
    };
    let popover = |content: Element<'static, Message>, here: bool| {
        let panel = (app.open && here).then(panel);
        let popover = Popover::new(content, "Choices", panel, Message::Close);
        if app.led { popover.led() } else { popover }
    };
    let field = text_input("", &app.typed)
        .id("typed")
        .on_input(Message::Typed);
    let field = Stop::field(field.width(200), "Font").into();
    let field = popover(field, app.field);
    let button = popover(plain("Colours", Message::Open).into(), !app.field);
    let below = button_below();
    // Scrolled, so that the place of the field is not where it is drawn.
    let page = column![
        space().height(100),
        field,
        button,
        below,
        space().height(600)
    ];
    Window::new(scrollable(page.spacing(8)).id("page").height(400)).into()
}

fn button_below() -> Element<'static, Message> {
    plain("Below", Message::Do("below")).into()
}

fn rig(field: bool) -> Rig<App, Message> {
    load_icons();
    let app = App {
        field,
        led: true,
        ..App::default()
    };
    let rig = Rig::new(app, view, update, (500.0, 400.0));
    let mut rig = rig.unused(|event| {
        let press = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
        press.then_some(Message::Key)
    });
    rig.wheel(Point::new(450.0, 300.0), -1.0);
    assert!(
        node(&mut rig, "Font").bounds.y > 80.0,
        "the layout does not know of it"
    );
    rig
}

fn give(rig: &mut Rig<App, Message>, id: &'static str) {
    let focus = iced_core::widget::operation::focusable::focus(Id::new(id));
    let _: Option<()> = rig.result(focus);
    rig.frame();
}

fn placed(rig: &mut Rig<App, Message>, words: &str) -> Point {
    rig.find(words)
}

#[test]
fn it_takes_no_key_and_no_focus() {
    let mut rig = rig(false);
    for _ in 0..2 {
        rig.named(Named::Tab);
    }
    assert_eq!(focused(&mut rig), "Colours");
    rig.named(Named::Enter);
    assert!(rig.app.open);
    assert_eq!(focused(&mut rig), "Colours", "the focus stays");
    assert_eq!(node(&mut rig, "Choices").info.role, Role::Dialog);
    rig.app.keys = 0;
    for key in [Named::Escape, Named::ArrowDown, Named::Home, Named::F7] {
        rig.named(key);
    }
    typed(&mut rig, "f", Modifiers::empty());
    assert_eq!(rig.app.keys, 5, "all go on to the program");
    assert!(rig.app.open && rig.app.done.is_empty());
    // The program closes it because of a key, and may use that key still while it is held.
    rig.app.open = false;
    rig.frame();
    assert_eq!(held(rig, Named::F7), 4);
}

#[test]
fn the_field_it_stands_at_goes_on_typing() {
    let mut rig = rig(true);
    give(&mut rig, "typed");
    rig.app.open = true;
    rig.frame();
    assert_eq!(focused(&mut rig), "Font");
    rig.write("Lib");
    assert_eq!(rig.app.typed, "Lib");
    assert!(rig.app.open);
    // A click there sets the caret and closes nothing. One on a button closes.
    let drawn = node(&mut rig, "Font").bounds;
    rig.click(Point::new(drawn.x + 8.0, drawn.center_y()));
    assert!(rig.app.open);
    rig.write("x");
    assert_ne!(rig.app.typed, "Libx", "the caret went there");
    assert_eq!(rig.app.typed.len(), 4);
    rig.click(Point::new(450.0, 390.0));
    assert!(!rig.app.open && rig.app.done.is_empty());
}

#[test]
fn a_field_inside_types_when_the_program_gives_it_the_focus() {
    let mut rig = rig(false);
    for _ in 0..2 {
        rig.named(Named::Tab);
    }
    rig.named(Named::Enter);
    give(&mut rig, "sought");
    assert_eq!(focused(&mut rig), "Search");
    rig.write("hot");
    assert_eq!(rig.app.sought, "hot");
    // The program gives it back, too.
    rig.app.open = false;
    rig.frame();
    give(&mut rig, "typed");
    assert_eq!(focused(&mut rig), "Font");
}

#[test]
fn pointer_and_finger_work_as_ever() {
    let mut rig = rig(false);
    rig.app.open = true;
    rig.frame();
    let first = placed(&mut rig, "First");
    rig.click(first);
    touch(&mut rig, first);
    lift(&mut rig, first);
    assert_eq!(rig.app.done, ["first", "first"]);
    let panel = node(&mut rig, "Choices").bounds;
    // What scrolls inside scrolls, and nothing below does.
    let low = Point::new(panel.x + 30.0, panel.y + panel.height - 30.0);
    rig.wheel(low, -10.0);
    let row = placed(&mut rig, "Row");
    rig.click(row);
    assert_eq!(rig.app.done.last(), Some(&"row"));
    // On its own button, by a finger and beside it.
    let beside = Point::new(450.0, 390.0);
    let button = placed(&mut rig, "Colours");
    for at in [button, beside] {
        rig.app.open = true;
        rig.frame();
        rig.click(at);
        assert!(!rig.app.open, "{at:?}");
        rig.app.open = true;
        rig.frame();
        rig.point(at);
        touch(&mut rig, at);
        assert!(!rig.app.open, "{at:?} with a finger");
        lift(&mut rig, at);
    }
    assert_eq!(rig.app.done.len(), 3, "and does nothing else");
}

/// Else nothing changed: the same view without it keeps the focus inside.
#[test]
fn without_it_the_panel_has_the_keys() {
    let mut rig = rig(false);
    rig.app.led = false;
    rig.app.open = true;
    rig.frame();
    assert_eq!(focused(&mut rig), "Search");
    rig.named(Named::Escape);
    assert!(!rig.app.open);
}

#[test]
fn a_scroll_bar_that_shows_late_makes_the_panel_wider() {
    let view = |(): &()| {
        let button = plain("Open", ());
        let row = space().width(100).height(250);
        let bar = scrollable::Direction::Vertical(scrollable::Scrollbar::new().spacing(2));
        let inside = scrollable(row).direction(bar);
        let popover = Popover::new(button, "Choices", Some(inside.into()), ());
        // In the whole window there would be room.
        column![space().height(60), popover].into()
    };
    let wide = |height: f32| {
        let mut rig = Rig::new((), view, |(), ()| Task::none(), (400.0, height));
        rig.frame();
        let nodes = rig.result(crate::access::tree()).unwrap_or_default();
        let mut panels = nodes.iter().filter(|node| node.info.label == "Choices");
        panels.next().expect("the panel").bounds.width
    };
    let without = wide(600.0);
    assert!(
        (wide(300.0) - without - 12.0).abs() < 0.1,
        "{}",
        wide(300.0)
    );
}

/// A line with the state of the program below stays free, on both ways to open.
#[test]
fn a_panel_keeps_clear_of_the_lower_edge() {
    let place = |bottom: f32, above: f32, height: f32| {
        let view = |&(bottom, above, height): &(f32, f32, f32)| {
            let row = space().width(100).height(height);
            let popover = Popover::new(
                plain("Open", ()),
                "Choices",
                Some(scrollable(row).into()),
                (),
            );
            let look = look::Popover::default().bottom(bottom);
            column![space().height(above), popover.look(look)].into()
        };
        let app = (bottom, above, height);
        let mut rig = Rig::new(app, view, |_, ()| Task::none(), (400.0, 300.0));
        rig.frame();
        node(&mut rig, "Choices").bounds
    };
    let end = |place: iced_core::Rectangle| place.y + place.height;
    assert!((end(place(0.0, 60.0, 900.0)) - 296.0).abs() < 0.1);
    assert!((end(place(28.0, 60.0, 900.0)) - 268.0).abs() < 0.1);
    assert_eq!(
        place(28.0, 60.0, 50.0),
        place(0.0, 60.0, 50.0),
        "with room for both"
    );
    assert!(
        end(place(28.0, 200.0, 60.0)) < 200.0,
        "it turns to the other side"
    );
}
