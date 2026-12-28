//! The pages, one file each. A page keeps its state here and takes its texts from `App::say`.

use iced::{Element, Task};

use crate::app::{App, Texts};

mod colours;
mod dialog;
mod float;
mod focus;
mod input;
mod notice;
mod number;
mod pick;
mod settings;
mod text;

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
    Pick,
    Dialog,
    Settings,
}

/// The state of all pages.
#[derive(Default)]
pub struct State {
    focus: focus::State,
    input: input::State,
    notice: notice::State,
    float: float::State,
    number: number::State,
    pick: pick::State,
    dialog: dialog::State,
    settings: settings::State,
}

#[derive(Debug, Clone)]
pub enum Message {
    Focus(focus::Message),
    Input(input::Message),
    Notice(notice::Message),
    Float(float::Message),
    Number(number::Message),
    Pick(pick::Message),
    Dialog(dialog::Message),
    Settings(settings::Message),
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Focus(message) => self.focus.update(message),
            Message::Input(message) => return self.input.update(message).map(Message::Input),
            Message::Notice(message) => self.notice.update(message),
            Message::Float(message) => self.float.update(message),
            Message::Number(message) => self.number.update(message),
            Message::Pick(message) => self.pick.update(message),
            Message::Dialog(message) => self.dialog.update(message),
            Message::Settings(message) => {
                return self.settings.update(message).map(Message::Settings);
            }
        }
        Task::none()
    }
}

impl Page {
    pub const ALL: [Self; 10] = [
        Self::Colours,
        Self::Text,
        Self::Focus,
        Self::Input,
        Self::Notice,
        Self::Float,
        Self::Number,
        Self::Pick,
        Self::Dialog,
        Self::Settings,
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
            Self::Pick => [
                "Pick a colour",
                "Farbe wählen",
                "Choisir une couleur",
                "Elegir un color",
            ],
            Self::Dialog => ["Dialogs", "Dialoge", "Dialogues", "Diálogos"],
            Self::Settings => ["Settings", "Einstellungen", "Réglages", "Ajustes"],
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
            Self::Pick => pick::view(app).map(Message::Pick),
            Self::Dialog => dialog::view(app).map(Message::Dialog),
            Self::Settings => settings::view(app).map(Message::Settings),
        }
    }

    /// The dialog that the page has opened. It lies over the whole window.
    pub fn over(self, app: &App) -> Option<Element<'_, Message>> {
        let open = (self == Self::Dialog).then(|| dialog::over(app)).flatten();
        open.map(|open| open.map(Message::Dialog))
    }
}
