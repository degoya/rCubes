//! A window in areas, whose pages are dragged to where somebody wants them.

use iced::widget::{column, container, responsive, row, scrollable, text};
use iced::{Element, Fill};
use rcubes::dock::{Areas, Edge, Grid, GridEvent, To};
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::list::{self, Arrows, Chosen, Keys, List};
use rcubes::tabs::Tab;
use rcubes::text::{note, shortened};
use rcubes::theme::space;

use crate::app::{App, Texts};

/// The least width of the three areas.
const NARROW: f32 = 520.0;

const AREAS: Texts = ["Areas", "Bereiche", "Zones", "Áreas"];
const TABBED: Texts = [
    "The middle takes a tab",
    "Die Mitte nimmt einen Tab auf",
    "Le centre reçoit un onglet",
    "El centro recibe una pestaña",
];
const AGAIN: Texts = [
    "Open all pages",
    "Alle Seiten öffnen",
    "Ouvrir toutes les pages",
    "Abrir todas las páginas",
];
const CLOSE: Texts = ["Close", "Schließen", "Fermer", "Cerrar"];
const ENLARGE: Texts = ["Enlarge", "Vergrößern", "Agrandir", "Ampliar"];
const MORE: Texts = [
    "All tabs",
    "Alle Tabs",
    "Tous les onglets",
    "Todas las pestañas",
];
const WORDS: Texts = [
    "Drag a tab to an edge, to the middle of another area or between its tabs.",
    "Einen Tab an einen Rand, in die Mitte eines anderen Bereichs oder zwischen dessen Tabs ziehen.",
    "Faites glisser un onglet vers un bord, au centre d’une autre zone ou entre ses onglets.",
    "Arrastre una pestaña a un borde, al centro de otra área o entre sus pestañas.",
];
const NOTHING: Texts = [
    "No page is open.",
    "Keine Seite ist offen.",
    "Aucune page n’est ouverte.",
    "No hay ninguna página abierta.",
];
const HELP: Texts = [
    "With the keyboard on a tab, Shift+Ctrl and an arrow move its page, and Shift+Ctrl+Enter enlarges its area. The borders move with the arrows.",
    "Ist die Tastatur auf einem Tab, bewegen Umschalt+Strg und ein Pfeil seine Seite, und Umschalt+Strg+Enter vergrößert den Bereich. Die Grenzen gehen mit den Pfeilen.",
    "Avec le clavier sur un onglet, Maj+Ctrl et une flèche déplacent sa page, et Maj+Ctrl+Entrée agrandit sa zone. Les flèches déplacent les limites.",
    "Con el teclado en una pestaña, Mayús+Ctrl y una flecha mueven su página, y Mayús+Ctrl+Intro amplía su área. Las flechas mueven los límites.",
];
/// The names in the list, with their numbers.
const FILE: Texts = ["File", "Datei", "Fichier", "Archivo"];
const COUNT: usize = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Files,
    Notes,
    Preview,
    History,
}

const PAGES: [Page; 4] = [Page::Files, Page::Notes, Page::Preview, Page::History];

impl Page {
    fn name(self) -> Texts {
        match self {
            Self::Files => ["Files", "Dateien", "Fichiers", "Archivos"],
            Self::Notes => ["Notes", "Notizen", "Notes", "Notas"],
            Self::Preview => ["Preview", "Vorschau", "Aperçu", "Vista previa"],
            Self::History => ["History", "Verlauf", "Historique", "Historial"],
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Files => Icon::Folder,
            Self::Notes => Icon::Edit,
            Self::Preview => Icon::Picture,
            Self::History => Icon::History,
        }
    }
}

pub struct State {
    areas: Areas<Page>,
    tabbed: bool,
    file: Chosen<usize>,
}

impl Default for State {
    fn default() -> Self {
        let mut areas = Areas::new(Page::Files);
        areas.put(Page::Preview, &To::Beside(Page::Files, Edge::Right));
        areas.put(Page::History, &To::Beside(Page::Preview, Edge::Bottom));
        areas.put(Page::Notes, &To::Tab(Page::Preview, 1));
        Self {
            areas,
            tabbed: true,
            file: Chosen::one(1),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Grid(GridEvent<Page>),
    Tabbed(bool),
    Again,
    File(list::Event<usize>),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Grid(event) => {
                self.areas.follow(&event);
            }
            Message::Tabbed(tabbed) => self.tabbed = tabbed,
            Message::Again => {
                for page in PAGES {
                    self.areas.open(page);
                }
            }
            Message::File(event) => {
                let keys = Keys::new(COUNT, |row| row);
                self.file.follow(&event, Arrows::Choose, &keys);
            }
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.grid;
    let switches = row![
        input::switch(
            app.say(TABBED),
            state.tabbed,
            Some(Message::Tabbed(!state.tabbed))
        ),
        input::button(app.say(AGAIN), Some(Message::Again)),
    ];

    // Three areas beside and below each other need some room. Without it the page goes to the side.
    let areas = responsive(move |size| {
        let areas = container(areas(app)).height(400);
        if size.width >= NARROW {
            return areas.into();
        }
        scrollable(areas.width(NARROW)).horizontal().into()
    });
    column![
        switches.spacing(space::LARGE).align_y(iced::Center).wrap(),
        container(areas).height(400),
        note(app.say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(space::MEDIUM)
    .width(Fill)
    .into()
}

fn areas(app: &App) -> Element<'_, Message> {
    let state = &app.pages.grid;
    let tab = |page: &Page| Tab::new(*page, app.say(page.name())).icon(page.icon());
    let page = |page: &Page| match page {
        Page::Files => {
            let name = |row: usize| format!("{} {}", app.say(FILE), row + 1);
            let keys = Keys::new(COUNT, |row| row);
            let list = List::new(app.say(Page::Files.name()), keys, &state.file, name, {
                move |row| shortened(name(row)).into()
            });
            list.single().on_event(Message::File).into()
        }
        _ => text(app.say(WORDS)).into(),
    };
    if state.areas.is_empty() {
        container(text(app.say(NOTHING))).center(Fill).into()
    } else {
        let grid = Grid::new(app.say(AREAS), &state.areas, tab, page, Message::Grid)
            .close(app.say(CLOSE))
            .enlarge(app.say(ENLARGE))
            .more(app.say(MORE));
        if state.tabbed { grid.tabbed() } else { grid }.into()
    }
}
