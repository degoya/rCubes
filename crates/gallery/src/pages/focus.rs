//! Controls of iced that the keyboard reaches, and a question that keeps the focus.

use iced::widget::{
    button, checkbox, column, container, opaque, radio, row, stack, text, text_input,
};
use iced::{Element, Fill};
use rcubes::access::Role;
use rcubes::focus::{Area, Label, Marked, Stop, assign, neighbours};
use rcubes::theme::{RADIUS_LARGE, space};

use crate::app::{App, Texts};

const SAVE: Texts = ["Save", "Speichern", "Enregistrer", "Guardar"];
const SEND: Texts = ["Send", "Senden", "Envoyer", "Enviar"];
const REMEMBER: Texts = [
    "Remember me",
    "Angemeldet bleiben",
    "Se souvenir",
    "Recordarme",
];
const NAME: Texts = ["Name", "Name", "Nom", "Nombre"];
const SIZE: Texts = ["Size", "Größe", "Taille", "Tamaño"];
const ASK: Texts = ["Ask", "Fragen", "Demander", "Preguntar"];
const UNASKED: Texts = [
    "Ask unexpectedly",
    "Überraschend fragen",
    "Demander par surprise",
    "Preguntar por sorpresa",
];
const SIZES: [Texts; 3] = [
    ["Small", "Klein", "Petit", "Pequeño"],
    ["Middle", "Mittel", "Moyen", "Mediano"],
    ["Large", "Groß", "Grand", "Grande"],
];
const KEYS: Texts = [
    "Tab and Shift+Tab walk. Space and Enter press. Hold Alt to see the letters.",
    "Tab und Umschalt+Tab gehen weiter. Leertaste und Enter drücken. Alt halten zeigt die Buchstaben.",
    "Tab et Maj+Tab avancent. Espace et Entrée appuient. Maintenir Alt montre les lettres.",
    "Tab y Mayús+Tab avanzan. Espacio e Intro pulsan. Mantener Alt muestra las letras.",
];
const READER: Texts = [
    "On Linux and Windows a screen reader can read this window and use it.",
    "Unter Linux und Windows kann ein Vorleseprogramm dieses Fenster lesen und bedienen.",
    "Sous Linux et Windows, un lecteur d’écran peut lire et utiliser cette fenêtre.",
    "En Linux y Windows, un lector de pantalla puede leer y usar esta ventana.",
];
const QUESTION: Texts = [
    "Overwrite the file?",
    "Datei überschreiben?",
    "Remplacer le fichier ?",
    "¿Sobrescribir el archivo?",
];
const PATIENCE: Texts = [
    "It ignores the keys until they have rested for a moment.",
    "Sie überhört die Tasten, bis diese kurz geruht haben.",
    "Elle ignore les touches jusqu’à une courte pause.",
    "Ignora las teclas hasta una breve pausa.",
];
const OVERWRITE: Texts = ["Overwrite", "Überschreiben", "Remplacer", "Sobrescribir"];
const KEEP: Texts = ["Keep", "Behalten", "Conserver", "Conservar"];
const LAST: Texts = ["Last:", "Zuletzt:", "Dernier :", "Último:"];

#[derive(Default)]
pub struct State {
    remember: bool,
    size: usize,
    name: String,
    /// The open question, and whether it comes unasked.
    question: Option<bool>,
    last: Option<Texts>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Pressed(Texts),
    Remember(bool),
    Size(usize),
    Name(String),
    Ask(bool),
    Answer(Texts),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Pressed(what) => self.last = Some(what),
            Message::Remember(on) => self.remember = on,
            Message::Size(size) => self.size = size,
            Message::Name(name) => self.name = name,
            Message::Ask(unasked) => self.question = Some(unasked),
            Message::Answer(answer) => {
                self.question = None;
                self.last = Some(answer);
            }
        }
    }
}

fn press<'a>(marked: &Marked, message: Option<Message>) -> Stop<'a, Message> {
    let shown = button(Label::new(marked.clone())).on_press_maybe(message.clone());
    Stop::button(shown, &marked.text, message).letter(marked.letter)
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.focus;
    let words = [SAVE, SEND, REMEMBER, NAME, SIZE, ASK, UNASKED].map(|texts| app.say(texts));
    let marked = assign(&words);
    let [save, send, remember, name, size, ask, unasked] = &marked[..] else {
        unreachable!("one for each word");
    };

    let buttons = row![
        press(save, Some(Message::Pressed(SAVE))),
        press(send, None),
        press(ask, Some(Message::Ask(false))),
        press(unasked, Some(Message::Ask(true))),
    ];
    let on = state.remember;
    let toggle = row![
        // no-keyboard: the stop below goes round the box and its words
        checkbox(on).on_toggle(Message::Remember),
        Label::new(remember.clone())
    ];
    let toggle = Stop::toggle(
        toggle.spacing(space::SMALL),
        &remember.text,
        Some(Message::Remember(!on)),
    )
    .checked(on)
    .letter(remember.letter);

    let sizes = [0, 1, 2];
    let (before, after) = neighbours(&sizes, Some(&state.size));
    let radios = sizes.map(|at| {
        let chosen = Some(state.size);
        // no-keyboard: the stop below goes round the whole group
        radio(app.say(SIZES[at]), at, chosen, Message::Size).into()
    });
    let choice = Stop::choice(
        row(radios).spacing(space::LARGE).wrap(),
        &size.text,
        before.copied().map(Message::Size),
        after.copied().map(Message::Size),
    )
    .role(Role::Radio)
    .value(app.say(SIZES[state.size]))
    .letter(size.letter);

    let field = text_input("", &state.name).on_input(Message::Name);
    let field = Stop::field(field, &name.text).letter(name.letter);
    let last = state.last.map_or("", |last| app.say(last));
    let page = column![
        text(app.say(KEYS)),
        text(app.say(READER)),
        buttons.spacing(space::MEDIUM).wrap(),
        toggle,
        column![Label::new(size.clone()), choice].spacing(space::SMALL),
        column![Label::new(name.clone()), field].spacing(space::TINY),
        text(format!("{} {last}", app.say(LAST))),
    ]
    .spacing(space::LARGE)
    .width(Fill);
    let layers = std::iter::once(page.into());
    stack(layers.chain(state.question.map(|unasked| question(app, unasked)))).into()
}

fn question(app: &App, unasked: bool) -> Element<'_, Message> {
    let marked = assign(&[app.say(OVERWRITE), app.say(KEEP)]);
    let answers = row![
        press(&marked[0], Some(Message::Answer(OVERWRITE))),
        press(&marked[1], Some(Message::Answer(KEEP))).safe(),
    ];
    let patience = unasked.then(|| text(app.say(PATIENCE)));
    let card = column![
        text(app.say(QUESTION)),
        patience,
        answers.spacing(space::MEDIUM).wrap()
    ]
    .spacing(space::LARGE);
    let card = container(card).padding(space::LARGE).style(|theme| {
        let all = theme.extended_palette();
        let edge = iced::border::rounded(RADIUS_LARGE).width(1.0);
        container::background(all.background.weak.color)
            .border(edge.color(all.background.strong.color))
    });
    let area = Area::new(card, app.say(QUESTION));
    let area = if unasked { area.unasked() } else { area };
    opaque(container(area).center(Fill))
}

#[cfg(test)]
mod tests {
    use iced::advanced::widget::Operation;
    use iced::advanced::widget::operation::{Outcome, black_box};
    use iced::keyboard::key::Named;
    use rcubes::access::{self, Node};
    use rcubes_test::Rig;

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::pages::Page;

    fn rig(language: usize, size: (f32, f32)) -> Rig<App, Message> {
        let app = App {
            language,
            page: Page::Focus,
            ..App::default()
        };
        Rig::new(app, App::view, App::update, size)
    }

    fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
        let mut tree = access::tree();
        rig.operate(&mut black_box(&mut tree));
        let Outcome::Some(nodes) = tree.finish() else {
            panic!("the tree is there at once");
        };
        nodes
    }

    fn focused(rig: &mut Rig<App, Message>) -> Option<String> {
        let mut nodes = nodes(rig).into_iter().filter(|node| node.focused);
        nodes.next().map(|node| node.info.label)
    }

    #[test]
    fn the_keyboard_reaches_everything_in_every_language() {
        for language in 0..LANGUAGES.len() {
            // The same window at 100 and at 200 percent.
            for size in [(1000.0, 700.0), (500.0, 350.0)] {
                let mut rig = rig(language, size);
                let all = nodes(&mut rig);
                let usable = all.iter().filter(|node| !node.info.state.disabled);
                for wanted in usable {
                    rig.named(Named::Tab);
                    assert_eq!(focused(&mut rig).as_ref(), Some(&wanted.info.label));
                }
            }
        }
    }

    #[test]
    fn every_language_has_enough_letters() {
        for language in 0..LANGUAGES.len() {
            let words = [SAVE, SEND, REMEMBER, NAME, SIZE, ASK, UNASKED];
            let marked = assign(&words.map(|texts| texts[language]));
            assert!(marked.iter().all(|one| one.letter.is_some()), "{marked:?}");
        }
    }

    #[test]
    fn the_question_opens_on_the_safe_answer_and_gives_the_focus_back() {
        let mut rig = rig(0, (1000.0, 700.0));
        for _ in 0..nodes(&mut rig).len() {
            if focused(&mut rig).as_deref() == Some("Ask") {
                break;
            }
            rig.named(Named::Tab);
        }
        assert_eq!(focused(&mut rig).as_deref(), Some("Ask"));
        rig.named(Named::Enter);
        assert_eq!(focused(&mut rig).as_deref(), Some("Keep"));
        rig.named(Named::Enter);
        assert_eq!(focused(&mut rig).as_deref(), Some("Ask"));
        assert!(rig.app.pages.focus.question.is_none());
    }
}
