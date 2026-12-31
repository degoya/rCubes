//! How a document looks on paper, with the settings beside it.

use std::io;
use std::path::{Path, PathBuf};

use iced::alignment::Horizontal;
use iced::widget::{column, container, row};
use iced::{Element, Fill, Point, Task};
use rcubes::icon::Icon;
use rcubes::input::{self, Numbers, Separators};
use rcubes::print::pdf::{self, Document, Error, Saved};
use rcubes::print::{
    Changed, Event, Form, Line, Page, Pages, Paper, Preview, Setup, Sheet, Style, Words, Zoom,
    preview, settings,
};
use rcubes::text::note;
use rcubes::theme::space;

use crate::app::{App, Texts};

const LABEL: Texts = [
    "Plants of the garden",
    "Pflanzen im Garten",
    "Plantes du jardin",
    "Plantas del jardín",
];
const BACK: Texts = [
    "Page before",
    "Vorige Seite",
    "Page précédente",
    "Página anterior",
];
const NEXT: Texts = [
    "Next page",
    "Nächste Seite",
    "Page suivante",
    "Página siguiente",
];
const PAGE: Texts = ["Page", "Seite", "Page", "Página"];
const OF: Texts = ["of", "von", "sur", "de"];
const LAID: Texts = ["Pages", "Seiten", "Pages", "Páginas"];
const ONE: Texts = ["One", "Eine", "Une", "Una"];
const TWO: Texts = ["Two", "Zwei", "Deux", "Dos"];
const ALL: Texts = ["All", "Alle", "Toutes", "Todas"];
const SMALLER: Texts = ["Smaller", "Kleiner", "Plus petit", "Más pequeño"];
const LARGER: Texts = ["Larger", "Größer", "Plus grand", "Más grande"];
const FIT: Texts = ["Fit", "Einpassen", "Ajuster", "Ajustar"];
const PRINTING: Texts = [
    "The PDF is being written.",
    "Die PDF wird geschrieben.",
    "Le PDF est en cours d’écriture.",
    "Se está escribiendo el PDF.",
];
const PRINTED: Texts = [
    "The PDF is with your viewer. You can print it there.",
    "Die PDF ist bei Ihrem Betrachter. Dort können Sie sie drucken.",
    "Le PDF est dans votre visionneuse. Vous pouvez l’y imprimer.",
    "El PDF está en su visor. Allí puede imprimirlo.",
];
const NOT_OPEN: Texts = [
    "No program opens the PDF. It is here:",
    "Kein Programm öffnet die PDF. Sie liegt hier:",
    "Aucun programme n’ouvre le PDF. Il se trouve ici :",
    "Ningún programa abre el PDF. Está aquí:",
];
const NOT_WRITTEN: Texts = [
    "The PDF could not be written.",
    "Die PDF ließ sich nicht schreiben.",
    "Le PDF n’a pas pu être écrit.",
    "No se pudo escribir el PDF.",
];
const HELP: Texts = [
    "Page Up and Page Down turn the pages, the arrows move a large one. 1 shows a page as a whole, 2 as wide as there is room, + and - change the zoom.",
    "Bild auf und Bild ab blättern, die Pfeile verschieben eine große Seite. 1 zeigt die ganze Seite, 2 die ganze Breite, + und - ändern den Zoom.",
    "Page préc. et Page suiv. tournent les pages, les flèches déplacent une grande page. 1 montre la page entière, 2 toute la largeur, + et - changent le zoom.",
    "Re Pág y Av Pág pasan las páginas, las flechas mueven una página grande. 1 muestra la página entera, 2 todo el ancho, + y - cambian el zoom.",
];

/// The same in every language.
const PLANTS: [&str; 12] = [
    "Rosa canina",
    "Salvia officinalis",
    "Lavandula angustifolia",
    "Iris pseudacorus",
    "Digitalis purpurea",
    "Sambucus nigra",
    "Thymus vulgaris",
    "Nymphaea alba",
    "Malus domestica",
    "Allium schoenoprasum",
    "Viola odorata",
    "Primula veris",
];
const ROWS: usize = 150;
/// How high a row is and the title, in points of the paper.
const ROW: f32 = 18.0;
const TITLE: f32 = 40.0;

/// How many rows have room on a page.
fn room(height: f32) -> usize {
    let rows = ((height - TITLE) / ROW).floor();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "at least one, and few"
    )]
    let rows = rows.max(1.0) as usize;
    rows
}

/// What is on a page, for the preview and for the PDF.
fn plants(title: &str, sheet: &Sheet, page: &mut Page) {
    let left = sheet.content.x;
    let right = left + sheet.content.width;
    let bottom = sheet.content.y + sheet.content.height;
    page.text(title, sheet.content.position(), Style::new(20.0));
    // fixed-colour: it lies on white paper
    let gray = iced::Color::from_rgb8(120, 120, 120);
    let small = Style::new(11.0);
    let rows = room(sheet.content.height);
    let first = (sheet.page - 1) * rows;
    let mut y = sheet.content.y + TITLE;
    for number in first..(first + rows).min(ROWS) {
        let plant = PLANTS[number % PLANTS.len()];
        let pieces = (number * 7 % 23 + 1).to_string();
        page.text(&(number + 1).to_string(), Point::new(left, y), small);
        page.text(plant, Point::new(left + 40.0, y), small);
        page.text(
            &pieces,
            Point::new(right, y),
            small.align(Horizontal::Right),
        );
        let below = y + ROW - 3.0;
        let ends = [left, right].map(|x| Point::new(x, below));
        page.line(ends[0], ends[1], Line::new(0.5, gray));
        y += ROW;
    }
    let number = format!("{} / {}", sheet.page, sheet.count);
    let middle = Point::new(sheet.size.width / 2.0, (bottom + sheet.size.height) / 2.0);
    page.text(&number, middle, Style::new(9.0).align(Horizontal::Center));
}

/// No test opens a viewer or leaves a file.
fn open(path: &Path) -> io::Result<()> {
    if cfg!(test) {
        std::fs::remove_file(path)
    } else {
        pdf::open(path)
    }
}

/// How far the printing is.
enum Printing {
    Writes,
    Done(Result<Saved, Error>),
}

pub struct State {
    seen: Preview,
    form: Form,
    /// The page to go to, also half typed.
    page: String,
    printing: Option<Printing>,
    /// The files that go when the gallery ends.
    files: Vec<PathBuf>,
}

impl Drop for State {
    fn drop(&mut self) {
        for file in &self.files {
            let _ = std::fs::remove_file(file);
        }
    }
}

impl Default for State {
    fn default() -> Self {
        let setup = Setup::new(Paper::A4);
        Self {
            form: Form::new(&setup, Separators::GERMAN),
            seen: Preview::new(setup.clone(), ROWS.div_ceil(room(setup.content().height))),
            page: "1".to_owned(),
            printing: None,
            files: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Seen(Event),
    Go(usize),
    Page(String),
    Lay(Pages),
    Zoom(Zoom),
    Form(Changed),
    /// With the title in the language of the program.
    Print(&'static str),
    Printed(Result<Saved, Error>),
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Seen(event) => self.seen.update(event),
            Message::Go(page) => self.seen.go(page),
            Message::Page(text) => {
                if let Ok(page) = text.trim().parse() {
                    self.seen.go(page);
                }
                self.page = text;
                return Task::none();
            }
            Message::Lay(pages) => self.seen.lay(pages),
            Message::Zoom(zoom) => self.seen.set_zoom(zoom),
            Message::Form(changed) => {
                self.form.update(changed);
                if let Some(setup) = self.form.setup(self.seen.count()) {
                    let count = ROWS.div_ceil(room(setup.content().height));
                    self.seen.change(setup, count);
                }
            }
            Message::Print(title) => {
                let Some(setup) = self.form.setup(self.seen.count()) else {
                    return Task::none();
                };
                self.printing = Some(Printing::Writes);
                let count = self.seen.count();
                return Document::new(title, &setup, count, move |sheet, page| {
                    plants(title, sheet, page);
                })
                .print(open)
                .map(Message::Printed);
            }
            Message::Printed(result) => {
                if let Ok(Saved { path, .. }) | Err(Error::Open { path, .. }) = &result {
                    self.files.push(path.clone());
                }
                self.printing = Some(Printing::Done(result));
            }
        }
        self.page = self.seen.page().to_string();
        Task::none()
    }
}

fn words(app: &App) -> Words<'static> {
    let say = |texts| app.say(texts);
    Words {
        paper: say(["Paper", "Papier", "Papier", "Papel"]),
        orientation: say(["Orientation", "Ausrichtung", "Orientation", "Orientación"]),
        orientations: [
            say(["Portrait", "Hoch", "Portrait", "Vertical"]),
            say(["Landscape", "Quer", "Paysage", "Horizontal"]),
        ],
        margins: [
            say(["Top (mm)", "Oben (mm)", "Haut (mm)", "Arriba (mm)"]),
            say(["Right (mm)", "Rechts (mm)", "Droite (mm)", "Derecha (mm)"]),
            say(["Bottom (mm)", "Unten (mm)", "Bas (mm)", "Abajo (mm)"]),
            say(["Left (mm)", "Links (mm)", "Gauche (mm)", "Izquierda (mm)"]),
        ],
        pages: [
            say(["From page", "Von Seite", "De la page", "De la página"]),
            say(["To page", "Bis Seite", "À la page", "A la página"]),
        ],
        copies: say(["Copies", "Exemplare", "Copies", "Copias"]),
        print: say(["Print", "Drucken", "Imprimer", "Imprimir"]),
        no_number: say([
            "This is no number.",
            "Das ist keine Zahl.",
            "Ce n’est pas un nombre.",
            "Esto no es un número.",
        ]),
        beyond: say([
            "This is not possible here.",
            "Das geht hier nicht.",
            "Ce n’est pas possible ici.",
            "Esto no es posible aquí.",
        ]),
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.print;
    let seen = &state.seen;
    let count = seen.count();
    let title = app.say(LABEL);
    let [page_word, of] = [PAGE, OF].map(|words| app.say(words));
    let pages = preview(title, seen, Message::Seen)
        .names(move |page, count| format!("{page_word} {page} {of} {count}"))
        .shows_margins(true)
        .draw(move |sheet, page| plants(title, sheet, page))
        .height(420);
    #[expect(clippy::cast_precision_loss, reason = "there are only a few pages")]
    let numbers = Numbers::new(Separators::GERMAN).between(1.0..=count as f64);
    let ways = row![
        input::icon_button(Icon::Back, app.say(BACK), seen.back().map(Message::Go)),
        input::icon_button(Icon::Forward, app.say(NEXT), seen.next().map(Message::Go)),
        input::number(page_word, state.page.as_str(), numbers)
            .on_input(Message::Page)
            .width(90),
        input::segments(
            app.say(LAID),
            [
                (Pages::One, app.say(ONE)),
                (Pages::Two, app.say(TWO)),
                (Pages::All, app.say(ALL)),
            ],
            Some(seen.pages()),
        )
        .on_choose(Message::Lay),
    ]
    .spacing(space::SMALL)
    .align_y(iced::Bottom)
    .wrap();
    let percent = seen.percent().unwrap_or(100.0);
    let at = |by: f32| Some(Message::Zoom(Zoom::At(percent / 100.0 * by)));
    let zoom = input::zoom(
        format!("{percent:.0} %"),
        [app.say(SMALLER), app.say(LARGER)],
        [
            at(0.8).filter(|_| percent > 10.0),
            at(1.25).filter(|_| percent < 500.0),
        ],
    )
    .fit(
        app.say(FIT),
        seen.zoom() == Zoom::Whole,
        Some(Message::Zoom(Zoom::Whole)),
    );
    let form = settings(
        &state.form,
        count,
        words(app),
        Message::Form,
        Message::Print(title),
    );
    let body = iced::Settings::default().default_text_size;
    let printed = state.printing.as_ref().map(|printing| {
        let words = match printing {
            Printing::Writes => app.say(PRINTING).to_owned(),
            Printing::Done(Ok(_)) => app.say(PRINTED).to_owned(),
            Printing::Done(Err(Error::Open { path, .. })) => {
                format!("{} {}", app.say(NOT_OPEN), path.display())
            }
            Printing::Done(Err(_)) => app.say(NOT_WRITTEN).to_owned(),
        };
        note(words, body)
    });
    column![
        ways,
        row![
            container(column![pages, zoom].spacing(space::SMALL)).max_width(340),
            container(form).width(230),
        ]
        .spacing(space::MEDIUM)
        .wrap(),
    ]
    .push(printed)
    .push(note(app.say(HELP), body))
    .spacing(space::MEDIUM)
    .width(Fill)
    .into()
}
