//! Another name for a row of a list, a tree and a table, and which columns a table shows.

use iced::widget::{column, container, row, text};
use iced::{Element, Fill};
use rcubes::float::{Entry, Item, Menu};
use rcubes::focus::Marked;
use rcubes::input;
use rcubes::layout::{Buttons, dialog};
use rcubes::list::{Arrows, Chosen, Event, Keys, Naming, Rename, stem};
use rcubes::table::{
    self, Choice, Chooser, ChooserEvent, ChooserWords, Column, Table, Width, choose_columns,
    column_items,
};
use rcubes::text::{muted, note, shortened};
use rcubes::theme::space;
use rcubes::tree::{Level, Tree};

use crate::app::{App, Texts};

const HINT: Texts = [
    "The button or two slow clicks give the row another name. Enter takes it, Escape drops it.",
    "Der Knopf oder zwei langsame Klicks geben der Zeile einen anderen Namen. Eingabe nimmt ihn, Escape verwirft ihn.",
    "Le bouton ou deux clics lents donnent un autre nom à la ligne. Entrée le prend, Échap l’abandonne.",
    "El botón o dos clics lentos dan otro nombre a la fila. Intro lo acepta, Escape lo descarta.",
];
const RENAME: Texts = ["&Rename", "&Umbenennen", "&Renommer", "&Renombrar"];
const NEW_NAME: Texts = ["New name", "Neuer Name", "Nouveau nom", "Nombre nuevo"];
const FOLDERS: Texts = ["Folders", "Ordner", "Dossiers", "Carpetas"];
const FILES: Texts = ["Files", "Dateien", "Fichiers", "Archivos"];
const COLUMNS: Texts = ["&Columns", "&Spalten", "&Colonnes", "&Columnas"];
const MORE: Texts = ["&More...", "&Mehr...", "&Plus...", "&Más..."];
const TITLES: [Texts; 4] = [
    ["Name", "Name", "Nom", "Nombre"],
    ["Size", "Größe", "Taille", "Tamaño"],
    ["Changed", "Geändert", "Modifié", "Modificado"],
    ["Owner", "Besitzer", "Propriétaire", "Propietario"],
];
const UP: Texts = ["Move up", "Nach oben", "Monter", "Subir"];
const DOWN: Texts = ["Move down", "Nach unten", "Descendre", "Bajar"];
const USUAL: Texts = [
    "&Standard columns",
    "&Standardspalten",
    "Colonnes &standard",
    "Columnas e&stándar",
];
const OK: Texts = ["OK", "OK", "OK", "Aceptar"];
const CANCEL: Texts = ["Cancel", "Abbrechen", "Annuler", "Cancelar"];
const CLOSE: Texts = ["Close", "Schließen", "Fermer", "Cerrar"];

/// The names of the folders and files as nobody has changed them, and the depth of a folder.
const TREE: [(Texts, usize); 4] = [
    (["Projects", "Projekte", "Projets", "Proyectos"], 0),
    (["Garden", "Garten", "Jardin", "Jardín"], 1),
    (["House", "Haus", "Maison", "Casa"], 1),
    (["Letters", "Briefe", "Lettres", "Cartas"], 0),
];
const TABLE: [(&str, &str, &str, &str); 4] = [
    ("garden.jpg", "2 MB", "2026-05-03", "Erika"),
    ("plan.pdf", "340 KB", "2026-06-09", "Max"),
    ("report.2026.odt", "88 KB", "2026-08-21", "Max"),
    ("seeds.txt", "2 KB", "2026-04-01", "Erika"),
];
/// The columns by their numbers, and whether they are to be seen.
const SHOWN: [(usize, bool); 4] = [(0, true), (1, true), (2, true), (3, false)];

/// Where a row stands: in the tree or in the table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum In {
    Tree,
    Table,
}

pub struct State {
    folder: Chosen<usize>,
    file: Chosen<usize>,
    /// The other names that somebody gave.
    folders: [Option<String>; 4],
    files: [Option<String>; 4],
    typed: Option<(In, usize, String)>,
    columns: Vec<(usize, bool)>,
    menu: bool,
    chooser: Option<Chooser<usize>>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            folder: Chosen::one(1),
            file: Chosen::one(1),
            folders: Default::default(),
            files: Default::default(),
            typed: None,
            columns: SHOWN.to_vec(),
            menu: false,
            chooser: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Row(In, Event<usize>),
    /// This row, which has this name now.
    Begin(In, usize, String),
    Name(Naming),
    Column(table::Event<usize>),
    Menu(bool),
    Show(usize, bool),
    More(Chooser<usize>),
    Chooser(ChooserEvent),
    Take,
    Cancel,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Row(at, event) => {
                let chosen = match at {
                    In::Tree => &mut self.folder,
                    In::Table => &mut self.file,
                };
                chosen.follow(&event, Arrows::Choose, &Keys::new(4, |row| row));
            }
            Message::Begin(at, row, name) => self.typed = Some((at, row, name)),
            Message::Name(Naming::Typed(name)) => {
                if let Some((_, _, typed)) = &mut self.typed {
                    *typed = name;
                }
            }
            Message::Name(Naming::Drop) => self.typed = None,
            Message::Name(_) => {
                if let Some((at, row, name)) = self.typed.take().filter(|one| !one.2.is_empty()) {
                    let names = match at {
                        In::Tree => &mut self.folders,
                        In::Table => &mut self.files,
                    };
                    names[row] = Some(name);
                }
            }
            Message::Column(table::Event::Menu { .. }) => self.menu = true,
            Message::Column(table::Event::Move { id, before }) => {
                let at = |columns: &[(usize, bool)], id| columns.iter().position(|one| one.0 == id);
                if let Some(from) = at(&self.columns, id) {
                    let column = self.columns.remove(from);
                    let to = before.and_then(|before| at(&self.columns, before));
                    self.columns
                        .insert(to.unwrap_or(self.columns.len()), column);
                }
            }
            Message::Column(_) => {}
            Message::Menu(open) => self.menu = open,
            Message::Show(id, shown) => {
                let mut columns = self.columns.iter_mut();
                if let Some(column) = columns.find(|column| column.0 == id) {
                    column.1 = shown;
                }
            }
            Message::More(chooser) => self.chooser = Some(chooser),
            Message::Chooser(event) => {
                if let Some(chooser) = &mut self.chooser {
                    chooser.update(event);
                }
            }
            Message::Take => {
                if let Some(chooser) = self.chooser.take() {
                    let columns = chooser.choices().map(|one| (one.id, one.shown));
                    self.columns = columns.collect();
                }
            }
            Message::Cancel => self.chooser = None,
        }
    }
}

fn name(app: &App, at: In, row: usize) -> String {
    let state = &app.pages.names;
    let (own, usual) = match at {
        In::Tree => (&state.folders[row], app.say(TREE[row].0)),
        In::Table => (&state.files[row], TABLE[row].0),
    };
    own.clone().unwrap_or_else(|| usual.to_owned())
}

/// The field for the row of this part whose name somebody types.
fn renames(app: &App, at: In) -> Option<Rename<'_, usize, Message>> {
    let typed = app.pages.names.typed.as_ref();
    let (_, row, text) = typed.filter(|(other, ..)| *other == at)?;
    let rename = Rename::new(*row, app.say(NEW_NAME), text, Message::Name);
    Some(match at {
        In::Tree => rename,
        In::Table => rename.marks(stem(text)),
    })
}

/// What a list tells, where two slow clicks begin to type.
fn heard(app: &App, at: In, event: Event<usize>) -> Message {
    match event {
        Event::Rename(row) => Message::Begin(at, row, name(app, at, row)),
        event => Message::Row(at, event),
    }
}

/// The button that does the same.
fn renaming(app: &App, at: In, chosen: &Chosen<usize>) -> input::Button<Message> {
    let begin = chosen.cursor();
    let begin = begin.map(|row| Message::Begin(at, *row, name(app, at, *row)));
    let words = match at {
        In::Tree => Marked::parse(app.say(RENAME)),
        // A letter for one of the two.
        In::Table => Marked::from(app.say(RENAME).replace('&', "")),
    };
    input::button(words, begin)
}

fn choices(app: &App, columns: &[(usize, bool)]) -> Vec<Choice<usize>> {
    let choice = |(id, shown): &(usize, bool)| {
        let choice = Choice::new(*id, app.say(TITLES[*id]), *shown);
        if *id == 0 { choice.fixed() } else { choice }
    };
    columns.iter().map(choice).collect()
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.names;
    let body = iced::Settings::default().default_text_size;
    let level = |row: usize| Level {
        depth: TREE[row].1,
        open: (row == 0).then_some(true),
    };
    let keys = || Keys::new(4, |row| row);
    let folder = |row| name(app, In::Tree, row);
    let tree = Tree::new(
        app.say(FOLDERS),
        keys(),
        &state.folder,
        level,
        folder,
        move |row| text(folder(row)).into(),
    );
    let tree = tree
        .on_event(|event| heard(app, In::Tree, event))
        .slow_clicks()
        .rename(renames(app, In::Tree));

    let shown = state.columns.iter().filter(|(_, shown)| *shown);
    let columns = shown.map(|(id, _)| {
        let title = app.say(TITLES[*id]);
        match id {
            0 => Column::new(*id, title, Width::REST),
            1 => Column::new(*id, title, Width::fixed(80.0)).right(),
            _ => Column::new(*id, title, Width::fixed(112.0)),
        }
        .unsorted()
    });
    let cell = |row: usize, id: &usize| {
        let (_, size, changed, owner) = TABLE[row];
        shortened(match id {
            0 => name(app, In::Table, row),
            1 => size.to_owned(),
            2 => changed.to_owned(),
            _ => owner.to_owned(),
        })
        .into()
    };
    let file = |row| name(app, In::Table, row);
    let table = Table::new(
        app.say(FILES),
        keys(),
        &state.file,
        columns.collect(),
        file,
        cell,
    );
    let table = table
        .on_event(|event| heard(app, In::Table, event))
        .on_columns(Message::Column)
        .slow_clicks()
        .rename(0, renames(app, In::Table));

    let items = state.menu.then(|| {
        let mut items = column_items(&choices(app, &state.columns), Message::Show);
        let chooser = Chooser::new(choices(app, &state.columns)).usual(choices(app, &SHOWN));
        let more = Entry::new(app.say(MORE), Some(Message::More(chooser)));
        items.extend([Item::Line, more.into()]);
        items
    });
    let label = Marked::parse(app.say(COLUMNS));
    let name = label.text.clone();
    let menu = input::button(label, Some(Message::Menu(true))).stop();
    let menu = Menu::new(menu.expanded(state.menu), name, items, Message::Menu(false));
    let page = column![
        note(app.say(HINT), body).style(muted),
        container(tree).height(120),
        renaming(app, In::Tree, &state.folder),
        container(table).height(160),
        row![renaming(app, In::Table, &state.file), menu].spacing(space::SMALL),
    ];
    let page = page.spacing(space::MEDIUM).width(Fill);
    page.into()
}

/// What lies over the window.
pub fn over(app: &App) -> Option<Element<'_, Message>> {
    let chooser = app.pages.names.chooser.as_ref()?;
    let name = Marked::parse(app.say(COLUMNS)).text;
    let words = ChooserWords::new(name, app.say(UP), app.say(DOWN));
    let words = words.usual(Marked::parse(app.say(USUAL)));
    let list = choose_columns(words, chooser, Message::Chooser).height(136);
    let buttons = Buttons::new()
        .accept(app.say(OK), Some(Message::Take))
        .cancel(app.say(CANCEL), Message::Cancel);
    let open = dialog(app.say(COLUMNS).replace('&', ""), list)
        .buttons(buttons)
        .close(app.say(CLOSE), Message::Cancel)
        .width(360.0);
    Some(open.into())
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message as Sent};
    use crate::pages::Page;

    #[test]
    fn the_menu_the_dialog_and_the_field_can_be_read_in_every_language() {
        load_font(rcubes::icon::FONT);
        let mut found = Vec::new();
        for (language, tongue) in LANGUAGES.iter().enumerate() {
            for scale in rcubes_test::SCALES {
                let app = App {
                    language,
                    page: Page::Names,
                    ..App::default()
                };
                let size = (960.0 / scale, 1040.0 / scale);
                let mut rig: Rig<App, Sent> = Rig::new(app, App::view, App::update, size);
                let theme = rig.app.theme();
                let mut look = |rig: &mut Rig<App, Sent>, what: &str| {
                    rig.frame();
                    let faults = rig.misfits(&theme).into_iter();
                    found.extend(faults.map(|fault| format!("{tongue}, {what}, {scale}: {fault}")));
                };
                rig.app.pages.names.menu = true;
                look(&mut rig, "menu");
                rig.app.pages.names.menu = false;
                let chooser = Chooser::new(choices(&rig.app, &SHOWN));
                let chooser = chooser.usual(choices(&rig.app, &SHOWN));
                rig.app.pages.names.chooser = Some(chooser);
                look(&mut rig, "dialog");
                rig.app.pages.names.chooser = None;
                for at in [In::Tree, In::Table] {
                    let name = name(&rig.app, at, 1);
                    rig.app.pages.names.typed = Some((at, 1, name));
                    look(&mut rig, "field");
                    rig.write("Z");
                    rig.named(Named::Enter);
                    assert_eq!(rig.app.pages.names.typed, None);
                }
                assert_eq!(name(&rig.app, In::Tree, 1), "Z");
                assert_eq!(name(&rig.app, In::Table, 1), "Z.pdf");
            }
        }
        assert!(found.is_empty(), "\n{}\n", found.join("\n"));
    }
}
