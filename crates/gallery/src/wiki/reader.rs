use iced::widget::column;
use iced::{Task, window};
use rcubes::{Element, focus, input, reader};

#[derive(Default)]
struct App {
    name: String,
}

#[derive(Debug, Clone)]
enum Message {
    Name(String),
    Another,
}

fn main() -> iced::Result {
    iced::application(boot, update, view)
        .title("Letters")
        .window(reader::settings(window::Settings::default()))
        .run()
}

fn boot() -> (App, Task<Message>) {
    (App::default(), reader::start())
}

fn view(app: &App) -> Element<'_, Message> {
    let page = input::field("Name", &app.name).on_input(Message::Name);
    reader::Window::new(focus::Window::new(page), "Letters").into()
}

/// The same for a program with several windows.
fn several() -> iced::Result {
    iced::daemon(first, update, view_of)
        .title("Letters")
        .run()
}

fn first() -> (App, Task<Message>) {
    let (_, opened) = reader::open(window::Settings::default());
    let tasks = [reader::listen(), opened.discard()];
    (App::default(), Task::batch(tasks))
}

fn view_of(app: &App, id: window::Id) -> Element<'_, Message> {
    let page = column![
        input::field("Name", &app.name).on_input(Message::Name),
        input::button("Another window", Some(Message::Another)),
    ];
    reader::Window::new(focus::Window::new(page), "Letters")
        .id(id)
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Name(name) => app.name = name,
        Message::Another => {
            let (_, opened) = reader::open(window::Settings::default());
            return opened.discard();
        }
    }
    Task::none()
}

// Below: only for the test. This page has no picture.

use iced::keyboard::key::Named;
use rcubes::access::{Role, tree};
use rcubes_test::Rig;

pub fn pictures(_: &mut super::Shoot) {}

#[test]
fn the_window_works_as_without_a_reader() {
    fn shown(app: &App) -> Element<'_, Message> {
        view_of(app, window::Id::unique())
    }

    // They open real windows, so they are only built here.
    let _ = [main, several];
    let _ = (boot, first);
    let mut rig = Rig::new(App::default(), shown, update, (400.0, 200.0));
    rig.named(Named::Tab);
    rig.write("Mia");
    assert_eq!(rig.app.name, "Mia");
    let controls = rig.result(tree()).expect("the controls");
    let roles: Vec<_> = controls.iter().map(|node| node.info.role).collect();
    assert_eq!(roles, [Role::Field, Role::Button]);
}
