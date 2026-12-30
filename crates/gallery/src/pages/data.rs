//! An answer of a program as a tree, to search and to change.

use iced::widget::{column, container, row, text};
use iced::{Element, Fill};
use rcubes::data::{Data, DataTree, Event, Explorer, Value, Words};
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::text::{muted, shortened};
use rcubes::theme::space;

use crate::app::{App, Texts};

const GARDEN: &str = r#"{
  "garden": "Hillside",
  "size": 1250.50,
  "open": true,
  "beds": [
    {"plant": "Beans", "count": 24, "sown": "2026-04-18"},
    {"plant": "Peas", "count": 48, "sown": null},
    {"plant": "Leeks", "count": 60, "sown": "2026-03-02"}
  ],
  "tools": ["spade", "rake", "hose"],
  "notes": "Water in the evening.\nThe gate sticks."
}"#;
const TREE: Texts = ["Data", "Daten", "Données", "Datos"];
const ROOT: Texts = ["All", "Alles", "Tout", "Todo"];
const NAME: Texts = ["Name", "Name", "Nom", "Nombre"];
const VALUE: Texts = ["Value", "Wert", "Valeur", "Valor"];
const ENTRIES: Texts = ["{} entries", "{} Einträge", "{} entrées", "{} entradas"];
const ENTRY: Texts = ["1 entry", "1 Eintrag", "1 entrée", "1 entrada"];
const TYPED: Texts = ["New text", "Neuer Text", "Nouveau texte", "Texto nuevo"];
const TAKEN: Texts = [
    "There is one with this name",
    "Den Namen gibt es schon",
    "Ce nom existe déjà",
    "Ese nombre ya existe",
];
const UNFIT: Texts = [
    "A number, true, false or null, please",
    "Bitte eine Zahl, true, false oder null",
    "Un nombre, true, false ou null",
    "Un número, true, false o null",
];
const SIGN: Texts = [
    r"Write \\ for \",
    r"Für \ bitte \\ schreiben",
    r"Écrivez \\ pour \",
    r"Escriba \\ para \",
];
const SEARCH: Texts = ["Search", "Suchen", "Rechercher", "Buscar"];
const EMPTY: Texts = [
    "Empty the search",
    "Suche leeren",
    "Effacer la recherche",
    "Vaciar la búsqueda",
];
const NEXT: Texts = ["Next", "Weiter", "Suivant", "Siguiente"];
const ADD: Texts = ["Add", "Hinzufügen", "Ajouter", "Añadir"];

pub struct State {
    data: Data,
    explorer: Explorer,
    search: String,
    /// In the language that the page was last built in.
    words: [Words; 4],
}

impl Default for State {
    fn default() -> Self {
        let data = Data::read(GARDEN).unwrap_or_else(|_| Value::Null.into());
        let mut explorer = Explorer::new(&data);
        let beds = data.entries(data.root())[3];
        explorer.turn(beds, true);
        explorer.go_to(&data, data.entries(beds)[0]);
        Self {
            data,
            explorer,
            search: String::new(),
            words: std::array::from_fn(|language| {
                let say = |texts: Texts| texts[language].to_owned();
                Words {
                    label: say(TREE),
                    root: say(ROOT),
                    name: say(NAME),
                    value: say(VALUE),
                    entries: say(ENTRIES),
                    entry: say(ENTRY),
                    typed: say(TYPED),
                    taken: say(TAKEN),
                    unfit: say(UNFIT),
                    sign: say(SIGN),
                }
            }),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Tree(Event),
    Search(String),
    Next,
    Add,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Tree(event) => {
                for change in self.explorer.follow(event, &self.data) {
                    self.data.apply(change);
                }
            }
            Message::Search(search) => {
                self.explorer.search(&search);
                self.search = search;
            }
            Message::Next => self.explorer.next(&self.data, false),
            Message::Add => self.add(),
        }
    }

    /// Something new in the entry with the cursor, or beside it.
    fn add(&mut self) {
        let Some(cursor) = self.explorer.cursor() else {
            return;
        };
        let holds = self.data.value(cursor).is_some_and(Value::holds);
        let to = if holds {
            Some(cursor)
        } else {
            self.data.parent(cursor)
        };
        let Some(to) = to else {
            return;
        };
        let names = self.data.entries(to);
        let is_free = |name: &String| {
            let mut names = names.iter().filter_map(|id| self.data.name(*id));
            names.all(|one| one != name)
        };
        let name = (1..).map(|number| format!("new {number}")).find(is_free);
        if let Some(id) = self.data.add(to, name.as_deref(), Value::Null) {
            self.explorer.go_to(&self.data, id);
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.data;
    let tree = DataTree::new(
        &state.data,
        &state.explorer,
        &state.words[app.language],
        Message::Tree,
    );
    let hits = state.explorer.hits(&state.data).len();
    let next = (hits > 0).then_some(Message::Next);
    let path = state.explorer.cursor().and_then(|id| state.data.path(id));
    column![
        row![
            input::search(app.say(SEARCH), &state.search, app.say(EMPTY)).on_input(Message::Search),
            input::button(app.say(NEXT), next),
            text(hits).style(muted),
        ]
        .align_y(iced::Bottom)
        .spacing(space::SMALL),
        container(tree.editable()).width(Fill).height(340),
        shortened(path.unwrap_or_default()).style(muted),
        input::button(app.say(ADD), Some(Message::Add)).icon(Icon::Add),
    ]
    .spacing(space::LARGE)
    .max_width(560)
    .into()
}
