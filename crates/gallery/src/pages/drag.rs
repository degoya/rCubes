//! What somebody sees while something is dragged: files that go into folders.

use iced::widget::{column, container, row, text};
use iced::{Element, Fill};
use rcubes::carry::Effect;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::list::{Arrows, Chosen, Event, Hand, Keys, List, goal};
use rcubes::text::{note, shortened};
use rcubes::theme::space;

use crate::app::{App, Texts};

const FILES: Texts = ["Files", "Dateien", "Fichiers", "Archivos"];
const PICTURES: Texts = ["Pictures", "Bilder", "Images", "Imágenes"];
const BACKUP: Texts = ["Backup", "Sicherung", "Sauvegarde", "Copia de seguridad"];
const OLD: Texts = ["Archive", "Archiv", "Archives", "Archivo histórico"];
const FULL: Texts = [
    "This folder can only be read",
    "Dieser Ordner lässt sich nur lesen",
    "Ce dossier est en lecture seule",
    "Esta carpeta es de solo lectura",
];
const HELP: Texts = [
    "Drag files onto a folder. Shift moves, Ctrl copies, both make a link, and Escape puts all back. Ctrl+X takes files and Ctrl+V puts them into the folder with the keyboard.",
    "Dateien auf einen Ordner ziehen. Umschalt verschiebt, Strg kopiert, beide zusammen verknüpfen, Escape legt alles zurück. Strg+X nimmt Dateien, Strg+V legt sie in den Ordner mit der Tastatur.",
    "Glissez des fichiers sur un dossier. Maj déplace, Ctrl copie, les deux créent un lien, Échap remet tout en place. Ctrl+X prend des fichiers et Ctrl+V les met dans le dossier qui a le clavier.",
    "Arrastre archivos a una carpeta. Mayús mueve, Ctrl copia, ambas crean un enlace y Escape lo devuelve todo. Ctrl+X toma archivos y Ctrl+V los pone en la carpeta que tiene el teclado.",
];
const NAMES: [&str; 6] = [
    "Harbour.png",
    "Lake in the morning.png",
    "Letter.odt",
    "Market.png",
    "Notes.txt",
    "Old map.pdf",
];

pub struct State {
    /// By their numbers.
    files: Vec<usize>,
    chosen: Chosen<usize>,
    /// How many files each folder has got.
    folders: [usize; 3],
    /// What is on its way.
    taken: Vec<usize>,
    hand: Option<Hand>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            files: (0..NAMES.len()).collect(),
            chosen: Chosen::default(),
            folders: [12, 3, 40],
            taken: Vec::new(),
            hand: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Files(Event<usize>),
    Put(usize, Effect),
    /// A folder is pressed. It opens nothing here.
    Folder,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Files(event) => {
                let keys = Keys::from(&self.files[..]);
                self.chosen.follow(&event, Arrows::Choose, &keys);
                match event {
                    Event::Take { keys, hand } => {
                        self.taken = keys;
                        let all = [Effect::Copy, Effect::Move, Effect::Link];
                        self.hand = Some(hand.icon(Icon::File).effects(all));
                    }
                    Event::LetGo => self.hand = None,
                    _ => {}
                }
            }
            Message::Put(folder, effect) => {
                self.folders[folder] += self.taken.len();
                if effect == Effect::Move {
                    self.files.retain(|file| !self.taken.contains(file));
                }
                self.hand = None;
            }
            Message::Folder => {}
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.drag;
    let hand = state.hand.as_ref();
    let name = |row: usize| NAMES[state.files[row]].to_owned();
    let row_of = |row: usize| shortened(NAMES[state.files[row]]).into();
    let keys = Keys::from(&state.files[..]);
    let files = List::new(app.say(FILES), keys, &state.chosen, name, row_of)
        .on_event(Message::Files)
        .gives(hand);
    let folder = |at: usize, name: Texts| {
        let name = app.say(name);
        let words = format!("{name} ({})", state.folders[at]);
        let button = input::button(words, Some(Message::Folder)).icon(Icon::Folder);
        let inside = container(button).padding(space::MEDIUM);
        goal(inside, hand, Message::Folder).name(name)
    };
    let all = [Effect::Copy, Effect::Move, Effect::Link];
    let folders = row![
        folder(0, PICTURES).effects(all, |effect| Message::Put(0, effect)),
        folder(1, BACKUP).effects([Effect::Copy], |effect| Message::Put(1, effect)),
        folder(2, OLD).refuses(Some(app.say(FULL))),
    ];
    column![
        column![text(app.say(FILES)), container(files).height(190)].spacing(space::SMALL),
        folders.spacing(space::SMALL).wrap(),
        note(app.say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(space::MEDIUM)
    .width(Fill)
    .into()
}
