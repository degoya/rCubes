//! Where one is, in two panels beside each other, and the same block with the look of a program.

use iced::widget::operation::focus;
use iced::widget::{column, container, row};
use iced::{Color, Element, Fill, Task, Theme};
use rcubes::input::field;
use rcubes::look::{self, PathStyle, StepStatus, StepStyle};
use rcubes::notice::badge;
use rcubes::path::{PathBar, Step, remote};
use rcubes::text::note;
use rcubes::theme::{Colors, Role, space as room};

use crate::app::{App, Texts};

const FOLDER: Texts = ["Folder", "Ordner", "Dossier", "Carpeta"];
const EDIT: Texts = [
    "Type a path",
    "Pfad eingeben",
    "Saisir un chemin",
    "Escribir una ruta",
];
const CHAPTER: Texts = ["Chapter", "Kapitel", "Chapitre", "Capítulo"];
const MARKED: Texts = ["Marked", "Markiert", "Marqués", "Marcados"];
const ITEMS: Texts = ["24 items", "24 Einträge", "24 éléments", "24 elementos"];
const FREE: Texts = [
    "24 items, 310 GB free",
    "24 Einträge, 310 GB frei",
    "24 éléments, 310 Go libres",
    "24 elementos, 310 GB libres",
];
const HELP: Texts = [
    "A click on a name goes there, a click behind the last one lets you type. Without room, … stands for the hidden ones and leads to the nearest of them. Keys: arrows, Enter.",
    "Ein Klick auf einen Namen geht dorthin, ein Klick dahinter lässt tippen. Fehlt der Platz, steht … für die verborgenen und führt zum nächsten davon. Tasten: Pfeile, Eingabe.",
    "Un clic sur un nom y mène, un clic derrière le dernier permet de taper. Faute de place, … remplace les noms cachés et mène au plus proche. Touches : flèches, Entrée.",
    "Un clic en un nombre lleva allí, un clic detrás del último permite escribir. Si falta sitio, … sustituye a los ocultos y lleva al más cercano. Teclas: flechas, Intro.",
];
const CHAPTERS: [Texts; 3] = [
    ["Handbook", "Handbuch", "Manuel", "Manual"],
    ["The garden", "Der Garten", "Le jardin", "El jardín"],
    [
        "Trees and hedges",
        "Bäume und Hecken",
        "Arbres et haies",
        "Árboles y setos",
    ],
];

/// The two panels, and the names under which the focus finds them and their fields.
const PANELS: [(&str, &str); 2] = [("left", "left-typed"), ("right", "right-typed")];

pub struct State {
    paths: [String; 2],
    typed: Option<(usize, String)>,
    active: usize,
    chapter: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            paths: ["/data/anna/pictures/garden/spring", "/media"].map(String::from),
            typed: None,
            active: 0,
            chapter: CHAPTERS.len() - 1,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Go(usize, String),
    Edit(usize),
    Type(usize, String),
    Enter,
    Cancel,
    Chapter(usize),
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(panel, path) => {
                self.active = panel;
                self.paths[panel] = path;
            }
            Message::Edit(panel) => {
                self.active = panel;
                self.typed = Some((panel, self.paths[panel].clone()));
                return focus(PANELS[panel].1);
            }
            Message::Type(panel, typed) => self.typed = Some((panel, typed)),
            Message::Enter | Message::Cancel => {
                let Some((panel, typed)) = self.typed.take() else {
                    return Task::none();
                };
                if matches!(message, Message::Enter) {
                    // Whoever looks on a disk says here that there is no such folder.
                    let open = remote("", &typed).pop();
                    self.paths[panel] = open.map_or(typed, |step| step.key);
                }
                return focus(PANELS[panel].0);
            }
            Message::Chapter(chapter) => self.chapter = chapter,
        }
        Task::none()
    }
}

fn panel(app: &App, at: usize) -> PathBar<'_, String, Message> {
    let state = &app.pages.path;
    let typed = state.typed.as_ref().filter(|(panel, _)| *panel == at);
    let typed = typed.map(|(_, typed)| {
        field(app.say(FOLDER), typed)
            .id(PANELS[at].1)
            .on_input(move |typed| Message::Type(at, typed))
            .on_submit(Message::Enter)
            .on_cancel(Message::Cancel)
    });
    let steps = remote("", &state.paths[at]);
    PathBar::new(app.say(FOLDER), steps, move |path| Message::Go(at, path))
        .on_edit(app.say(EDIT), Message::Edit(at))
        .typing(typed)
        .below([app.say(FREE), app.say(ITEMS)])
        .active(state.active == at)
        .id(PANELS[at].0)
}

/// A program that shows bare names close to each other.
fn bare() -> look::PathBar {
    let color = |theme: &Theme, role| Color::from(Colors::of(theme).get(role));
    let step = move |theme: &Theme, status: StepStatus| StepStyle {
        text: if status.hovered {
            color(theme, Role::Text)
        } else {
            Colors::of(theme).accent_text().into()
        },
        ..StepStyle::default()
    };
    look::PathBar::new(PathStyle::of, step)
        .text(20)
        .sign("/", 0.0)
        .least(24.0, 0.0)
}

pub fn view(app: &App) -> Element<'_, Message> {
    let chapters = CHAPTERS.iter().enumerate();
    let chapters = chapters.take(app.pages.path.chapter + 1);
    let chapters = chapters.map(|(at, name)| Step::new(app.say(*name), at));
    let book = PathBar::new(app.say(CHAPTER), chapters.collect(), Message::Chapter).look(bare());
    let marked = badge(3, 99, app.say(MARKED));
    column![
        row![
            container(panel(app, 0)).width(Fill),
            container(panel(app, 1).side(marked)).width(Fill),
        ]
        .spacing(room::SMALL),
        book,
        note(app.say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(room::LARGE)
    .width(Fill)
    .into()
}
