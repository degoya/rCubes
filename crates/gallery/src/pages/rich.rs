//! Text with formats to write, its tools, and a bar to find and replace.

use iced::widget::operation::focus;
use iced::widget::{column, container};
use iced::{Element, Fill, Task};
use rcubes::find::{self, Find, find_bar};
use rcubes::icon::Icon;
use rcubes::input::{self, icon_button};
use rcubes::rich::doc::html_in::with_pictures;
use rcubes::rich::{self, Action, Event, Image, Rich, editor, table_tools, tools};
use rcubes::theme::space;
use rcubes::toolbar::{Tool, toolbar};

use crate::app::{App, Texts};
use crate::pages::seen::hills;

const TEXT_OF_IT: &str = "\
<h2>The garden in <span style='color:#1a7f37'>May</span></h2>\
<p>The gate opens at <b>eight</b> and closes at <i>dusk</i>. Bring <u>gloves</u>, \
<s>boots</s> shoes and <span style='background:#fff3a3;color:#1f1f1f'>something to drink</span>.</p>\
<ul><li>Water the beds<li>Cut the hedge</ul>\
<table border=1><tr><td><b>Bed</b><td><b>Litres</b><tr><td>Roses<td>12<tr><td>Herbs<td>4</table>\
<blockquote>A garden is never finished.</blockquote>\
<p><img src='cid:hills' alt='Hills in the evening' width=160 height=100></p>\
<p>More about it: <a href='https://example.org/garden'>the plan of the garden</a>.</p>";
const TEXT: Texts = ["Text", "Text", "Texte", "Texto"];
const TOOLS: Texts = ["Formats", "Formate", "Formats", "Formatos"];
const MORE: Texts = [
    "More formats",
    "Weitere Formate",
    "Autres formats",
    "Más formatos",
];
const EMPTY: Texts = [
    "Write something",
    "Hier schreiben",
    "Écrivez ici",
    "Escriba aquí",
];
const FIXED: Texts = ["Read only", "Nur lesen", "Lecture seule", "Solo lectura"];
const UNDO: Texts = ["Undo", "Rückgängig", "Annuler", "Deshacer"];
const REDO: Texts = ["Redo", "Wiederholen", "Rétablir", "Rehacer"];
const PAINTER: Texts = [
    "Copy format",
    "Format übertragen",
    "Copier le format",
    "Copiar formato",
];
const BOLD: Texts = ["Bold", "Fett", "Gras", "Negrita"];
const ITALIC: Texts = ["Italic", "Kursiv", "Italique", "Cursiva"];
const UNDERLINE: Texts = ["Underline", "Unterstrichen", "Souligné", "Subrayado"];
const STRIKE: Texts = ["Strikethrough", "Durchgestrichen", "Barré", "Tachado"];
const SUPERSCRIPT: Texts = ["Superscript", "Hochgestellt", "Exposant", "Superíndice"];
const SUBSCRIPT: Texts = ["Subscript", "Tiefgestellt", "Indice", "Subíndice"];
const CLEAR: Texts = [
    "Clear formats",
    "Formate entfernen",
    "Effacer les formats",
    "Borrar formatos",
];
const BULLETS: Texts = ["Bullets", "Aufzählung", "Puces", "Viñetas"];
const NUMBERS: Texts = ["Numbers", "Nummerierung", "Numérotation", "Numeración"];
const QUOTE: Texts = ["Quote", "Zitat", "Citation", "Cita"];
const OUTDENT: Texts = [
    "Indent less",
    "Weniger einrücken",
    "Diminuer le retrait",
    "Reducir sangría",
];
const INDENT: Texts = [
    "Indent more",
    "Mehr einrücken",
    "Augmenter le retrait",
    "Aumentar sangría",
];
const LEFT: Texts = ["Left", "Links", "À gauche", "Izquierda"];
const CENTER: Texts = ["Centre", "Mitte", "Centré", "Centro"];
const RIGHT: Texts = ["Right", "Rechts", "À droite", "Derecha"];
const JUSTIFY: Texts = ["Justify", "Blocksatz", "Justifié", "Justificado"];
const LINK: Texts = ["Link", "Link", "Lien", "Enlace"];
const TABLE: Texts = ["Table", "Tabelle", "Tableau", "Tabla"];
const INSERT: Texts = [
    "Insert table",
    "Tabelle einfügen",
    "Insérer un tableau",
    "Insertar tabla",
];
const ROW_ABOVE: Texts = [
    "Row above",
    "Zeile darüber",
    "Ligne au-dessus",
    "Fila encima",
];
const ROW_BELOW: Texts = [
    "Row below",
    "Zeile darunter",
    "Ligne au-dessous",
    "Fila debajo",
];
const COLUMN_BEFORE: Texts = [
    "Column before",
    "Spalte davor",
    "Colonne avant",
    "Columna antes",
];
const COLUMN_AFTER: Texts = [
    "Column after",
    "Spalte dahinter",
    "Colonne après",
    "Columna después",
];
const DELETE_ROW: Texts = [
    "Delete row",
    "Zeile löschen",
    "Supprimer la ligne",
    "Eliminar fila",
];
const DELETE_COLUMN: Texts = [
    "Delete column",
    "Spalte löschen",
    "Supprimer la colonne",
    "Eliminar columna",
];
const BORDERS: Texts = ["Lines", "Linien", "Bordures", "Bordes"];
const DELETE_TABLE: Texts = [
    "Delete table",
    "Tabelle löschen",
    "Supprimer le tableau",
    "Eliminar tabla",
];
const SORT_UP: Texts = [
    "Sort up",
    "Aufsteigend sortieren",
    "Tri croissant",
    "Orden ascendente",
];
const SORT_DOWN: Texts = [
    "Sort down",
    "Absteigend sortieren",
    "Tri décroissant",
    "Orden descendente",
];
const FIND: Texts = ["Find", "Suchen", "Rechercher", "Buscar"];
const WITH: Texts = [
    "Replace with",
    "Ersetzen durch",
    "Remplacer par",
    "Reemplazar con",
];
const PREVIOUS: Texts = ["Previous", "Zurück", "Précédent", "Anterior"];
const NEXT: Texts = ["Next", "Weiter", "Suivant", "Siguiente"];
const REPLACE: Texts = ["Replace", "Ersetzen", "Remplacer", "Reemplazar"];
const ALL: Texts = [
    "Replace all",
    "Alle ersetzen",
    "Tout remplacer",
    "Reemplazar todo",
];
const CASE: Texts = [
    "Match case",
    "Groß und klein",
    "Respecter la casse",
    "Mayúsculas",
];
const WHOLE: Texts = [
    "Whole words",
    "Ganze Wörter",
    "Mots entiers",
    "Palabras completas",
];
const CLOSE: Texts = ["Close", "Schließen", "Fermer", "Cerrar"];
const COUNT: Texts = ["{} of {}", "{} von {}", "{} sur {}", "{} de {}"];

/// The name of the editor for the keyboard.
const EDITOR: &str = "rich-editor";

pub struct State {
    rich: Rich,
    find: Find,
    with: String,
    /// The bar is there.
    asks: bool,
    fixed: bool,
    /// In percent.
    zoom: u16,
}

impl Default for State {
    fn default() -> Self {
        Self {
            rich: Rich::new(with_pictures(TEXT_OF_IT, &|_| Some((480, 300))).0)
                .images([Image::new("hills", (480, 300), hills())]),
            find: Find::new("garden"),
            with: "yard".into(),
            asks: false,
            fixed: false,
            zoom: 100,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Rich(Event),
    /// With one of the tools: the keyboard goes back to the text.
    Tool(Event),
    Find(find::Event),
    /// The rows of the table, or the paragraphs; `true`: downwards.
    Sort(bool),
    Asks(bool),
    Fixed(bool),
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tool(event) => {
                self.on(event);
                return focus(EDITOR);
            }
            Message::Sort(down) => {
                self.sort(down);
                return focus(EDITOR);
            }
            Message::Rich(event) => self.on(event),
            Message::Asks(asks) => self.asks = asks,
            Message::Fixed(fixed) => self.fixed = fixed,
            Message::Find(event) => self.look_for(event),
        }
        Task::none()
    }

    fn on(&mut self, event: Event) {
        match event {
            Event::Act(action) => _ = self.rich.act(action),
            Event::Find => self.asks = true,
            Event::Zoom { larger } => {
                let zoom = if larger {
                    self.zoom + 10
                } else {
                    self.zoom - 10
                };
                self.zoom = zoom.clamp(50, 200);
            }
            // A program asks for the address. Here one is taken back, or the same one is set.
            Event::Link => {
                let is_new = self.rich.editor().link_here().is_none();
                _ = self.rich.act(Action::ChooseForLink);
                let words = self.rich.editor().chosen().map(|words| words.to_text());
                let link = is_new.then(|| rich::Link {
                    text: words.unwrap_or_else(|| "example.org".into()),
                    target: "https://example.org/".into(),
                });
                _ = self.rich.act(Action::Link(link));
            }
            _ => {}
        }
    }

    /// By the number at the start, and what has none by its words.
    fn sort(&mut self, down: bool) {
        let key = |text: &str| {
            let number = text.split(' ').next()?.parse::<i64>().ok();
            (!text.is_empty()).then(|| (number.is_none(), number, text.to_lowercase()))
        };
        self.rich.edit(|text| {
            if text.in_cell() {
                text.sort_rows(down, true, key);
            } else {
                text.sort(down, key);
            }
        });
    }

    fn look_for(&mut self, event: find::Event) {
        let Self {
            rich, find, with, ..
        } = self;
        match event {
            find::Event::Text(text) => find.text = text,
            find::Event::With(text) => *with = text,
            find::Event::Case(case) => find.case = case,
            find::Event::Whole(whole) => find.words = whole,
            find::Event::Next => _ = rich.edit(|text| text.find_next(find, false)),
            find::Event::Previous => _ = rich.edit(|text| text.find_next(find, true)),
            find::Event::Replace if !self.fixed => {
                _ = rich.edit(|text| text.replace_next(find, with));
            }
            find::Event::All if !self.fixed => {
                _ = rich.edit(|text| text.replace_all(find, with));
            }
            find::Event::Close => self.asks = false,
            _ => {}
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.rich;
    let say = |texts| app.say(texts).to_owned();
    let words = rich::Words {
        undo: say(UNDO),
        redo: say(REDO),
        painter: say(PAINTER),
        bold: say(BOLD),
        italic: say(ITALIC),
        underline: say(UNDERLINE),
        strike: say(STRIKE),
        superscript: say(SUPERSCRIPT),
        subscript: say(SUBSCRIPT),
        clear: say(CLEAR),
        bullets: say(BULLETS),
        numbers: say(NUMBERS),
        quote: say(QUOTE),
        outdent: say(OUTDENT),
        indent: say(INDENT),
        left: say(LEFT),
        center: say(CENTER),
        right: say(RIGHT),
        justify: say(JUSTIFY),
        link: say(LINK),
    };
    let bar = (!state.fixed).then(|| {
        let tools = tools(&state.rich, words, |_| None, Message::Tool);
        let words = rich::TableWords {
            insert: say(INSERT),
            row_above: say(ROW_ABOVE),
            row_below: say(ROW_BELOW),
            column_before: say(COLUMN_BEFORE),
            column_after: say(COLUMN_AFTER),
            delete_row: say(DELETE_ROW),
            delete_column: say(DELETE_COLUMN),
            borders: say(BORDERS),
            delete: say(DELETE_TABLE),
        };
        let mut table = table_tools(&state.rich, words, Message::Tool);
        let sort = |icon, texts, down| {
            Tool::new(icon_button(icon, app.say(texts), Some(Message::Sort(down))))
        };
        table.push(Tool::line());
        table.push(sort(Icon::SortUp, SORT_UP, false));
        table.push(sort(Icon::SortDown, SORT_DOWN, true));
        column![
            toolbar(app.say(TOOLS), app.say(MORE), tools),
            toolbar(app.say(TABLE), app.say(MORE), table),
        ]
        .spacing(space::SMALL)
    });
    let words = find::Words {
        find: say(FIND),
        with: say(WITH),
        previous: say(PREVIOUS),
        next: say(NEXT),
        replace: say(REPLACE),
        all: say(ALL),
        case: say(CASE),
        whole: say(WHOLE),
        close: say(CLOSE),
    };
    let places = state.rich.editor().find(&state.find);
    let own = state.rich.editor().selection().ends();
    let at = places.iter().position(|place| *place == own);
    let at = at.map_or_else(|| "\u{2013}".into(), |at| (at + 1).to_string());
    let count = app.say(COUNT).replacen("{}", &at, 1);
    let asks = state.asks.then(|| {
        find_bar(&state.find, words, Message::Find)
            .replace(&state.with)
            .found(count.replacen("{}", &places.len().to_string(), 1))
    });
    let tick = |texts, on: bool, message: fn(bool) -> Message| {
        input::checkbox(app.say(texts), on, Some(message(!on)))
    };
    let ticks = iced::widget::row![
        tick(FIND, state.asks, Message::Asks),
        tick(FIXED, state.fixed, Message::Fixed),
    ]
    .spacing(space::MEDIUM)
    .wrap();
    let text = editor(app.say(TEXT), &state.rich)
        .on_event(Message::Rich)
        .placeholder(app.say(EMPTY))
        .read_only(state.fixed)
        .zoom(state.zoom)
        .pictures()
        .id(EDITOR);
    column![ticks, asks, bar, container(text).height(380).width(Fill)]
        .spacing(space::MEDIUM)
        .into()
}
