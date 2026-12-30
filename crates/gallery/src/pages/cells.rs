//! A table whose cells are chosen and edited one by one.

use iced::widget::{column, container, text};
use iced::{Element, Fill};
use rcubes::input::{self, Check};
use rcubes::list::Keys;
use rcubes::table::{CellChoice, CellEvent, CellTyping, Cells, Column, Edit, Table, Width};
use rcubes::text::{muted, shortened};
use rcubes::theme::space;

use crate::app::{App, Texts};

const PLANTS: [(Texts, u32, bool); 8] = [
    (["Beans", "Bohnen", "Haricots", "Judías"], 24, true),
    (["Carrots", "Möhren", "Carottes", "Zanahorias"], 120, true),
    (["Leeks", "Lauch", "Poireaux", "Puerros"], 60, false),
    (["Peas", "Erbsen", "Petits pois", "Guisantes"], 48, true),
    (["Radishes", "Radieschen", "Radis", "Rábanos"], 200, true),
    (["Spinach", "Spinat", "Épinards", "Espinacas"], 80, false),
    (["Squash", "Kürbis", "Courges", "Calabazas"], 6, false),
    (["Tomatoes", "Tomaten", "Tomates", "Tomates"], 9, true),
];
const BEDS: Texts = ["Beds", "Beete", "Planches", "Bancales"];
const PLANT: Texts = ["Plant", "Pflanze", "Plante", "Planta"];
const COUNT: Texts = ["Count", "Anzahl", "Nombre", "Cantidad"];
const SOWN: Texts = ["Sown", "Gesät", "Semé", "Sembrado"];
const TYPED: Texts = ["New text", "Neuer Text", "Nouveau texte", "Texto nuevo"];
const WRONG: Texts = [
    "A whole number, please",
    "Bitte eine ganze Zahl",
    "Un nombre entier, s’il vous plaît",
    "Un número entero, por favor",
];
const HOW: Texts = [
    "The arrows go from cell to cell, and typing changes one. With Shift several are chosen, to copy, to empty or to fill them.",
    "Die Pfeile führen von Zelle zu Zelle, und Tippen ändert eine. Mit Umschalt wählt man mehrere, zum Kopieren, Leeren oder Füllen.",
    "Les flèches vont de cellule en cellule, et taper en modifie une. Avec Maj, on en choisit plusieurs pour les copier, les vider ou les remplir.",
    "Las flechas van de celda en celda, y escribir cambia una. Con Mayús se eligen varias para copiarlas, vaciarlas o rellenarlas.",
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Of {
    Plant,
    Count,
    Sown,
}

struct Bed {
    /// The name that somebody gave it.
    name: Option<String>,
    count: u32,
    is_sown: bool,
}

pub struct State {
    beds: Vec<Bed>,
    choice: CellChoice<usize, Of>,
    edit: Option<(usize, Of, String, bool)>,
}

impl Default for State {
    fn default() -> Self {
        let bed = |(_, count, is_sown)| Bed {
            name: None,
            count,
            is_sown,
        };
        Self {
            beds: PLANTS.map(bed).into(),
            choice: CellChoice::one(1, Of::Plant),
            edit: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    /// What is done with a cell, and what stands in it.
    Cell(CellEvent<usize, Of>, String),
    Typing(CellTyping<usize, Of>),
    Sown(usize, bool),
}

impl State {
    fn set(&mut self, row: usize, of: Of, typed: &str) -> bool {
        let bed = &mut self.beds[row];
        match (of, typed.trim().parse()) {
            (Of::Plant, _) => bed.name = Some(typed.to_owned()),
            (Of::Count, Ok(count)) => bed.count = count,
            (Of::Sown, _) if typed.is_empty() => bed.is_sown = false,
            _ => return false,
        }
        true
    }

    fn take(&mut self) -> bool {
        let Some((row, of, typed, by_letter)) = self.edit.take() else {
            return false;
        };
        let is_taken = self.set(row, of, &typed);
        if !is_taken {
            self.edit = Some((row, of, typed, by_letter));
        }
        is_taken
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Cell(event, words) => {
                self.choice.follow(&event);
                match event {
                    CellEvent::Edit {
                        row,
                        column: Of::Sown,
                        ..
                    } => self.beds[row].is_sown = !self.beds[row].is_sown,
                    CellEvent::Edit { row, column, typed } => {
                        let by_letter = typed.is_some();
                        self.edit = Some((row, column, typed.unwrap_or(words), by_letter));
                    }
                    CellEvent::Clear { rows, columns } => {
                        for row in rows {
                            for of in &columns {
                                self.set(row, *of, "");
                            }
                        }
                    }
                    CellEvent::Paste { cells, .. } => {
                        for (row, of, text) in cells {
                            self.set(row, of, &text);
                        }
                    }
                    _ => {}
                }
            }
            Message::Typing(CellTyping::Typed(text)) => {
                if let Some(edit) = &mut self.edit {
                    edit.2 = text;
                }
            }
            Message::Typing(CellTyping::Drop) => self.edit = None,
            Message::Typing(CellTyping::Take { next }) => {
                if self.take() {
                    self.choice = CellChoice::one(next.0, next.1);
                }
            }
            Message::Typing(CellTyping::Left) => {
                self.take();
            }
            Message::Typing(_) => {}
            Message::Sown(row, is_sown) => self.beds[row].is_sown = is_sown,
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.cells;
    let words = move |row: usize, of: &Of| {
        let bed = &state.beds[row];
        match of {
            Of::Plant => match &bed.name {
                Some(name) => name.clone(),
                None => app.say(PLANTS[row].0).to_owned(),
            },
            Of::Count => bed.count.to_string(),
            Of::Sown if bed.is_sown => app.say(SOWN).to_owned(),
            Of::Sown => String::new(),
        }
    };
    let cell = move |row: usize, of: &Of| match of {
        Of::Sown => {
            let on = if state.beds[row].is_sown {
                Check::On
            } else {
                Check::Off
            };
            let tick = input::checkbox("", on, Some(Message::Sown(row, on != Check::On)));
            tick.name(app.say(SOWN)).into()
        }
        Of::Plant => shortened(words(row, of)).into(),
        Of::Count => text(words(row, of)).into(),
    };
    let edit = state.edit.as_ref().map(|(row, of, typed, by_letter)| {
        let is_wrong = *of == Of::Count && typed.trim().parse::<u32>().is_err();
        Edit::new(*row, *of, app.say(TYPED), typed, Message::Typing)
            .at_end(*by_letter)
            .error(is_wrong.then(|| app.say(WRONG)))
    });
    let tell = move |event: CellEvent<usize, Of>| {
        let text = match &event {
            CellEvent::Edit { row, column, .. } => words(*row, column),
            _ => String::new(),
        };
        Message::Cell(event, text)
    };
    let table = Table::new(
        app.say(BEDS),
        Keys::new(state.beds.len(), |row| row),
        state.choice.rows(),
        vec![
            Column::new(Of::Plant, app.say(PLANT), Width::REST),
            Column::new(Of::Count, app.say(COUNT), Width::fixed(90.0)).right(),
            Column::new(Of::Sown, app.say(SOWN), Width::fixed(90.0)),
        ],
        move |row| words(row, &Of::Plant),
        cell,
    )
    .cells(Cells::new(&state.choice, words, tell).edit(edit));
    column![
        text(app.say(HOW)).style(muted),
        container(table).width(Fill).height(300)
    ]
    .spacing(space::LARGE)
    .max_width(480)
    .into()
}
