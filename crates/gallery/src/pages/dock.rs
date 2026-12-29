//! Columns beside the main part of a window, and how high the rows of its list are.

use iced::widget::{column, container, row, text};
use iced::{Element, Fill};
use rcubes::dock::{Column, Dock};
use rcubes::input::{self, Numbers, Separators};
use rcubes::list::{self, Arrows, Chosen, Keys, List};
use rcubes::text::{note, shortened};
use rcubes::theme::{row_height, space};

use crate::app::{App, Texts};

const PLACES: Texts = ["Places", "Orte", "Emplacements", "Lugares"];
const PREVIEW: Texts = ["Preview", "Vorschau", "Aperçu", "Vista previa"];
const FILES: Texts = ["Files", "Dateien", "Fichiers", "Archivos"];
const BORDER: Texts = [
    "Border between places and files",
    "Grenze zwischen Orten und Dateien",
    "Limite entre les emplacements et les fichiers",
    "Límite entre los lugares y los archivos",
];
const ROOM: Texts = [
    "More height for each row",
    "Mehr Höhe je Zeile",
    "Hauteur en plus par ligne",
    "Más altura por fila",
];
const ONLY: Texts = [
    "A whole number from 0 to 12.",
    "Eine ganze Zahl von 0 bis 12.",
    "Un nombre entier de 0 à 12.",
    "Un número entero de 0 a 12.",
];
const OPEN: Texts = ["Open", "Öffnen", "Ouvrir", "Abrir"];
const NOTHING: Texts = [
    "Choose a file.",
    "Eine Datei wählen.",
    "Choisissez un fichier.",
    "Elija un archivo.",
];
const HELP: Texts = [
    "In a narrow window first the right column goes, then the left one. With more room they are back. Escape leads out of a column.",
    "In einem schmalen Fenster geht erst die rechte Spalte, dann die linke. Mit mehr Platz sind sie wieder da. Escape führt aus einer Spalte heraus.",
    "Dans une fenêtre étroite, la colonne de droite disparaît d’abord, puis celle de gauche. Elles reviennent dès qu’il y a de la place. Échap fait sortir d’une colonne.",
    "En una ventana estrecha desaparece primero la columna derecha y luego la izquierda. Con más espacio vuelven. Escape saca de una columna.",
];
const NAMES: [Texts; 4] = [
    ["Garden", "Garten", "Jardin", "Jardín"],
    ["Letters", "Briefe", "Lettres", "Cartas"],
    ["Music", "Musik", "Musique", "Música"],
    ["Pictures", "Bilder", "Images", "Imágenes"],
];
/// The files of each place.
const COUNT: usize = 40;
/// The size of the text in the list of files.
const TEXT: f32 = 14.0;

pub struct State {
    /// Which columns are wanted.
    places: bool,
    preview: bool,
    width: f32,
    place: Chosen<usize>,
    file: Chosen<usize>,
    /// What stands in the field, and the last number in it that counts.
    typed: String,
    more: f32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            places: true,
            preview: true,
            width: 140.0,
            place: Chosen::one(0),
            file: Chosen::one(1),
            typed: "4".into(),
            more: 4.0,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Places(bool),
    Preview(bool),
    Width(f32),
    Place(list::Event<usize>),
    File(list::Event<usize>),
    More(String),
    Nothing,
}

/// The languages write whole numbers in the same way.
fn numbers() -> Numbers<'static> {
    Numbers::new(Separators::ENGLISH).between(0.0..=12.0)
}

/// Only whole numbers from 0 to 12 count.
fn read(typed: &str) -> Option<f32> {
    let more = numbers().read(typed).ok()?;
    (more.fract() == 0.0).then_some(more as f32)
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Places(places) => self.places = places,
            Message::Preview(preview) => self.preview = preview,
            Message::Width(width) => self.width = width,
            Message::Place(event) => {
                let keys = Keys::new(NAMES.len(), |row| row);
                self.place.follow(&event, Arrows::Choose, &keys);
            }
            Message::File(event) => {
                let keys = Keys::new(COUNT, |row| row);
                self.file.follow(&event, Arrows::Choose, &keys);
            }
            Message::More(typed) => {
                self.more = read(&typed).unwrap_or(self.more);
                self.typed = typed;
            }
            Message::Nothing => {}
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.dock;
    let place = state.place.cursor().copied().unwrap_or(0);
    let name = move |file: usize| format!("{} {}", app.say(NAMES[place]), file + 1);

    let switches = row![
        input::switch(
            app.say(PLACES),
            state.places,
            Some(Message::Places(!state.places))
        ),
        input::switch(
            app.say(PREVIEW),
            state.preview,
            Some(Message::Preview(!state.preview))
        ),
    ];
    let wrong =
        (!state.typed.trim().is_empty() && read(&state.typed).is_none()).then(|| app.say(ONLY));
    let more = input::number(app.say(ROOM), &state.typed, numbers())
        .error(wrong)
        .on_input(Message::More)
        .width(240);

    let places = state.places.then(|| {
        let keys = Keys::new(NAMES.len(), |row| row);
        let place = |row: usize| app.say(NAMES[row]);
        let list = List::new(
            app.say(PLACES),
            keys,
            &state.place,
            move |row| place(row).to_owned(),
            move |row| shortened(place(row)).into(),
        );
        Column::new(
            app.say(PLACES),
            list.single().on_event(Message::Place),
            state.width,
        )
        .movable(app.say(BORDER), 100.0..=240.0, Message::Width)
        .usual(140.0)
    });
    let files = List::new(
        app.say(FILES),
        Keys::new(COUNT, |row| row),
        &state.file,
        name,
        move |row| shortened(name(row)).points(TEXT).into(),
    )
    .heights(row_height(TEXT) + state.more)
    .on_event(Message::File);
    let preview = state.preview.then(|| {
        let content = match state.file.cursor() {
            Some(file) => column![
                text(name(*file)),
                input::button(app.say(OPEN), Some(Message::Nothing)),
            ],
            None => column![text(app.say(NOTHING))],
        };
        let content = content.spacing(space::SMALL).padding(space::SMALL);
        Column::new(app.say(PREVIEW), content, 160.0)
    });
    let dock = Dock::new(files, 200.0).left(places).right(preview);

    column![
        switches.spacing(space::LARGE).wrap(),
        more,
        container(dock).height(260),
        note(app.say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(space::MEDIUM)
    .width(Fill)
    .into()
}
