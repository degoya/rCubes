//! A table whose rows stand in each other, chosen as rows or cell by cell.

use std::collections::BTreeSet;

use iced::widget::{column, container, text};
use iced::{Element, Fill};
use rcubes::input::{self, Check};
use rcubes::list::{Arrows, Chosen, Event, Keys};
use rcubes::table::{CellChoice, CellEvent, CellTyping, Cells, Column, Edit, Table, Width};
use rcubes::text::shortened;
use rcubes::theme::space;
use rcubes::tree::{Level, open_rows};

use crate::app::{App, Texts};

/// What it is, how deep it stands, and how many days it takes.
const WORK: [(Texts, usize, u32); 9] = [
    (["House", "Haus", "Maison", "Casa"], 0, 95),
    (["Ground", "Boden", "Sol", "Suelo"], 1, 20),
    (["Roof", "Dach", "Toit", "Tejado"], 1, 32),
    (["Beams", "Balken", "Poutres", "Vigas"], 2, 14),
    (["Tiles", "Ziegel", "Tuiles", "Tejas"], 2, 18),
    (["Windows", "Fenster", "Fenêtres", "Ventanas"], 1, 9),
    (["Garden", "Garten", "Jardin", "Jardín"], 0, 12),
    (["Fence", "Zaun", "Clôture", "Valla"], 1, 4),
    (["Trees", "Bäume", "Arbres", "Árboles"], 1, 3),
];
const PLAN: Texts = ["Work", "Arbeit", "Travaux", "Trabajo"];
const DAYS: Texts = ["Days", "Tage", "Jours", "Días"];
const SINGLE: Texts = [
    "Choose single cells",
    "Einzelne Zellen wählen",
    "Choisir des cellules",
    "Elegir celdas",
];
const TYPED: Texts = ["New text", "Neuer Text", "Nouveau texte", "Texto nuevo"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Of {
    Work,
    Days,
}

pub struct State {
    open: BTreeSet<usize>,
    chosen: Chosen<usize>,
    cells: CellChoice<usize, Of>,
    has_cells: bool,
    /// The names and the days that somebody typed.
    typed: Vec<[Option<String>; 2]>,
    edit: Option<(usize, Of, String, bool)>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            open: [0, 2].into(),
            chosen: Chosen::one(2),
            cells: CellChoice::one(2, Of::Work),
            has_cells: false,
            typed: vec![[None, None]; WORK.len()],
            edit: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Row(Event<usize>),
    /// What is done with a cell, and what stands in it.
    Cell(CellEvent<usize, Of>, String),
    Typing(CellTyping<usize, Of>),
    HasCells(bool),
}

impl State {
    fn shown(&self) -> Vec<usize> {
        open_rows(WORK.len(), |at| WORK[at].1, |at| self.open.contains(&at))
    }

    fn set(&mut self, row: usize, of: Of, text: String) {
        self.typed[row][of as usize] = Some(text);
    }

    fn take(&mut self) {
        if let Some((row, of, text, _)) = self.edit.take() {
            self.set(row, of, text);
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Row(event) => {
                let shown = self.shown();
                let keys = Keys::new(shown.len(), |row| shown[row]);
                self.chosen.follow(&event, Arrows::Choose, &keys);
                match event {
                    Event::Turn { key, open: true } => {
                        self.open.insert(key);
                    }
                    Event::Turn { key, open: false } => {
                        self.open.remove(&key);
                    }
                    _ => {}
                }
            }
            Message::Cell(event, words) => {
                self.cells.follow(&event);
                match event {
                    CellEvent::Edit { row, column, typed } => {
                        let by_letter = typed.is_some();
                        self.edit = Some((row, column, typed.unwrap_or(words), by_letter));
                    }
                    CellEvent::Clear { rows, columns } => {
                        for row in rows {
                            for of in &columns {
                                self.set(row, *of, String::new());
                            }
                        }
                    }
                    CellEvent::Paste { cells, .. } => {
                        for (row, of, text) in cells {
                            self.set(row, of, text);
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
                self.take();
                self.cells = CellChoice::one(next.0, next.1);
            }
            Message::Typing(CellTyping::Left) => self.take(),
            Message::Typing(_) => {}
            Message::HasCells(has_cells) => {
                self.take();
                self.has_cells = has_cells;
            }
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.nested;
    let shown = state.shown();
    let at = {
        let shown = shown.clone();
        move |row: usize| shown[row]
    };
    let of_key = move |key: usize, of: Of| match (&state.typed[key][of as usize], of) {
        (Some(text), _) => text.clone(),
        (None, Of::Work) => app.say(WORK[key].0).to_owned(),
        (None, Of::Days) => WORK[key].2.to_string(),
    };
    let words = {
        let at = at.clone();
        move |row: usize, of: &Of| of_key(at(row), *of)
    };
    let (names, cells, levels) = (words.clone(), words.clone(), at.clone());
    let has_more = |at: usize| WORK.get(at + 1).is_some_and(|next| next.1 > WORK[at].1);
    let chosen = if state.has_cells {
        state.cells.rows()
    } else {
        &state.chosen
    };
    let mut table = Table::new(
        app.say(PLAN),
        Keys::new(shown.len(), at),
        chosen,
        vec![
            Column::new(Of::Work, app.say(PLAN), Width::REST),
            Column::new(Of::Days, app.say(DAYS), Width::fixed(80.0)).right(),
        ],
        move |row| names(row, &Of::Work),
        move |row, of| match of {
            Of::Work => shortened(cells(row, of)).into(),
            Of::Days => text(cells(row, of)).into(),
        },
    )
    .tree(move |row| {
        let at = levels(row);
        Level {
            depth: WORK[at].1,
            open: has_more(at).then(|| state.open.contains(&at)),
        }
    })
    .on_event(Message::Row);
    if state.has_cells {
        let edit = state.edit.as_ref().map(|(row, of, typed, by_letter)| {
            Edit::new(*row, *of, app.say(TYPED), typed, Message::Typing).at_end(*by_letter)
        });
        let tell = move |event: CellEvent<usize, Of>| {
            let text = match &event {
                CellEvent::Edit { row, column, .. } => of_key(*row, *column),
                _ => String::new(),
            };
            Message::Cell(event, text)
        };
        table = table.cells(Cells::new(&state.cells, words, tell).edit(edit));
    }
    let on = if state.has_cells {
        Check::On
    } else {
        Check::Off
    };
    column![
        input::checkbox(
            app.say(SINGLE),
            on,
            Some(Message::HasCells(!state.has_cells))
        ),
        container(table).width(Fill).height(320)
    ]
    .spacing(space::LARGE)
    .max_width(480)
    .into()
}
