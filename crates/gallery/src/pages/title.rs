//! A title bar that acts on the window of the gallery.

use iced::widget::{column, container, row};
use iced::{Element, Fill, Task, window};
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::tabs::{Tab, Tabs};
use rcubes::text::{note, shortened};
use rcubes::theme::space;
use rcubes::title::{Control, TitleEvent, Words, title_bar, window_frame};

use crate::app::{App, Texts};

const TITLE: Texts = ["Garden", "Garten", "Jardin", "Jardín"];
const WINDOW: Texts = ["Window", "Fenster", "Fenêtre", "Ventana"];
const MINIMIZE: Texts = ["Minimize", "Minimieren", "Réduire", "Minimizar"];
const MAXIMIZE: Texts = ["Maximize", "Maximieren", "Agrandir", "Maximizar"];
const RESTORE: Texts = ["Restore", "Wiederherstellen", "Restaurer", "Restaurar"];
const CLOSE: Texts = ["Close", "Schließen", "Fermer", "Cerrar"];
const FRAME: Texts = [
    "This window has the frame of the system",
    "Dieses Fenster hat den Rahmen des Systems",
    "Cette fenêtre a le cadre du système",
    "Esta ventana tiene el marco del sistema",
];
const LEFT: Texts = [
    "Buttons at the left",
    "Knöpfe links",
    "Boutons à gauche",
    "Botones a la izquierda",
];
const TABS: Texts = [
    "Tabs in place of the title",
    "Tabs statt des Titels",
    "Onglets à la place du titre",
    "Pestañas en lugar del título",
];
const HELP: Texts = [
    "The bar and the edges below act on this window: drag it at a free place, or click there twice.",
    "Die Leiste und die Ränder unten steuern dieses Fenster: an einer freien Stelle ziehen oder dort doppelt klicken.",
    "La barre et les bords ci-dessous agissent sur cette fenêtre : faites glisser un endroit libre ou double-cliquez dessus.",
    "La barra y los bordes de abajo actúan sobre esta ventana: arrastre un lugar libre o haga doble clic en él.",
];
const CLOSED: Texts = [
    "Close was pressed. The gallery stays open.",
    "Schließen wurde gedrückt. Die Galerie bleibt offen.",
    "Fermer a été actionné. La galerie reste ouverte.",
    "Se pulsó Cerrar. La galería sigue abierta.",
];
const BEDS: Texts = ["Beds", "Beete", "Parterres", "Arriates"];
const SEEDS: Texts = ["Seeds", "Samen", "Graines", "Semillas"];
const PAGE: Texts = [
    "Twelve beds, three of them empty.",
    "Zwölf Beete, drei davon leer.",
    "Douze parterres, dont trois vides.",
    "Doce arriates, tres de ellos vacíos.",
];

#[derive(Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a switch of the page"
)]
pub struct State {
    maximized: bool,
    /// The frame of the system is gone.
    bare: bool,
    left: bool,
    tabs: bool,
    seeds: bool,
    closed: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    Title(TitleEvent),
    Maximized(bool),
    Frame,
    Left,
    Tabs,
    Tab(bool),
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Title(TitleEvent::Close) => self.closed = true,
            Message::Title(event) => {
                self.closed = false;
                return window::latest().and_then(move |id| match event {
                    TitleEvent::Drag => window::drag(id),
                    TitleEvent::Menu => window::show_system_menu(id),
                    TitleEvent::Minimize => window::minimize(id, true),
                    TitleEvent::Maximize => window::toggle_maximize(id)
                        .chain(window::is_maximized(id).map(Message::Maximized)),
                    TitleEvent::Resize(edge) => window::drag_resize(id, edge),
                    _ => Task::none(),
                });
            }
            Message::Maximized(maximized) => self.maximized = maximized,
            Message::Frame => {
                self.bare = !self.bare;
                return window::latest().and_then(window::toggle_decorations);
            }
            Message::Left => self.left = !self.left,
            Message::Tabs => self.tabs = !self.tabs,
            Message::Tab(seeds) => self.seeds = seeds,
        }
        Task::none()
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.title;
    let switches = row![
        input::switch(app.say(FRAME), !state.bare, Some(Message::Frame)),
        input::switch(app.say(LEFT), state.left, Some(Message::Left)),
        input::switch(app.say(TABS), state.tabs, Some(Message::Tabs)),
    ];
    let words = Words {
        bar: app.say(WINDOW).into(),
        minimize: app.say(MINIMIZE).into(),
        maximize: app.say(MAXIMIZE).into(),
        restore: app.say(RESTORE).into(),
        close: app.say(CLOSE).into(),
    };
    let all = [Control::Minimize, Control::Maximize, Control::Close];
    let back = [Control::Close, Control::Minimize, Control::Maximize];
    let (left, right): (&[_], &[_]) = if state.left {
        (&back, &[])
    } else {
        (&[], &all)
    };
    let mut bar = title_bar(app.say(TITLE), words, Message::Title)
        .icon(Icon::Folder)
        .controls(left, right)
        .room(0.0)
        .maximized(state.maximized);
    if state.tabs {
        let all = [(false, BEDS), (true, SEEDS)];
        let all = all.map(|(key, name)| Tab::new(key, app.say(name)));
        bar = bar.content(Tabs::new(
            app.say(TITLE),
            all.into(),
            state.seeds,
            Message::Tab,
        ));
    }
    let said = app.say(if state.closed { CLOSED } else { PAGE });
    let page = container(shortened(said)).padding(space::LARGE);
    let window = window_frame(column![bar, page.height(Fill)], Message::Title);
    column![
        switches.spacing(space::LARGE).wrap(),
        container(window).height(160),
        note(app.say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(space::MEDIUM)
    .width(Fill)
    .into()
}
