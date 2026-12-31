use iced::widget::canvas::Text;
use iced::widget::{column, container, row};
use iced::{Font, Point, Task};
use rcubes::Element;
use rcubes::input::{self, Separators};
use rcubes::print::{
    Changed, Event, Form, Paper, Preview, Setup, Words, lines, preview, settings,
};

const LETTER: &str = "Dear neighbours,\n\n\
    The old pear tree at the pond has to be cut this autumn. Before that, everybody is invited \
    to pick what is left on it. Ladders are in the shed, and baskets are at the gate.\n\n\
    We meet on Saturday at nine. Whoever cannot come and would like some pears leaves a note.\n\n\
    The garden club";
const SIZE: f32 = 14.0;
const HIGH: f32 = 20.0;

struct App {
    seen: Preview,
    form: Form,
    /// The letter as it is broken for this paper.
    lines: Vec<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Seen(Event),
    Form(Changed),
    Print,
}

/// The lines of the letter, and how many pages they fill.
fn broken(setup: &Setup) -> (Vec<String>, usize) {
    let content = setup.content();
    let lines = lines::<iced::Renderer>(LETTER, content.width, SIZE, Font::DEFAULT);
    let pages = lines.len().div_ceil(room(content.height));
    (lines, pages)
}

/// How many lines a page has.
fn room(height: f32) -> usize {
    ((height / HIGH) as usize).max(1)
}

impl App {
    fn new() -> Self {
        let setup = Setup::new(Paper::A5);
        let (lines, pages) = broken(&setup);
        Self {
            form: Form::new(&setup, Separators::ENGLISH),
            seen: Preview::new(setup, pages),
            lines,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let words = Words {
            paper: "Paper",
            orientation: "Orientation",
            orientations: ["Portrait", "Landscape"],
            margins: ["Top (mm)", "Right (mm)", "Bottom (mm)", "Left (mm)"],
            pages: ["From page", "To page"],
            copies: "Copies",
            print: "Print",
            no_number: "This is no number.",
            beyond: "This is not possible here.",
        };
        let pages = preview("Letter", &self.seen, Message::Seen).paint(|sheet, frame| {
            let room = room(sheet.content.height);
            let lines = self.lines.iter().skip((sheet.page - 1) * room).take(room);
            let mut y = sheet.content.y;
            for line in lines {
                frame.fill_text(Text {
                    content: line.clone(),
                    position: Point::new(sheet.content.x, y),
                    size: SIZE.into(),
                    ..Text::default()
                });
                y += HIGH;
            }
        });
        let seen = &self.seen;
        let turn = |words, to: Option<usize>| {
            input::button(words, to.map(|page| Message::Seen(Event::go(page))))
        };
        let below = row![turn("Back", seen.back()), turn("Next", seen.next())];
        let form = settings(&self.form, seen.count(), words, Message::Form, Message::Print);
        row![
            column![pages, below.spacing(8)].spacing(8),
            container(form).width(240),
        ]
        .spacing(16)
        .into()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Seen(event) => self.seen.update(event),
            Message::Form(changed) => {
                self.form.update(changed);
                // Nothing while a number is wrong.
                if let Some(setup) = self.form.setup(self.seen.count()) {
                    let (lines, pages) = broken(&setup);
                    self.lines = lines;
                    self.seen.change(setup, pages);
                }
            }
            // The program writes its file for the printer here, as `form.setup(…)` says.
            Message::Print => {}
        }
        Task::none()
    }
}

// Below: only for the pictures and the test.

use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<App, Message> {
    // no-label: a function
    let mut rig = Rig::new(
        App::new(),
        |app| framed(app.view()),
        App::update,
        (640.0, 520.0),
    );
    rig.frame();
    rig.frame();
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("print", open);
}

#[test]
fn another_paper_breaks_the_letter_anew() {
    let mut rig = open();
    let before = rig.app.lines.len();
    let place = rig.find("Landscape");
    rig.click(place);
    rig.frame();
    assert!(rig.app.seen.setup().landscape);
    assert!(rig.app.lines.len() < before);
}

#[test]
fn every_page_has_its_lines() {
    let mut rig = open();
    let height = rig.app.seen.setup().content().height;
    let pages = rig.app.lines.len().div_ceil(room(height));
    assert_eq!(rig.app.seen.count(), pages);
    rig.named(Named::Tab);
    rig.named(Named::End);
    assert_eq!(rig.app.seen.page(), pages);
}
