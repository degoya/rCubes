//! Numbers as lines, areas and bars.

use iced::widget::{column, row};
use iced::{Element, Fill};
use rcubes::chart::{self, Chart, Series, Values};
use rcubes::input;
use rcubes::text::note;
use rcubes::theme::space;

use crate::app::{App, Texts};

const KIND: Texts = ["Kind", "Art", "Type", "Tipo"];
const LABEL: Texts = [
    "Water in the garden",
    "Wasser im Garten",
    "L’eau au jardin",
    "Agua en el jardín",
];
const NAMES: [Texts; 3] = [
    ["Rain", "Regen", "Pluie", "Lluvia"],
    ["Well", "Brunnen", "Puits", "Pozo"],
    ["Pond", "Teich", "Étang", "Estanque"],
];
const WEEK: Texts = ["Week", "Woche", "Semaine", "Semana"];
const ADD: Texts = [
    "Add a week",
    "Eine Woche mehr",
    "Ajouter une semaine",
    "Añadir una semana",
];
const HELP: Texts = [
    "The pointer or the arrows go from week to week. A name above the chart hides its numbers. In week 5 nobody measured the well.",
    "Zeiger und Pfeile gehen von Woche zu Woche. Ein Name über dem Diagramm blendet seine Zahlen aus. In Woche 5 hat niemand den Brunnen gemessen.",
    "Le pointeur ou les flèches vont de semaine en semaine. Un nom au-dessus du graphique masque ses nombres. En semaine 5, personne n’a mesuré le puits.",
    "El puntero o las flechas van de semana en semana. Un nombre sobre el gráfico oculta sus números. En la semana 5 nadie midió el pozo.",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Lines,
    Areas,
    Bars,
    Stacked,
}

impl Kind {
    const ALL: [Self; 4] = [Self::Lines, Self::Areas, Self::Bars, Self::Stacked];

    fn name(self) -> Texts {
        match self {
            Self::Lines => ["Lines", "Linien", "Lignes", "Líneas"],
            Self::Areas => ["Areas", "Flächen", "Aires", "Áreas"],
            Self::Bars => ["Bars", "Balken", "Barres", "Barras"],
            Self::Stacked => ["Stacked", "Gestapelt", "Empilées", "Apiladas"],
        }
    }
}

pub struct State {
    kind: Kind,
    values: [Values; 3],
    hidden: [bool; 3],
}

impl Default for State {
    fn default() -> Self {
        Self {
            kind: Kind::Lines,
            values: [
                Values::new([12.0, 18.0, 9.0, 22.0, 26.0, 17.0, 14.0, 20.0]),
                Values::new([30.0, 28.0, 31.0, 27.0, f64::NAN, 25.0, 29.0, 33.0]),
                Values::new([6.0, 7.5, 5.0, 8.0, 11.0, 10.0, 9.0, 12.5]),
            ],
            hidden: [false; 3],
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Kind(Kind),
    Toggle(usize),
    Add,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Kind(kind) => self.kind = kind,
            Message::Toggle(series) => self.hidden[series] = !self.hidden[series],
            Message::Add => {
                for (values, by) in self.values.iter_mut().zip([7, 5, 3]) {
                    let week = u32::try_from(values.end()).unwrap_or(0);
                    values.push(f64::from(8 + week * by % 23));
                }
            }
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.chart;
    let kinds = Kind::ALL.map(|kind| (kind, app.say(kind.name())));
    let kinds = input::segments(app.say(KIND), kinds, Some(state.kind)).on_choose(Message::Kind);
    let add = input::button(app.say(ADD), Some(Message::Add));
    let series = (0..3)
        .map(|at| Series::new(app.say(NAMES[at]), &state.values[at]).shown(!state.hidden[at]));
    let label = app.say(LABEL);
    let chart: Chart<'_, Message> = match state.kind {
        Kind::Lines => chart::lines(label, series),
        Kind::Areas => chart::areas(label, series),
        Kind::Bars => chart::bars(label, series),
        Kind::Stacked => chart::stacked(label, series),
    };
    let chart = chart
        .names(|week| format!("{} {}", app.say(WEEK), week + 1))
        .words(|value| format!("{value} l"))
        .on_toggle(Message::Toggle);
    column![
        row![kinds, add]
            .spacing(space::LARGE)
            .align_y(iced::Center)
            .wrap(),
        chart,
        note(app.say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(space::MEDIUM)
    .width(Fill)
    .into()
}
