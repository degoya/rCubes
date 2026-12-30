//! Cards, frames round fields, lines between parts, and a question with a field.

use iced::widget::{column, container, row};
use iced::{Element, Fill};
use rcubes::focus::assign;
use rcubes::input;
use rcubes::layout::{Buttons, Divider, card, dialog, fields};
use rcubes::text::heading;
use rcubes::theme::space;

use crate::app::{App, Texts};

const CUSTOMER: Texts = ["Customer", "Kunde", "Client", "Cliente"];
const ADDRESS: Texts = ["Address", "Anschrift", "Adresse", "Dirección"];
const NAME: Texts = ["Name", "Name", "Nom", "Nombre"];
const TOWN: Texts = ["Town", "Ort", "Ville", "Población"];
const NEWS: Texts = ["News", "Neuigkeiten", "Nouvelles", "Novedades"];
const MAILS: Texts = ["By mail", "Per Mail", "Par courriel", "Por correo"];
const LETTERS: Texts = ["By letter", "Per Brief", "Par lettre", "Por carta"];
const SAVE: Texts = ["Save", "Speichern", "Enregistrer", "Guardar"];
const RESET: Texts = ["Reset", "Zurücksetzen", "Réinitialiser", "Restablecer"];
const LINES: Texts = ["Lines", "Linien", "Lignes", "Líneas"];
const FOLDER: Texts = [
    "Open a folder",
    "Einen Ordner öffnen",
    "Ouvrir un dossier",
    "Abrir una carpeta",
];
const OR: Texts = ["or", "oder", "ou", "o"];
const EMPTY: Texts = [
    "Begin with an empty one",
    "Mit einem leeren beginnen",
    "Commencer avec un dossier vide",
    "Empezar con una vacía",
];
const HELP: Texts = ["Help", "Hilfe", "Aide", "Ayuda"];
const EARLIER: Texts = ["Earlier", "Früher", "Plus tôt", "Antes"];
const NEW: Texts = [
    "New folder...",
    "Neuer Ordner...",
    "Nouveau dossier...",
    "Nueva carpeta...",
];
const TITLE: Texts = [
    "New folder",
    "Neuer Ordner",
    "Nouveau dossier",
    "Carpeta nueva",
];
const CREATE: Texts = ["Create", "Anlegen", "Créer", "Crear"];
const CANCEL: Texts = ["Cancel", "Abbrechen", "Annuler", "Cancelar"];
const CLOSE: Texts = ["Close", "Schließen", "Fermer", "Cerrar"];
/// The folder that is there already.
const THERE: Texts = ["Letters", "Briefe", "Lettres", "Cartas"];
const TAKEN: Texts = [
    "There is a folder with this name. Choose another one.",
    "Es gibt schon einen Ordner mit diesem Namen. Wählen Sie einen anderen.",
    "Un dossier porte déjà ce nom. Choisissez-en un autre.",
    "Ya hay una carpeta con este nombre. Elija otro.",
];

#[derive(Default)]
pub struct State {
    name: String,
    town: String,
    mails: bool,
    letters: bool,
    /// The name in the question while it is open.
    asked: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Name(String),
    Town(String),
    Mails(bool),
    Letters(bool),
    Ask(Option<String>),
    Reset,
    Did,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Name(name) => self.name = name,
            Message::Town(town) => self.town = town,
            Message::Mails(on) => self.mails = on,
            Message::Letters(on) => self.letters = on,
            Message::Ask(name) => self.asked = name,
            Message::Reset => *self = Self::default(),
            Message::Did => {}
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.cards;
    let texts = [
        NAME, TOWN, MAILS, LETTERS, SAVE, RESET, FOLDER, EMPTY, HELP, NEW,
    ];
    let marked = assign(&texts.map(|texts| app.say(texts)));
    let word = |at: usize| marked[at].clone();
    let address = column![
        input::field(word(0), &state.name).on_input(Message::Name),
        input::field(word(1), &state.town).on_input(Message::Town),
    ];
    let news = column![
        input::checkbox(word(2), state.mails, Some(Message::Mails(!state.mails))),
        input::checkbox(
            word(3),
            state.letters,
            Some(Message::Letters(!state.letters))
        ),
    ];
    let content = column![
        fields(app.say(ADDRESS), address.spacing(space::SMALL)),
        fields(app.say(NEWS), news.spacing(space::SMALL)),
    ];
    let buttons = Buttons::new()
        .accept(word(4), Some(Message::Did))
        .other(word(5), Some(Message::Reset));
    let customer = card(content.spacing(space::MEDIUM))
        .title(app.say(CUSTOMER))
        .actions(buttons)
        .width(420);

    let act = |at| input::button(word(at), Some(Message::Did));
    let lines = column![
        act(6),
        Divider::new().words(app.say(OR)),
        act(7),
        Divider::new().words(app.say(EARLIER)).at_start(),
        row![
            act(8),
            container(Divider::upright()).height(28),
            input::button(word(9), Some(Message::Ask(Some(String::new()))))
        ]
        .spacing(space::MEDIUM)
        .wrap(),
    ];
    let body = iced::Settings::default().default_text_size;
    let page = column![
        customer,
        heading(app.say(LINES), body),
        lines.spacing(space::MEDIUM).max_width(420),
    ];
    page.spacing(space::LARGE).width(Fill).into()
}

/// What lies over the window.
pub fn over(app: &App) -> Option<Element<'_, Message>> {
    let asked = app.pages.cards.asked.as_ref();
    asked.map(|name| question(app, name))
}

/// A question with a field: what is wrong stands below it, and only a good name can be taken.
fn question<'a>(app: &'a App, name: &'a str) -> Element<'a, Message> {
    let is_there = name == app.say(THERE);
    let is_good = !name.is_empty() && !is_there;
    let mut field = input::field(app.say(NAME), name)
        .on_input(|name| Message::Ask(Some(name)))
        .error(is_there.then(|| app.say(TAKEN)));
    if is_good {
        field = field.on_submit(Message::Ask(None));
    }
    let buttons = Buttons::new()
        .accept(app.say(CREATE), is_good.then_some(Message::Ask(None)))
        .cancel(app.say(CANCEL), Message::Ask(None));
    dialog(app.say(TITLE), field)
        .buttons(buttons)
        .close(app.say(CLOSE), Message::Ask(None))
        .into()
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::pages::Page;

    #[test]
    fn the_question_can_be_read_and_takes_only_a_good_name() {
        load_font(rcubes::icon::FONT);
        for language in 0..LANGUAGES.len() {
            for scale in rcubes_test::SCALES {
                let app = App {
                    language,
                    page: Page::Cards,
                    ..App::default()
                };
                let size = (960.0 / scale, 1040.0 / scale);
                let mut rig: Rig<App, Message> = Rig::new(app, App::view, App::update, size);
                rig.app.pages.cards.asked = Some(String::new());
                rig.frame();
                let there = rig.app.say(THERE).to_owned();
                rig.write(&there);
                rig.named(Named::Enter);
                assert_eq!(rig.app.pages.cards.asked.as_ref(), Some(&there));
                let theme = rig.app.theme();
                assert_eq!(rig.misfits(&theme), [""; 0], "{language} at {scale}");
                rig.write("2");
                rig.named(Named::Enter);
                assert_eq!(rig.app.pages.cards.asked, None);
            }
        }
    }
}
