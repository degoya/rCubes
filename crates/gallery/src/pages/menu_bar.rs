//! A menu bar, keys that are drawn as keys, and which keys are possible next.

use iced::widget::{column, container, row};
use iced::{Element, Fill, Theme};
use rcubes::float::{Entry, Item, Tooltip};
use rcubes::focus::assign;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::menu_bar::{self, MenuBar, Title};
use rcubes::shortcut::{Keys, NextKeys};
use rcubes::text::{heading, muted, note};
use rcubes::theme::{Colors, RADIUS, Role, space};

use crate::app::{App, Texts};

const BAR: Texts = ["Menu bar", "Menüleiste", "Barre de menus", "Barra de menús"];
const MORE: Texts = ["More menus", "Weitere Menüs", "Autres menus", "Más menús"];
const HINT: Texts = [
    "A click opens a menu, then it follows the pointer. `Alt` or `F10` leads to the titles, the arrows from one to the next.",
    "Ein Klick öffnet ein Menü, dann folgt es dem Zeiger. `Alt` oder `F10` führt zu den Titeln, die Pfeile von einem zum nächsten.",
    "Un clic ouvre un menu, puis il suit le pointeur. `Alt` ou `F10` mène aux titres, les flèches de l’un à l’autre.",
    "Un clic abre un menú, que luego sigue al puntero. `Alt` o `F10` lleva a los títulos, las flechas de uno a otro.",
];
const NARROW: Texts = [
    "In a narrow window",
    "In einem schmalen Fenster",
    "Dans une fenêtre étroite",
    "En una ventana estrecha",
];
const GREY: Texts = [
    "As if a dialog were open",
    "Wie bei offenem Dialog",
    "Comme si un dialogue était ouvert",
    "Como con un diálogo abierto",
];
const NAME: Texts = ["Name", "Name", "Nom", "Nombre"];

const FILE: Texts = ["&File", "&Datei", "&Fichier", "&Archivo"];
const NEW: Texts = ["New", "Neu", "Nouveau", "Nuevo"];
const RECENT: Texts = ["Recent", "Zuletzt geöffnet", "Récents", "Recientes"];
const MINUTES: Texts = [
    "Minutes.docx",
    "Protokoll.docx",
    "Compte rendu.docx",
    "Acta.docx",
];
const PLAN: Texts = ["Plan.docx", "Plan.docx", "Projet.docx", "Proyecto.docx"];
const PRINT: Texts = ["Print", "Drucken", "Imprimer", "Imprimir"];
const EDIT: Texts = ["&Edit", "&Bearbeiten", "&Édition", "&Editar"];
const COPY: Texts = ["Copy", "Kopieren", "Copier", "Copiar"];
const PASTE: Texts = ["Paste", "Einfügen", "Coller", "Pegar"];
const VIEW: Texts = ["&View", "&Ansicht", "&Affichage", "&Ver"];
const HIDDEN: Texts = [
    "Show hidden files",
    "Verborgene Dateien zeigen",
    "Afficher les fichiers cachés",
    "Mostrar archivos ocultos",
];
const ORDERS: [Texts; 3] = [
    ["By name", "Nach Name", "Par nom", "Por nombre"],
    ["By date", "Nach Datum", "Par date", "Por fecha"],
    ["By size", "Nach Größe", "Par taille", "Por tamaño"],
];
const HELP: Texts = ["&Help", "&Hilfe", "Aid&e", "Ay&uda"];
const ABOUT: Texts = ["About", "Über", "À propos", "Acerca de"];

const NEW_KEYS: Texts = ["Ctrl+N", "Strg+N", "Ctrl+N", "Ctrl+N"];
const PRINT_KEYS: Texts = ["Ctrl+P", "Strg+P", "Ctrl+P", "Ctrl+P"];
const COPY_KEYS: Texts = ["Ctrl+C", "Strg+C", "Ctrl+C", "Ctrl+C"];
const PASTE_KEYS: Texts = [
    "Ctrl+Shift+V",
    "Strg+Umschalt+V",
    "Ctrl+Maj+V",
    "Ctrl+Mayús+V",
];

const KEYS: Texts = ["Keys", "Tasten", "Touches", "Teclas"];
const SAID: Texts = [
    "`Ctrl+S` saves the letter, `Ctrl+K, S` saves all of them.",
    "`Strg+S` speichert den Brief, `Strg+K, S` speichert alle.",
    "`Ctrl+S` enregistre la lettre, `Ctrl+K, S` les enregistre toutes.",
    "`Ctrl+S` guarda la carta, `Ctrl+K, S` las guarda todas.",
];
const SAVE: Texts = ["Save", "Speichern", "Enregistrer", "Guardar"];
const SAVE_HINT: Texts = [
    "Saves the letter `Ctrl+S`",
    "Speichert den Brief `Strg+S`",
    "Enregistre la lettre `Ctrl+S`",
    "Guarda la carta `Ctrl+S`",
];
const NEXT: Texts = [
    "Which keys come next?",
    "Welche Tasten kommen jetzt?",
    "Quelles touches ensuite ?",
    "¿Qué teclas siguen?",
];
const AFTER: [Texts; 2] = [
    [
        "After Ctrl+K",
        "Nach Strg+K",
        "Après Ctrl+K",
        "Después de Ctrl+K",
    ],
    [
        "After Ctrl+G",
        "Nach Strg+G",
        "Après Ctrl+G",
        "Después de Ctrl+G",
    ],
];
const STEPS: [[(&str, Texts); 3]; 2] = [
    [("N", NEW), ("P", PRINT), ("F1", ABOUT)],
    [("1", ORDERS[0]), ("2", ORDERS[1]), ("3", ORDERS[2])],
];

#[derive(Default)]
pub struct State {
    bar: menu_bar::State,
    narrow: menu_bar::State,
    grey: bool,
    hidden: bool,
    order: usize,
    name: String,
    /// How often somebody asked for the next keys.
    asked: usize,
}

#[derive(Debug, Clone)]
pub enum Message {
    Bar(menu_bar::State),
    Narrow(menu_bar::State),
    Grey(bool),
    Hidden(bool),
    Order(usize),
    Name(String),
    Did,
    Ask,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Bar(state) => self.bar = state,
            Message::Narrow(state) => self.narrow = state,
            Message::Grey(on) => self.grey = on,
            Message::Hidden(on) => self.hidden = on,
            Message::Order(order) => self.order = order,
            Message::Name(name) => self.name = name,
            Message::Did => {}
            Message::Ask => self.asked += 1,
        }
    }
}

fn titles(app: &App) -> Vec<Title<Message>> {
    let state = &app.pages.menu_bar;
    let entry = |texts| Entry::new(app.say(texts), Some(Message::Did));
    let recent = vec![entry(MINUTES).into(), entry(PLAN).into()];
    let file = vec![
        entry(NEW)
            .icon(Icon::Add)
            .shortcut(app.say(NEW_KEYS))
            .into(),
        Entry::submenu(app.say(RECENT), recent).into(),
        Item::Line,
        entry(PRINT)
            .icon(Icon::Print)
            .shortcut(app.say(PRINT_KEYS))
            .into(),
    ];
    let edit = vec![
        entry(COPY)
            .icon(Icon::Copy)
            .shortcut(app.say(COPY_KEYS))
            .into(),
        Entry::new(app.say(PASTE), None)
            .icon(Icon::Paste)
            .shortcut(app.say(PASTE_KEYS))
            .into(),
    ];
    let hidden = Entry::new(app.say(HIDDEN), Some(Message::Hidden(!state.hidden)));
    let mut view = vec![hidden.checked(state.hidden).into(), Item::Line];
    view.extend(ORDERS.iter().enumerate().map(|(at, order)| {
        let entry = Entry::new(app.say(*order), Some(Message::Order(at)));
        entry.chosen(state.order == at).into()
    }));
    vec![
        Title::new(app.say(FILE), file),
        Title::new(app.say(EDIT), edit),
        Title::new(app.say(VIEW), view),
        Title::new(app.say(HELP), vec![entry(ABOUT).into()]),
    ]
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.menu_bar;
    let body = iced::Settings::default().default_text_size;
    let title = |name| heading(app.say(name), body);
    let marked = assign(&[NAME, SAVE, NEXT, GREY].map(|texts| app.say(texts)));
    let [name, save, next, grey] = &marked[..] else {
        unreachable!("one for each word");
    };
    let bar = MenuBar::new(app.say(BAR), titles(app), state.bar, Message::Bar)
        .more(app.say(MORE))
        .drawn_keys()
        .enabled(!state.grey);
    // Only the first bar has the letters: a window has one.
    let narrow = MenuBar::new(app.say(BAR), titles(app), state.narrow, Message::Narrow)
        .more(app.say(MORE))
        .enabled(!state.grey);
    let framed = |bar| container(bar).padding(space::TINY).style(frame);
    let hint = Tooltip::new(
        input::button(save.clone(), Some(Message::Did)),
        app.say(SAVE_HINT),
    );
    let page = column![
        column![
            title(BAR),
            framed(bar).width(Fill),
            input::field(name.clone(), &state.name).on_input(Message::Name),
            Keys::new(app.say(HINT)),
            input::checkbox(grey.clone(), state.grey, Some(Message::Grey(!state.grey))),
            note(app.say(NARROW), body).style(muted),
            framed(narrow).width(150),
        ]
        .spacing(space::MEDIUM),
        column![
            title(KEYS),
            Keys::new(app.say(SAID)),
            row![
                hint.drawn_keys(),
                input::button(next.clone(), Some(Message::Ask))
            ]
            .spacing(space::MEDIUM)
            .wrap(),
        ]
        .spacing(space::MEDIUM),
    ]
    .spacing(space::HUGE)
    .width(Fill);
    let step = state.asked.checked_sub(1).map(|asked| asked % 2);
    let keys = step.map(|step| {
        let keys = STEPS[step].iter();
        let keys = keys.map(|(key, does)| ((*key).to_owned(), app.say(*does).to_owned()));
        keys.collect()
    });
    NextKeys::new(page, app.say(AFTER[step.unwrap_or(0)]), keys).into()
}

fn frame(theme: &Theme) -> container::Style {
    let edge = Colors::of(theme).get(Role::Border);
    let ground: iced::Color = Colors::of(theme).get(Role::Surface).into();
    container::background(ground).border(iced::border::rounded(RADIUS).color(edge).width(1))
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes::access::{self, Node, Role};
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::pages::Page;

    fn rig(language: usize, size: (f32, f32)) -> Rig<App, Message> {
        load_font(rcubes::icon::FONT);
        let app = App {
            language,
            page: Page::MenuBar,
            ..App::default()
        };
        Rig::new(app, App::view, App::update, size)
    }

    fn nodes(rig: &mut Rig<App, Message>, role: Role) -> Vec<Node> {
        let nodes = rig.result(access::tree()).unwrap_or_default();
        let nodes = nodes.into_iter();
        nodes.filter(|node| node.info.role == role).collect()
    }

    /// Every menu of both bars and the next keys, in the narrowest window of `checks` at 100 to 200 percent.
    #[test]
    fn what_is_open_can_be_read_in_every_language() {
        let mut found = Vec::new();
        for (language, tongue) in LANGUAGES.iter().enumerate() {
            for scale in rcubes_test::SCALES {
                let size = (960.0 / scale, 1040.0 / scale);
                let mut rig = rig(language, size);
                let theme = rig.app.theme();
                let mut look = |rig: &mut Rig<App, Message>, what: &str| {
                    assert_eq!(rig.restless(), None, "{what}");
                    let faults = rig.misfits(&theme).into_iter();
                    let at = format!("{tongue}, {what}, at {scale}");
                    found.extend(faults.map(|fault| format!("{at}: {fault}")));
                };
                rig.named(Named::F10);
                rig.named(Named::ArrowDown);
                for title in 0..4 {
                    look(&mut rig, &format!("menu {title}"));
                    for menu in nodes(&mut rig, Role::Menu) {
                        let inside = menu.bounds;
                        assert!(inside.x >= 0.0 && inside.x + inside.width <= size.0);
                        assert!(inside.y >= 0.0 && inside.y + inside.height <= size.1);
                    }
                    rig.named(Named::ArrowRight);
                }
                rig.named(Named::Escape);
                rig.app.pages.menu_bar.asked = 1;
                rig.frame();
                look(&mut rig, "next keys");
                assert_eq!(nodes(&mut rig, Role::ListItem).len(), 3);
            }
        }
        assert!(found.is_empty(), "\n{}\n", found.join("\n"));
    }
}
