//! The bars at the edges of a window: tools, places, how things stand.

use iced::widget::{column, container, row, text};
use iced::{Element, Theme};
use rcubes::float::{Entry, Menu};
use rcubes::icon::Icon;
use rcubes::input::{self, Kind};
use rcubes::list::{Arrows, Chosen, Event, Hand, Keys, List};
use rcubes::notice::Kind as How;
use rcubes::rail::{Place, rail};
use rcubes::status::{state, status_bar};
use rcubes::text::heading;
use rcubes::theme::{Colors, Density, Role, space};
use rcubes::toolbar::{Tool, Toolbar, toolbar};

use crate::app::{App, Texts};

const TOOLS: Texts = [
    "Toolbar",
    "Werkzeugleiste",
    "Barre d’outils",
    "Barra de herramientas",
];
const NARROW: Texts = [
    "With little room, and framed",
    "Mit wenig Platz und gerahmt",
    "Avec peu de place et encadrée",
    "Con poco espacio y con marco",
];
const LARGE: Texts = [
    "With large icons",
    "Mit großen Symbolen",
    "Avec de grandes icônes",
    "Con iconos grandes",
];
const MORE: Texts = [
    "More tools",
    "Weitere Werkzeuge",
    "Autres outils",
    "Más herramientas",
];
const NEW: Texts = ["New", "Neu", "Nouveau", "Nuevo"];
const OPEN: Texts = ["Open", "Öffnen", "Ouvrir", "Abrir"];
const SAVE: Texts = ["Save", "Speichern", "Enregistrer", "Guardar"];
const WAYS: Texts = [
    "Other ways to save",
    "Anders speichern",
    "Enregistrer autrement",
    "Guardar de otro modo",
];
const ALL: Texts = [
    "Save all",
    "Alle speichern",
    "Tout enregistrer",
    "Guardar todo",
];
const COPY: Texts = [
    "Save a copy",
    "Kopie speichern",
    "Enregistrer une copie",
    "Guardar una copia",
];
const SMALL: Texts = [
    "Small rows",
    "Kleine Zeilen",
    "Petites lignes",
    "Filas pequeñas",
];
const SORT: Texts = ["Sort", "Sortieren", "Trier", "Ordenar"];
const BY: [Texts; 2] = [
    ["By name", "Nach Name", "Par nom", "Por nombre"],
    ["By date", "Nach Datum", "Par date", "Por fecha"],
];
const LOCK: Texts = ["Lock", "Sperren", "Verrouiller", "Bloquear"];
const HELP: Texts = ["Help", "Hilfe", "Aide", "Ayuda"];
const ARRANGE: Texts = ["Arrange…", "Anordnen…", "Organiser…", "Organizar…"];
const ABOUT: Texts = [
    "About the bar",
    "Zur Leiste",
    "À propos de la barre",
    "Sobre la barra",
];

const PLACES: Texts = [
    "Navigation bar and a toolbar from the top to the bottom",
    "Navigationsleiste und eine Werkzeugleiste von oben nach unten",
    "Barre de navigation et une barre d’outils de haut en bas",
    "Barra de navegación y una barra de herramientas de arriba abajo",
];
const MORE_PLACES: Texts = [
    "More places",
    "Weitere Bereiche",
    "Autres lieux",
    "Más lugares",
];
const PLACE: [(Icon, Texts); 5] = [
    (Icon::Folder, ["Files", "Dateien", "Fichiers", "Archivos"]),
    (Icon::Search, ["Search", "Suche", "Recherche", "Buscar"]),
    (Icon::Calendar, ["Dates", "Termine", "Dates", "Fechas"]),
    (Icon::User, ["People", "Personen", "Personnes", "Personas"]),
    (
        Icon::Settings,
        ["Settings", "Einstellungen", "Réglages", "Ajustes"],
    ),
];
const FOUND: Texts = [
    "new results",
    "neue Treffer",
    "nouveaux résultats",
    "resultados nuevos",
];

const PUT: Texts = [
    "Letters that can be put onto a place",
    "Briefe, die sich auf einen Bereich ziehen lassen",
    "Lettres à déposer sur un lieu",
    "Cartas que se pueden soltar en un lugar",
];
const LETTERS: [Texts; 3] = [
    [
        "Meeting on Friday",
        "Treffen am Freitag",
        "Réunion vendredi",
        "Reunión el viernes",
    ],
    [
        "Summer party",
        "Sommerfest",
        "Fête d’été",
        "Fiesta de verano",
    ],
    ["A bill", "Eine Rechnung", "Une facture", "Una factura"],
];

const STATUS: Texts = [
    "Status bar",
    "Statusleiste",
    "Barre d’état",
    "Barra de estado",
];
const STATES: Texts = ["States", "Zustände", "États", "Estados"];
const SAID: [(How, Texts); 4] = [
    (
        How::Success,
        ["Connected", "Verbunden", "Connecté", "Conectado"],
    ),
    (
        How::Info,
        [
            "Reading the folder",
            "Liest den Ordner",
            "Lecture du dossier",
            "Leyendo la carpeta",
        ],
    ),
    (
        How::Warning,
        [
            "The disk is nearly full",
            "Der Datenträger ist fast voll",
            "Le disque est presque plein",
            "El disco está casi lleno",
        ],
    ),
    (
        How::Danger,
        [
            "Not connected",
            "Nicht verbunden",
            "Non connecté",
            "Sin conexión",
        ],
    ),
];
const LONG: Texts = [
    "Connected, 1204 files in 31 folders, 17 of them changed since yesterday evening",
    "Verbunden, 1204 Dateien in 31 Ordnern, 17 davon seit gestern Abend geändert",
    "Connecté, 1204 fichiers dans 31 dossiers, dont 17 modifiés depuis hier soir",
    "Conectado, 1204 archivos en 31 carpetas, 17 de ellos modificados desde ayer por la noche",
];
const TASKS: Texts = ["2 tasks", "2 Aufgaben", "2 tâches", "2 tareas"];
const ZOOM: [Texts; 2] = [
    ["Smaller", "Kleiner", "Plus petit", "Más pequeño"],
    ["Larger", "Größer", "Plus grand", "Más grande"],
];

pub struct State {
    small: bool,
    locked: bool,
    by: usize,
    /// The bar with an open menu of its own.
    menu: Option<usize>,
    place: usize,
    zoom: u16,
    letters: Chosen<usize>,
    held: Vec<usize>,
    hand: Option<Hand>,
    /// What went where last.
    put: Option<(usize, usize)>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            small: true,
            locked: false,
            by: 0,
            menu: None,
            place: 0,
            zoom: 100,
            letters: Chosen::default(),
            held: Vec::new(),
            hand: None,
            put: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Pressed,
    Small,
    Lock,
    By(usize),
    Menu(Option<usize>),
    Go(usize),
    Zoom(u16),
    Letters(Event<usize>),
    Put(usize),
    LetGo,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Pressed => {}
            Message::Small => self.small = !self.small,
            Message::Lock => self.locked = !self.locked,
            Message::By(by) => self.by = by,
            Message::Menu(menu) => self.menu = menu,
            Message::Go(place) => self.place = place,
            Message::Zoom(zoom) => self.zoom = zoom,
            Message::Letters(Event::Take { keys, hand }) => {
                (self.held, self.hand) = (keys, Some(hand));
            }
            Message::Put(place) => {
                self.put = self.held.first().map(|letter| (*letter, place));
                self.hand = None;
            }
            Message::Letters(Event::LetGo) | Message::LetGo => self.hand = None,
            Message::Letters(event) => {
                let keys = Keys::new(LETTERS.len(), |row| row);
                self.letters.follow(&event, Arrows::Choose, &keys);
            }
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let part = |name, content: Element<'static, Message>| {
        column![heading(app.say(name), body), content].spacing(space::SMALL)
    };
    let narrow = container(own(app, 1, tools(app).framed())).max_width(230);
    column![
        part(TOOLS, own(app, 0, tools(app))),
        part(NARROW, narrow.into()),
        part(LARGE, own(app, 2, tools(app).icon_size(32))),
        part(PLACES, places(app)),
        column![heading(app.say(PUT), body), letters(app)].spacing(space::SMALL),
        part(STATUS, status(app)),
        part(STATES, states(app)),
    ]
    .spacing(space::HUGE)
    .into()
}

fn tools(app: &App) -> Toolbar<Message> {
    let State {
        small, locked, by, ..
    } = app.pages.bars;
    let press = |may: bool| may.then_some(Message::Pressed);
    let save = input::icon_button(Icon::Save, app.say(SAVE), press(!locked));
    let ways = [ALL, COPY].map(|words| Entry::new(app.say(words), press(true)).into());
    let sorts = BY.into_iter().zip(0..).map(|(words, at)| {
        let entry = Entry::new(app.say(words), Some(Message::By(at)));
        entry.checked(by == at).into()
    });
    let sort = input::button(app.say(SORT), None).icon(Icon::Filter);
    let small = input::button(app.say(SMALL), Some(Message::Small)).on(small);
    let lock = input::icon_button(Icon::Lock, app.say(LOCK), Some(Message::Lock)).on(locked);
    let help = input::icon_button(Icon::Info, app.say(HELP), press(true));
    let tools = [
        Tool::new(input::button(app.say(NEW), press(true)).icon(Icon::Add)).keys("F2"),
        Tool::new(input::icon_button(Icon::Folder, app.say(OPEN), press(true))),
        Tool::split(save, app.say(WAYS), ways.into()),
        Tool::line(),
        Tool::menu(sort, sorts.collect()),
        Tool::new(small),
        Tool::new(lock),
    ];
    toolbar(app.say(TOOLS), app.say(MORE), tools).apart([Tool::new(help).keys("F1")])
}

/// With a menu of the bar itself.
fn own(app: &App, at: usize, bar: Toolbar<Message>) -> Element<'static, Message> {
    let items = || vec![Entry::new(app.say(ARRANGE), Some(Message::Pressed)).into()];
    let items = (app.pages.bars.menu == Some(at)).then(items);
    let (open, close) = (Message::Menu(Some(at)), Message::Menu(None));
    Menu::context(bar, app.say(ABOUT), items, open, close).into()
}

fn places(app: &App) -> Element<'static, Message> {
    let here = app.pages.bars.place;
    let bar = |named| {
        let place = |at: usize| {
            let (icon, name) = PLACE[at];
            let place = Place::new(icon, app.say(name), Some(Message::Go(at)));
            let place = place.chosen(here == at);
            place.dot((at == 1).then(|| app.say(FOUND)))
        };
        let bar = rail(app.say(PLACES), app.say(MORE_PLACES), (0..4).map(place));
        bar.apart([place(4)]).named(named)
    };
    row![
        container(bar(false)).height(300),
        container(bar(true)).height(300),
        container(bar(true).density(Density::Compact)).height(300),
        container(tools(app).upright().density(Density::Comfortable)).height(300),
        container(tools(app).upright().framed().icon_size(24)).height(200),
    ]
    .spacing(space::HUGE)
    .wrap()
    .vertical_spacing(space::MEDIUM)
    .into()
}

fn letters(app: &App) -> Element<'_, Message> {
    let state = &app.pages.bars;
    let hand = state.hand.as_ref();
    let places = [1, 2, 3].map(|at| {
        let (icon, name) = PLACE[at];
        let place = Place::new(icon, app.say(name), Some(Message::Pressed));
        if at == 1 {
            place
        } else {
            place.on_put(Message::Put(at))
        }
    });
    let bar = rail(app.say(PUT), app.say(MORE_PLACES), places);
    let name = |row: usize| app.say(LETTERS[row]).to_owned();
    let letter = |row: usize| text(app.say(LETTERS[row])).into();
    let keys = Keys::new(LETTERS.len(), |row| row);
    let list = List::new(app.say(PUT), keys, &state.letters, name, letter);
    let went = state.put.map(|(letter, place)| {
        let words = format!("{} → {}", app.say(LETTERS[letter]), app.say(PLACE[place].1));
        self::state(How::Success, words)
    });
    let list = list.on_event(Message::Letters).gives(hand);
    row![
        bar.takes(hand, Message::LetGo),
        container(list).width(280),
        went.map(Element::from),
    ]
    .spacing(space::MEDIUM)
    .height(150)
    .into()
}

fn status(app: &App) -> Element<'static, Message> {
    let zoom = app.pages.bars.zoom;
    let quiet = |one: input::Button<Message>| one.kind(Kind::Quiet).density(Density::Compact);
    let step = |sign, words, to: Option<u16>| {
        quiet(input::icon_button(
            sign,
            app.say(words),
            to.map(Message::Zoom),
        ))
    };
    let bar = |words: String| {
        let steps = row![
            step(Icon::Collapse, ZOOM[0], (zoom > 50).then(|| zoom - 25)),
            text(format!("{zoom} %")),
            step(Icon::Expand, ZOOM[1], (zoom < 200).then_some(zoom + 25)),
        ];
        let steps = steps.spacing(space::TINY).align_y(iced::Center);
        let tasks = input::button(app.say(TASKS), Some(Message::Pressed));
        status_bar(app.say(STATUS), state(How::Success, words))
            .part(quiet(tasks))
            .part(steps)
    };
    let long = app.say(LONG);
    let size = || text("1920 × 1080");
    column![
        bar(app.say(SAID[0].1).to_owned()),
        bar(long.to_owned()).middle(size()),
        container(bar(long.to_owned())).max_width(230),
    ]
    .spacing(space::SMALL)
    .into()
}

fn states(app: &App) -> Element<'static, Message> {
    let all = |dots| {
        let signs = SAID.map(|(kind, words)| {
            let sign = state(kind, app.say(words));
            if dots { sign.dot() } else { sign }.into()
        });
        column(signs).spacing(space::TINY)
    };
    let ground = |theme: &Theme| {
        container::background(iced::Color::from(Colors::of(theme).get(Role::Surface)))
    };
    let both = row![all(false), all(true)].spacing(space::HUGE);
    container(both.wrap())
        .padding(space::SMALL)
        .style(ground)
        .into()
}
