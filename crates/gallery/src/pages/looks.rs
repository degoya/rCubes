//! Blocks with the look of a program: rCommander as it is today, light and dark.

use iced::widget::text::Wrapping;
use iced::widget::{button, column, container, row, space as gap, text, themer};
use iced::{Border, Center, Element, Fill, Theme};
use rcubes::dock::{self, Dock};
use rcubes::float::{Entry, Item, Menu, Select, Tooltip};
use rcubes::icon::{Icon, icon};
use rcubes::input::{self, Check};
use rcubes::list::{self, Arrows, Chosen, Keys};
use rcubes::menu_bar::{self, Lead, MenuBar, Title};
use rcubes::palette::{self, Finder, Palette};
use rcubes::split::{At, Split};
use rcubes::table::{Column, Table, Width};
use rcubes::tabs::{Tab, Tabs};
use rcubes::theme::space;
use rcubes::toolbar::{Tool, toolbar};
use rcubes::tree::{Level, Tree};

use crate::app::{App, Texts};
use crate::looks::rcommander::{self as look, Tokens};

const OK: Texts = ["&Copy", "&Kopieren", "&Copier", "&Copiar"];
const CANCEL: Texts = ["Cancel", "Abbrechen", "Annuler", "Cancelar"];
const LATER: Texts = ["Later", "Später", "Plus tard", "Más tarde"];
const TARGET: Texts = ["Copy &to", "Kopieren &nach", "Copier &vers", "Copiar &en"];
const EXAMPLE: Texts = ["A folder", "Ein Ordner", "Un dossier", "Una carpeta"];
const DATES: Texts = [
    "Keep the &dates",
    "&Datum behalten",
    "Garder les &dates",
    "Conservar las &fechas",
];
const RIGHTS: Texts = [
    "Copy the rights",
    "Rechte mitkopieren",
    "Copier les droits",
    "Copiar los permisos",
];
const EXISTING: Texts = [
    "Existing files",
    "Vorhandene Dateien",
    "Fichiers existants",
    "Archivos existentes",
];
const ANSWERS: [Texts; 3] = [
    ["Ask", "Fragen", "Demander", "Preguntar"],
    ["Overwrite", "Überschreiben", "Remplacer", "Sobrescribir"],
    ["Skip", "Überspringen", "Ignorer", "Omitir"],
];
const MORE: Texts = ["More", "Mehr", "Plus", "Más"];
const MORE_TIP: Texts = [
    "Everything else that can be done with the file",
    "Alles, was sich mit der Datei sonst machen lässt",
    "Tout ce qu’on peut faire d’autre avec le fichier",
    "Todo lo demás que se puede hacer con el archivo",
];
const VIEW: Texts = ["View", "Ansehen", "Afficher", "Ver"];
const EDIT: Texts = ["Edit", "Bearbeiten", "Modifier", "Editar"];
const DELETE: Texts = ["Delete", "Löschen", "Supprimer", "Eliminar"];

const FILE: Texts = ["&File", "&Datei", "&Fichier", "&Archivo"];
const SHOW: Texts = ["&View", "&Ansicht", "&Affichage", "&Ver"];
const SORT: Texts = ["&Sort by", "&Sortieren nach", "&Trier par", "&Ordenar por"];
const MENUS: Texts = ["Menus", "Menüs", "Menus", "Menús"];

/// A folder of a panel: name and size.
const FILES: [(&str, &str); 9] = [
    ("garden", ""),
    ("letters", ""),
    ("plan.pdf", "1 204 312"),
    ("plants.csv", "18 440"),
    ("pond.png", "2 310 556"),
    ("roses.png", "1 998 031"),
    ("seeds.txt", "912"),
    ("shed.pdf", "640 118"),
    ("water.txt", "2 077"),
];
const PANEL: Texts = ["Files", "Dateien", "Fichiers", "Archivos"];
const COMMANDS: Texts = ["Commands", "Befehle", "Commandes", "Comandos"];
const TREE: Texts = ["Folders", "Ordner", "Dossiers", "Carpetas"];
const NAME: Texts = ["Name ↑", "Name ↑", "Nom ↑", "Nombre ↑"];
const SIZE: Texts = ["Size", "Größe", "Taille", "Tamaño"];

const SHEETS: Texts = ["Pages", "Seiten", "Pages", "Páginas"];
const PAGES: [Texts; 3] = [
    ["General", "Allgemein", "Général", "General"],
    ["Filter", "Filter", "Filtre", "Filtro"],
    ["Rights", "Rechte", "Droits", "Permisos"],
];
const PREVIEW: Texts = ["Preview", "Vorschau", "Aperçu", "Vista previa"];
const PLACES: [&str; 3] = ["Garden", "House", "Scans"];
const BORDER: Texts = [
    "Border between folders and files",
    "Grenze zwischen Ordnern und Dateien",
    "Limite entre les dossiers et les fichiers",
    "Límite entre las carpetas y los archivos",
];

pub struct State {
    page: usize,
    place: usize,
    border: At,
    files: Chosen<usize>,
    folder: Chosen<usize>,
    target: String,
    dates: bool,
    answer: usize,
    menu: bool,
    bar: menu_bar::State,
    commands: Finder<()>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            page: 0,
            place: 0,
            border: At::Share(0.3),
            files: {
                let mut files = Chosen::one(4);
                files.toggle(5);
                files.go_to(2, Arrows::Keep);
                files
            },
            folder: Chosen::one(1),
            target: "Projects/Garden".into(),
            dates: true,
            answer: 0,
            menu: false,
            bar: menu_bar::State::default(),
            commands: Finder::new(vec![
                palette::Entry::new("Copy", Some(())).keys("F5"),
                palette::Entry::new("Copy the path", Some(())).keys("Ctrl+P"),
                palette::Entry::new("Compare", Some(())),
            ]),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    File(list::Event<usize>),
    Folder(list::Event<usize>),
    Target(String),
    Dates,
    Answer(usize),
    Menu(bool),
    Bar(menu_bar::State),
    Command(palette::Event),
    Page(usize),
    Place(usize),
    Border(At),
    Nothing,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::File(event) => {
                let keys = Keys::new(FILES.len(), |row| row);
                self.files.follow(&event, Arrows::Keep, &keys);
            }
            Message::Folder(event) => {
                let keys = Keys::new(4, |row| row);
                self.folder.follow(&event, Arrows::Choose, &keys);
            }
            Message::Target(target) => self.target = target,
            Message::Dates => self.dates = !self.dates,
            Message::Answer(answer) => self.answer = answer,
            Message::Menu(open) => self.menu = open,
            Message::Bar(state) => self.bar = state,
            Message::Command(event) => _ = self.commands.update(event),
            Message::Page(page) => self.page = page,
            Message::Place(place) => self.place = place,
            Message::Border(at) => self.border = at,
            Message::Nothing => {}
        }
    }
}

/// The list of a panel.
fn panel(app: &App, tokens: Tokens) -> Element<'_, Message> {
    let files = &app.pages.looks.files;
    let columns = vec![
        Column::new(0, app.say(NAME), Width::REST),
        Column::new(1, app.say(SIZE), Width::fixed(96.0)).right(),
    ];
    let cell = |row: usize, column: &usize| {
        let (name, size) = FILES[row];
        let words = if *column == 0 { name } else { size };
        let words = text(words).size(look::TEXT_SIZE);
        words.wrapping(Wrapping::None).into()
    };
    // Its own mark at the row of the cursor.
    let pill = |row, cells| {
        let is_here = files.cursor() == Some(&row);
        let mark = container(gap().width(3).height(14)).style(move |theme: &Theme| {
            if is_here {
                let mark = container::background(theme.palette().primary);
                mark.border(Border::default().rounded(1.5))
            } else {
                container::Style::default()
            }
        });
        row![mark, cells].spacing(8).align_y(Center).into()
    };
    let keys = Keys::new(FILES.len(), |row| row);
    let name = |row: usize| FILES[row].0.to_owned();
    let table = Table::new(app.say(PANEL), keys, files, columns, name, cell)
        .on_event(Message::File)
        .around((look::PILL, 0.0), pill)
        .look(look::list(tokens))
        .head(look::head(tokens));
    container(table).height(Fill).into()
}

/// The palette of all commands, without its card.
fn commands(app: &App, tokens: Tokens) -> Element<'_, Message> {
    let finder = &app.pages.looks.commands;
    Palette::new(app.say(COMMANDS), finder, Message::Command)
        .placeholder(app.say(COMMANDS))
        .look(look::palette(tokens))
        .panel()
}

/// The folders beside a panel, with their signs. This page only shows them.
fn folders(app: &App, tokens: Tokens) -> Element<'_, Message> {
    const FOLDERS: [(usize, Option<bool>, &str); 4] = [
        (0, Some(true), "Projects"),
        (1, None, "Garden"),
        (1, Some(false), "House"),
        (0, None, "Scans"),
    ];
    let words = |words| {
        let words = text(words).size(look::TEXT_SIZE);
        words.wrapping(Wrapping::None)
    };
    let level = |at: usize| Level {
        depth: FOLDERS[at].0,
        open: FOLDERS[at].1,
    };
    let sign = move |at: usize| {
        let sign = match FOLDERS[at].1 {
            Some(true) => Icon::Expand,
            Some(false) => Icon::Unfold,
            None => return gap().into(),
        };
        icon(sign, look::TEXT_SIZE).into()
    };
    let keys = Keys::new(FOLDERS.len(), |row| row);
    let name = |at: usize| FOLDERS[at].2.to_owned();
    let row = move |at: usize| words(FOLDERS[at].2).into();
    let tree = Tree::new(
        app.say(TREE),
        keys,
        &app.pages.looks.folder,
        level,
        name,
        row,
    )
    .on_event(Message::Folder)
    .sign(sign)
    .look(look::folders(tokens))
    .shape(look::levels());
    container(tree).height(Fill).into()
}

/// Its bar of buttons, with icons of 24.
fn buttons(app: &App, tokens: Tokens) -> Element<'_, Message> {
    let tool = |icon, name| {
        Tool::new(input::icon_button(
            icon,
            app.say(name),
            Some(Message::Nothing),
        ))
    };
    let tools = [
        tool(Icon::Search, VIEW),
        tool(Icon::Edit, EDIT),
        Tool::line(),
        tool(Icon::Delete, DELETE),
        tool(Icon::Folder, TREE),
    ];
    toolbar(app.say(COMMANDS), app.say(MORE), tools)
        .look(look::button_bar(tokens, 24.0, 5.0, true))
        .into()
}

/// The column that shows the file at the cursor. In a narrow window it is not there.
fn preview(app: &App, tokens: Tokens) -> dock::Column<'_, Message> {
    let (name, size) = app
        .pages
        .looks
        .files
        .cursor()
        .map_or(("", ""), |row| FILES[*row]);
    let words = column![
        text(name).size(look::TEXT_SIZE),
        text(size)
            .size(look::TEXT_SIZE)
            .color(tokens.text_secondary),
    ];
    let words = container(words.spacing(6)).padding(space::LARGE);
    dock::Column::new(app.say(PREVIEW), words, 190.0)
}

/// The menus at the top of the window.
fn menus(app: &App, tokens: Tokens) -> Element<'_, Message> {
    let entry = |texts, keys| {
        let entry = Entry::new(app.say(texts), Some(Message::Nothing));
        Item::from(entry.shortcut(keys))
    };
    let name = Entry::new("&Name", Some(Message::Nothing)).shortcut("Ctrl+F3");
    let sort = vec![name.into(), entry(SIZE, "Ctrl+F6")];
    let titles = vec![
        Title::new(
            app.say(FILE),
            vec![entry(VIEW, "F3"), entry(EDIT, "F4"), entry(DELETE, "F8")],
        ),
        Title::new(
            app.say(SHOW),
            vec![
                Entry::submenu(app.say(SORT), sort).into(),
                entry(PREVIEW, "Ctrl+Q"),
            ],
        ),
    ];
    MenuBar::new(app.say(MENUS), titles, app.pages.looks.bar, Message::Bar)
        .in_place()
        .led_by(Lead::Letters)
        .look(look::menu_bar(tokens))
        .into()
}

/// The parts of a copy dialog.
fn part<'a>(app: &'a App, tokens: Tokens, open: bool) -> Element<'a, Message> {
    let state = &app.pages.looks;
    let say = |texts| app.say(texts);
    let main = look::dialog_button(button::primary);
    let other = look::dialog_button(button::secondary);
    let answers = ANSWERS.map(say);
    let answer = Select::new(
        say(EXISTING),
        answers,
        Some(answers[state.answer]),
        move |name| {
            let at = answers.iter().position(|other| *other == name);
            Message::Answer(at.unwrap_or(0))
        },
    );
    let menu = open.then(|| {
        let entry = |texts, keys| Entry::new(say(texts), Some(Message::Nothing)).shortcut(keys);
        vec![
            entry(VIEW, "F3").into(),
            entry(EDIT, "F4").into(),
            Item::Line,
            Entry::new(say(DELETE), None).shortcut("F8").into(),
        ]
    });
    let more = input::button(say(MORE), Some(Message::Menu(true))).look(other.clone());
    let more = Menu::new(more, say(MORE), menu, Message::Menu(false)).look(look::menu(tokens));
    let words = input::field(rcubes::focus::Marked::parse(say(TARGET)), &state.target);
    let dates = rcubes::focus::Marked::parse(say(DATES));
    let copy = input::button(
        rcubes::focus::Marked::parse(say(OK)),
        Some(Message::Nothing),
    );
    let cancel = input::button(say(CANCEL), Some(Message::Nothing)).icon(Icon::Close);
    let pages = PAGES.iter().enumerate();
    let pages = pages.map(|(at, title)| Tab::new(at, say(*title)));
    let pages = Tabs::new(say(SHEETS), pages.collect(), state.page, Message::Page);
    let places = PLACES.iter().enumerate();
    let places = places.map(|(at, title)| Tab::new(at, *title));
    let places = Tabs::new(say(PANEL), places.collect(), state.place, Message::Place);
    let both = Split::new(
        say(BORDER),
        folders(app, tokens),
        column![places.look(look::folder_tabs(tokens)), panel(app, tokens)],
        state.border,
        Message::Border,
    );
    let both = both.stacked().least(48.0, 120.0).usual(At::Share(0.3));
    let both = Dock::new(both.look(look::divider()), 340.0)
        .right(preview(app, tokens))
        .look(look::columns(tokens));
    let parts = column![
        buttons(app, tokens),
        menus(app, tokens),
        pages.width(Fill).look(look::page_tabs(tokens)),
        words
            .placeholder(say(EXAMPLE))
            .on_input(Message::Target)
            .look(look::captioned()),
        input::checkbox(dates, state.dates, Some(Message::Dates)).look(look::check()),
        input::checkbox(say(RIGHTS), Check::Off, None).look(look::check()),
        answer.width(200).look(look::choice()),
        row![
            copy.icon(Icon::Copy).look(main),
            cancel.look(other.clone()),
            input::button(say(LATER), None).look(other),
            Tooltip::new(more, say(MORE_TIP)).look(look::tip(tokens)),
        ]
        .spacing(space::SMALL)
        .wrap(),
        commands(app, tokens),
        container(both).height(340),
    ];
    let page = container(parts.spacing(space::MEDIUM))
        .padding(space::LARGE)
        .width(Fill);
    themer(Some(look::theme(tokens)), page)
        .text_color(|theme| theme.palette().text)
        .background(|theme| theme.palette().background.into())
        .into()
}

pub fn view(app: &App) -> Element<'_, Message> {
    let dark = app.theme().extended_palette().is_dark;
    let tokens = if dark { look::DARK } else { look::LIGHT };
    part(app, tokens, app.pages.looks.menu)
}
