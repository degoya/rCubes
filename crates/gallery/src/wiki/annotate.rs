use iced::Task;
use iced::widget::{column, row};
use rcubes::Element;
use rcubes::annotate::{Event, Kind, Mark, Notes, Tool, annotate};
use rcubes::image::Handle;
use rcubes::input;
use rcubes::theme::Rgb;

struct App {
    /// The program has opened the file and made this of it.
    photo: Handle,
    notes: Notes,
}

#[derive(Debug, Clone)]
enum Message {
    Notes(Event),
    Take(Tool),
    Write(String),
    Undo,
}

impl App {
    fn new(photo: Handle, width: u32, height: u32) -> Self {
        // fixed-colour: it is seen on this photo in every look
        let red = Rgb([200, 30, 40]);
        // What the program has stored.
        let stored = [
            (Kind::Round, [(300.0, 66.0), (372.0, 138.0)], ""),
            (Kind::Arrow, [(222.0, 70.0), (294.0, 94.0)], ""),
            (Kind::Text, [(78.0, 40.0), (218.0, 78.0)], "Evening sun"),
            (Kind::Number, [(170.0, 236.0), (202.0, 268.0)], "1"),
        ];
        let marks = stored.map(|(kind, ends, words)| Mark {
            kind,
            points: ends.map(Into::into).to_vec(),
            color: red,
            width: 4.0,
            words: words.to_owned(),
        });
        Self {
            photo,
            notes: Notes::new(width, height).with(marks),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let notes = &self.notes;
        let tool = |words, tool| {
            input::button(words, Some(Message::Take(tool))).on(notes.tool() == tool)
        };
        let tools = row![
            tool("Choose", Tool::Choose),
            tool("Cut out", Tool::Crop),
            tool("Arrow", Tool::Draw(Kind::Arrow)),
            tool("Text", Tool::Draw(Kind::Text)),
            tool("Cover", Tool::Draw(Kind::Cover)),
            input::button("Undo", notes.can_undo().then_some(Message::Undo)),
        ];
        let words = notes.only().filter(|mark| mark.kind == Kind::Text);
        let words = words.map(|mark| input::field("Words", &mark.words).on_input(Message::Write));
        let photo = annotate("Hills", self.photo.clone(), notes, Message::Notes);
        column![tools.spacing(4), photo].push(words).spacing(8).into()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Notes(event) => self.notes.update(event),
            Message::Take(tool) => self.notes.take(tool),
            Message::Write(words) => self.notes.write(words),
            Message::Undo => self.notes.undo(),
        }
        Task::none()
    }
}

// Below: only for the pictures and the test.

use iced::mouse::Button;
use iced::{Point, Vector};
use rcubes_test::Rig;

use super::{Shoot, framed};
use crate::pages::seen::hills;

type Tested = Rig<App, Message>;

fn open() -> Tested {
    let app = App::new(hills(), 480, 300);
    // no-label: a function
    let mut rig = Rig::new(app, |app| framed(app.view()), App::update, (600.0, 420.0));
    rig.frame();
    rig
}

/// Where a note is in the window.
fn note(rig: &mut Tested, name: &str) -> Point {
    let nodes = rig.result(rcubes::access::tree()).unwrap_or_default();
    let mut nodes = nodes.into_iter();
    let found = nodes.find(|node| node.info.label.starts_with(name));
    found.expect("the note").bounds.center()
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("annotate", open);
    shoot.take("annotate-crop", || {
        let mut rig = open();
        rig.carry_out(vec![Message::Take(Tool::Crop)]);
        rig.frame();
        let sun = note(&mut rig, "Circle");
        rig.hold(sun - Vector::new(180.0, 60.0), Button::Left);
        rig.point(sun);
        rig.point(sun + Vector::new(90.0, 90.0));
        rig.let_go(Button::Left);
        rig.frame();
        rig
    });
}

#[test]
fn a_covered_place_is_drawn_and_undone() {
    let mut rig = open();
    let sun = note(&mut rig, "Circle");
    rig.carry_out(vec![Message::Take(Tool::Draw(Kind::Cover))]);
    rig.frame();
    rig.hold(sun, Button::Left);
    rig.point(sun + Vector::new(30.0, 30.0));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.notes.marks().count(), 5);
    rig.carry_out(vec![Message::Undo]);
    assert_eq!(rig.app.notes.marks().count(), 4);
}

#[test]
fn words_are_written_on_the_chosen_note() {
    let mut rig = open();
    let words = note(&mut rig, "Text: Evening sun");
    rig.click(words);
    rig.carry_out(vec![Message::Write("Moon".to_owned())]);
    rig.frame();
    note(&mut rig, "Text: Moon");
}
