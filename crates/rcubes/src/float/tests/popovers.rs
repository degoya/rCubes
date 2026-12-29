use iced_widget::column;

use super::*;
use crate::focus::HELD;

#[derive(Default)]
pub(super) struct App {
    window: Option<window::Id>,
    open: bool,
    low: bool,
    clicks: u32,
    below: u32,
    name: String,
    size: Option<&'static str>,
    /// A click inside closes it.
    closes: bool,
}

#[derive(Debug, Clone)]
pub(super) enum Message {
    Open,
    Focus,
    Close,
    Click,
    Below,
    Name(String),
    Size(&'static str),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Open => app.open = true,
        Message::Focus => {
            app.open = true;
            let id = app.window.expect("a window");
            let focus = iced_core::widget::operation::focusable::focus(Id::new("name"));
            return within(id, focus);
        }
        Message::Close => app.open = false,
        Message::Click => {
            app.clicks += 1;
            app.open &= !app.closes;
        }
        Message::Below => app.below += 1,
        Message::Name(name) => app.name = name,
        Message::Size(size) => app.size = Some(size),
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let panel = app.open.then(|| {
        let field = text_input("", &app.name).id("name").on_input(Message::Name);
        let inside = column![
            Tooltip::new(
                plain("Inside", Message::Click).letter(Some('i')),
                "Explains it"
            ),
            Stop::field(field, "Name").letter(Some('n')),
            Select::new("Size", ["Small", "Large"], app.size, Message::Size),
        ];
        inside.spacing(8).width(200).into()
    });
    let face = Popover::new(
        plain("More", Message::Open),
        "Options",
        panel,
        Message::Close,
    );
    let above = space().height(if app.low { 330 } else { 0 });
    let under = button(space().width(Length::Fill).height(Length::Fill)).on_press(Message::Below);
    let page = column![
        above,
        row![plain("First", Message::Below), face].spacing(8),
        under
    ];
    let window = Window::new(page);
    match app.window {
        Some(id) => window.id(id).into(),
        None => window.into(),
    }
}

fn rig(app: App) -> Rig<App, Message> {
    load_icons();
    Rig::new(app, view, update, (400.0, 400.0))
}

pub(super) fn open() -> Rig<App, Message> {
    let mut rig = rig(App::default());
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "More");
    rig.named(Named::Enter);
    assert!(rig.app.open);
    rig
}

/// The keyboard is on a button that closes it.
pub(super) fn closing() -> Rig<App, Message> {
    let mut rig = open();
    rig.app.closes = true;
    assert_eq!(focused(&mut rig), "Inside");
    rig
}

#[test]
fn the_focus_goes_inside_stays_and_comes_back() {
    let mut rig = open();
    assert_eq!(node(&mut rig, "Options").info.role, Role::Dialog);
    let walk = ["Inside", "Name", "Size", "Inside"];
    for name in walk {
        assert_eq!(focused(&mut rig), name);
        rig.named(Named::Tab);
    }
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    assert_eq!(focused(&mut rig), "Inside");
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    assert_eq!(focused(&mut rig), "Size");
    rig.named(Named::Escape);
    assert!(!rig.app.open);
    assert_eq!(focused(&mut rig), "More");
}

#[test]
fn the_controls_inside_work_with_keys_and_letters() {
    let mut rig = open();
    rig.named(Named::Space);
    assert_eq!(rig.app.clicks, 1);
    typed(&mut rig, "i", HELD);
    assert_eq!(rig.app.clicks, 2);
    typed(&mut rig, "n", HELD);
    assert_eq!(focused(&mut rig), "Name");
    rig.write("An");
    typed(&mut rig, "n", HELD);
    assert_eq!(rig.app.name, "An", "the letter with Alt is no text");
    rig.named(Named::Escape);
    assert!(!rig.app.open, "one Escape is enough, also from a field");
}

#[test]
fn a_click_inside_works_and_one_beside_only_closes() {
    let mut rig = open();
    let at = rig.find("Inside");
    rig.click(at);
    assert_eq!((rig.app.clicks, rig.app.below, rig.app.open), (1, 0, true));
    let panel = node(&mut rig, "Options").bounds;
    // On the air inside.
    rig.click(Point::new(panel.x + 2.0, panel.y + 2.0));
    assert!(rig.app.open);
    rig.click(Point::new(390.0, 390.0));
    assert_eq!((rig.app.below, rig.app.open), (0, false));
    rig.click(Point::new(390.0, 390.0));
    assert_eq!(rig.app.below, 1, "now it is there again");
}

#[test]
fn a_finger_beside_it_closes_it() {
    let mut rig = open();
    let id = touch::Finger(1);
    let position = Point::new(390.0, 390.0);
    rig.point(position);
    rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
    assert!(!rig.app.open);
}

#[test]
fn what_opens_inside_closes_first() {
    let mut rig = open();
    let size = node(&mut rig, "Size").bounds;
    rig.click(size.center());
    assert_eq!(of_role(&mut rig, Role::ListItem).len(), 2);
    rig.named(Named::Escape);
    assert!(rig.app.open && of_role(&mut rig, Role::ListItem).is_empty());
    rig.click(size.center());
    rig.click(Point::new(390.0, 390.0));
    assert!(rig.app.open && of_role(&mut rig, Role::ListItem).is_empty());
    rig.click(size.center());
    let large = rig.find("Large");
    rig.click(large);
    assert_eq!(rig.app.size, Some("Large"));
    assert!(rig.app.open);
}

/// iced asks only the topmost overlay where the pointer is, and a tooltip says nowhere.
#[test]
fn under_a_tooltip_the_panel_still_has_the_pointer() {
    let mut rig = open();
    let at = rig.find("Inside");
    rig.point(at);
    wait(&mut rig, 500);
    assert_eq!(of_role(&mut rig, Role::Tooltip).len(), 1);
    rig.click(at);
    assert_eq!((rig.app.clicks, rig.app.below), (1, 0));
    rig.point(at + iced_core::Vector::new(1.0, 0.0));
    rig.wheel(at, -1.0);
    assert!(rig.app.open);
}

#[test]
fn it_opens_above_where_there_is_no_room_below() {
    let mut rig = rig(App {
        low: true,
        open: true,
        ..App::default()
    });
    let control = node(&mut rig, "More").bounds;
    let panel = node(&mut rig, "Options").bounds;
    assert!(panel.y + panel.height <= control.y, "{panel:?}");
    assert_eq!(rig.misfits(&Theme::Dark), Vec::<String>::new());
}

#[test]
fn nothing_below_moves_and_nothing_draws_at_rest() {
    let mut rig = rig(App::default());
    let before = node(&mut rig, "First").bounds;
    rig.app.open = true;
    rig.frame();
    assert_eq!(node(&mut rig, "First").bounds, before);
    assert_eq!(rig.restless(), None);
}

#[test]
fn a_program_finds_a_field_inside_by_its_window() {
    for (id, found) in [(true, "Name"), (false, "Inside")] {
        let (one, other) = (window::Id::unique(), window::Id::unique());
        let mut rig = rig(App {
            window: Some(one),
            ..App::default()
        });
        if id {
            rig.carry_out(vec![Message::Focus]);
        } else {
            rig.app.open = true;
            rig.frame();
            let focus = iced_core::widget::operation::focusable::focus(Id::new("name"));
            let scope = crate::focus::name_of(other);
            let _: Option<()> = rig.result(iced_core::widget::operation::scope(scope, focus));
        }
        rig.frame();
        assert_eq!(focused(&mut rig), found);
    }
}
