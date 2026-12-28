//! A page of settings with a search.

use iced::widget::operation::focus;
use iced::{Element, Task};
use rcubes::float::Select;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::layout::{Entry, Group, Settings};

use crate::app::{App, Texts};

const SEARCH: Texts = [
    "Search the settings",
    "Einstellungen durchsuchen",
    "Rechercher dans les réglages",
    "Buscar en los ajustes",
];
const EXAMPLE: Texts = [
    "for example night",
    "zum Beispiel Nacht",
    "par exemple nuit",
    "por ejemplo noche",
];
const EMPTY: Texts = ["Empty", "Leeren", "Vider", "Vaciar"];
const NOTHING: Texts = [
    "No setting has these words.",
    "Keine Einstellung enthält diese Wörter.",
    "Aucun réglage ne contient ces mots.",
    "Ningún ajuste contiene estas palabras.",
];

const LOOK: Texts = ["Look", "Aussehen", "Apparence", "Apariencia"];
const COLOURS: Texts = ["Colours", "Farben", "Couleurs", "Colores"];
const COLOURS_ABOUT: Texts = [
    "High contrast helps where the light is bad, too.",
    "Hoher Kontrast hilft auch bei schlechtem Licht.",
    "Un contraste élevé aide aussi quand la lumière est mauvaise.",
    "El contraste alto también ayuda con poca luz.",
];
/// What nobody sees, but may type.
const COLOURS_MORE: Texts = [
    "theme night mode",
    "Design Nacht Modus",
    "thème nuit mode",
    "tema noche modo",
];
const LOOKS: [Texts; 3] = [
    ["Light", "Hell", "Clair", "Claro"],
    ["Dark", "Dunkel", "Sombre", "Oscuro"],
    [
        "High contrast",
        "Hoher Kontrast",
        "Contraste élevé",
        "Contraste alto",
    ],
];
const MOTION: Texts = [
    "Less motion",
    "Weniger Bewegung",
    "Moins de mouvement",
    "Menos movimiento",
];

const MAIL: Texts = ["Messages", "Nachrichten", "Messages", "Mensajes"];
const MAIL_ABOUT: Texts = [
    "It holds for all accounts.",
    "Das gilt für alle Konten.",
    "Cela vaut pour tous les comptes.",
    "Vale para todas las cuentas.",
];
const SOUND: Texts = [
    "Play a sound when a message comes",
    "Ton abspielen, wenn eine Nachricht kommt",
    "Émettre un son à l’arrivée d’un message",
    "Reproducir un sonido al llegar un mensaje",
];
const SOUND_ABOUT: Texts = [
    "It stays silent between 10 in the evening and 7 in the morning.",
    "Zwischen 22 und 7 Uhr bleibt er stumm.",
    "Il reste muet entre 22 heures et 7 heures.",
    "Permanece en silencio entre las 22 y las 7 horas.",
];
const OWN: Texts = [
    "Use an own server",
    "Eigenen Server benutzen",
    "Utiliser son propre serveur",
    "Usar un servidor propio",
];
const SERVER: Texts = ["Server", "Server", "Serveur", "Servidor"];
const SERVER_ABOUT: Texts = [
    "Its name in the network, such as mail.example.org.",
    "Sein Name im Netz, zum Beispiel mail.example.org.",
    "Son nom sur le réseau, par exemple mail.example.org.",
    "Su nombre en la red, por ejemplo mail.example.org.",
];
const PICTURES: Texts = [
    "Pictures in messages",
    "Bilder in Nachrichten",
    "Images dans les messages",
    "Imágenes en los mensajes",
];
const PICTURES_WHEN: [Texts; 3] = [
    ["Always", "Immer", "Toujours", "Siempre"],
    [
        "From people I know",
        "Von Bekannten",
        "De mes contacts",
        "De personas conocidas",
    ],
    ["Never", "Nie", "Jamais", "Nunca"],
];
const AGAIN: Texts = [
    "Start again",
    "Neu beginnen",
    "Recommencer",
    "Empezar de nuevo",
];
const AGAIN_ABOUT: Texts = [
    "Every setting gets its first value back.",
    "Alle Einstellungen bekommen ihren ersten Wert zurück.",
    "Chaque réglage reprend sa première valeur.",
    "Cada ajuste recupera su primer valor.",
];
const RESET: Texts = ["Reset", "Zurücksetzen", "Réinitialiser", "Restablecer"];

#[derive(Default)]
pub struct State {
    typed: String,
    look: usize,
    motion: bool,
    sound: bool,
    own: bool,
    server: String,
    pictures: usize,
}

#[derive(Debug, Clone)]
pub enum Message {
    Typed(String),
    Clear,
    Look(usize),
    Motion(bool),
    Sound(bool),
    Own(bool),
    Server(String),
    Pictures(usize),
    Reset,
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Typed(typed) => self.typed = typed,
            Message::Clear => {
                self.typed.clear();
                return focus("settings-search");
            }
            Message::Look(look) => self.look = look,
            Message::Motion(on) => self.motion = on,
            Message::Sound(on) => self.sound = on,
            Message::Own(on) => self.own = on,
            Message::Server(server) => self.server = server,
            Message::Pictures(when) => self.pictures = when,
            Message::Reset => *self = Self::default(),
        }
        Task::none()
    }
}

/// A value with its name in the language of the page.
#[derive(Debug, Clone, PartialEq)]
struct Choice(usize, &'static str);

impl std::fmt::Display for Choice {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.1)
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.settings;
    let look = [0, 1, 2].map(|at| Choice(at, app.say(LOOKS[at])));
    let chosen = look[state.look].clone();
    let look = Select::new(app.say(COLOURS), look, Some(chosen), |Choice(at, _)| {
        Message::Look(at)
    });
    let switch = |words, on: bool, message: fn(bool) -> Message| {
        Entry::tick(input::switch(app.say(words), on, Some(message(!on))))
    };
    let server = state.own.then(|| {
        let field = input::field(app.say(SERVER), &state.server).on_input(Message::Server);
        Entry::field(field).about(app.say(SERVER_ABOUT))
    });
    let when = PICTURES_WHEN.map(|words| app.say(words));
    let pictures = input::radio(
        app.say(PICTURES),
        when.into_iter().enumerate(),
        Some(state.pictures),
    )
    .on_choose(Message::Pictures);
    let reset = input::button(app.say(RESET), Some(Message::Reset)).icon(Icon::Reset);

    let first = [
        Entry::select(look)
            .about(app.say(COLOURS_ABOUT))
            .keywords(app.say(COLOURS_MORE)),
        switch(MOTION, state.motion, Message::Motion),
    ];
    let mail = [
        switch(SOUND, state.sound, Message::Sound).about(app.say(SOUND_ABOUT)),
        switch(OWN, state.own, Message::Own),
    ];
    let mail = mail.into_iter().chain(server);
    let mail = mail.chain([
        Entry::content("", pictures).keywords([&[app.say(PICTURES)], &when[..]].concat().join(" ")),
        Entry::button(app.say(AGAIN), reset).about(app.say(AGAIN_ABOUT)),
    ]);
    let search = input::field(app.say(SEARCH), &state.typed)
        .id("settings-search")
        .placeholder(app.say(EXAMPLE))
        .clear(app.say(EMPTY), Message::Clear)
        .on_input(Message::Typed);
    Settings::new([
        Group::new(app.say(LOOK), first),
        Group::new(app.say(MAIL), mail).about(app.say(MAIL_ABOUT)),
    ])
    .search(search, app.say(NOTHING))
    .letters()
    .into()
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes::access::{self, Role};
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::checks::WINDOWS;
    use crate::pages::Page;

    fn rig(language: usize, typed: &str) -> Rig<App, Message> {
        load_font(rcubes::icon::FONT);
        let mut app = App {
            language,
            page: Page::Settings,
            ..App::default()
        };
        app.pages.settings.typed = typed.into();
        app.pages.settings.own = true;
        Rig::new(app, App::view, App::update, WINDOWS[0])
    }

    #[test]
    fn what_was_found_can_be_read_too() {
        for (language, tongue) in LANGUAGES.iter().enumerate() {
            for typed in ["", "e", "zzz"] {
                let mut rig = rig(language, typed);
                let theme = rig.app.theme();
                let found = rig.misfits_in(&theme, &WINDOWS);
                assert!(
                    found.is_empty(),
                    "{typed:?}, {tongue}\n{}",
                    found.join("\n")
                );
            }
        }
    }

    #[test]
    fn a_hidden_word_finds_the_colours_in_every_language() {
        for (language, night) in ["night", "nacht", "NUIT", "noche"].into_iter().enumerate() {
            let mut rig = rig(language, night);
            let all = rig.result(access::tree()).unwrap_or_default();
            let mut selects = all.iter().filter(|node| node.info.role == Role::Select);
            let first = selects.find(|node| node.info.label == COLOURS[language]);
            assert!(first.is_some(), "{night}");
            assert!(!all.iter().any(|node| node.info.label == MOTION[language]));
        }
    }

    #[test]
    fn the_keyboard_reaches_every_entry() {
        let mut rig = rig(0, "");
        let all = rig.result(access::tree()).unwrap_or_default();
        for wanted in all.iter().filter(|node| node.info.role != Role::Heading) {
            rig.named(Named::Tab);
            let now = rig.result(access::tree()).unwrap_or_default();
            let focused = now.into_iter().find(|node| node.focused);
            assert_eq!(focused.map(|node| node.info), Some(wanted.info.clone()));
        }
    }
}
