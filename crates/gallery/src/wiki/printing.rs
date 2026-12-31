use std::io;
use std::path::{Path, PathBuf};

use iced::alignment::Horizontal;
use iced::widget::{column, container, row};
use iced::{Color, Point, Rectangle, Size, Task};
use rcubes::Element;
use rcubes::input;
use rcubes::print::pdf::{self, Document, Error, Saved};
use rcubes::print::{Event, Line, Page, Paper, Preview, Setup, Sheet, Style, mm, preview};

const ITEMS: [(&str, &str); 3] = [
    ("Pears, two baskets", "12,50 €"),
    ("Jam of quinces", "4,80 €"),
    ("Ladder, one day", "3,00 €"),
];
// fixed-colour: it is for paper
const GREEN: Color = Color::from_rgb8(0x2e, 0x6b, 0x3a);

/// What is on a page, for the preview and for the PDF.
fn bill(sheet: &Sheet, page: &mut Page) {
    let Rectangle { x, y, width, .. } = sheet.content;
    let (text, right) = (Style::new(11.0), x + width);

    let head = Rectangle::new(Point::new(x, y), Size::new(width, mm(14.0)));
    page.area(head, mm(2.0), GREEN);
    // fixed-colour: it lies on the green area
    let title = Style::new(18.0).color(Color::WHITE);
    page.text(
        "The garden club",
        Point::new(x + mm(4.0), y + mm(3.0)),
        title,
    );

    let mut y = y + mm(22.0);
    let words = "Dear neighbour, thank you for your help this autumn. This is what you took home:";
    y += page.paragraph(words, Point::new(x, y), width, text) + mm(6.0);

    for (item, price) in ITEMS {
        page.text(item, Point::new(x, y), text);
        page.text(price, Point::new(right, y), text.align(Horizontal::Right));
        y += mm(7.0);
        // fixed-colour: it lies on white paper
        let line = Line::new(0.5, Color::from_rgb8(120, 120, 120));
        page.line(
            Point::new(x, y - mm(1.0)),
            Point::new(right, y - mm(1.0)),
            line,
        );
    }

    let number = format!("{} / {}", sheet.page, sheet.count);
    let below = Point::new(sheet.size.width / 2.0, sheet.size.height - mm(12.0));
    page.text(&number, below, Style::new(9.0).align(Horizontal::Center));
}

struct App {
    seen: Preview,
    says: String,
    /// The files that are to go when the program ends.
    files: Vec<PathBuf>,
    /// A test puts something else here, so no viewer opens.
    open: fn(&Path) -> io::Result<()>,
}

#[derive(Debug, Clone)]
enum Message {
    Seen(Event),
    Print,
    Printed(Result<Saved, Error>),
}

impl App {
    fn new() -> Self {
        Self {
            seen: Preview::new(Setup::new(Paper::A5), 1),
            says: String::new(),
            files: Vec::new(),
            open: pdf::open,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let below = row![
            input::button("Print", Some(Message::Print)),
            iced::widget::text(&self.says),
        ];
        column![
            container(preview("Bill", &self.seen, Message::Seen).draw(bill)).height(420),
            below.spacing(12).align_y(iced::Center),
        ]
        .spacing(12)
        .into()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Seen(event) => self.seen.update(event),
            Message::Print => {
                self.says = "The PDF is being written.".to_owned();
                return Document::new("Bill", self.seen.setup(), self.seen.count(), bill)
                    .language("en")
                    .print(self.open)
                    .map(Message::Printed);
            }
            Message::Printed(Ok(saved)) => {
                self.says = "Print it in your viewer.".to_owned();
                self.files.push(saved.path);
            }
            Message::Printed(Err(Error::Open { path, .. })) => {
                self.says = format!("No program opens it: {}", path.display());
                self.files.push(path);
            }
            Message::Printed(Err(_)) => {
                self.says = "The PDF could not be written.".to_owned();
            }
        }
        Task::none()
    }
}

impl Drop for App {
    fn drop(&mut self) {
        for file in &self.files {
            let _ = std::fs::remove_file(file);
        }
    }
}

// Below: only for the pictures and the test.

use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<App, Message> {
    // no-label: a function
    let mut app = App::new();
    app.open = |_| Ok(());
    let mut rig = Rig::new(app, |app| framed(app.view()), App::update, (460.0, 510.0));
    rig.frame();
    rig.frame();
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("printing", open);
}

#[test]
fn a_file_without_a_viewer_is_named_and_goes_with_the_program() {
    let document = Document::new("Bill", &Setup::new(Paper::A5), 1, bill);
    let saved = document.save_temporarily().expect("a file");
    let path = saved.path.clone();
    assert!(saved.missing.is_empty(), "{:?}", saved.missing);
    let mut rig = open();
    let error = Error::Open {
        path: saved.path,
        error: io::Error::from(io::ErrorKind::NotFound).into(),
    };
    rig.carry_out(vec![Message::Printed(Err(error))]);
    let words = format!("No program opens it: {}", path.display());
    assert!(super::shows(&mut rig, &words));
    assert!(path.exists());
    drop(rig);
    assert!(!path.exists());
}
