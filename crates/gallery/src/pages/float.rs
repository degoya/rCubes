//! What opens above the rest: tooltips, any content, menus and lists.

use iced::widget::{button, checkbox, column, container, row, text, text_input};
use iced::{Element, Fill, Theme};
use rcubes::float::{Entry, Item, Menu, Popover, Select, Tooltip, Typed};
use rcubes::focus::{Label, Marked, Stop, assign};
use rcubes::icon::Icon;
use rcubes::text::{Cut, heading, muted, note, shortened};
use rcubes::theme::{Colors, RADIUS, Role, space};

use crate::app::{App, Texts};

const EDIT: Texts = ["Edit", "Bearbeiten", "Édition", "Edición"];
const COPY: Texts = ["Copy", "Kopieren", "Copier", "Copiar"];
const PASTE: Texts = ["Paste", "Einfügen", "Coller", "Pegar"];
const RENAME: Texts = ["Rename", "Umbenennen", "Renommer", "Cambiar nombre"];
const DELETE: Texts = ["Delete", "Löschen", "Supprimer", "Eliminar"];
const MOVE: Texts = ["Move to", "Verschieben nach", "Déplacer vers", "Mover a"];
const FOLDERS: Texts = ["Folders", "Ordner", "Dossiers", "Carpetas"];
const DOCUMENTS: Texts = ["Documents", "Dokumente", "Documents", "Documentos"];
const PICTURES: Texts = ["Pictures", "Bilder", "Images", "Imágenes"];
const OTHER: Texts = ["Other", "Weitere", "Autres", "Otras"];
const ARCHIVE: Texts = ["Archive", "Archiv", "Archives", "Archivo"];
const HIDDEN: Texts = [
    "Show hidden files",
    "Verborgene Dateien zeigen",
    "Afficher les fichiers cachés",
    "Mostrar archivos ocultos",
];
const COPY_KEYS: Texts = ["Ctrl+C", "Strg+C", "Ctrl+C", "Ctrl+C"];
const PASTE_KEYS: Texts = ["Ctrl+V", "Strg+V", "Ctrl+V", "Ctrl+V"];
const DELETE_KEY: Texts = ["Del", "Entf", "Suppr", "Supr"];

const OPTIONS: Texts = ["Options", "Optionen", "Options", "Opciones"];
const NAME: Texts = ["Name", "Name", "Nom", "Nombre"];
const SIZE: Texts = ["Size", "Größe", "Taille", "Tamaño"];
const CHOOSE: Texts = ["Choose", "Auswählen", "Choisir", "Elegir"];
const SIZES: [Texts; 3] = [
    ["Small", "Klein", "Petit", "Pequeño"],
    ["Middle", "Mittel", "Moyen", "Mediano"],
    ["Large", "Groß", "Grand", "Grande"],
];
const DISABLED: Texts = [
    "Cannot be used now",
    "Zurzeit gesperrt",
    "Indisponible",
    "No disponible",
];

const TOOLTIPS: Texts = ["Tooltips", "Hinweise", "Infobulles", "Sugerencias"];
const MENUS: Texts = ["Menus", "Menüs", "Menus", "Menús"];
const CONTENT: Texts = [
    "Any content",
    "Beliebiger Inhalt",
    "Contenu libre",
    "Contenido libre",
];
const LISTS: Texts = [
    "One of a list",
    "Eines aus einer Liste",
    "Un choix dans une liste",
    "Uno de una lista",
];
const SAVE: Texts = ["Save", "Speichern", "Enregistrer", "Guardar"];
const SAVE_HINT: Texts = [
    "Writes the file to its folder. A copy of the old one stays there for thirty days.",
    "Schreibt die Datei in ihren Ordner. Dort bleibt dreißig Tage lang eine Kopie der alten.",
    "Écrit le fichier dans son dossier. Une copie de l’ancien y reste trente jours.",
    "Escribe el archivo en su carpeta. Allí queda una copia del anterior durante treinta días.",
];
const FILE: Texts = [
    "Minutes of the meeting on Monday.docx",
    "Protokoll der Besprechung am Montag.docx",
    "Compte rendu de la réunion de lundi.docx",
    "Acta de la reunión del lunes.docx",
];
const KEYS: Texts = [
    "Rest on something with the pointer, or go there with Tab.",
    "Mit dem Zeiger auf etwas ruhen oder mit Tab hingehen.",
    "Laisser le pointeur sur un élément, ou y aller avec Tab.",
    "Dejar el puntero sobre algo, o llegar con Tab.",
];
const AREA: Texts = [
    "Right click here, or press the menu key",
    "Hier rechts klicken oder die Menütaste drücken",
    "Clic droit ici, ou touche Menu",
    "Clic derecho aquí, o la tecla Menú",
];
const PLACES: Texts = ["Places", "Orte", "Lieux", "Lugares"];
const SEARCH: Texts = [
    "Type to search",
    "Tippen sucht",
    "Taper pour chercher",
    "Escribir para buscar",
];
const NOTHING: Texts = [
    "Nothing found",
    "Nichts gefunden",
    "Rien trouvé",
    "Nada encontrado",
];
const FREE: Texts = [
    "120 GB free",
    "120 GB frei",
    "120 Go libres",
    "120 GB libres",
];
const CLOSE_OTHERS: Texts = [
    "Close the others",
    "Andere schließen",
    "Fermer les autres",
    "Cerrar los demás",
];
const SURE: Texts = [
    "Close the 4 other tabs?",
    "Die 4 anderen Reiter schließen?",
    "Fermer les 4 autres onglets ?",
    "¿Cerrar las otras 4 pestañas?",
];
const CLOSE_FOUR: Texts = [
    "Close 4 tabs",
    "4 Reiter schließen",
    "Fermer 4 onglets",
    "Cerrar 4 pestañas",
];
const KEEP: Texts = ["Keep them", "Behalten", "Les garder", "Conservarlas"];
const FOOT: Texts = [
    "All of them are on this computer",
    "Alle liegen auf diesem Rechner",
    "Tous sont sur cet ordinateur",
    "Todos están en este equipo",
];
const LAST: Texts = ["Last:", "Zuletzt:", "Dernier :", "Último:"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Open {
    Menu,
    Context,
    Options,
    Places,
    Question,
}

#[derive(Default)]
pub struct State {
    open: Option<Open>,
    last: Option<Texts>,
    hidden: bool,
    size: Option<usize>,
    name: String,
    /// What is typed in the menu of places, and the one that holds.
    typed: String,
    place: usize,
    /// The question is there.
    sure: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    Open(Open),
    Close,
    Did(Texts),
    Hidden(bool),
    Size(usize),
    Name(String),
    Typed(Typed),
    Place(usize),
    Sure,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Open(what) => self.open = Some(what),
            Message::Close => {
                (self.open, self.sure) = (None, false);
                self.typed.clear();
            }
            Message::Did(what) => self.last = Some(what),
            Message::Hidden(on) => self.hidden = on,
            Message::Size(size) => self.size = Some(size),
            Message::Name(name) => self.name = name,
            Message::Typed(typed) => typed.change(&mut self.typed),
            Message::Place(place) => self.place = place,
            Message::Sure => self.sure = true,
        }
    }
}

/// A size in the language of the page.
#[derive(Debug, Clone, PartialEq)]
struct Choice(usize, &'static str);

impl std::fmt::Display for Choice {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.1)
    }
}

fn sizes<'a>(app: &App, label: Texts) -> Select<'a, Choice, Message> {
    let all = [0, 1, 2].map(|at| Choice(at, app.say(SIZES[at])));
    let chosen = app.pages.float.size.map(|at| all[at].clone());
    let send = |Choice(at, _)| Message::Size(at);
    Select::new(app.say(label), all, chosen, send).placeholder(app.say(CHOOSE))
}

fn press<'a>(label: &Marked, message: Option<Message>) -> Stop<'a, Message> {
    let shown = button(Label::new(label.clone())).on_press_maybe(message.clone());
    Stop::button(shown, &label.text, message).letter(label.letter)
}

fn items(app: &App) -> Vec<Item<Message>> {
    let entry = |texts| Entry::new(app.say(texts), Some(Message::Did(texts)));
    let hidden = app.pages.float.hidden;
    let folders = vec![
        Item::Heading(app.say(FOLDERS).into()),
        entry(DOCUMENTS).icon(Icon::Folder).into(),
        entry(PICTURES).icon(Icon::Folder).into(),
        Item::Line,
        Entry::submenu(app.say(OTHER), vec![entry(ARCHIVE).into()]).into(),
    ];
    let paste = Entry::new(app.say(PASTE), None);
    let show = Entry::new(app.say(HIDDEN), Some(Message::Hidden(!hidden)));
    vec![
        entry(COPY)
            .icon(Icon::Copy)
            .shortcut(app.say(COPY_KEYS))
            .into(),
        paste.icon(Icon::Paste).shortcut(app.say(PASTE_KEYS)).into(),
        entry(RENAME).icon(Icon::Rename).shortcut("F2").into(),
        Item::Line,
        Entry::submenu(app.say(MOVE), folders).into(),
        show.checked(hidden).into(),
        Item::Line,
        entry(DELETE)
            .icon(Icon::Delete)
            .shortcut(app.say(DELETE_KEY))
            .into(),
    ]
}

fn options<'a>(app: &App) -> Element<'a, Message> {
    let state = &app.pages.float;
    let hidden = state.hidden;
    let marked = assign(&[HIDDEN, NAME, SIZE].map(|texts| app.say(texts)));
    let [show, name, size] = &marked[..] else {
        unreachable!("one for each word");
    };
    let toggle = row![
        // no-keyboard: the stop below goes round the box and its words
        checkbox(hidden).on_toggle(Message::Hidden),
        Label::new(show.clone())
    ];
    let toggle = Stop::toggle(
        toggle.spacing(space::SMALL),
        &show.text,
        Some(Message::Hidden(!hidden)),
    )
    .checked(hidden)
    .letter(show.letter);
    let field = text_input("", &state.name).on_input(Message::Name);
    let field = Stop::field(field, &name.text).letter(name.letter);
    column![
        toggle,
        column![Label::new(name.clone()), field].spacing(space::TINY),
        column![
            Label::new(size.clone()),
            sizes(app, SIZE).letter(size.letter)
        ]
        .spacing(space::TINY),
    ]
    .spacing(space::MEDIUM)
    .width(260)
    .into()
}

/// Typing searches here, and the place that holds has a ground of its own.
fn places(app: &App) -> Vec<Item<Message>> {
    let state = &app.pages.float;
    let typed = state.typed.to_lowercase();
    let all = [DOCUMENTS, PICTURES, ARCHIVE, OTHER]
        .into_iter()
        .enumerate();
    let found = all.filter(|(_, texts)| app.say(*texts).to_lowercase().contains(&typed));
    let words = if state.typed.is_empty() {
        app.say(SEARCH)
    } else {
        &state.typed
    };
    let mut items = vec![Item::Heading(words.to_owned())];
    items.extend(found.map(|(at, texts)| {
        let entry = Entry::new(app.say(texts), Some(Message::Place(at)));
        let entry = entry.checked(at == state.place);
        entry.detail(app.say(FREE)).detail_right().into()
    }));
    if items.len() == 1 {
        items.push(Entry::new(app.say(NOTHING), None).into());
    }
    items
}

/// A question in the place of the entries.
fn question(app: &App) -> Vec<Item<Message>> {
    if app.pages.float.sure {
        vec![
            Item::Heading(app.say(SURE).into()),
            Entry::new(app.say(CLOSE_FOUR), Some(Message::Did(CLOSE_FOUR))).into(),
            Entry::new(app.say(KEEP), Some(Message::Did(KEEP))).into(),
        ]
    } else {
        let others = Entry::new(app.say(CLOSE_OTHERS), Some(Message::Sure));
        vec![others.stays().into()]
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.float;
    let body = iced::Settings::default().default_text_size;
    let is_open = |what| state.open == Some(what);
    let marked = assign(&[EDIT, SAVE, OPTIONS, PLACES, CLOSE_OTHERS].map(|texts| app.say(texts)));
    let [edit, save, more, place, others] = &marked[..] else {
        unreachable!("one for each word");
    };

    let face = press(edit, Some(Message::Open(Open::Menu))).expanded(is_open(Open::Menu));
    let menu = Menu::new(
        face,
        &edit.text,
        is_open(Open::Menu).then(|| items(app)),
        Message::Close,
    );
    let face = press(place, Some(Message::Open(Open::Places))).expanded(is_open(Open::Places));
    let items_of_places = is_open(Open::Places).then(|| places(app));
    let places = Menu::new(face, &place.text, items_of_places, Message::Close)
        .without_ticks()
        .foot(app.say(FOOT))
        .foot_icon(Icon::Info)
        .as_wide()
        .on_type(&state.typed, Message::Typed);
    let face = press(others, Some(Message::Open(Open::Question))).expanded(is_open(Open::Question));
    let items_of_question = is_open(Open::Question).then(|| question(app));
    let question = Menu::new(face, &others.text, items_of_question, Message::Close)
        .page(usize::from(state.sure))
        .asks(state.sure);
    let menus = row![menu, places, question].spacing(space::MEDIUM).wrap();
    let area = container(text(app.say(AREA)))
        .padding(space::LARGE)
        .width(Fill)
        .style(frame);
    let area = Stop::button(area, app.say(AREA), Some(Message::Open(Open::Context)));
    let context = Menu::context(
        area,
        app.say(EDIT),
        is_open(Open::Context).then(|| items(app)),
        Message::Open(Open::Context),
        Message::Close,
    );

    let name = container(shortened(app.say(FILE)).cut(Cut::Middle))
        .padding([space::TINY, space::SMALL])
        .width(180)
        .style(frame);
    let name = Stop::button(name, app.say(FILE), Some(Message::Did(FILE)));
    let hints = row![
        Tooltip::new(press(save, Some(Message::Did(SAVE))), app.say(SAVE_HINT)),
        Tooltip::whole(name).above(),
    ];
    let face = press(more, Some(Message::Open(Open::Options))).expanded(is_open(Open::Options));
    let popover = Popover::new(
        face,
        app.say(OPTIONS),
        is_open(Open::Options).then(|| options(app)),
        Message::Close,
    );

    let lists = row![
        sizes(app, LISTS).width(160),
        sizes(app, DISABLED)
            .placeholder(app.say(DISABLED))
            .enabled(false)
            .width(200),
    ];
    let title = |name| heading(app.say(name), body);
    let last = state.last.map_or("", |last| app.say(last));
    column![
        column![title(MENUS), menus, context].spacing(space::MEDIUM),
        column![
            title(TOOLTIPS),
            note(app.say(KEYS), body).style(muted),
            hints.spacing(space::MEDIUM).wrap(),
        ]
        .spacing(space::MEDIUM),
        column![title(CONTENT), popover].spacing(space::MEDIUM),
        column![title(LISTS), lists.spacing(space::MEDIUM).wrap()].spacing(space::MEDIUM),
        text(format!("{} {last}", app.say(LAST))),
    ]
    .spacing(space::HUGE)
    .width(Fill)
    .into()
}

fn frame(theme: &Theme) -> container::Style {
    let edge = Colors::of(theme).field_border();
    let ground: iced::Color = Colors::of(theme).get(Role::Surface).into();
    container::background(ground).border(iced::border::rounded(RADIUS).color(edge).width(1))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use iced::keyboard::key::Named;
    use iced::mouse::Button;
    use rcubes::access::{self, Node};
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::pages::Page;

    fn rig(look: usize, language: usize, size: (f32, f32)) -> Rig<App, Message> {
        load_font(rcubes::icon::FONT);
        let app = App {
            look,
            language,
            page: Page::Float,
            ..App::default()
        };
        Rig::new(app, App::view, App::update, size)
    }

    fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
        rig.result(access::tree()).unwrap_or_default()
    }

    /// Goes to a control with Tab.
    fn walk(rig: &mut Rig<App, Message>, label: &str) {
        for _ in 0..nodes(rig).len() {
            if nodes(rig)
                .iter()
                .any(|node| node.focused && node.info.label == label)
            {
                return;
            }
            rig.named(Named::Tab);
        }
        panic!("{label} cannot be reached");
    }

    /// Opens one thing after the other with the keyboard and looks at each.
    fn each_open(rig: &mut Rig<App, Message>, mut look: impl FnMut(&mut Rig<App, Message>, &str)) {
        let language = rig.app.language;
        walk(rig, EDIT[language]);
        rig.named(Named::Enter);
        look(rig, "menu");
        for key in [Named::End, Named::ArrowUp, Named::ArrowUp, Named::Enter] {
            rig.named(key);
        }
        for key in [Named::End, Named::ArrowRight] {
            rig.named(key);
        }
        let menus = |node: &&Node| node.info.role == access::Role::Menu;
        assert_eq!(nodes(rig).iter().filter(menus).count(), 3);
        look(rig, "submenus");
        rig.named(Named::Escape);
        walk(rig, PLACES[language]);
        rig.named(Named::Enter);
        look(rig, "places");
        rig.write("zz");
        look(rig, "nothing found");
        rig.named(Named::Escape);
        rig.named(Named::Escape);
        walk(rig, CLOSE_OTHERS[language]);
        rig.named(Named::Enter);
        rig.named(Named::Enter);
        look(rig, "question");
        rig.named(Named::Escape);
        for (label, name) in [(SAVE, "hint"), (FILE, "whole")] {
            walk(rig, label[language]);
            rig.now += Duration::from_millis(500);
            rig.frame();
            let hint = |node: &Node| node.info.role == access::Role::Tooltip;
            assert!(nodes(rig).iter().any(hint), "{name}");
            look(rig, name);
        }
        walk(rig, OPTIONS[language]);
        rig.named(Named::Enter);
        look(rig, "options");
        walk(rig, SIZE[language]);
        rig.named(Named::Enter);
        look(rig, "options-list");
        rig.named(Named::Escape);
        rig.named(Named::Escape);
        walk(rig, LISTS[language]);
        rig.named(Named::Enter);
        look(rig, "list");
        rig.named(Named::Escape);
        assert_eq!(rig.app.pages.float.open, None);
    }

    /// The same windows as in `checks`: the usual one, a small and a narrow one, at 100 to 200
    /// percent.
    #[test]
    fn what_is_open_can_be_read_in_every_language() {
        let mut found = Vec::new();
        for (language, tongue) in LANGUAGES.iter().enumerate() {
            for (width, height) in [(1280.0, 800.0), (1366.0, 768.0), (960.0, 1040.0)] {
                for scale in rcubes_test::SCALES {
                    let mut rig = rig(0, language, (width / scale, height / scale));
                    let theme = rig.app.theme();
                    each_open(&mut rig, |rig, name| {
                        assert_eq!(rig.restless(), None, "{name}");
                        let faults = rig.misfits(&theme).into_iter();
                        found.extend(
                            faults.map(|fault| {
                                format!("{tongue}, {name}, {width} at {scale}: {fault}")
                            }),
                        );
                    });
                }
            }
        }
        assert!(found.is_empty(), "\n{}\n", found.join("\n"));
    }

    #[test]
    fn a_right_click_opens_the_same_menu() {
        let mut rig = rig(0, 0, (1000.0, 800.0));
        let at = rig.find(AREA[0]);
        rig.hold(at, Button::Right);
        rig.let_go(Button::Right);
        assert_eq!(rig.app.pages.float.open, Some(Open::Context));
        let copy = rig.find(COPY[0]);
        rig.click(copy);
        let state = &rig.app.pages.float;
        assert_eq!((state.open, state.last), (None, Some(COPY)));
    }
}
