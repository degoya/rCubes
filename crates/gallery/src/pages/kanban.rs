//! Tasks in columns, to drag from one to the next.

use iced::widget::{column, container, row, space as gap};
use iced::{Element, Fill};
use rcubes::input::switch;
use rcubes::kanban::{Change, Event, Kanban, Lane, Words};
use rcubes::list::Keys;
use rcubes::text::{Size, muted, note, shortened};
use rcubes::theme::space;

use crate::app::{App, Texts};

const LABEL: Texts = ["Tasks", "Aufgaben", "Tâches", "Tareas"];
const LANES: [Texts; 4] = [
    ["Open", "Offen", "À faire", "Pendiente"],
    ["In work", "In Arbeit", "En cours", "En curso"],
    ["To check", "Zu prüfen", "À vérifier", "Por revisar"],
    ["Done", "Fertig", "Terminé", "Hecho"],
];
const TASKS: [Texts; 8] = [
    [
        "Paint the door",
        "Tür streichen",
        "Peindre la porte",
        "Pintar la puerta",
    ],
    [
        "Order the tiles",
        "Fliesen bestellen",
        "Commander le carrelage",
        "Pedir los azulejos",
    ],
    [
        "Measure the kitchen",
        "Küche ausmessen",
        "Mesurer la cuisine",
        "Medir la cocina",
    ],
    [
        "Clean the gutter",
        "Dachrinne reinigen",
        "Nettoyer la gouttière",
        "Limpiar el canalón",
    ],
    [
        "Fix the lamp",
        "Lampe reparieren",
        "Réparer la lampe",
        "Arreglar la lámpara",
    ],
    [
        "Plant the hedge",
        "Hecke pflanzen",
        "Planter la haie",
        "Plantar el seto",
    ],
    [
        "Call the plumber",
        "Klempner anrufen",
        "Appeler le plombier",
        "Llamar al fontanero",
    ],
    [
        "Sort the tools",
        "Werkzeug sortieren",
        "Trier les outils",
        "Ordenar las herramientas",
    ],
];
const PLACES: Texts = ["Room", "Raum", "Pièce", "Sala"];
const FOLD: Texts = ["Fold", "Einklappen", "Replier", "Plegar"];
const UNFOLD: Texts = ["Unfold", "Ausklappen", "Déplier", "Desplegar"];
const OVER: Texts = [
    "More than planned",
    "Mehr als geplant",
    "Plus que prévu",
    "Más de lo previsto",
];
const EMPTY: Texts = [
    "Nothing here",
    "Hier ist nichts",
    "Rien ici",
    "Aquí no hay nada",
];
const STRICT: Texts = [
    "Nothing goes into Done without a check",
    "Nichts wird ohne Prüfung fertig",
    "Rien n’est terminé sans vérification",
    "Nada se da por hecho sin revisar",
];
const NOW_IN: Texts = [
    "is now in",
    "ist jetzt in",
    "est maintenant dans",
    "está ahora en",
];
const HELP: Texts = [
    "Drag the cards, or press Alt and an arrow. Left and Right go to the next column.",
    "Karten ziehen, oder Alt und einen Pfeil drücken. Links und Rechts gehen in die nächste Spalte.",
    "Glissez les cartes, ou appuyez sur Alt et une flèche. Gauche et Droite vont à la colonne voisine.",
    "Arrastre las tarjetas, o pulse Alt y una flecha. Izquierda y Derecha van a la columna de al lado.",
];

struct Column {
    at: usize,
    tasks: Vec<usize>,
    open: bool,
}

pub struct State {
    columns: Vec<Column>,
    /// What the board knows itself.
    board: rcubes::kanban::State<usize, usize>,
    strict: bool,
}

impl Default for State {
    fn default() -> Self {
        let tasks = [vec![0, 1, 2], vec![3, 4, 5], vec![6], vec![7]];
        let columns = tasks.into_iter().enumerate();
        let columns = columns.map(|(at, tasks)| Column {
            at,
            tasks,
            open: at != 3,
        });
        Self {
            columns: columns.collect(),
            board: rcubes::kanban::State::default(),
            strict: false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    /// What happened, and the language for what is said of it.
    Board(usize, Event<usize, usize>),
    Strict,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Strict => self.strict = !self.strict,
            Message::Board(language, event) => match self.board.update(event) {
                Some(Change::Move(to)) => {
                    let columns = &mut self.columns;
                    let (name, key) = (|one: &Column| one.at, |task: &usize| *task);
                    if !to.bring(columns, name, |one| &mut one.tasks, key) {
                        return;
                    }
                    let [task, lane] = [TASKS[to.card], LANES[to.to]].map(|texts| texts[language]);
                    self.board
                        .tell(format!("{task} {} {lane}", NOW_IN[language]));
                }
                Some(Change::Fold { lane, open }) => self.columns[lane].open = open,
                _ => {}
            },
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.kanban;
    let language = app.language;
    let own = |texts: Texts| app.say(texts).to_owned();
    let words = Words {
        fold: [own(FOLD), own(UNFOLD)],
        over: own(OVER),
        empty: own(EMPTY),
    };
    let lanes = state.columns.iter().map(|one| {
        let lane = Lane::new(one.at, app.say(LANES[one.at]), Keys::from(&one.tasks[..]));
        lane.open(one.open).limit((one.at == 1).then_some(2))
    });
    let board = Kanban::new(
        app.say(LABEL),
        words,
        lanes,
        &state.board,
        |task| app.say(TASKS[*task]).to_owned(),
        |task| {
            let place = format!("{} {}", app.say(PLACES), task % 3 + 1);
            column![
                shortened(app.say(TASKS[*task])),
                shortened(place).size(Size::Note).style(muted),
            ]
            .into()
        },
        move |event| Message::Board(language, event),
    );
    // Only from the column before it.
    let may = |task: &usize, lane: &usize| {
        !state.strict || *lane != 3 || state.columns[2].tasks.contains(task)
    };
    column![
        container(board.may(may)).height(340),
        row![
            switch(app.say(STRICT), state.strict, Some(Message::Strict)),
            gap().width(Fill),
        ],
        note(app.say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(space::MEDIUM)
    .width(Fill)
    .into()
}
