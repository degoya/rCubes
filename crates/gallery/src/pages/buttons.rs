//! Buttons that stay pressed, in groups, of two parts, options beside each other, links, back and forward.

use iced::widget::{Column, column, row, text};
use iced::{Center, Element};
use rcubes::float::{Entry, Menu};
use rcubes::icon::Icon;
use rcubes::input::{self, Kind};
use rcubes::text::heading;
use rcubes::theme::{Density, space};

use crate::app::{App, Texts};

const DISABLED: Texts = ["Disabled", "Gesperrt", "Désactivé", "Desactivado"];

const TOGGLE: Texts = [
    "On or off",
    "An oder aus",
    "Activé ou désactivé",
    "Activado o no",
];
const NOTES: Texts = ["Notes", "Notizen", "Notes", "Notas"];
const FAVOURITES: Texts = ["Favourites", "Favoriten", "Favoris", "Favoritos"];
const LOCK: Texts = ["Lock", "Sperren", "Verrouiller", "Bloquear"];

const GROUP: Texts = ["Group", "Gruppe", "Groupe", "Grupo"];
const SHOWN: Texts = [
    "Shown columns",
    "Gezeigte Spalten",
    "Colonnes affichées",
    "Columnas visibles",
];
const COLUMNS: [(Icon, Texts); 3] = [
    (Icon::User, ["Names", "Namen", "Noms", "Nombres"]),
    (Icon::Calendar, ["Days", "Tage", "Jours", "Días"]),
    (Icon::Attach, ["Files", "Dateien", "Fichiers", "Archivos"]),
];

const CHOICE: Texts = [
    "Choice side by side",
    "Auswahl nebeneinander",
    "Choix côte à côte",
    "Opciones una al lado de otra",
];
const PERIODS: [Texts; 3] = [
    ["Day", "Tag", "Jour", "Día"],
    ["Week", "Woche", "Semaine", "Semana"],
    ["Month", "Monat", "Mois", "Mes"],
];

const SPLIT: Texts = [
    "Button in two parts",
    "Geteilter Knopf",
    "Bouton en deux parties",
    "Botón en dos partes",
];
const SEND: Texts = ["Send", "Senden", "Envoyer", "Enviar"];
const WAYS: Texts = [
    "Other ways to send",
    "Anders senden",
    "Autres façons d’envoyer",
    "Otras formas de enviar",
];
const LATER: Texts = [
    "Send later",
    "Später senden",
    "Envoyer plus tard",
    "Enviar más tarde",
];
const DRAFT: Texts = [
    "Keep as a draft",
    "Als Entwurf behalten",
    "Garder comme brouillon",
    "Guardar como borrador",
];

const LINKS: Texts = ["Links", "Links", "Liens", "Enlaces"];
/// The words before, in and after the link.
const SENTENCE: [Texts; 3] = [
    [
        "All changes stand in the ",
        "Alle Änderungen stehen im ",
        "Tous les changements figurent dans le ",
        "Todos los cambios figuran en el ",
    ],
    [
        "list of versions",
        "Verzeichnis der Versionen",
        "journal des versions",
        "registro de versiones",
    ],
    [
        ", newest first.",
        ", das Neueste zuerst.",
        ", du plus récent au plus ancien.",
        ", primero lo más reciente.",
    ],
];
const HELP: Texts = [
    "Open the help",
    "Hilfe öffnen",
    "Ouvrir l’aide",
    "Abrir la ayuda",
];

const WAY: Texts = [
    "Back and forward",
    "Zurück und vor",
    "Précédent et suivant",
    "Atrás y adelante",
];
const TURNS: [Texts; 2] = [
    ["Earlier", "Früher", "Plus tôt", "Antes"],
    ["Later", "Später", "Plus tard", "Después"],
];

const FIRST: i32 = 2024;
const LAST: i32 = 2026;

pub struct State {
    notes: bool,
    columns: [bool; 3],
    period: usize,
    open: Option<Which>,
    year: i32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            notes: true,
            columns: [true, true, false],
            period: 1,
            open: None,
            year: LAST,
        }
    }
}

/// The two buttons with a menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Main,
    Usual,
}

#[derive(Debug, Clone)]
pub enum Message {
    Pressed,
    Notes,
    Column(usize),
    Period(usize),
    Open(Option<Which>),
    Turn(i32),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Pressed => {}
            Message::Notes => self.notes = !self.notes,
            Message::Column(at) => self.columns[at] = !self.columns[at],
            Message::Period(period) => self.period = period,
            Message::Open(open) => self.open = open,
            Message::Turn(by) => self.year += by,
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let part = |name, [used, disabled]: [Element<'static, Message>; 2]| {
        let both = column![used, text(app.say(DISABLED)), disabled].spacing(space::SMALL);
        column![heading(app.say(name), body), both].spacing(space::SMALL)
    };
    column![
        part(TOGGLE, [true, false].map(|may| toggles(app, may))),
        part(GROUP, [true, false].map(|may| group(app, may))),
        part(CHOICE, [true, false].map(|may| periods(app, may))),
        part(SPLIT, [true, false].map(|may| ways(app, may))),
        part(LINKS, [true, false].map(|may| links(app, may))),
        part(WAY, [true, false].map(|may| years(app, may))),
    ]
    .spacing(space::HUGE)
    .into()
}

fn toggles(app: &App, may: bool) -> Element<'static, Message> {
    let notes = app.pages.buttons.notes;
    let one = |words, icon, on, message: Message| {
        let one = input::button(app.say(words), may.then_some(message));
        one.icon(icon).on(on)
    };
    row![
        one(NOTES, Icon::Edit, notes, Message::Notes),
        one(FAVOURITES, Icon::Show, !notes, Message::Notes),
        one(LOCK, Icon::Lock, notes, Message::Notes).kind(Kind::Quiet),
    ]
    .spacing(space::SMALL)
    .wrap()
    .into()
}

fn group(app: &App, may: bool) -> Element<'static, Message> {
    let on = app.pages.buttons.columns;
    let columns = COLUMNS.into_iter().zip(0..).map(|((icon, words), at)| {
        let one = input::button(app.say(words), may.then_some(Message::Column(at)));
        one.icon(icon).on(on[at])
    });
    input::button_group(app.say(SHOWN), columns).into()
}

fn periods(app: &App, may: bool) -> Element<'static, Message> {
    let all = |density| {
        let periods = PERIODS.into_iter().map(|words| app.say(words)).enumerate();
        let all = input::segments(app.say(CHOICE), periods, Some(app.pages.buttons.period));
        let all = if may {
            all.on_choose(Message::Period)
        } else {
            all
        };
        all.density(density).into()
    };
    let heights = if may {
        &Density::ALL[..]
    } else {
        &Density::ALL[1..2]
    };
    Column::with_children(heights.iter().map(|density| all(*density)))
        .spacing(space::SMALL)
        .into()
}

fn ways(app: &App, may: bool) -> Element<'static, Message> {
    let open = app.pages.buttons.open.filter(|_| may);
    let one = |which, kind| {
        let send = input::button(app.say(SEND), may.then_some(Message::Pressed));
        let send = send.kind(kind).icon(Icon::Send);
        let opens = may.then_some(Message::Open(Some(which)));
        let is_open = open == Some(which);
        let send = input::split_button(send, app.say(WAYS), opens).open(is_open);
        let ways =
            [LATER, DRAFT].map(|words| Entry::new(app.say(words), Some(Message::Pressed)).into());
        let ways = is_open.then(|| ways.into());
        Menu::new(send, app.say(WAYS), ways, Message::Open(None))
    };
    row![
        one(Which::Main, Kind::Main),
        one(Which::Usual, Kind::Secondary)
    ]
    .spacing(space::MEDIUM)
    .wrap()
    .into()
}

fn links(app: &App, may: bool) -> Element<'static, Message> {
    let press = may.then_some(Message::Pressed);
    let [before, words, after] = SENTENCE.map(|words| app.say(words));
    let versions = input::link(words, press.clone());
    column![
        input::linked_text([before.into(), versions.into(), after.into()]),
        input::link(app.say(HELP), press),
    ]
    .spacing(space::SMALL)
    .into()
}

fn years(app: &App, may: bool) -> Element<'static, Message> {
    let year = app.pages.buttons.year;
    let turn = |by: i32| {
        let there = (FIRST..=LAST).contains(&(year + by));
        (may && there).then_some(Message::Turn(by))
    };
    let names = TURNS.map(|words| app.say(words));
    let pair = input::back_forward(names, [turn(-1), turn(1)]);
    row![pair.between(text(year.to_string()))]
        .align_y(Center)
        .into()
}
