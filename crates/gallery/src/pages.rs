//! The pages, one file each. A page keeps its state here and takes its texts from `App::say`.

use iced::{Element, Task};

use crate::app::{App, Texts};

mod annotate;
mod arrange;
mod bars;
mod board;
mod branch;
mod buttons;
mod calendar;
mod cards;
mod cells;
mod chart;
mod chat;
mod chips;
mod code;
mod colours;
mod commands;
mod compare;
mod compose;
mod data;
mod date;
mod dialog;
mod dock;
mod drag;
mod find;
mod float;
mod focus;
mod form;
mod grid;
mod input;
mod kanban;
mod knob;
mod list;
mod looks;
mod menu_bar;
pub mod mixer;
mod names;
mod nested;
mod note;
mod notice;
mod number;
mod order;
mod panels;
mod path;
mod people;
mod pick;
mod preferences;
mod print;
mod properties;
mod ribbon;
mod rich;
mod rules;
mod sections;
pub mod seen;
mod settings;
mod signs;
pub mod system;
mod text;
mod themes;
mod time;
mod timeline;
mod title;
mod tree;
mod values;
mod wizard;
mod words;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Colours,
    Text,
    Focus,
    Input,
    Buttons,
    Note,
    Chips,
    Chat,
    Notice,
    Float,
    Number,
    Date,
    Time,
    Calendar,
    Knob,
    Mixer,
    Pick,
    Signs,
    Branch,
    Values,
    List,
    Order,
    Drag,
    Kanban,
    Rules,
    Tree,
    Names,
    Cells,
    Nested,
    Data,
    Compare,
    Code,
    Rich,
    Properties,
    Sections,
    Path,
    Find,
    Arrange,
    MenuBar,
    Ribbon,
    Bars,
    Commands,
    Compose,
    Dock,
    Grid,
    Panels,
    Timeline,
    Chart,
    Board,
    Annotate,
    Print,
    Title,
    Dialog,
    Form,
    Cards,
    Seen,
    People,
    Words,
    Wizard,
    Settings,
    Preferences,
    Themes,
    System,
    Looks,
}

/// The state of all pages.
#[derive(Default)]
pub struct State {
    focus: focus::State,
    input: input::State,
    buttons: buttons::State,
    note: note::State,
    chips: chips::State,
    chat: chat::State,
    notice: notice::State,
    float: float::State,
    number: number::State,
    date: date::State,
    time: time::State,
    calendar: calendar::State,
    knob: knob::State,
    mixer: mixer::State,
    pick: pick::State,
    signs: signs::State,
    branch: branch::State,
    values: values::State,
    list: list::State,
    order: order::State,
    drag: drag::State,
    kanban: kanban::State,
    rules: rules::State,
    tree: tree::State,
    names: names::State,
    cells: cells::State,
    nested: nested::State,
    data: data::State,
    compare: compare::State,
    code: code::State,
    rich: rich::State,
    properties: properties::State,
    sections: sections::State,
    path: path::State,
    find: find::State,
    arrange: arrange::State,
    menu_bar: menu_bar::State,
    ribbon: ribbon::State,
    bars: bars::State,
    commands: commands::State,
    compose: compose::State,
    dock: dock::State,
    grid: grid::State,
    panels: panels::State,
    timeline: timeline::State,
    chart: chart::State,
    board: board::State,
    annotate: annotate::State,
    print: print::State,
    title: title::State,
    dialog: dialog::State,
    form: form::State,
    cards: cards::State,
    seen: seen::State,
    people: people::State,
    words: words::State,
    wizard: wizard::State,
    settings: settings::State,
    preferences: preferences::State,
    themes: themes::State,
    system: system::State,
    looks: looks::State,
}

#[derive(Debug, Clone)]
pub enum Message {
    Focus(focus::Message),
    Input(input::Message),
    Buttons(buttons::Message),
    Note(note::Message),
    Chips(chips::Message),
    Chat(chat::Message),
    Notice(notice::Message),
    Float(float::Message),
    Number(number::Message),
    Date(date::Message),
    Time(time::Message),
    Calendar(calendar::Message),
    Knob(knob::Message),
    Mixer(mixer::Message),
    Pick(pick::Message),
    Signs(signs::Message),
    Branch(branch::Message),
    Values(values::Message),
    List(list::Message),
    Order(order::Message),
    Drag(drag::Message),
    Kanban(kanban::Message),
    Rules(rules::Message),
    Tree(tree::Message),
    Names(names::Message),
    Cells(cells::Message),
    Nested(nested::Message),
    Data(data::Message),
    Compare(compare::Message),
    Code(code::Message),
    Rich(rich::Message),
    Properties(properties::Message),
    Sections(sections::Message),
    Path(path::Message),
    Find(find::Message),
    Arrange(arrange::Message),
    MenuBar(menu_bar::Message),
    Ribbon(ribbon::Message),
    Bars(bars::Message),
    Commands(commands::Message),
    Compose(compose::Message),
    Dock(dock::Message),
    Grid(grid::Message),
    Panels(panels::Message),
    Timeline(timeline::Message),
    Chart(chart::Message),
    Board(board::Message),
    Annotate(annotate::Message),
    Print(print::Message),
    Title(title::Message),
    Dialog(dialog::Message),
    Form(form::Message),
    Cards(cards::Message),
    Seen(seen::Message),
    People(people::Message),
    Words(words::Message),
    Wizard(wizard::Message),
    Settings(settings::Message),
    Preferences(preferences::Message),
    Themes(themes::Message),
    System(system::Message),
    Looks(looks::Message),
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Focus(message) => self.focus.update(message),
            Message::Input(message) => return self.input.update(message).map(Message::Input),
            Message::Buttons(message) => self.buttons.update(message),
            Message::Note(message) => self.note.update(message),
            Message::Chips(message) => self.chips.update(message),
            Message::Chat(message) => self.chat.update(message),
            Message::Notice(message) => self.notice.update(message),
            Message::Float(message) => self.float.update(message),
            Message::Number(message) => self.number.update(message),
            Message::Date(message) => self.date.update(message),
            Message::Time(message) => self.time.update(message),
            Message::Calendar(message) => self.calendar.update(message),
            Message::Knob(message) => self.knob.update(message),
            Message::Mixer(message) => self.mixer.update(message),
            Message::Pick(message) => self.pick.update(message),
            Message::Signs(message) => self.signs.update(message),
            Message::Branch(message) => self.branch.update(message),
            Message::Values(message) => self.values.update(message),
            Message::List(message) => self.list.update(message),
            Message::Order(message) => self.order.update(message),
            Message::Drag(message) => self.drag.update(message),
            Message::Kanban(message) => self.kanban.update(message),
            Message::Rules(message) => self.rules.update(message),
            Message::Tree(message) => self.tree.update(message),
            Message::Names(message) => self.names.update(message),
            Message::Cells(message) => self.cells.update(message),
            Message::Nested(message) => self.nested.update(message),
            Message::Data(message) => self.data.update(message),
            Message::Compare(message) => self.compare.update(message),
            Message::Code(message) => self.code.update(message),
            Message::Rich(message) => return self.rich.update(message).map(Message::Rich),
            Message::Properties(message) => self.properties.update(message),
            Message::Sections(message) => self.sections.update(message),
            Message::Path(message) => return self.path.update(message).map(Message::Path),
            Message::Find(message) => self.find.update(message),
            Message::Arrange(message) => self.arrange.update(message),
            Message::MenuBar(message) => self.menu_bar.update(message),
            Message::Ribbon(message) => self.ribbon.update(message),
            Message::Bars(message) => self.bars.update(message),
            Message::Commands(message) => self.commands.update(message),
            Message::Compose(message) => {
                return self.compose.update(message).map(Message::Compose);
            }
            Message::Dock(message) => self.dock.update(message),
            Message::Grid(message) => self.grid.update(message),
            Message::Panels(message) => self.panels.update(message),
            Message::Timeline(message) => self.timeline.update(message),
            Message::Chart(message) => self.chart.update(message),
            Message::Board(message) => self.board.update(message),
            Message::Annotate(message) => self.annotate.update(message),
            Message::Print(message) => return self.print.update(message).map(Message::Print),
            Message::Title(message) => return self.title.update(message).map(Message::Title),
            Message::Cards(message) => self.cards.update(message),
            Message::Seen(message) => self.seen.update(message),
            Message::People(message) => self.people.update(message),
            Message::Words(message) => self.words.update(message),
            Message::Dialog(message) => self.dialog.update(message),
            Message::Form(message) => return self.form.update(message).map(Message::Form),
            Message::Wizard(message) => self.wizard.update(message),
            Message::Looks(message) => self.looks.update(message),
            Message::Preferences(message) => self.preferences.update(message),
            Message::Themes(message) => self.themes.update(message),
            Message::System(message) => return self.system.update(message).map(Message::System),
            Message::Settings(message) => {
                return self.settings.update(message).map(Message::Settings);
            }
        }
        Task::none()
    }
}

impl Page {
    pub const ALL: [Self; 64] = [
        Self::Colours,
        Self::Text,
        Self::Focus,
        Self::Input,
        Self::Buttons,
        Self::Note,
        Self::Chips,
        Self::Chat,
        Self::Notice,
        Self::Float,
        Self::Number,
        Self::Date,
        Self::Time,
        Self::Calendar,
        Self::Knob,
        Self::Mixer,
        Self::Pick,
        Self::Signs,
        Self::Branch,
        Self::Values,
        Self::List,
        Self::Order,
        Self::Drag,
        Self::Kanban,
        Self::Rules,
        Self::Tree,
        Self::Names,
        Self::Cells,
        Self::Nested,
        Self::Data,
        Self::Compare,
        Self::Code,
        Self::Rich,
        Self::Properties,
        Self::Sections,
        Self::Path,
        Self::Find,
        Self::Arrange,
        Self::MenuBar,
        Self::Ribbon,
        Self::Bars,
        Self::Commands,
        Self::Compose,
        Self::Dock,
        Self::Grid,
        Self::Panels,
        Self::Timeline,
        Self::Chart,
        Self::Board,
        Self::Annotate,
        Self::Print,
        Self::Title,
        Self::Dialog,
        Self::Form,
        Self::Wizard,
        Self::Cards,
        Self::Seen,
        Self::People,
        Self::Words,
        Self::Settings,
        Self::Preferences,
        Self::Themes,
        Self::System,
        Self::Looks,
    ];

    pub fn name(self) -> Texts {
        match self {
            Self::Colours => ["Colours", "Farben", "Couleurs", "Colores"],
            Self::Text => ["Text", "Text", "Texte", "Texto"],
            Self::Focus => [
                "Focus and keys",
                "Fokus und Tasten",
                "Focus et touches",
                "Foco y teclas",
            ],
            Self::Input => ["Input", "Eingabe", "Saisie", "Entrada"],
            Self::Buttons => ["Buttons", "Knöpfe", "Boutons", "Botones"],
            Self::Note => [
                "Notes and search",
                "Notiz und Suche",
                "Note et recherche",
                "Nota y búsqueda",
            ],
            Self::Chips => [
                "Suggestions and chips",
                "Vorschläge und Chips",
                "Suggestions et puces",
                "Sugerencias y fichas",
            ],
            Self::Chat => [
                "Chat and mentions",
                "Unterhaltung und Erwähnungen",
                "Discussion et mentions",
                "Conversación y menciones",
            ],
            Self::Notice => [
                "Messages and progress",
                "Meldungen und Fortschritt",
                "Messages et progression",
                "Mensajes y progreso",
            ],
            Self::Float => [
                "Float",
                "Was aufklappt",
                "Éléments flottants",
                "Desplegables",
            ],
            Self::Number => ["Number", "Zahl", "Nombre", "Número"],
            Self::Date => ["Date", "Datum", "Date", "Fecha"],
            Self::Time => ["Time", "Uhrzeit", "Heure", "Hora"],
            Self::Calendar => ["Calendar", "Kalender", "Agenda", "Calendario"],
            Self::Mixer => ["Mixer", "Mischpult", "Table de mixage", "Mezclador"],
            Self::Knob => [
                "Knobs",
                "Drehregler",
                "Boutons rotatifs",
                "Mandos giratorios",
            ],
            Self::Pick => [
                "Pick a colour",
                "Farbe wählen",
                "Choisir une couleur",
                "Elegir un color",
            ],
            Self::Signs => [
                "Pick a sign",
                "Zeichen wählen",
                "Choisir un signe",
                "Elegir un signo",
            ],
            Self::Branch => [
                "Pick in a tree",
                "Im Baum wählen",
                "Choisir dans un arbre",
                "Elegir en un árbol",
            ],
            Self::Values => [
                "Range, font, path",
                "Bereich, Schrift, Pfad",
                "Plage, police, chemin",
                "Intervalo, fuente, ruta",
            ],
            Self::List => ["Lists", "Listen", "Listes", "Listas"],
            Self::Tree => [
                "Tree and tiles",
                "Baum und Kacheln",
                "Arborescence et vignettes",
                "Árbol y mosaicos",
            ],
            Self::Names => [
                "Renaming and columns",
                "Umbenennen und Spalten",
                "Renommer et colonnes",
                "Renombrar y columnas",
            ],
            Self::Cells => ["Cells", "Zellen", "Cellules", "Celdas"],
            Self::Nested => [
                "Tree with columns",
                "Baum mit Spalten",
                "Arbre à colonnes",
                "Árbol con columnas",
            ],
            Self::Compare => ["Compare", "Vergleich", "Comparaison", "Comparación"],
            Self::Code => ["Source code", "Quelltext", "Code source", "Código"],
            Self::Rich => [
                "Text editor",
                "Texteditor",
                "Éditeur de texte",
                "Editor de texto",
            ],
            Self::Data => [
                "Data tree",
                "Datenbaum",
                "Arbre de données",
                "Árbol de datos",
            ],
            Self::Properties => ["Properties", "Eigenschaften", "Propriétés", "Propiedades"],
            Self::Sections => ["Sections", "Abschnitte", "Sections", "Secciones"],
            Self::Path => ["Path bar", "Pfadleiste", "Barre de chemin", "Barra de ruta"],
            Self::Find => [
                "Find by typing",
                "Tippen und finden",
                "Trouver en tapant",
                "Buscar escribiendo",
            ],
            Self::Arrange => [
                "Tabs and shortcuts",
                "Tabs und Kürzel",
                "Onglets et raccourcis",
                "Pestañas y atajos",
            ],
            Self::MenuBar => [
                "Menu bar and keys",
                "Menüleiste und Tasten",
                "Menus et touches",
                "Menús y teclas",
            ],
            Self::Ribbon => ["Ribbon", "Menüband", "Ruban", "Cinta de opciones"],
            Self::Compose => [
                "Own ribbon",
                "Eigenes Menüband",
                "Ruban personnalisé",
                "Cinta propia",
            ],
            Self::Bars => ["Bars", "Leisten", "Barres", "Barras"],
            Self::Commands => [
                "Commands and undo",
                "Befehle und Rückgängig",
                "Commandes et annulation",
                "Comandos y deshacer",
            ],
            Self::Dock => [
                "Columns and rows",
                "Spalten und Zeilen",
                "Colonnes et lignes",
                "Columnas y filas",
            ],
            Self::Panels => [
                "Floating panels",
                "Schwebende Fensterchen",
                "Panneaux flottants",
                "Paneles flotantes",
            ],
            Self::Grid => [
                "Areas and docking",
                "Bereiche und Andocken",
                "Zones et ancrage",
                "Áreas y acoplamiento",
            ],
            Self::Title => [
                "Title bar",
                "Titelleiste",
                "Barre de titre",
                "Barra de título",
            ],
            Self::Board => ["Board", "Freie Fläche", "Surface libre", "Superficie libre"],
            Self::Annotate => [
                "Picture with notes",
                "Bild mit Anmerkungen",
                "Image avec notes",
                "Imagen con notas",
            ],
            Self::Print => [
                "Print preview",
                "Druckvorschau",
                "Aperçu avant impression",
                "Vista previa de impresión",
            ],
            Self::Chart => ["Charts", "Diagramme", "Graphiques", "Gráficos"],
            Self::Timeline => [
                "Timeline",
                "Zeitleiste",
                "Frise chronologique",
                "Línea de tiempo",
            ],
            Self::Order => [
                "Moving rows",
                "Umsortieren",
                "Déplacer des lignes",
                "Mover filas",
            ],
            Self::Drag => [
                "Drag and drop",
                "Ziehen und Ablegen",
                "Glisser-déposer",
                "Arrastrar y soltar",
            ],
            Self::Dialog => ["Dialogs", "Dialoge", "Dialogues", "Diálogos"],
            Self::Kanban => [
                "Task board",
                "Aufgabentafel",
                "Tableau de tâches",
                "Tablero de tareas",
            ],
            Self::Rules => ["Rules", "Regeln", "Règles", "Reglas"],
            Self::Form => ["Form", "Formular", "Formulaire", "Formulario"],
            Self::Seen => [
                "Pictures and files",
                "Bilder und Dateien",
                "Images et fichiers",
                "Imágenes y archivos",
            ],
            Self::People => [
                "People and stars",
                "Personen und Sterne",
                "Personnes et étoiles",
                "Personas y estrellas",
            ],
            Self::Words => [
                "Ready words",
                "Fertige Wörter",
                "Mots prêts à l’emploi",
                "Palabras preparadas",
            ],
            Self::Cards => [
                "Cards and lines",
                "Karten und Linien",
                "Cartes et lignes",
                "Tarjetas y líneas",
            ],

            Self::Wizard => [
                "Wizard and spinner",
                "Assistent und Spinner",
                "Assistant et attente",
                "Asistente y espera",
            ],
            Self::Settings => ["Settings", "Einstellungen", "Réglages", "Ajustes"],
            Self::Themes => ["Themes", "Themes", "Thèmes", "Temas"],
            Self::Preferences => [
                "Settings in cards",
                "Einstellungen in Karten",
                "Réglages en cartes",
                "Ajustes en tarjetas",
            ],
            Self::System => ["System", "System", "Système", "Sistema"],
            Self::Looks => [
                "As in rCommander",
                "Wie in rCommander",
                "Comme dans rCommander",
                "Como en rCommander",
            ],
        }
    }

    pub fn view(self, app: &App) -> Element<'_, Message> {
        match self {
            Self::Colours => colours::view(app),
            Self::Text => text::view(app),
            Self::Focus => focus::view(app).map(Message::Focus),
            Self::Input => input::view(app).map(Message::Input),
            Self::Buttons => buttons::view(app).map(Message::Buttons),
            Self::Note => note::view(app).map(Message::Note),
            Self::Chips => chips::view(app).map(Message::Chips),
            Self::Chat => chat::view(app).map(Message::Chat),
            Self::Notice => notice::view(app).map(Message::Notice),
            Self::Float => float::view(app).map(Message::Float),
            Self::Number => number::view(app).map(Message::Number),
            Self::Date => date::view(app).map(Message::Date),
            Self::Time => time::view(app).map(Message::Time),
            Self::Calendar => calendar::view(app).map(Message::Calendar),
            Self::Knob => knob::view(app).map(Message::Knob),
            Self::Mixer => mixer::view(app).map(Message::Mixer),
            Self::Pick => pick::view(app).map(Message::Pick),
            Self::Signs => signs::view(app).map(Message::Signs),
            Self::Branch => branch::view(app).map(Message::Branch),
            Self::Values => values::view(app).map(Message::Values),
            Self::List => list::view(app).map(Message::List),
            Self::Order => order::view(app).map(Message::Order),
            Self::Drag => drag::view(app).map(Message::Drag),
            Self::Kanban => kanban::view(app).map(Message::Kanban),
            Self::Rules => rules::view(app).map(Message::Rules),
            Self::Tree => tree::view(app).map(Message::Tree),
            Self::Names => names::view(app).map(Message::Names),
            Self::Cells => cells::view(app).map(Message::Cells),
            Self::Nested => nested::view(app).map(Message::Nested),
            Self::Data => data::view(app).map(Message::Data),
            Self::Compare => compare::view(app).map(Message::Compare),
            Self::Code => code::view(app).map(Message::Code),
            Self::Rich => rich::view(app).map(Message::Rich),
            Self::Properties => properties::view(app).map(Message::Properties),
            Self::Sections => sections::view(app).map(Message::Sections),
            Self::Path => path::view(app).map(Message::Path),
            Self::Find => find::view(app).map(Message::Find),
            Self::Arrange => arrange::view(app).map(Message::Arrange),
            Self::MenuBar => menu_bar::view(app).map(Message::MenuBar),
            Self::Ribbon => ribbon::view(app).map(Message::Ribbon),
            Self::Bars => bars::view(app).map(Message::Bars),
            Self::Commands => commands::view(app).map(Message::Commands),
            Self::Compose => compose::view(app).map(Message::Compose),
            Self::Dock => dock::view(app).map(Message::Dock),
            Self::Grid => grid::view(app).map(Message::Grid),
            Self::Panels => panels::view(app).map(Message::Panels),
            Self::Timeline => timeline::view(app).map(Message::Timeline),
            Self::Chart => chart::view(app).map(Message::Chart),
            Self::Board => board::view(app).map(Message::Board),
            Self::Annotate => annotate::view(app).map(Message::Annotate),
            Self::Print => print::view(app).map(Message::Print),
            Self::Title => title::view(app).map(Message::Title),
            Self::Dialog => dialog::view(app).map(Message::Dialog),
            Self::Cards => cards::view(app).map(Message::Cards),
            Self::Seen => seen::view(app).map(Message::Seen),
            Self::People => people::view(app).map(Message::People),
            Self::Words => words::view(app).map(Message::Words),
            Self::Form => form::view(app).map(Message::Form),
            Self::Wizard => wizard::view(app).map(Message::Wizard),
            Self::Settings => settings::view(app).map(Message::Settings),
            Self::Preferences => preferences::view(app).map(Message::Preferences),
            Self::Themes => themes::view(app).map(Message::Themes),
            Self::System => system::view(app).map(Message::System),
            Self::Looks => looks::view(app).map(Message::Looks),
        }
    }

    /// The dialog or the palette that the page has opened. It lies over the whole window.
    pub fn over(self, app: &App) -> Option<Element<'_, Message>> {
        match self {
            Self::Dialog => dialog::over(app).map(|open| open.map(Message::Dialog)),
            Self::Form => form::over(app).map(|open| open.map(Message::Form)),
            Self::Wizard => wizard::over(app).map(|open| open.map(Message::Wizard)),
            Self::Cards => cards::over(app).map(|open| open.map(Message::Cards)),
            Self::Names => names::over(app).map(|open| open.map(Message::Names)),
            Self::Themes => themes::over(app).map(|open| open.map(Message::Themes)),
            Self::Find => find::over(app).map(|open| open.map(Message::Find)),
            _ => None,
        }
    }
}
