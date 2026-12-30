use std::path::{Path, PathBuf};

use iced::Task;
use rcubes::Element;
use rcubes::drop::{self, Files};

#[derive(Default)]
struct App {
    pictures: Vec<PathBuf>,
    error: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Came(Files),
    Choose,
}

fn only_pictures(file: &Path) -> Result<(), String> {
    let end = file.extension().unwrap_or_default();
    if ["png", "jpg"].iter().any(|one| end.eq_ignore_ascii_case(one)) {
        Ok(())
    } else {
        Err("Only pictures fit here".to_owned())
    }
}

fn view(app: &App) -> Element<'_, Message> {
    drop::area("Drag pictures here", "Let go to add them", Message::Came)
        .takes(only_pictures)
        .button("Choose files...", Message::Choose)
        .help("PNG and JPEG")
        .error(app.error.clone())
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        // All that were let go together.
        Message::Came(files) => {
            app.pictures.extend(files.taken);
            app.error = files.refused.first().map(|(file, reason)| {
                let name = file.file_name().unwrap_or_default();
                format!("{}: {reason}", name.to_string_lossy())
            });
        }
        // Here the program opens the window of the system for choosing files.
        Message::Choose => {}
    }
    Task::none()
}

/// A page that takes files anywhere, and shows it only while some are over the window.
fn letter(words: &str) -> Element<'_, Message> {
    let page = container(text(words)).width(Fill).height(Fill);
    drop::over(page, "Let go to attach them", Message::Came).into()
}

// Below: only for the pictures and the test.

use iced::Length::Fill;
use iced::widget::{container, text};
use iced::{Event, window};
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<App, Message> {
    Rig::new(App::default(), |app| framed(view(app)), update, (380.0, 200.0))
}

fn hover(file: &str) -> Event {
    Event::Window(window::Event::FileHovered(file.into()))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("files", open);
    shoot.take("files-over", || {
        let mut rig = open();
        rig.send(hover("garden.png"));
        rig
    });
    shoot.take("files-refused", || {
        let mut rig = open();
        rig.send(hover("letter.txt"));
        rig
    });
    shoot.take("files-page", || {
        let words = "Dear Ada,\n\nhere are the pictures of the garden.";
        let page = |words: &&'static str| framed(letter(words));
        let mut rig = Rig::new(words, page, |_, _| Task::none(), (380.0, 200.0));
        rig.send(hover("garden.png"));
        rig
    });
}

#[test]
fn pictures_come_together_and_the_letter_does_not() {
    let mut rig = open();
    let files = ["one.png", "letter.txt", "two.jpg"];
    rig.together(&files.map(|file| Event::Window(window::Event::FileDropped(file.into()))));
    rig.frame();
    assert_eq!(rig.app.pictures.len(), 2);
    rig.find("letter.txt: Only pictures fit here");
}
