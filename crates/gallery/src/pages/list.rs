//! Many things: a table and a list over the same hundred thousand files.

use iced::widget::{column, container, text};
use iced::{Element, Fill};
use rcubes::icon::Icon;
use rcubes::list::{self, Arrows, Chosen, Keys, List, Side, Swipe};
use rcubes::table::{self, Column, Table, Width};
use rcubes::text::{heading, shortened};
use rcubes::theme::space;

use crate::app::{App, Texts};

const COUNT: usize = 100_000;

const FILES: Texts = ["Files", "Dateien", "Fichiers", "Archivos"];
const NAME: Texts = ["Name", "Name", "Nom", "Nombre"];
const KIND: Texts = ["Kind", "Art", "Type", "Tipo"];
const SIZE: Texts = ["Size", "Größe", "Taille", "Tamaño"];
const CHOSEN: Texts = ["Chosen", "Ausgewählt", "Sélection", "Selección"];
const NOTHING: Texts = [
    "Choose something above.",
    "Oben etwas auswählen.",
    "Choisissez quelque chose ci-dessus.",
    "Elija algo arriba.",
];
const TAKE_OUT: Texts = ["Take out", "Herausnehmen", "Retirer", "Quitar"];
const HINT: Texts = [
    "A finger to the left or Enter takes one out.",
    "Ein Finger nach links oder die Eingabetaste nimmt eine heraus.",
    "Un doigt vers la gauche ou Entrée en retire un.",
    "Un dedo hacia la izquierda o Intro quita uno.",
];
const WATER: Texts = [
    "Water in cubic metres, month by month",
    "Wasser in Kubikmetern, Monat für Monat",
    "Eau en mètres cubes, mois par mois",
    "Agua en metros cúbicos, mes a mes",
];
const HOUSE: Texts = ["House", "Haus", "Maison", "Casa"];
const HOUSES: usize = 40;
const MONTHS: usize = 24;
const KINDS: [(Texts, &str, Texts); 3] = [
    (
        ["Picture", "Bild", "Image", "Imagen"],
        "png",
        ["Holiday", "Urlaub", "Vacances", "Vacaciones"],
    ),
    (
        ["Text", "Text", "Texte", "Texto"],
        "txt",
        ["Minutes", "Protokoll", "Compte rendu", "Acta"],
    ),
    (
        ["Music", "Musik", "Musique", "Música"],
        "ogg",
        ["Recording", "Aufnahme", "Enregistrement", "Grabación"],
    ),
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Of {
    Name,
    Kind,
    Size,
}

pub struct State {
    /// The files in the order that the table shows, by their numbers.
    files: Vec<usize>,
    chosen: Chosen<usize>,
    below: Chosen<usize>,
    sorted: (Of, bool),
    columns: Vec<(Of, Option<f32>)>,
    houses: Chosen<usize>,
    /// How wide each column with a month is, behind that of the houses.
    widths: Vec<f32>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            files: (0..COUNT).collect(),
            chosen: Chosen::one(1),
            below: Chosen::default(),
            sorted: (Of::Name, true),
            columns: vec![(Of::Name, None), (Of::Kind, None), (Of::Size, None)],
            houses: Chosen::default(),
            widths: std::iter::once(120.0).chain([72.0; MONTHS]).collect(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    File(list::Event<usize>),
    Below(list::Event<usize>),
    Column(table::Event<Of>),
    House(list::Event<usize>),
    Month(table::Event<usize>),
}

/// Invented, and for each file the same every time.
fn kilobytes(file: usize) -> usize {
    file * 7_919 % 9_973 + 1
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::File(event) => {
                let keys = Keys::from(&self.files[..]);
                self.chosen.follow(&event, Arrows::Choose, &keys);
            }
            Message::Below(event) => {
                let chosen = self.chosen.among(&Keys::from(&self.files[..]));
                let keys = Keys::from(&chosen[..]);
                self.below.follow(&event, Arrows::Choose, &keys);
                if let list::Event::Swiped { key, .. } | list::Event::Open(key) = event {
                    self.chosen.toggle(key);
                }
            }
            Message::House(event) => {
                let keys = Keys::new(HOUSES, |row| row);
                self.houses.follow(&event, Arrows::Choose, &keys);
            }
            Message::Month(event) => {
                if let table::Event::Width(at, width) = event {
                    let usual = if at == 0 { 120.0 } else { 72.0 };
                    self.widths[at] = width.unwrap_or(usual);
                }
            }
            Message::Column(event) => self.arrange(event),
        }
    }

    fn arrange(&mut self, event: table::Event<Of>) {
        match event {
            table::Event::Sort(of) => {
                self.sorted = (of, self.sorted != (of, true));
                match of {
                    Of::Name => self.files.sort_unstable(),
                    Of::Kind => self.files.sort_by_key(|file| (file % KINDS.len(), *file)),
                    Of::Size => self.files.sort_by_key(|file| (kilobytes(*file), *file)),
                }
                if !self.sorted.1 {
                    self.files.reverse();
                }
            }
            table::Event::Width(of, width) => {
                let mut columns = self.columns.iter_mut();
                if let Some(column) = columns.find(|column| column.0 == of) {
                    column.1 = width;
                }
            }
            table::Event::Move { id, before } => {
                let Some(from) = self.columns.iter().position(|one| one.0 == id) else {
                    return;
                };
                let column = self.columns.remove(from);
                let to = self.columns.iter().position(|one| Some(one.0) == before);
                self.columns
                    .insert(to.unwrap_or(self.columns.len()), column);
            }
            _ => {}
        }
    }
}

fn name(app: &App, file: usize) -> String {
    let (_, end, words) = KINDS[file % KINDS.len()];
    format!("{} {:06}.{end}", app.say(words), file + 1)
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.list;
    let columns = state.columns.iter().map(|(of, width)| match of {
        Of::Name => Column::new(*of, app.say(NAME), Width::REST),
        Of::Kind => Column::new(*of, app.say(KIND), Width::fixed(width.unwrap_or(110.0))),
        Of::Size => Column::new(*of, app.say(SIZE), Width::fixed(width.unwrap_or(90.0))).right(),
    });
    let cell = move |row: usize, of: &Of| -> Element<'_, Message> {
        let file = state.files[row];
        match of {
            Of::Name => shortened(name(app, file)).into(),
            Of::Kind => shortened(app.say(KINDS[file % KINDS.len()].0)).into(),
            Of::Size => shortened(format!("{} KB", kilobytes(file))).into(),
        }
    };
    let table = Table::new(
        app.say(FILES),
        Keys::from(&state.files[..]),
        &state.chosen,
        columns.collect(),
        move |row| name(app, state.files[row]),
        cell,
    )
    .sorted(state.sorted.0, state.sorted.1)
    .on_event(Message::File)
    .on_columns(Message::Column);

    // What a filter leaves: here only what is chosen above.
    let chosen = state.chosen.among(&Keys::from(&state.files[..]));
    let keys = {
        let chosen = chosen.clone();
        Keys::new(chosen.len(), move |row| chosen[row])
    };
    let again = chosen.clone();
    let below = List::new(
        app.say(CHOSEN),
        keys,
        &state.below,
        move |row| name(app, again[row]),
        move |row| shortened(name(app, chosen[row])).into(),
    )
    .empty(text(app.say(NOTHING)))
    .swipes(|_, side| {
        let takes = || Swipe::new(Icon::Close, app.say(TAKE_OUT)).danger();
        (side == Side::Left).then(takes)
    })
    .on_event(Message::Below);
    let body = iced::Settings::default().default_text_size;
    column![
        container(table).height(320),
        heading(app.say(CHOSEN), body),
        container(below).height(140),
        text(app.say(HINT)),
        heading(app.say(WATER), body),
        container(wide(app)).height(240),
    ]
    .spacing(space::MEDIUM)
    .width(Fill)
    .into()
}

/// Two years beside the houses, which stay.
fn wide(app: &App) -> Element<'_, Message> {
    let state = &app.pages.list;
    let columns = state.widths.iter().enumerate().map(|(at, width)| {
        let title = match at.checked_sub(1) {
            None => app.say(HOUSE).to_owned(),
            Some(month) => format!("{:02}/{}", month % 12 + 1, 2025 + month / 12),
        };
        let column = Column::new(at, title, Width::fixed(*width)).unsorted();
        if at == 0 { column } else { column.right() }
    });
    let house = move |row: usize| format!("{} {}", app.say(HOUSE), row + 1);
    let cell = move |row: usize, at: &usize| -> Element<'_, Message> {
        match at {
            0 => shortened(house(row)).into(),
            month => shortened((kilobytes(row * MONTHS + month) % 30 + 4).to_string()).into(),
        }
    };
    let keys = Keys::new(HOUSES, |row| row);
    Table::new(
        app.say(WATER),
        keys,
        &state.houses,
        columns.collect(),
        house,
        cell,
    )
    .wide(1)
    .fixed_order()
    .on_event(Message::House)
    .on_columns(Message::Month)
    .into()
}
