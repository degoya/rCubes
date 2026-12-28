//! Buttons, text fields, checkboxes, radio buttons and switches, each in every state.

use iced::widget::operation::focus;
use iced::widget::{Column, Row, column, container, row};
use iced::{Element, Task};
use rcubes::focus::{Marked, assign};
use rcubes::icon::Icon;
use rcubes::input::{self, Check, Kind};
use rcubes::text::heading;
use rcubes::theme::{Density, space};

use crate::app::{App, Texts};

const BUTTONS: Texts = ["Buttons", "Knöpfe", "Boutons", "Botones"];
const DISABLED: Texts = ["Disabled", "Gesperrt", "Désactivé", "Desactivado"];
const HEIGHTS: Texts = [
    "Three heights",
    "Drei Höhen",
    "Trois hauteurs",
    "Tres alturas",
];
const LONG: Texts = [
    "Long words in narrow room",
    "Lange Wörter auf wenig Platz",
    "Longs mots à l’étroit",
    "Palabras largas en poco espacio",
];
const FIELDS: Texts = ["Text fields", "Textfelder", "Champs de texte", "Campos"];
const CHOICES: Texts = ["Choices", "Auswahl", "Choix", "Opciones"];

const KINDS: [(Kind, Icon, Texts); 4] = [
    (
        Kind::Main,
        Icon::Save,
        ["Save", "Speichern", "Enregistrer", "Guardar"],
    ),
    (
        Kind::Secondary,
        Icon::Copy,
        ["Copy", "Kopieren", "Copier", "Copiar"],
    ),
    (
        Kind::Quiet,
        Icon::Help,
        ["Explain", "Erklären", "Expliquer", "Explicar"],
    ),
    (
        Kind::Danger,
        Icon::Delete,
        ["Delete", "Löschen", "Supprimer", "Eliminar"],
    ),
];
const REFRESH: Texts = ["Refresh", "Aktualisieren", "Actualiser", "Actualizar"];
const ACCEPT: Texts = [
    "Accept all changes in the folder",
    "Alle Änderungen im Ordner übernehmen",
    "Accepter toutes les modifications du dossier",
    "Aceptar todos los cambios de la carpeta",
];

const NAME: Texts = ["Name", "Name", "Nom", "Nombre"];
const NAME_HELP: Texts = [
    "It stands above every letter.",
    "Er steht über jedem Brief.",
    "Il figure en tête de chaque lettre.",
    "Aparece encima de cada carta.",
];
const EXAMPLE: Texts = [
    "for example Mia Example",
    "zum Beispiel Mia Muster",
    "par exemple Mia Exemple",
    "por ejemplo Mía Ejemplo",
];
const EMPTY: Texts = ["Empty", "Leeren", "Vider", "Vaciar"];
const LIMIT: Texts = [
    "Largest size",
    "Höchste Größe",
    "Taille maximale",
    "Tamaño máximo",
];
const GIGABYTE: Texts = ["GB", "GB", "Go", "GB"];
const LIMIT_WRONG: Texts = [
    "Only digits, please, such as 250.",
    "Bitte nur Ziffern, zum Beispiel 250.",
    "Uniquement des chiffres, par exemple 250.",
    "Solo cifras, por ejemplo 250.",
];
const PASSWORD: Texts = ["Password", "Passwort", "Mot de passe", "Contraseña"];
const SERVER: Texts = ["Server", "Server", "Serveur", "Servidor"];

const BACKUP: Texts = [
    "Back up everything",
    "Alles sichern",
    "Tout sauvegarder",
    "Guardar todo",
];
const PARTS: [Texts; 2] = [
    ["Pictures", "Bilder", "Images", "Imágenes"],
    ["Letters", "Briefe", "Lettres", "Cartas"],
];
const RHYTHM: Texts = ["How often", "Wie oft", "Fréquence", "Frecuencia"];
const RHYTHMS: [Texts; 3] = [
    ["Every day", "Jeden Tag", "Chaque jour", "Cada día"],
    ["Every week", "Jede Woche", "Chaque semaine", "Cada semana"],
    ["Never", "Nie", "Jamais", "Nunca"],
];
const NIGHT: Texts = [
    "Only at night",
    "Nur nachts",
    "Seulement la nuit",
    "Solo de noche",
];

/// All that have a letter, because each letter counts for the whole page.
const LETTERS: [Texts; 8] = [
    NAME, LIMIT, PASSWORD, BACKUP, PARTS[0], PARTS[1], RHYTHM, NIGHT,
];

pub struct State {
    name: String,
    limit: String,
    password: String,
    parts: [bool; 2],
    rhythm: usize,
    night: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            name: "Mia".to_owned(),
            limit: "25o".to_owned(),
            password: "example".to_owned(),
            parts: [true, false],
            rhythm: 0,
            night: true,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Pressed,
    Name(String),
    Clear,
    Limit(String),
    Password(String),
    All(bool),
    Part(usize),
    Rhythm(usize),
    Night(bool),
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Pressed => {}
            Message::Name(name) => self.name = name,
            Message::Clear => {
                self.name.clear();
                return focus("name");
            }
            Message::Limit(limit) => self.limit = limit,
            Message::Password(password) => self.password = password,
            Message::All(on) => self.parts = [on; 2],
            Message::Part(part) => self.parts[part] = !self.parts[part],
            Message::Rhythm(rhythm) => self.rhythm = rhythm,
            Message::Night(night) => self.night = night,
        }
        Task::none()
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let part = |name, content| column![heading(app.say(name), body), content].spacing(space::SMALL);
    let marked = assign(&LETTERS.map(|texts| app.say(texts)));
    let (names, words) = marked.split_at(3);
    column![
        part(BUTTONS, buttons(app)),
        part(FIELDS, fields(app, names)),
        part(CHOICES, choices(app, words)),
    ]
    .spacing(space::HUGE)
    .into()
}

fn buttons(app: &App) -> Element<'_, Message> {
    let line = |on_press: Option<Message>| {
        let kinds = KINDS.map(|(kind, icon, words)| {
            let button = input::button(app.say(words), on_press.clone());
            button.kind(kind).icon(icon).into()
        });
        let icon = input::icon_button(Icon::Refresh, app.say(REFRESH), on_press);
        let line = Row::with_children(kinds).push(icon);
        line.spacing(space::MEDIUM).wrap()
    };
    let heights = Density::ALL.map(|density| {
        let button = input::button(app.say(KINDS[1].2), Some(Message::Pressed));
        button.density(density).into()
    });
    let narrow = [Kind::Main, Kind::Secondary].map(|kind| {
        let button = input::button(app.say(ACCEPT), Some(Message::Pressed));
        container(button.kind(kind)).max_width(180).into()
    });
    column![
        line(Some(Message::Pressed)),
        app.say(DISABLED),
        line(None),
        app.say(HEIGHTS),
        Row::with_children(heights).spacing(space::MEDIUM).wrap(),
        app.say(LONG),
        Row::with_children(narrow).spacing(space::MEDIUM).wrap(),
    ]
    .spacing(space::MEDIUM)
    .into()
}

fn fields<'a>(app: &'a App, marked: &[Marked]) -> Element<'a, Message> {
    let state = &app.pages.input;
    let [name, limit, password] = marked else {
        unreachable!("one for each word");
    };
    let number = state.limit.bytes().all(|digit| digit.is_ascii_digit());
    column![
        input::field(name.clone(), &state.name)
            .id("name")
            .placeholder(app.say(EXAMPLE))
            .help(app.say(NAME_HELP))
            .clear(app.say(EMPTY), Message::Clear)
            .on_input(Message::Name),
        input::field(limit.clone(), &state.limit)
            .unit(app.say(GIGABYTE))
            .error((!number).then(|| app.say(LIMIT_WRONG)))
            .width(200)
            .on_input(Message::Limit),
        input::field(password.clone(), &state.password)
            .secret()
            .on_input(Message::Password),
        input::field(app.say(SERVER), "example.org"),
    ]
    .spacing(space::LARGE)
    .max_width(400)
    .into()
}

fn choices<'a>(app: &'a App, marked: &[Marked]) -> Element<'a, Message> {
    let state = &app.pages.input;
    let [backup, pictures, letters, rhythm, night] = marked else {
        unreachable!("one for each word");
    };
    let all = match state.parts {
        [true, true] => Check::On,
        [false, false] => Check::Off,
        _ => Check::Mixed,
    };
    let toggled = Message::All(all != Check::On);
    let parts = [pictures, letters].into_iter().zip(0..);
    let parts = parts.map(|(words, at)| {
        let on = state.parts[at];
        input::checkbox(words.clone(), on, Some(Message::Part(at))).into()
    });
    let rhythms = || RHYTHMS.into_iter().map(|words| app.say(words)).enumerate();
    let used = column![
        input::checkbox(backup.clone(), all, Some(toggled)),
        container(Column::with_children(parts)).padding([0.0, space::HUGE]),
        input::radio(rhythm.clone(), rhythms(), Some(state.rhythm)).on_choose(Message::Rhythm),
        input::switch(
            night.clone(),
            state.night,
            Some(Message::Night(!state.night))
        ),
    ];
    // The same, disabled.
    let disabled = column![
        app.say(DISABLED),
        input::checkbox(app.say(BACKUP), all, None),
        input::checkbox(app.say(PARTS[0]), state.parts[0], None),
        input::checkbox(app.say(PARTS[1]), state.parts[1], None),
        input::radio(app.say(RHYTHM), rhythms(), Some(state.rhythm)),
        input::switch(app.say(NIGHT), state.night, None),
        input::switch(app.say(NIGHT), !state.night, None),
    ];
    row![used.spacing(space::SMALL), disabled.spacing(space::SMALL)]
        .spacing(space::HUGE * 2.0)
        .wrap()
        .into()
}

#[cfg(test)]
mod tests {
    use iced::advanced::widget::operation::{Operation, Outcome, black_box};
    use iced::keyboard::key::Named;
    use rcubes::access::{self, Node};
    use rcubes_test::Rig;

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::pages::Page;

    fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
        let mut tree = access::tree();
        rig.operate(&mut black_box(&mut tree));
        let Outcome::Some(nodes) = tree.finish() else {
            panic!("the tree is there at once");
        };
        nodes
    }

    #[test]
    fn the_keyboard_reaches_everything_in_every_language() {
        for language in 0..LANGUAGES.len() {
            for size in [(1000.0, 700.0), (500.0, 350.0)] {
                let app = App {
                    language,
                    page: Page::Input,
                    ..App::default()
                };
                let mut rig = Rig::new(app, App::view, App::update, size);
                let all = nodes(&mut rig);
                assert!(all.len() > 30, "{}", all.len());
                for wanted in all.iter().filter(|node| !node.info.state.disabled) {
                    rig.named(Named::Tab);
                    let now = nodes(&mut rig).into_iter().find(|node| node.focused);
                    let now = now.map(|node| node.info.label);
                    assert_eq!(now.as_ref(), Some(&wanted.info.label));
                }
            }
        }
    }

    #[test]
    fn every_language_has_enough_letters() {
        for language in 0..LANGUAGES.len() {
            let marked = assign(&LETTERS.map(|texts| texts[language]));
            assert!(marked.iter().all(|one| one.letter.is_some()), "{marked:?}");
        }
    }
}
