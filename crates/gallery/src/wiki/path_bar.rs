use iced::Task;
use iced::widget::operation::focus;
use rcubes::Element;
use rcubes::input::field;
use rcubes::path::{PathBar, remote};

#[derive(Debug, Clone)]
enum Message {
    Go(String),
    Edit,
    Type(String),
    Enter,
    Cancel,
}

struct Folder {
    /// The open folder on the server.
    path: String,
    /// What is being typed.
    typed: Option<String>,
}

impl Folder {
    fn view(&self) -> Element<'_, Message> {
        let typing = self.typed.as_deref().map(|typed| {
            field("Path", typed)
                .id("path")
                .on_input(Message::Type)
                .on_submit(Message::Enter)
                .on_cancel(Message::Cancel)
        });
        PathBar::new("Folder", remote("sftp://box", &self.path), Message::Go)
            .on_edit("Type a path", Message::Edit)
            .typing(typing)
            .below(["1,204 items, 310 GB free", "1,204 items"])
            .id("folder")
            .into()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(path) => self.path = path,
            Message::Edit => {
                self.typed = Some(self.path.clone());
                return focus("path");
            }
            Message::Type(typed) => self.typed = Some(typed),
            Message::Enter => {
                self.path = self.typed.take().unwrap_or_default();
                return focus("folder");
            }
            Message::Cancel => {
                self.typed = None;
                return focus("folder");
            }
        }
        Task::none()
    }
}

use iced::widget::text_input;
use iced::{Font, Length};
use rcubes::look;

/// A field with its label before it, 8 away, and a font of its own.
fn labelled() -> look::Field {
    look::Field::new(text_input::default)
        .place(look::Place::Beside(Length::Shrink, 8.0))
        .padding([1, 4])
        .text(13)
        .font(Font::MONOSPACE)
        .label(13)
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(width: f32) -> Rig<Folder, Message> {
    let folder = Folder {
        path: "/data/anna/pictures/garden".into(),
        typed: None,
    };
    Rig::new(
        folder,
        |folder| framed(folder.view()),
        Folder::update,
        (width, 96.0),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("path-bar", || {
        let mut rig = open(480.0);
        rig.named(Named::Tab);
        rig
    });
    shoot.take("path-bar-narrow", || {
        let mut rig = open(280.0);
        rig.named(Named::Tab);
        rig.named(Named::Home);
        rig
    });
    shoot.take("path-bar-typing", || {
        let mut rig = open(480.0);
        rig.named(Named::Tab);
        rig.named(Named::End);
        rig.named(Named::Enter);
        rig
    });
}

#[test]
fn a_field_with_its_label_before_it() {
    fn view(folder: &Folder) -> Element<'_, Message> {
        let typing = field("Path", folder.typed.as_deref().unwrap_or_default());
        let typing = typing.on_input(Message::Type).look(labelled());
        let bar = PathBar::new("Folder", remote("", &folder.path), Message::Go);
        framed(bar.typing(Some(typing)))
    }
    let folder = Folder {
        path: "/".into(),
        typed: Some("/data".into()),
    };
    let mut rig = Rig::new(folder, view, Folder::update, (480.0, 96.0));
    assert!(rig.texts().iter().any(|(text, _)| text == "Path"));
    rig.named(Named::Tab);
    rig.write("/anna");
    assert_eq!(rig.app.typed.as_deref(), Some("/data/anna"));
}

#[test]
fn a_click_and_the_dots_lead_out() {
    let mut rig = open(480.0);
    let anna = rig.find("anna");
    rig.click(anna);
    assert_eq!(rig.app.path, "/data/anna");
    let mut rig = open(280.0);
    rig.named(Named::Tab);
    rig.named(Named::Home);
    rig.named(Named::Enter);
    assert_eq!(rig.app.path, "/data/anna");
}

#[test]
fn a_path_is_typed_and_the_keyboard_comes_back() {
    let mut rig = open(480.0);
    rig.named(Named::Tab);
    rig.named(Named::End);
    rig.named(Named::Enter);
    rig.write("/spring");
    rig.named(Named::Enter);
    assert_eq!(rig.app.path, "/data/anna/pictures/garden/spring");
    // The row has the focus again.
    rig.named(Named::ArrowLeft);
    rig.named(Named::Enter);
    assert_eq!(rig.app.path, "/data/anna/pictures/garden");
    rig.named(Named::End);
    rig.named(Named::Enter);
    rig.write("x");
    rig.named(Named::Escape);
    assert_eq!(rig.app.path, "/data/anna/pictures/garden");
}
