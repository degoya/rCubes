//! The places of a side bar in sections, and facts about the chosen one.

use iced::widget::{column, container, row, text};
use iced::{Element, Fill};
use rcubes::icon::Icon;
use rcubes::layout::beneath;
use rcubes::list::Chosen;
use rcubes::sections::{Event, Part, Row, Section, Sections};
use rcubes::text::note;
use rcubes::theme::space;

use crate::app::{App, Texts};

const PLACES: Texts = ["Places", "Orte", "Emplacements", "Lugares"];
const TITLES: [Texts; 4] = [
    ["Favourites", "Favoriten", "Favoris", "Favoritos"],
    ["Devices", "Geräte", "Appareils", "Dispositivos"],
    ["Servers", "Server", "Serveurs", "Servidores"],
    ["Fixed", "Fest", "Fixe", "Fijo"],
];
const NAMES: [Texts; 7] = [
    ["Music", "Musik", "Musique", "Música"],
    ["Pictures", "Bilder", "Images", "Imágenes"],
    ["Camera", "Kamera", "Appareil photo", "Cámara"],
    ["Archive", "Archiv", "Archives", "Archivo"],
    ["Letters", "Briefe", "Lettres", "Cartas"],
    [
        "Scans of all the old letters from the attic",
        "Scans aller alten Briefe vom Dachboden",
        "Numérisations de toutes les vieilles lettres du grenier",
        "Escaneos de todas las cartas viejas del desván",
    ],
    ["Trash", "Papierkorb", "Corbeille", "Papelera"],
];
const FREE: Texts = ["12 GB free", "12 GB frei", "12 Go libres", "12 GB libres"];
const EJECT: Texts = ["Eject", "Auswerfen", "Éjecter", "Expulsar"];
const FACTS: Texts = ["Facts", "Angaben", "Informations", "Datos"];
const ABOUT: [Texts; 2] = [
    ["General", "Allgemein", "Général", "General"],
    ["Rights", "Rechte", "Droits", "Permisos"],
];
const LABELS: [Texts; 4] = [
    ["Name", "Name", "Nom", "Nombre"],
    ["Place", "Ort", "Emplacement", "Ubicación"],
    ["Owner", "Besitzer", "Propriétaire", "Propietario"],
    ["Permissions", "Zugriff", "Autorisations", "Acceso"],
];
const HELP: Texts = [
    "A click on a heading folds it. Hold it for a moment and let it go on another one to move the section, or press Alt and an arrow.",
    "Ein Klick auf eine Überschrift klappt sie zu. Wer sie kurz hält und auf einer anderen loslässt, verschiebt den Abschnitt. Alt und ein Pfeil tun dasselbe.",
    "Un clic sur un titre le replie. Maintenez-le un instant et relâchez-le sur un autre pour déplacer la section, ou appuyez sur Alt et une flèche.",
    "Un clic en un título lo pliega. Manténgalo un momento y suéltelo sobre otro para mover la sección, o pulse Alt y una flecha.",
];

pub struct State {
    /// The sections in their order, and whether each is open.
    order: Vec<(usize, bool)>,
    here: usize,
    cursor: Chosen<Part<usize, usize>>,
    ejected: bool,
    about: [bool; 2],
    fact: Chosen<Part<usize, String>>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            order: vec![(0, true), (1, true), (2, true), (3, true)],
            here: 5,
            cursor: Chosen::one(Part::Heading(0)),
            ejected: false,
            about: [true, true],
            fact: Chosen::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Place(Event<usize, usize>),
    Fact(Event<usize, String>),
    Eject,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Place(event) => {
                self.cursor = Chosen::one(event.part());
                match event {
                    Event::Open { key, .. } => self.here = key,
                    Event::Fold { section, open } => {
                        for one in &mut self.order {
                            if one.0 == section {
                                one.1 = open;
                            }
                        }
                    }
                    Event::Move { section, place } => {
                        place.bring(&mut self.order, &[section], |one| one.0);
                    }
                    _ => {}
                }
            }
            Message::Fact(event) => {
                self.fact = Chosen::one(event.part());
                if let Event::Fold { section, open } = event {
                    self.about[section] = open;
                }
            }
            Message::Eject => self.ejected = true,
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.sections;
    let place = |key: usize| {
        Row::new(key, app.say(NAMES[key]))
            .icon(Icon::Folder)
            .current(key == state.here)
    };
    let sections = state.order.iter().map(|(section, open)| {
        let rows = match section {
            0 => vec![place(0), place(1)],
            1 if state.ejected => vec![],
            1 => vec![place(2).note(app.say(FREE)).button(
                Icon::Close,
                app.say(EJECT),
                Some(Message::Eject),
            )],
            2 => {
                let server = Row::new(9, "nas.example").label();
                let share = |key| place(key).inner().hint("smb://nas.example/share");
                vec![place(3), server, share(4), share(5)]
            }
            _ => vec![place(6)],
        };
        let one = Section::new(*section, app.say(TITLES[*section]), rows);
        if *section == 3 { one } else { one.open(*open) }
    });
    let bar = Sections::new(app.say(PLACES), sections, &state.cursor)
        .movable()
        .on_event(Message::Place);

    let name = app.say(NAMES[state.here]);
    let [label, place, owner, rights] = LABELS.map(|label| app.say(label));
    let facts = [
        vec![
            Row::fact(label, name),
            Row::fact(place, format!("smb://nas.example/{name}")),
        ],
        vec![
            Row::fact(owner, "anna"),
            Row::fact(rights, "drwxr-xr-x (0755)"),
        ],
    ];
    let facts = facts.into_iter().enumerate().map(|(at, rows)| {
        let title = app.say(ABOUT[at]);
        Section::new(at, title, rows).open(state.about[at])
    });
    let facts = Sections::facts(app.say(FACTS), facts, &state.fact).on_event(Message::Fact);
    let preview = container(text(name)).center(Fill);

    column![
        row![
            container(bar).width(260).height(400),
            container(beneath(preview, Some(facts.into())))
                .width(360)
                .height(540),
        ]
        .spacing(space::LARGE)
        .wrap(),
        note(app.say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(space::MEDIUM)
    .width(Fill)
    .into()
}
