//! The window for tests behaves like a real one.

use iced_widget::{button, column, scrollable, space, text, text_input};

use super::*;

#[derive(Default)]
struct App {
    count: u32,
    name: String,
    escaped: bool,
}

#[derive(Clone)]
enum Message {
    Add,
    Name(String),
    Escape,
}

fn view(app: &App) -> Element<'_, Message> {
    let page = column![
        text(app.count),
        button("Add").on_press(Message::Add),
        text_input("Name", &app.name)
            .id("name")
            .on_input(Message::Name),
        space().height(400),
        text("Far down"),
    ];
    scrollable(page).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Add => {
            app.count += 1;
            return iced_runtime::widget::operation::focus("name");
        }
        Message::Name(name) => app.name = name,
        Message::Escape => app.escaped = true,
    }
    Task::none()
}

fn escape(event: &Event) -> Option<Message> {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event else {
        return None;
    };
    (*key == Key::Named(key::Named::Escape)).then_some(Message::Escape)
}

fn rig() -> Rig<App, Message> {
    Rig::new(App::default(), view, update, (200.0, 200.0)).unused(escape)
}

#[test]
fn a_click_runs_the_task_and_the_keys_follow() {
    let mut rig = rig();
    rig.write("lost");
    let add = rig.find("Add");
    rig.click(add);
    assert_eq!((rig.app.count, rig.app.name.as_str()), (1, ""));
    rig.write("a b");
    assert_eq!(rig.app.name, "a b");
    assert!(rig.texts().iter().any(|(text, _)| text == "1"));
}

#[test]
fn a_key_that_nobody_used_reaches_the_program() {
    let mut rig = rig();
    rig.named(key::Named::Escape);
    assert!(rig.app.escaped);
}

#[test]
fn what_is_scrolled_away_is_not_in_sight() {
    let mut rig = rig();
    let seen = |rig: &mut Rig<_, _>, wanted| rig.texts().iter().any(|(text, _)| text == wanted);
    assert!(seen(&mut rig, "Add") && !seen(&mut rig, "Far down"));
    rig.wheel(Point::new(50.0, 100.0), -20.0);
    assert!(!seen(&mut rig, "Add") && seen(&mut rig, "Far down"));
}

#[test]
fn a_picture_has_the_colours_of_the_theme() {
    let mut rig = rig();
    for theme in [Theme::Light, Theme::Dark] {
        let (size, dots) = rig.picture(&theme, 1.5);
        assert_eq!(size, Size::new(300, 300));
        let last = &dots[dots.len() - 4..];
        assert_eq!(last, theme.palette().background.into_rgba8());
    }
}

#[test]
fn an_operation_gives_its_result() {
    use iced_core::widget::operation::focusable::{count, find_focused, focus};
    let mut rig = rig();
    assert_eq!(rig.result(find_focused()), None);
    rig.operate(&mut focus::<()>("name".into()));
    assert_eq!(rig.result(find_focused()), Some("name".into()));
    // This one goes over the view twice.
    let found = rig.result(count());
    assert_eq!(found.map(|found| found.focused), Some(Some(0)));
}
