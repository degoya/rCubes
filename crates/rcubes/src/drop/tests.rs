use std::path::{Path, PathBuf};

use iced_core::Length::Fill;
use iced_core::keyboard::key::Named;
use iced_core::{Event, Size, window};
use iced_runtime::Task;
use iced_widget::{Container, column, container, stack, text};
use rcubes_test::{Element, Rig};

use super::{Files, area, over};
use crate::access::{self, Role};
use crate::focus::Window;
use crate::theme::Colors;

#[derive(Default)]
struct App {
    page: bool,
    locked: bool,
    came: Vec<Files>,
    asked: usize,
    error: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Came(Files),
    Choose,
}

fn only_pictures(file: &Path) -> Result<(), String> {
    let is_one = file.extension().is_some_and(|end| end == "png");
    is_one
        .then_some(())
        .ok_or_else(|| "Only pictures fit here".to_owned())
}

/// It fills the window, as a page does.
fn page<'a>(words: &'a str) -> Container<'a, Message> {
    container(text(words)).width(Fill).height(Fill)
}

fn view(app: &App) -> Element<'_, Message> {
    if app.page {
        let page = over(page("A letter"), "Let go to attach them", Message::Came);
        return Window::new(page.enabled(!app.locked)).into();
    }
    let place = area("Drag pictures here", "Let go to add them", Message::Came)
        .takes(only_pictures)
        .button("Choose files…", Message::Choose)
        .help("PNG, up to 10 MB")
        .error(app.error.clone())
        .enabled(!app.locked);
    Window::new(column![place].padding(16)).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Came(files) => app.came.push(files),
        Message::Choose => app.asked += 1,
    }
    Task::none()
}

fn rig(app: App) -> Rig<App, Message> {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new(app, view, update, (400.0, 260.0))
}

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

/// Several events before the next picture, as the system sends them.
fn drag(rig: &mut Rig<App, Message>, make: fn(PathBuf) -> window::Event, names: &[&str]) {
    let all = paths(names)
        .into_iter()
        .map(|file| Event::Window(make(file)));
    rig.together(&all.collect::<Vec<_>>());
}

fn says(rig: &mut Rig<App, Message>, words: &str) -> bool {
    rig.texts().iter().any(|(text, _)| text == words)
}

#[test]
fn several_files_come_together_and_what_does_not_fit_has_a_reason() {
    let mut rig = rig(App::default());
    let names = ["one.png", "letter.txt", "two.png"];
    drag(&mut rig, window::Event::FileHovered, &names);
    assert!(says(&mut rig, "Let go to add them"));
    drag(&mut rig, window::Event::FileDropped, &names);
    rig.frame();
    assert!(!says(&mut rig, "Let go to add them"));
    assert_eq!(
        rig.app.came,
        [Files {
            taken: paths(&["one.png", "two.png"]),
            refused: vec![("letter.txt".into(), "Only pictures fit here".to_owned())],
        }]
    );
}

#[test]
fn when_none_fits_the_reason_shows_at_once() {
    let mut rig = rig(App::default());
    drag(&mut rig, window::Event::FileHovered, &["a.txt", "b.txt"]);
    assert!(says(&mut rig, "Only pictures fit here"));
    let nodes = rig.result(access::tree()).expect("the controls");
    let status = nodes.iter().find(|node| node.info.role == Role::Status);
    assert_eq!(
        status.expect("it says so").info.label,
        "Only pictures fit here"
    );
    rig.send(Event::Window(window::Event::FilesHoveredLeft));
    assert!(!says(&mut rig, "Only pictures fit here"));
    assert!(says(&mut rig, "Drag pictures here"));
    assert!(rig.app.came.is_empty());
}

#[test]
fn the_button_does_the_same_without_a_mouse() {
    let mut rig = rig(App::default());
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(rig.app.asked, 1);
}

#[test]
fn a_disabled_one_takes_nothing() {
    for page in [false, true] {
        let mut rig = rig(App {
            page,
            locked: true,
            ..App::default()
        });
        let before = rig.texts();
        drag(&mut rig, window::Event::FileHovered, &["one.png"]);
        assert_eq!(rig.texts(), before);
        drag(&mut rig, window::Event::FileDropped, &["one.png"]);
        rig.frame();
        assert!(rig.app.came.is_empty());
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        assert_eq!(rig.app.asked, 0);
    }
}

#[test]
fn a_page_takes_files_anywhere() {
    let mut rig = rig(App {
        page: true,
        ..App::default()
    });
    assert!(!says(&mut rig, "Let go to attach them"));
    drag(&mut rig, window::Event::FileHovered, &["any.txt"]);
    assert!(says(&mut rig, "Let go to attach them"));
    drag(&mut rig, window::Event::FileDropped, &["any.txt"]);
    rig.frame();
    assert_eq!(rig.app.came[0].taken, paths(&["any.txt"]));
    assert_eq!(rig.app.came.len(), 1);
}

/// What lies above, such as a dialog, gets them, and nothing comes twice.
#[test]
fn only_one_of_several_gets_them() {
    fn two(_: &App) -> Element<'_, Message> {
        let below = over(page("Below"), "Not here", |_| Message::Choose);
        let above = over(page("Above"), "Here", Message::Came);
        Window::new(stack![below, above]).into()
    }
    let mut rig = Rig::new(App::default(), two, update, (300.0, 200.0));
    drag(&mut rig, window::Event::FileHovered, &["one.png"]);
    assert!(says(&mut rig, "Here") && !says(&mut rig, "Not here"));
    drag(&mut rig, window::Event::FileDropped, &["one.png"]);
    rig.frame();
    assert_eq!((rig.app.came.len(), rig.app.asked), (1, 0));
}

#[test]
fn it_can_be_read_in_every_window_and_look() {
    let mut rig = rig(App {
        error: Some("letter.txt: Only pictures fit here".to_owned()),
        ..App::default()
    });
    for hovered in [&[][..], &["a.png"], &["a.txt"]] {
        drag(&mut rig, window::Event::FileHovered, hovered);
        for colors in Colors::ALL {
            let theme = colors.theme("Drop");
            let faults = rig.misfits_in(&theme, &[(640.0, 480.0), (480.0, 520.0)]);
            assert!(faults.is_empty(), "{hovered:?}: {faults:#?}");
        }
        rig.resize(Size::new(400.0, 260.0));
        rig.send(Event::Window(window::Event::FilesHoveredLeft));
    }
}
