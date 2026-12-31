//! A form that says what is wrong when somebody leaves a field or saves.

use iced::widget::{column, container, text};
use iced::{Element, Fill, Task};
use rcubes::float::Select;
use rcubes::focus::Marked;
use rcubes::form::{Form, Submit};
use rcubes::input::{self, field};
use rcubes::layout::{Buttons, question};
use rcubes::text::muted;
use rcubes::theme::space;

use crate::app::{App, Texts};

const ABOUT: Texts = [
    "Leave a field empty and go on, or save at once. The name “Ada” is taken.",
    "Ein Feld leer lassen und weitergehen, oder gleich speichern. Der Name „Ada“ ist vergeben.",
    "Laissez un champ vide et continuez, ou enregistrez tout de suite. Le nom « Ada » est pris.",
    "Deje un campo vacío y siga, o guarde enseguida. El nombre «Ada» está ocupado.",
];
const NAME: Texts = ["&Name", "&Name", "&Nom", "&Nombre"];
const PASSWORD: Texts = ["&Password", "&Passwort", "&Mot de passe", "&Contraseña"];
const AGAIN: Texts = [
    "Password a&gain",
    "Passwort n&och einmal",
    "Mot de passe, encore une &fois",
    "Contraseña, &otra vez",
];
const KIND: Texts = [
    "Kind of account",
    "Art des Kontos",
    "Type de compte",
    "Tipo de cuenta",
];
const KINDS: [Texts; 2] = [
    ["Reader", "Leser", "Lecteur", "Lector"],
    ["Writer", "Schreiber", "Rédacteur", "Redactor"],
];
const AGREE: Texts = [
    "I have read the &rules",
    "Ich habe die &Regeln gelesen",
    "J’ai lu les &règles",
    "He leído las &reglas",
];
const SAVE: Texts = ["&Save", "&Speichern", "&Enregistrer", "&Guardar"];
const RESET: Texts = ["&Back", "&Zurück", "&Retour", "&Atrás"];

const NO_NAME: Texts = [
    "Enter a name.",
    "Einen Namen eingeben.",
    "Saisissez un nom.",
    "Escriba un nombre.",
];
const TAKEN: Texts = [
    "Somebody has this name. Take another one.",
    "Der Name ist vergeben. Einen anderen nehmen.",
    "Ce nom est déjà pris. Choisissez-en un autre.",
    "Este nombre está ocupado. Elija otro.",
];
const SHORT: Texts = [
    "Take 8 characters or more.",
    "Mindestens 8 Zeichen nehmen.",
    "Prenez au moins 8 caractères.",
    "Use al menos 8 caracteres.",
];
const DIFFERS: Texts = [
    "This is another password.",
    "Das ist ein anderes Passwort.",
    "Ce mot de passe est différent.",
    "Es otra contraseña.",
];
const NO_KIND: Texts = [
    "Choose a kind.",
    "Eine Art wählen.",
    "Choisissez un type.",
    "Elija un tipo.",
];
const UNREAD: Texts = [
    "Read the rules first.",
    "Zuerst die Regeln lesen.",
    "Lisez d’abord les règles.",
    "Lea primero las reglas.",
];

const ASK: Texts = [
    "Discard the changes?",
    "Änderungen verwerfen?",
    "Abandonner les modifications ?",
    "¿Descartar los cambios?",
];
const LOST: Texts = [
    "What you typed is not saved yet.",
    "Das Eingetippte ist noch nicht gespeichert.",
    "Votre saisie n’est pas encore enregistrée.",
    "Lo escrito aún no está guardado.",
];
const DISCARD: Texts = [
    "&Discard the changes",
    "Änderungen &verwerfen",
    "&Abandonner",
    "&Descartar los cambios",
];
const STAY: Texts = [
    "&Go on editing",
    "&Weiter bearbeiten",
    "&Continuer",
    "&Seguir editando",
];

#[derive(Debug, Clone, Default, PartialEq)]
struct Account {
    name: String,
    password: String,
    again: String,
    kind: Option<usize>,
    agreed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    Name,
    Password,
    Again,
    Kind,
    Agreed,
}

/// What is wrong in this language, in the order of the fields.
fn rules(account: &Account, language: usize) -> [(Key, Option<&'static str>); 6] {
    let short = account.password.chars().count() < 8;
    [
        (Key::Name, account.name.trim().is_empty(), NO_NAME),
        (Key::Name, account.name.trim() == "Ada", TAKEN),
        (Key::Password, short, SHORT),
        (Key::Again, account.password != account.again, DIFFERS),
        (Key::Kind, account.kind.is_none(), NO_KIND),
        (Key::Agreed, !account.agreed, UNREAD),
    ]
    .map(|(key, wrong, words)| (key, wrong.then_some(words[language])))
}

pub struct State {
    account: Account,
    form: Form<Key, Account>,
    pub asks: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            account: Account::default(),
            form: Form::new(Account::default()),
            asks: false,
        }
    }
}

/// What somebody does, and the language in which the form answers.
#[derive(Debug, Clone)]
pub struct Message(usize, Act);

#[derive(Debug, Clone)]
enum Act {
    Name(String),
    Password(String),
    Again(String),
    Kind(usize),
    Agreed(bool),
    Left(Key),
    Save,
    /// Back to what was saved.
    Reset,
    Discard,
    Stay,
}

impl State {
    pub fn update(&mut self, Message(language, act): Message) -> Task<Message> {
        let Self { account, form, .. } = self;
        let key = match act {
            Act::Name(name) => {
                account.name = name;
                Key::Name
            }
            Act::Password(password) => {
                account.password = password;
                Key::Password
            }
            Act::Again(again) => {
                account.again = again;
                Key::Again
            }
            Act::Kind(kind) => {
                account.kind = Some(kind);
                Key::Kind
            }
            Act::Agreed(agreed) => {
                account.agreed = agreed;
                Key::Agreed
            }
            Act::Left(key) => {
                form.left(&key, rules(account, language));
                return Task::none();
            }
            Act::Save => {
                match form.submit(rules(account, language)) {
                    Submit::Wrong(key) => return form.jump(&key),
                    Submit::Ready => form.begin(account.clone()),
                    // `Submit::Waits`: a check is still running.
                    _ => {}
                }
                return Task::none();
            }
            Act::Stay => {
                self.asks = false;
                return Task::none();
            }
            Act::Reset if form.is_changed(account) => {
                self.asks = true;
                return Task::none();
            }
            Act::Reset | Act::Discard => {
                self.asks = false;
                *account = form.saved().clone();
                form.begin(account.clone());
                return Task::none();
            }
        };
        form.changed(&key, rules(account, language));
        Task::none()
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let State { account, form, .. } = &app.pages.form;
    let language = app.language;
    let does = move |act| Message(language, act);
    let left = |key| does(Act::Left(key));
    let marked = |words| Marked::parse(app.say(words));

    let name = field(marked(NAME), &account.name)
        .on_input(move |text| does(Act::Name(text)))
        .on_submit(does(Act::Save))
        .error(form.error(&Key::Name));
    let password = field(marked(PASSWORD), &account.password)
        .secret()
        .on_input(move |text| does(Act::Password(text)))
        .on_submit(does(Act::Save))
        .error(form.error(&Key::Password));
    let again = field(marked(AGAIN), &account.again)
        .secret()
        .on_input(move |text| does(Act::Again(text)))
        .on_submit(does(Act::Save))
        .error(form.error(&Key::Again));
    let kinds = KINDS.map(|kind| app.say(kind));
    let kind = Select::new(
        app.say(KIND),
        kinds,
        account.kind.map(|kind| kinds[kind]),
        move |chosen| {
            let kind = kinds.iter().position(|kind| *kind == chosen);
            does(Act::Kind(kind.unwrap_or(0)))
        },
    );
    let kind = kind.placeholder(app.say(KIND));
    let agreed = input::checkbox(
        marked(AGREE),
        account.agreed,
        Some(does(Act::Agreed(!account.agreed))),
    );
    let buttons = Buttons::new()
        .accept(marked(SAVE), Some(does(Act::Save)))
        .cancel(marked(RESET), does(Act::Reset));
    let page = column![
        form.part(&Key::Name, name, left(Key::Name)),
        form.part(&Key::Password, password, left(Key::Password)),
        form.part(&Key::Again, again, left(Key::Again)),
        form.part(&Key::Kind, kind, left(Key::Kind)).says_error(),
        form.part(&Key::Agreed, agreed, left(Key::Agreed))
            .says_error(),
        buttons,
    ];
    let page = container(page.spacing(space::MEDIUM)).max_width(420);
    column![text(app.say(ABOUT)).style(muted), page]
        .spacing(space::LARGE)
        .width(Fill)
        .into()
}

/// The question before changes are lost.
pub fn over(app: &App) -> Option<Element<'_, Message>> {
    let marked = |words| Marked::parse(app.say(words));
    let does = |act| Message(app.language, act);
    app.pages.form.asks.then(|| {
        let buttons = Buttons::new()
            .danger(marked(DISCARD), Some(does(Act::Discard)))
            .cancel(marked(STAY), does(Act::Stay));
        question(app.say(ASK), app.say(LOST))
            .buttons(buttons)
            .into()
    })
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes::access;
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::checks::WINDOWS;
    use crate::pages::Page;

    fn rig(language: usize) -> Rig<App, Message> {
        load_font(rcubes::icon::FONT);
        let app = App {
            language,
            page: Page::Form,
            ..App::default()
        };
        Rig::new(app, App::view, App::update, WINDOWS[0])
    }

    fn act(language: usize, act: Act) -> Vec<Message> {
        let message = super::Message(language, act);
        vec![Message::In(crate::pages::Message::Form(message))]
    }

    fn focused(rig: &mut Rig<App, Message>) -> String {
        let all = rig.result(access::tree()).unwrap_or_default();
        let focused = all.into_iter().find(|node| node.focused);
        focused.map(|node| node.info.label).unwrap_or_default()
    }

    #[test]
    fn what_is_wrong_and_the_question_can_be_read() {
        for (language, tongue) in LANGUAGES.iter().enumerate() {
            let mut rig = rig(language);
            let theme = rig.app.theme();
            rig.carry_out(act(language, Act::Save));
            rig.frame();
            let mut found = rig.misfits_in(&theme, &WINDOWS);
            rig.app.pages.form.asks = true;
            rig.frame();
            found.extend(rig.misfits_in(&theme, &WINDOWS));
            assert!(found.is_empty(), "{tongue}\n{}", found.join("\n"));
        }
    }

    #[test]
    fn the_keyboard_alone_fills_it_in() {
        let mut rig = rig(0);
        rig.carry_out(act(0, Act::Save));
        rig.frame();
        assert_eq!(focused(&mut rig), "Name");
        rig.write("Eva");
        rig.named(Named::Enter);
        assert_eq!(focused(&mut rig), "Password");
        rig.write("a long one");
        rig.named(Named::Tab);
        rig.write("a long one");
        rig.named(Named::Enter);
        assert_eq!(focused(&mut rig), "Kind of account");
        rig.named(Named::ArrowDown);
        rig.named(Named::Tab);
        rig.named(Named::Space);
        rig.named(Named::Tab);
        assert_eq!(focused(&mut rig), "Save");
        let state = &rig.app.pages.form;
        assert!(state.form.is_changed(&state.account));
        rig.named(Named::Enter);
        let state = &rig.app.pages.form;
        assert!(!state.form.is_changed(&state.account), "saved");
    }
}
