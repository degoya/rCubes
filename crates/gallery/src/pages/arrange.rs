//! Tabs, two parts with a border between them, and shortcuts.

use iced::widget::{column, container, text};
use iced::{Element, Fill};
use rcubes::icon::Icon;
use rcubes::shortcut::{Chord, Shortcut};
use rcubes::split::{At, Split};
use rcubes::tabs::{Tab, Tabs};
use rcubes::text::note;
use rcubes::theme::space as room;

use crate::app::{App, Texts};

const PAGES: Texts = ["Pages", "Seiten", "Pages", "Páginas"];
const MORE: Texts = [
    "All tabs",
    "Alle Tabs",
    "Tous les onglets",
    "Todas las pestañas",
];
const CLOSE: Texts = ["Close", "Schließen", "Fermer", "Cerrar"];
const BORDER: Texts = [
    "Border between list and preview",
    "Grenze zwischen Liste und Vorschau",
    "Limite entre la liste et l’aperçu",
    "Límite entre la lista y la vista previa",
];
const LIST: Texts = ["List", "Liste", "Liste", "Lista"];
const PREVIEW: Texts = ["Preview", "Vorschau", "Aperçu", "Vista previa"];
const PRESS: Texts = [
    "Press the keys",
    "Tasten drücken",
    "Appuyez sur les touches",
    "Pulse las teclas",
];
const REMOVE: Texts = ["Remove", "Entfernen", "Supprimer", "Quitar"];
const TAKEN: Texts = [
    "Already used by:",
    "Schon vergeben an:",
    "Déjà utilisé par :",
    "Ya lo usa:",
];
const HELP: Texts = [
    "Tabs: arrows choose, Ctrl and arrow move, Delete closes. Border: drag it, or use the arrows; a double click brings it back.",
    "Tabs: Pfeile wählen, Strg und Pfeil verschieben, Entf schließt. Grenze: ziehen oder Pfeiltasten; ein Doppelklick stellt sie zurück.",
    "Onglets : les flèches choisissent, Ctrl et flèche déplacent, Suppr ferme. Limite : faites-la glisser ou utilisez les flèches ; un double-clic la remet en place.",
    "Pestañas: las flechas eligen, Ctrl y flecha mueven, Supr cierra. Límite: arrástrelo o use las flechas; un doble clic lo devuelve a su sitio.",
];

const TITLES: [Texts; 6] = [
    ["Start", "Start", "Accueil", "Inicio"],
    ["Letters", "Briefe", "Lettres", "Cartas"],
    ["Bills", "Rechnungen", "Factures", "Facturas"],
    [
        "Travel to Lisbon",
        "Reise nach Lissabon",
        "Voyage à Lisbonne",
        "Viaje a Lisboa",
    ],
    ["Garden", "Garten", "Jardin", "Jardín"],
    ["Recipes", "Rezepte", "Recettes", "Recetas"],
];
const COMMANDS: [Texts; 2] = [
    ["Search", "Suchen", "Rechercher", "Buscar"],
    [
        "New letter",
        "Neuer Brief",
        "Nouvelle lettre",
        "Carta nueva",
    ],
];

/// The keys that have another name than on an English keyboard.
const KEYS: [(&str, Texts); 10] = [
    ("Ctrl", ["Ctrl", "Strg", "Ctrl", "Ctrl"]),
    ("Shift", ["Shift", "Umschalt", "Maj", "Mayús"]),
    ("Delete", ["Delete", "Entf", "Suppr", "Supr"]),
    ("Insert", ["Insert", "Einfg", "Inser", "Insert"]),
    ("Enter", ["Enter", "Eingabe", "Entrée", "Intro"]),
    ("Space", ["Space", "Leertaste", "Espace", "Espacio"]),
    ("Home", ["Home", "Pos1", "Début", "Inicio"]),
    ("End", ["End", "Ende", "Fin", "Fin"]),
    ("PageUp", ["Page up", "Bild auf", "Page préc.", "Re Pág"]),
    ("PageDown", ["Page down", "Bild ab", "Page suiv.", "Av Pág"]),
];

const USUAL: At = At::Share(0.4);

pub struct State {
    /// Their numbers in `TITLES`.
    tabs: Vec<usize>,
    chosen: usize,
    border: At,
    chords: [Option<Chord>; 2],
    /// The command whose shortcut is being recorded, and which other one has what was pressed.
    records: Option<usize>,
    taken: Option<usize>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tabs: (0..TITLES.len()).collect(),
            chosen: 1,
            border: USUAL,
            chords: ["Ctrl+F", "Ctrl+Shift+N"].map(|chord| chord.parse().ok()),
            records: None,
            taken: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Choose(usize),
    Close(usize),
    Move(usize, usize),
    Border(At),
    Record(usize),
    Chord(Chord),
    Cancel,
    Clear(usize),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Choose(tab) => self.chosen = tab,
            Message::Close(tab) => {
                let Some(at) = self.tabs.iter().position(|one| *one == tab) else {
                    return;
                };
                self.tabs.remove(at);
                if self.chosen == tab {
                    let next = self.tabs.get(at).or(self.tabs.last());
                    self.chosen = next.copied().unwrap_or(0);
                }
            }
            Message::Move(tab, to) => {
                self.tabs.retain(|one| *one != tab);
                self.tabs.insert(to, tab);
            }
            Message::Border(at) => self.border = at,
            Message::Record(command) => {
                (self.records, self.taken) = (Some(command), None);
            }
            Message::Chord(chord) => {
                let Some(command) = self.records else {
                    return;
                };
                let has = |other: &Option<Chord>| other.as_ref() == Some(&chord);
                let holder = self.chords.iter().position(has);
                self.taken = holder.filter(|other| *other != command);
                if self.taken.is_none() {
                    self.chords[command] = Some(chord);
                    self.records = None;
                }
            }
            Message::Cancel => (self.records, self.taken) = (None, None),
            Message::Clear(command) => self.chords[command] = None,
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.arrange;
    let tabs = state.tabs.iter().map(|tab| {
        let title = Tab::new(*tab, app.say(TITLES[*tab]));
        // The first one stays.
        if *tab == 0 {
            title.icon(Icon::Folder).fixed()
        } else {
            title
        }
    });
    let tabs = Tabs::new(
        app.say(PAGES),
        tabs.collect(),
        state.chosen,
        Message::Choose,
    )
    .on_close(app.say(CLOSE), Message::Close)
    .on_move(Message::Move)
    .more(app.say(MORE));

    let part = |title| container(text(app.say(title))).center(Fill);
    let split = Split::new(
        app.say(BORDER),
        part(LIST),
        part(PREVIEW),
        state.border,
        Message::Border,
    )
    .least(80.0, 120.0)
    .usual(USUAL);

    let name = |key: &str| {
        let known = KEYS.iter().find(|(name, _)| *name == key);
        known.map(|(_, words)| app.say(*words).to_owned())
    };
    let shortcuts = COMMANDS.iter().enumerate().map(|(command, title)| {
        let keys = state.chords[command].as_ref();
        // The pictures are the same on every system, and the font of the tests has no sign for Cmd.
        let shown = |keys: &Chord| match cfg!(test) {
            true => keys.words(name),
            false => keys.shown(name),
        };
        let keys = keys.map(shown).unwrap_or_default();
        let records = state.records == Some(command);
        let taken = state.taken.filter(|_| records);
        let taken = taken.map(|other| format!("{} {}", app.say(TAKEN), app.say(COMMANDS[other])));
        Shortcut::new(
            app.say(*title),
            keys,
            Some(Message::Record(command)),
            Message::Chord,
            Message::Cancel,
        )
        .recording(records, app.say(PRESS))
        .problem(taken)
        .clear(app.say(REMOVE), Message::Clear(command))
        .width(260)
        .into()
    });

    column![
        tabs,
        container(split).height(140),
        column(shortcuts).spacing(room::MEDIUM),
        note(app.say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(room::MEDIUM)
    .width(Fill)
    .into()
}
