//! The pages, one file each. A page keeps its state here and takes its texts from `App::say`.

use iced::{Element, Task};

use crate::app::{App, Texts};

mod arrange;
mod colours;
mod compose;
mod date;
mod dialog;
mod dock;
mod find;
mod float;
mod focus;
mod input;
mod knob;
mod list;
mod looks;
mod notice;
mod number;
mod order;
mod path;
mod pick;
mod ribbon;
mod sections;
mod settings;
mod text;
mod time;
mod tree;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Colours,
    Text,
    Focus,
    Input,
    Notice,
    Float,
    Number,
    Date,
    Time,
    Knob,
    Pick,
    List,
    Order,
    Tree,
    Sections,
    Path,
    Find,
    Arrange,
    Ribbon,
    Compose,
    Dock,
    Dialog,
    Settings,
    Looks,
}

/// The state of all pages.
#[derive(Default)]
pub struct State {
    focus: focus::State,
    input: input::State,
    notice: notice::State,
    float: float::State,
    number: number::State,
    date: date::State,
    time: time::State,
    knob: knob::State,
    pick: pick::State,
    list: list::State,
    order: order::State,
    tree: tree::State,
    sections: sections::State,
    path: path::State,
    find: find::State,
    arrange: arrange::State,
    ribbon: ribbon::State,
    compose: compose::State,
    dock: dock::State,
    dialog: dialog::State,
    settings: settings::State,
    looks: looks::State,
}

#[derive(Debug, Clone)]
pub enum Message {
    Focus(focus::Message),
    Input(input::Message),
    Notice(notice::Message),
    Float(float::Message),
    Number(number::Message),
    Date(date::Message),
    Time(time::Message),
    Knob(knob::Message),
    Pick(pick::Message),
    List(list::Message),
    Order(order::Message),
    Tree(tree::Message),
    Sections(sections::Message),
    Path(path::Message),
    Find(find::Message),
    Arrange(arrange::Message),
    Ribbon(ribbon::Message),
    Compose(compose::Message),
    Dock(dock::Message),
    Dialog(dialog::Message),
    Settings(settings::Message),
    Looks(looks::Message),
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Focus(message) => self.focus.update(message),
            Message::Input(message) => return self.input.update(message).map(Message::Input),
            Message::Notice(message) => self.notice.update(message),
            Message::Float(message) => self.float.update(message),
            Message::Number(message) => self.number.update(message),
            Message::Date(message) => self.date.update(message),
            Message::Time(message) => self.time.update(message),
            Message::Knob(message) => self.knob.update(message),
            Message::Pick(message) => self.pick.update(message),
            Message::List(message) => self.list.update(message),
            Message::Order(message) => self.order.update(message),
            Message::Tree(message) => self.tree.update(message),
            Message::Sections(message) => self.sections.update(message),
            Message::Path(message) => return self.path.update(message).map(Message::Path),
            Message::Find(message) => self.find.update(message),
            Message::Arrange(message) => self.arrange.update(message),
            Message::Ribbon(message) => self.ribbon.update(message),
            Message::Compose(message) => {
                return self.compose.update(message).map(Message::Compose);
            }
            Message::Dock(message) => self.dock.update(message),
            Message::Dialog(message) => self.dialog.update(message),
            Message::Looks(message) => self.looks.update(message),
            Message::Settings(message) => {
                return self.settings.update(message).map(Message::Settings);
            }
        }
        Task::none()
    }
}

impl Page {
    pub const ALL: [Self; 24] = [
        Self::Colours,
        Self::Text,
        Self::Focus,
        Self::Input,
        Self::Notice,
        Self::Float,
        Self::Number,
        Self::Date,
        Self::Time,
        Self::Knob,
        Self::Pick,
        Self::List,
        Self::Order,
        Self::Tree,
        Self::Sections,
        Self::Path,
        Self::Find,
        Self::Arrange,
        Self::Ribbon,
        Self::Compose,
        Self::Dock,
        Self::Dialog,
        Self::Settings,
        Self::Looks,
    ];

    pub fn name(self) -> Texts {
        match self {
            Self::Colours => ["Colours", "Farben", "Couleurs", "Colores"],
            Self::Text => ["Text", "Text", "Texte", "Texto"],
            Self::Focus => [
                "Focus and keys",
                "Fokus und Tasten",
                "Focus et touches",
                "Foco y teclas",
            ],
            Self::Input => ["Input", "Eingabe", "Saisie", "Entrada"],
            Self::Notice => [
                "Messages and progress",
                "Meldungen und Fortschritt",
                "Messages et progression",
                "Mensajes y progreso",
            ],
            Self::Float => [
                "Float",
                "Was aufklappt",
                "Éléments flottants",
                "Desplegables",
            ],
            Self::Number => ["Number", "Zahl", "Nombre", "Número"],
            Self::Date => ["Date", "Datum", "Date", "Fecha"],
            Self::Time => ["Time", "Uhrzeit", "Heure", "Hora"],
            Self::Knob => [
                "Knobs",
                "Drehregler",
                "Boutons rotatifs",
                "Mandos giratorios",
            ],
            Self::Pick => [
                "Pick a colour",
                "Farbe wählen",
                "Choisir une couleur",
                "Elegir un color",
            ],
            Self::List => ["Lists", "Listen", "Listes", "Listas"],
            Self::Tree => [
                "Tree and tiles",
                "Baum und Kacheln",
                "Arborescence et vignettes",
                "Árbol y mosaicos",
            ],
            Self::Sections => ["Sections", "Abschnitte", "Sections", "Secciones"],
            Self::Path => ["Path bar", "Pfadleiste", "Barre de chemin", "Barra de ruta"],
            Self::Find => [
                "Find by typing",
                "Tippen und finden",
                "Trouver en tapant",
                "Buscar escribiendo",
            ],
            Self::Arrange => [
                "Tabs and shortcuts",
                "Tabs und Kürzel",
                "Onglets et raccourcis",
                "Pestañas y atajos",
            ],
            Self::Ribbon => ["Ribbon", "Menüband", "Ruban", "Cinta de opciones"],
            Self::Compose => [
                "Own ribbon",
                "Eigenes Menüband",
                "Ruban personnalisé",
                "Cinta propia",
            ],
            Self::Dock => [
                "Columns and rows",
                "Spalten und Zeilen",
                "Colonnes et lignes",
                "Columnas y filas",
            ],
            Self::Order => [
                "Moving rows",
                "Umsortieren",
                "Déplacer des lignes",
                "Mover filas",
            ],
            Self::Dialog => ["Dialogs", "Dialoge", "Dialogues", "Diálogos"],
            Self::Settings => ["Settings", "Einstellungen", "Réglages", "Ajustes"],
            Self::Looks => [
                "As in rCommander",
                "Wie in rCommander",
                "Comme dans rCommander",
                "Como en rCommander",
            ],
        }
    }

    pub fn view(self, app: &App) -> Element<'_, Message> {
        match self {
            Self::Colours => colours::view(app),
            Self::Text => text::view(app),
            Self::Focus => focus::view(app).map(Message::Focus),
            Self::Input => input::view(app).map(Message::Input),
            Self::Notice => notice::view(app).map(Message::Notice),
            Self::Float => float::view(app).map(Message::Float),
            Self::Number => number::view(app).map(Message::Number),
            Self::Date => date::view(app).map(Message::Date),
            Self::Time => time::view(app).map(Message::Time),
            Self::Knob => knob::view(app).map(Message::Knob),
            Self::Pick => pick::view(app).map(Message::Pick),
            Self::List => list::view(app).map(Message::List),
            Self::Order => order::view(app).map(Message::Order),
            Self::Tree => tree::view(app).map(Message::Tree),
            Self::Sections => sections::view(app).map(Message::Sections),
            Self::Path => path::view(app).map(Message::Path),
            Self::Find => find::view(app).map(Message::Find),
            Self::Arrange => arrange::view(app).map(Message::Arrange),
            Self::Ribbon => ribbon::view(app).map(Message::Ribbon),
            Self::Compose => compose::view(app).map(Message::Compose),
            Self::Dock => dock::view(app).map(Message::Dock),
            Self::Dialog => dialog::view(app).map(Message::Dialog),
            Self::Settings => settings::view(app).map(Message::Settings),
            Self::Looks => looks::view(app).map(Message::Looks),
        }
    }

    /// The dialog or the palette that the page has opened. It lies over the whole window.
    pub fn over(self, app: &App) -> Option<Element<'_, Message>> {
        match self {
            Self::Dialog => dialog::over(app).map(|open| open.map(Message::Dialog)),
            Self::Find => find::over(app).map(|open| open.map(Message::Find)),
            _ => None,
        }
    }
}
