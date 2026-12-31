//! A text of several lines, a search, and a password that can be shown.

use iced::Element;
use iced::widget::{column, container, text};
use rcubes::focus::{Marked, assign};
use rcubes::input::{self, text_editor};
use rcubes::text::{heading, muted};
use rcubes::theme::space;

use crate::app::{App, Texts};

const LINES: Texts = [
    "Several lines",
    "Mehrere Zeilen",
    "Plusieurs lignes",
    "Varias líneas",
];
const NOTE: Texts = ["Note", "Notiz", "Note", "Nota"];
const NOTE_HELP: Texts = [
    "Grows up to 8 lines. Ctrl+Enter sends it, Ctrl+Z takes back.",
    "Wächst bis auf 8 Zeilen. Strg+Eingabe schickt sie ab, Strg+Z nimmt zurück.",
    "S’agrandit jusqu’à 8 lignes. Ctrl+Entrée l’envoie, Ctrl+Z annule.",
    "Crece hasta 8 líneas. Ctrl+Intro la envía, Ctrl+Z deshace.",
];
const NOTE_TEXT: Texts = [
    "The room is on the second floor.\n\nPlease bring along:\n- the plans\n- the key",
    "Der Raum ist im zweiten Stock.\n\nBitte mitbringen:\n- die Pläne\n- den Schlüssel",
    "La salle est au deuxième étage.\n\nMerci d’apporter :\n- les plans\n- la clé",
    "La sala está en la segunda planta.\n\nPor favor, traer:\n- los planos\n- la llave",
];
const SENT: Texts = ["Sent.", "Abgeschickt.", "Envoyé.", "Enviado."];
const LETTER: Texts = [
    "Letter with a fixed height",
    "Brief mit fester Höhe",
    "Lettre de hauteur fixe",
    "Carta de altura fija",
];
const LETTER_LINE: Texts = [
    "This is line",
    "Das ist Zeile",
    "Voici la ligne",
    "Esta es la línea",
];
const REASON: Texts = ["Reason", "Grund", "Motif", "Motivo"];
const EXAMPLE: Texts = [
    "Why do you need it?",
    "Wofür wird es gebraucht?",
    "Pourquoi en avez-vous besoin ?",
    "¿Para qué se necesita?",
];
const REASON_WRONG: Texts = [
    "Please a few words.",
    "Bitte ein paar Worte.",
    "Quelques mots, s’il vous plaît.",
    "Unas palabras, por favor.",
];
const LOCKED: Texts = ["Disabled", "Gesperrt", "Désactivé", "Desactivado"];

const SEARCH: Texts = ["Search", "Suche", "Recherche", "Búsqueda"];
const EMPTY: Texts = [
    "Empty the search",
    "Suche leeren",
    "Vider la recherche",
    "Vaciar la búsqueda",
];
const FRUIT: [Texts; 5] = [
    ["Apple", "Apfel", "Pomme", "Manzana"],
    ["Pear", "Birne", "Poire", "Pera"],
    ["Cherry", "Kirsche", "Cerise", "Cereza"],
    ["Plum", "Pflaume", "Prune", "Ciruela"],
    ["Grape", "Traube", "Raisin", "Uva"],
];
const NONE: Texts = [
    "Nothing found.",
    "Nichts gefunden.",
    "Rien trouvé.",
    "No se encontró nada.",
];

const PASSWORD: Texts = ["Password", "Passwort", "Mot de passe", "Contraseña"];
const SHOW: Texts = [
    "Show the password",
    "Passwort anzeigen",
    "Afficher le mot de passe",
    "Mostrar la contraseña",
];
const PASSWORD_HELP: Texts = [
    "It is hidden again as soon as you leave the field.",
    "Beim Verlassen des Feldes wird es wieder verdeckt.",
    "Il est de nouveau masqué dès que vous quittez le champ.",
    "Se oculta de nuevo al salir del campo.",
];

/// All that have a letter, because each letter counts for the whole page.
const LETTERS: [Texts; 5] = [NOTE, LETTER, REASON, SEARCH, PASSWORD];

/// The texts of one language. A program has only one.
struct Written {
    note: text_editor::Content,
    letter: text_editor::Content,
    reason: text_editor::Content,
}

pub struct State {
    written: [Written; 4],
    sent: bool,
    search: String,
    password: String,
}

impl Default for State {
    fn default() -> Self {
        let written = std::array::from_fn(|language| {
            let lines: Vec<_> = (1..=40)
                .map(|line| format!("{} {line}.", LETTER_LINE[language]))
                .collect();
            Written {
                note: text_editor::Content::with_text(NOTE_TEXT[language]),
                letter: text_editor::Content::with_text(&lines.join("\n")),
                reason: text_editor::Content::new(),
            }
        });
        Self {
            written,
            sent: false,
            search: String::new(),
            password: "Example 123".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Which {
    Note,
    Letter,
    Reason,
}

#[derive(Debug, Clone)]
pub enum Message {
    Write(usize, Which, text_editor::Action),
    Send,
    Search(String),
    Password(String),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Write(language, which, action) => {
                self.sent &= !action.is_edit();
                let written = &mut self.written[language];
                let content = match which {
                    Which::Note => &mut written.note,
                    Which::Letter => &mut written.letter,
                    Which::Reason => &mut written.reason,
                };
                content.perform(action);
            }
            Message::Send => self.sent = true,
            Message::Search(search) => self.search = search,
            Message::Password(password) => self.password = password,
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let part = |name, content| column![heading(app.say(name), body), content].spacing(space::SMALL);
    let marked = assign(&LETTERS.map(|texts| app.say(texts)));
    let [note, letter, reason, find, password] = marked.as_slice() else {
        unreachable!("one for each word");
    };
    column![
        part(LINES, lines(app, [note, letter, reason])),
        part(SEARCH, search(app, find)),
        part(PASSWORD, secret(app, password)),
    ]
    .spacing(space::HUGE)
    .max_width(400)
    .into()
}

fn lines<'a>(app: &'a App, [note, letter, reason]: [&Marked; 3]) -> Element<'a, Message> {
    let language = app.language;
    let state = &app.pages.note;
    let written = &state.written[language];
    let write = move |which| move |action| Message::Write(language, which, action);
    let is_empty = written.reason.text().trim().is_empty();
    let sent = state.sent.then(|| text(app.say(SENT)));
    column![
        input::text_area(note.clone(), &written.note)
            .help(app.say(NOTE_HELP))
            .on_action(write(Which::Note))
            .on_submit(Message::Send),
        sent,
        input::text_area(letter.clone(), &written.letter)
            .lines(4..=4)
            .on_action(write(Which::Letter)),
        input::text_area(reason.clone(), &written.reason)
            .placeholder(app.say(EXAMPLE))
            .error(is_empty.then(|| app.say(REASON_WRONG)))
            .on_action(write(Which::Reason)),
        input::text_area(app.say(LOCKED), &written.note).lines(2..=2),
    ]
    .spacing(space::LARGE)
    .into()
}

fn search<'a>(app: &'a App, label: &Marked) -> Element<'a, Message> {
    let wanted = &app.pages.note.search;
    let found: Vec<_> = FRUIT
        .iter()
        .map(|names| app.say(*names))
        .filter(|name| name.to_lowercase().contains(&wanted.to_lowercase()))
        .collect();
    let found = if found.is_empty() {
        app.say(NONE).to_owned()
    } else {
        found.join(", ")
    };
    column![
        input::search(label.clone(), wanted, app.say(EMPTY)).on_input(Message::Search),
        container(text(found).style(muted)),
    ]
    .spacing(space::SMALL)
    .into()
}

fn secret<'a>(app: &'a App, label: &Marked) -> Element<'a, Message> {
    input::field(label.clone(), &app.pages.note.password)
        .reveal(app.say(SHOW))
        .help(app.say(PASSWORD_HELP))
        .on_input(Message::Password)
        .into()
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use iced::keyboard::{Key, Modifiers};
    use rcubes::access;
    use rcubes_test::Rig;

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::pages::Page;

    fn rig(language: usize, size: (f32, f32)) -> Rig<App, Message> {
        let app = App {
            language,
            page: Page::Note,
            ..App::default()
        };
        Rig::new(app, App::view, App::update, size)
    }

    #[test]
    fn the_keyboard_reaches_everything_in_every_language() {
        for language in 0..LANGUAGES.len() {
            for size in [(1000.0, 700.0), (500.0, 350.0)] {
                let mut rig = rig(language, size);
                let all = rig.result(access::tree()).expect("the controls");
                assert!(all.len() > 14, "{}", all.len());
                for wanted in all.iter().filter(|node| !node.info.state.disabled) {
                    rig.named(Named::Tab);
                    let now = rig.result(access::tree()).expect("the controls");
                    let now = now.into_iter().find(|node| node.focused).expect("a stop");
                    assert_eq!(now.info.label, wanted.info.label);
                    // It is all in sight, or at least as much as the window shows.
                    assert!(now.bounds.y < size.1 && now.bounds.y + now.bounds.height > 0.0);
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

    #[test]
    fn the_menu_of_a_field_speaks_every_language() {
        for language in 0..LANGUAGES.len() {
            let mut rig = rig(language, (1000.0, 700.0));
            let at = rig.find(NOTE[language]) + iced::Vector::new(0.0, 40.0);
            rig.hold(at, iced::mouse::Button::Right);
            let all = rig.result(access::tree()).expect("the controls");
            let entries: Vec<_> = all
                .iter()
                .filter(|node| node.info.role == access::Role::MenuItem)
                .map(|node| node.info.label.as_str())
                .collect();
            assert_eq!(entries.len(), 7, "{entries:?}");
            let copy = ["Copy", "Kopieren", "Copier", "Copiar"][language];
            assert!(entries.contains(&copy), "{entries:?}");
        }
    }

    #[test]
    fn a_note_is_sent_and_writing_begins_another_one() {
        let mut rig = rig(0, (1000.0, 700.0));
        let at = rig.find("Note") + iced::Vector::new(0.0, 40.0);
        rig.click(at);
        rig.press(Key::Named(Named::Enter), Modifiers::COMMAND);
        assert!(rig.app.pages.note.sent);
        rig.named(Named::ArrowLeft);
        assert!(rig.app.pages.note.sent);
        rig.write("x");
        assert!(!rig.app.pages.note.sent);
    }
}
