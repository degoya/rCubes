//! Items that lie freely on a large surface.

use iced::widget::{column, row, text};
use iced::{Element, Fill, Point, Rectangle, Size};
use rcubes::board::{self, Event, Item, Shape, View};
use rcubes::input;
use rcubes::text::note;
use rcubes::theme::{Rgb, space};

use crate::app::{App, Texts};

const LABEL: Texts = [
    "Plan of the garden",
    "Plan des Gartens",
    "Plan du jardin",
    "Plano del jardín",
];
const OVERVIEW: Texts = ["Overview", "Übersicht", "Vue d’ensemble", "Vista general"];
const ALL: Texts = ["Show all", "Alles zeigen", "Tout afficher", "Mostrar todo"];
const CHOSEN: Texts = [
    "Show chosen",
    "Gewähltes zeigen",
    "Afficher la sélection",
    "Mostrar lo elegido",
];
const FULL: Texts = ["100 %", "100 %", "100 %", "100 %"];
const GRID: Texts = [
    "Snap to the grid",
    "Am Raster einrasten",
    "Aligner sur la grille",
    "Ajustar a la cuadrícula",
];
const HELP: Texts = [
    "Drag an item, or a frame around several. The wheel moves the plan, and with Ctrl or Cmd it comes closer. By keyboard: the arrows go from item to item, with Alt they move it, and + and - come closer.",
    "Zieh ein Ding, oder einen Rahmen um mehrere. Das Rad verschiebt den Plan, mit Strg oder Cmd kommt er näher. Mit der Tastatur: Die Pfeile gehen von Ding zu Ding, mit Alt verschieben sie es, + und - ändern den Zoom.",
    "Fais glisser un élément, ou un cadre autour de plusieurs. La molette déplace le plan, avec Ctrl ou Cmd elle le rapproche. Au clavier : les flèches vont d’un élément à l’autre, avec Alt elles le déplacent, + et - changent le zoom.",
    "Arrastra un elemento, o un marco alrededor de varios. La rueda mueve el plano, y con Ctrl o Cmd lo acerca. Con el teclado: las flechas van de un elemento a otro, con Alt lo mueven, y + y - cambian el zoom.",
];

/// The beds with their names, places and colours.
const BEDS: [(Texts, [f32; 4], [u8; 3], Shape); 7] = [
    (
        ["Vegetables", "Gemüse", "Légumes", "Verduras"],
        [0.0, 0.0, 160.0, 100.0],
        [58, 140, 70],
        Shape::Box,
    ),
    (
        ["Pond", "Teich", "Étang", "Estanque"],
        [220.0, 0.0, 140.0, 100.0],
        [50, 120, 190],
        Shape::Round,
    ),
    (
        ["Roses", "Rosen", "Roses", "Rosas"],
        [0.0, 140.0, 120.0, 80.0],
        [190, 70, 60],
        Shape::Box,
    ),
    (
        ["Bees", "Bienen", "Abeilles", "Abejas"],
        [420.0, 20.0, 120.0, 120.0],
        [200, 140, 20],
        Shape::Diamond,
    ),
    (
        ["Shed", "Schuppen", "Cabane", "Cobertizo"],
        [180.0, 160.0, 100.0, 80.0],
        [120, 100, 90],
        Shape::Box,
    ),
    (
        ["Compost", "Kompost", "Compost", "Compost"],
        [320.0, 180.0, 100.0, 60.0],
        [120, 100, 90],
        Shape::Box,
    ),
    (
        ["Herbs", "Kräuter", "Herbes", "Hierbas"],
        [480.0, 180.0, 100.0, 60.0],
        [58, 140, 70],
        Shape::Box,
    ),
];

pub struct State {
    places: Vec<Rectangle>,
    chosen: Vec<usize>,
    view: View,
    snaps: bool,
}

impl Default for State {
    fn default() -> Self {
        let places = BEDS.map(|(_, [x, y, width, height], ..)| {
            Rectangle::new(Point::new(x, y), Size::new(width, height))
        });
        Self {
            view: board::around(places).map_or(View::START, View::Fit),
            places: places.to_vec(),
            chosen: vec![0],
            snaps: true,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Board(Event<usize>),
    View(View),
    Snaps(bool),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Board(Event::View(view)) | Message::View(view) => self.view = view,
            Message::Board(Event::Choose(chosen)) => self.chosen = chosen,
            Message::Board(Event::Change(change)) => {
                for one in change.items {
                    self.places[one.item] = one.place;
                }
            }
            Message::Board(_) => {}
            Message::Snaps(snaps) => self.snaps = snaps,
        }
    }

    fn chosen(&self) -> Option<View> {
        let chosen = self.chosen.iter().map(|key| self.places[*key]);
        board::around(chosen).map(View::Fit)
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.board;
    let items = BEDS.iter().zip(&state.places).enumerate();
    let items = items.map(|(key, ((name, _, color, shape), place))| {
        // fixed-colour: they belong to the plants, not to the look
        let color = Rgb(*color);
        Item::new(key, app.say(*name), *place)
            .color(color)
            .shape(*shape)
    });
    let plan = board::board(app.say(LABEL), state.view, items)
        .chosen(state.chosen.iter().copied())
        .grid(20.0, true)
        .snapping(state.snaps)
        .overview(app.say(OVERVIEW))
        .on_event(Message::Board)
        .height(380);
    let all = board::around(state.places.iter().copied()).map(View::Fit);
    let zoom = state.view.zoom().unwrap_or(1.0);
    let buttons = row![
        input::button(app.say(ALL), all.map(Message::View)),
        input::button(app.say(CHOSEN), state.chosen().map(Message::View)),
        input::button(app.say(FULL), Some(Message::View(state.view.at_zoom(1.0)))),
        text(format!("{:.0} %", zoom * 100.0)),
        input::switch(
            app.say(GRID),
            state.snaps,
            Some(Message::Snaps(!state.snaps))
        ),
    ]
    .spacing(space::MEDIUM)
    .align_y(iced::Center)
    .wrap();
    column![
        buttons,
        plan,
        note(app.say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(space::MEDIUM)
    .width(Fill)
    .into()
}
