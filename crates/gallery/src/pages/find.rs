//! Finding by typing: one of many values, any command, and the folder that something goes to.

use iced::Element;
use iced::widget::{column, container, text};
use rcubes::float::{Combo, Popover};
use rcubes::focus::{Label, Marked};
use rcubes::input;
use rcubes::palette::{Entry, Event, Finder, Outcome, Palette};
use rcubes::text::note;
use rcubes::theme::space;

use crate::app::{App, Texts};

const PLACE: Texts = [
    "&Time zone",
    "&Zeitzone",
    "&Fuseau horaire",
    "&Zona horaria",
];
const TYPE_PLACE: Texts = [
    "Search for a city",
    "Stadt suchen",
    "Chercher une ville",
    "Buscar una ciudad",
];
const NOTHING: Texts = [
    "Nothing found",
    "Nichts gefunden",
    "Aucun résultat",
    "Nada encontrado",
];
const COMMANDS: Texts = [
    "All commands",
    "Alle Befehle",
    "Toutes les commandes",
    "Todos los comandos",
];
const TYPE_COMMAND: Texts = [
    "Search for a command, its menu or its keys",
    "Befehl, Menü oder Taste suchen",
    "Chercher une commande, un menu ou une touche",
    "Buscar un comando, su menú o sus teclas",
];
const LAST: Texts = [
    "Used last",
    "Zuletzt benutzt",
    "Utilisées récemment",
    "Usados recientemente",
];
const MORE: Texts = ["more", "weitere", "de plus", "más"];
const MOVE: Texts = [
    "Move to a folder",
    "In Ordner verschieben",
    "Déplacer vers un dossier",
    "Mover a una carpeta",
];
const TYPE_FOLDER: Texts = [
    "Search for a folder",
    "Ordner suchen",
    "Chercher un dossier",
    "Buscar una carpeta",
];
const FIRST: Texts = [
    "Choose a folder first",
    "Zuerst einen Ordner wählen",
    "Choisissez d’abord un dossier",
    "Elija primero una carpeta",
];
const NOT_YET: Texts = [
    "Nothing done yet",
    "Noch nichts ausgeführt",
    "Rien n’a encore été fait",
    "Aún no se ha hecho nada",
];
const HELP: Texts = [
    "Every word that is typed has to be found. The arrows choose, Enter takes it, Escape closes.",
    "Jedes getippte Wort muss vorkommen. Die Pfeile wählen, Eingabe übernimmt, Escape schließt.",
    "Chaque mot saisi doit être trouvé. Les flèches choisissent, Entrée valide, Échap ferme.",
    "Cada palabra escrita debe aparecer. Las flechas eligen, Intro acepta, Escape cierra.",
];

const CITIES: [&str; 22] = [
    "Amsterdam",
    "Athens",
    "Auckland",
    "Bangkok",
    "Berlin",
    "Bogotá",
    "Buenos Aires",
    "Cairo",
    "Cape Town",
    "Chicago",
    "Denver",
    "Helsinki",
    "Lisbon",
    "London",
    "Los Angeles",
    "Madrid",
    "Mexico City",
    "New York",
    "São Paulo",
    "Tokyo",
    "Vienna",
    "Zurich",
];

const FILE: Texts = ["File", "Datei", "Fichier", "Archivo"];
const EDIT: Texts = ["Edit", "Bearbeiten", "Édition", "Edición"];
const SHOW: Texts = ["View", "Ansicht", "Affichage", "Vista"];

/// The name, its menu and its keys. One without keys cannot be used now.
const ALL: [(Texts, Texts, &str); 14] = [
    (["New", "Neu", "Nouveau", "Nuevo"], FILE, "Ctrl+N"),
    (["Open", "Öffnen", "Ouvrir", "Abrir"], FILE, "Ctrl+O"),
    (
        ["Save", "Speichern", "Enregistrer", "Guardar"],
        FILE,
        "Ctrl+S",
    ),
    (["Print", "Drucken", "Imprimer", "Imprimir"], FILE, "Ctrl+P"),
    (
        ["Undo", "Rückgängig", "Annuler", "Deshacer"],
        EDIT,
        "Ctrl+Z",
    ),
    (["Redo", "Wiederholen", "Rétablir", "Rehacer"], EDIT, ""),
    (["Copy", "Kopieren", "Copier", "Copiar"], EDIT, "Ctrl+C"),
    (["Paste", "Einfügen", "Coller", "Pegar"], EDIT, "Ctrl+V"),
    (
        [
            "Select all",
            "Alles auswählen",
            "Tout sélectionner",
            "Seleccionar todo",
        ],
        EDIT,
        "Ctrl+A",
    ),
    (["Find", "Suchen", "Rechercher", "Buscar"], EDIT, "Ctrl+F"),
    (
        ["Zoom in", "Vergrößern", "Agrandir", "Ampliar"],
        SHOW,
        "Ctrl++",
    ),
    (
        ["Zoom out", "Verkleinern", "Réduire", "Reducir"],
        SHOW,
        "Ctrl+-",
    ),
    (
        [
            "Full screen",
            "Vollbild",
            "Plein écran",
            "Pantalla completa",
        ],
        SHOW,
        "F11",
    ),
    (
        ["Side bar", "Seitenleiste", "Volet latéral", "Barra lateral"],
        SHOW,
        "F9",
    ),
];

const FOLDERS: [Texts; 6] = [
    ["Archive", "Archiv", "Archives", "Archivo"],
    ["Bills", "Rechnungen", "Factures", "Facturas"],
    ["Family", "Familie", "Famille", "Familia"],
    ["Garden", "Garten", "Jardin", "Jardín"],
    ["Travel", "Reisen", "Voyages", "Viajes"],
    ["Work", "Arbeit", "Travail", "Trabajo"],
];

#[derive(Default)]
pub struct State {
    city: Option<&'static str>,
    commands: Option<Finder<usize>>,
    folders: Option<Finder<usize>>,
    /// The commands that were used, the last one first.
    last: Vec<usize>,
    done: Option<Texts>,
}

#[derive(Debug, Clone)]
pub enum Message {
    City(&'static str),
    /// Opens the palette in this language.
    Commands(usize),
    Command(Event),
    Folders(usize),
    Folder(Event),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::City(city) => self.city = Some(city),
            Message::Commands(language) => {
                let entries = ALL.iter().enumerate().map(|(at, (name, menu, keys))| {
                    let entry = Entry::new(name[language], (!keys.is_empty()).then_some(at));
                    entry.group(menu[language]).keys(*keys)
                });
                let finder = Finder::new(entries.collect());
                self.commands = Some(finder.recent(&self.last));
            }
            Message::Folders(language) => {
                let entries = FOLDERS.iter().enumerate();
                let entries = entries.map(|(at, name)| Entry::new(name[language], Some(at)));
                self.folders = Some(Finder::new(entries.collect()).asking(None));
            }
            Message::Command(event) => {
                match self.commands.as_mut().map(|finder| finder.update(event)) {
                    None | Some(Outcome::Stay) => return,
                    Some(Outcome::Close) => {}
                    Some(Outcome::Run(command)) => {
                        self.last.retain(|other| *other != command);
                        self.last.insert(0, command);
                        self.last.truncate(3);
                        self.done = Some(ALL[command].0);
                    }
                }
                self.commands = None;
            }
            Message::Folder(event) => {
                match self.folders.as_mut().map(|finder| finder.update(event)) {
                    None | Some(Outcome::Stay) => return,
                    Some(Outcome::Close) => {}
                    Some(Outcome::Run(folder)) => self.done = Some(FOLDERS[folder]),
                }
                self.folders = None;
            }
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.find;
    let say = |texts| app.say(texts);
    let place = Marked::parse(say(PLACE));
    let city = Combo::new(place.clone(), &CITIES[..], state.city, Message::City)
        .placeholder(say(TYPE_PLACE))
        .empty(say(NOTHING))
        .width(260);
    let commands = input::button(say(COMMANDS), Some(Message::Commands(app.language)));
    let open = Message::Folders(app.language);
    let folders = input::button(say(MOVE), Some(open));
    let panel = state.folders.as_ref().map(|finder| {
        let panel = Palette::new(say(MOVE), finder, Message::Folder)
            .placeholder(say(TYPE_FOLDER))
            .empty(say(NOTHING))
            .choose_first(say(FIRST));
        container(panel.panel()).width(280).into()
    });
    let folders = Popover::new(folders, say(MOVE), panel, Message::Folder(Event::Close));
    let done = state.done.unwrap_or(NOT_YET);
    column![
        column![Label::new(place), city].spacing(space::TINY),
        commands,
        folders,
        text(say(done)),
        note(say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(space::MEDIUM)
    .into()
}

/// The palette lies over the whole window.
pub fn over(app: &App) -> Option<Element<'_, Message>> {
    let finder = app.pages.find.commands.as_ref()?;
    let more = app.say(MORE);
    let palette = Palette::new(app.say(COMMANDS), finder, Message::Command)
        .placeholder(app.say(TYPE_COMMAND))
        .empty(app.say(NOTHING))
        .parts(app.say(LAST), app.say(COMMANDS))
        .more(move |left| format!("{left} {more}"));
    Some(palette.into())
}
