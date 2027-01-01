//! Signs to choose from, in the page and behind a button. The set is a small one of the gallery.

use iced::widget::{column, container, row, text};
use iced::{Element, Fill};
use rcubes::float::Popover;
use rcubes::input;
use rcubes::signs::{Event, Picker, Sign, Signs};
use rcubes::text::{heading, note};
use rcubes::theme::space;

use crate::app::{App, Texts};

const IN_PAGE: Texts = [
    "In the page",
    "In der Seite",
    "Dans la page",
    "En la página",
];
const BUTTON: Texts = [
    "Behind a button",
    "Hinter einem Knopf",
    "Derrière un bouton",
    "Tras un botón",
];
const SIGNS: Texts = ["Signs", "Zeichen", "Signes", "Signos"];
const INSERT: Texts = [
    "Insert a sign",
    "Zeichen einfügen",
    "Insérer un signe",
    "Insertar un signo",
];
const SEARCH: Texts = ["Search", "Suchen", "Rechercher", "Buscar"];
const CLEAR: Texts = [
    "Clear the search",
    "Suche leeren",
    "Effacer la recherche",
    "Borrar la búsqueda",
];
const NOTHING: Texts = [
    "Nothing found",
    "Nichts gefunden",
    "Aucun résultat",
    "Nada encontrado",
];
const LAST: Texts = [
    "Used last",
    "Zuletzt benutzt",
    "Utilisés récemment",
    "Usados recientemente",
];
const HOLLOW: Texts = [
    "Hollow arrows",
    "Hohle Pfeile",
    "Flèches creuses",
    "Flechas huecas",
];
const WRITTEN: Texts = [
    "Nothing inserted yet",
    "Noch nichts eingefügt",
    "Rien d’inséré pour l’instant",
    "Aún no se ha insertado nada",
];
const HELP: Texts = [
    "The arrows lead through the signs while the field keeps the keyboard. Enter takes one.",
    "Die Pfeile führen durch die Zeichen, während das Feld die Tastatur behält. Eingabe übernimmt.",
    "Les flèches parcourent les signes, le champ garde le clavier. Entrée en prend un.",
    "Las flechas recorren los signos y el campo conserva el teclado. Intro toma uno.",
];

/// A sign with its name. An arrow has a hollow one beside it.
type Known = (&'static str, Option<&'static str>, Texts);

const ARROWS: [Known; 4] = [
    (
        "←",
        Some("⇦"),
        [
            "Arrow to the left",
            "Pfeil nach links",
            "Flèche à gauche",
            "Flecha a la izquierda",
        ],
    ),
    (
        "→",
        Some("⇨"),
        [
            "Arrow to the right",
            "Pfeil nach rechts",
            "Flèche à droite",
            "Flecha a la derecha",
        ],
    ),
    (
        "↑",
        Some("⇧"),
        [
            "Arrow up",
            "Pfeil nach oben",
            "Flèche en haut",
            "Flecha arriba",
        ],
    ),
    (
        "↓",
        Some("⇩"),
        [
            "Arrow down",
            "Pfeil nach unten",
            "Flèche en bas",
            "Flecha abajo",
        ],
    ),
];
const MATHS: [Known; 10] = [
    (
        "≈",
        None,
        [
            "About the same",
            "Ungefähr gleich",
            "Environ égal",
            "Casi igual",
        ],
    ),
    (
        "≠",
        None,
        ["Not the same", "Ungleich", "Différent", "Distinto"],
    ),
    (
        "≤",
        None,
        ["At most", "Höchstens", "Au plus", "Como máximo"],
    ),
    (
        "≥",
        None,
        ["At least", "Mindestens", "Au moins", "Como mínimo"],
    ),
    (
        "±",
        None,
        [
            "Plus or minus",
            "Plus oder minus",
            "Plus ou moins",
            "Más o menos",
        ],
    ),
    ("∞", None, ["Infinite", "Unendlich", "Infini", "Infinito"]),
    ("√", None, ["Root", "Wurzel", "Racine", "Raíz"]),
    ("∑", None, ["Sum", "Summe", "Somme", "Suma"]),
    ("∏", None, ["Product", "Produkt", "Produit", "Producto"]),
    ("∫", None, ["Integral", "Integral", "Intégrale", "Integral"]),
];
const MONEY: [Known; 4] = [
    ("€", None, ["Euro", "Euro", "Euro", "Euro"]),
    ("£", None, ["Pound", "Pfund", "Livre", "Libra"]),
    ("¥", None, ["Yen", "Yen", "Yen", "Yen"]),
    ("¢", None, ["Cent", "Cent", "Cent", "Centavo"]),
];
const TEXT: [Known; 6] = [
    ("§", None, ["Section", "Paragraf", "Paragraphe", "Sección"]),
    (
        "©",
        None,
        ["Copyright", "Copyright", "Copyright", "Copyright"],
    ),
    ("•", None, ["Dot", "Punkt", "Puce", "Viñeta"]),
    (
        "…",
        None,
        [
            "Ellipsis",
            "Auslassung",
            "Points de suspension",
            "Puntos suspensivos",
        ],
    ),
    ("†", None, ["Dagger", "Kreuz", "Obèle", "Cruz"]),
    ("°", None, ["Degree", "Grad", "Degré", "Grado"]),
];
const GROUPS: [(Texts, &[Known]); 4] = [
    (["Arrows", "Pfeile", "Flèches", "Flechas"], &ARROWS),
    (
        ["Mathematics", "Mathematik", "Mathématiques", "Matemáticas"],
        &MATHS,
    ),
    (["Money", "Geld", "Argent", "Dinero"], &MONEY),
    (["Text", "Text", "Texte", "Texto"], &TEXT),
];

pub struct State {
    /// The one in the page, made for a language.
    here: [Picker; 4],
    open: bool,
    behind: [Picker; 4],
    last: Vec<String>,
    hollow: bool,
    written: String,
}

/// All signs in this language. They are found by their English name, too.
fn all(language: usize, last: &[String], hollow: bool) -> Picker {
    let groups = GROUPS.map(|(name, signs)| {
        let sign = |(sign, hollow, name): &Known| {
            let sign = Sign::new(*sign, name[language]).keywords(name[0]);
            sign.variants(*hollow)
        };
        (name[language].to_owned(), signs.iter().map(sign).collect())
    });
    Picker::new(groups)
        .recent(LAST[language], last)
        .variant(usize::from(hollow))
}

fn each(last: &[String], hollow: bool) -> [Picker; 4] {
    std::array::from_fn(|language| all(language, last, hollow))
}

impl Default for State {
    fn default() -> Self {
        let last = vec!["→".to_owned(), "€".to_owned()];
        Self {
            here: each(&last, false),
            open: false,
            behind: each(&last, false),
            last,
            hollow: false,
            written: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    /// In the page, and in which language.
    Here(usize, Event),
    Behind(usize, Event),
    Open,
    Close,
    Hollow(bool),
}

impl State {
    fn take(&mut self, sign: String) {
        self.written.push_str(&sign);
        self.last.retain(|other| *other != sign);
        self.last.insert(0, sign);
        self.last.truncate(12);
    }

    /// Whoever chose in the page is done. After each sign they would move below the pointer, and a quick
    /// second click would take another one.
    fn settle(&mut self) {
        for (language, picker) in self.here.iter_mut().enumerate() {
            picker.set_recent(LAST[language], &self.last);
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Here(language, event) => {
                if matches!(event, Event::Typed(_)) {
                    self.settle();
                }
                if let Some(sign) = self.here[language].update(event) {
                    self.take(sign);
                }
            }
            Message::Behind(language, event) => {
                if let Some(sign) = self.behind[language].update(event) {
                    self.open = false;
                    self.take(sign);
                    self.settle();
                }
            }
            Message::Open => {
                self.settle();
                self.behind = each(&self.last, self.hollow);
                self.open = true;
            }
            Message::Close => self.open = false,
            Message::Hollow(on) => {
                self.hollow = on;
                for picker in self.here.iter_mut().chain(&mut self.behind) {
                    picker.set_variant(usize::from(on));
                }
            }
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let (state, language) = (&app.pages.signs, app.language);
    let body = iced::Settings::default().default_text_size;
    let part = |name, content| column![heading(app.say(name), body), content].spacing(space::SMALL);
    let signs = |picker, tell: fn(usize, Event) -> Message| {
        Signs::new(app.say(SIGNS), app.say(CLEAR), picker, move |event| {
            tell(language, event)
        })
        .placeholder(app.say(SEARCH))
        .empty(app.say(NOTHING))
    };
    let panel = state.open.then(|| {
        let signs = signs(&state.behind[language], Message::Behind);
        container(signs).width(280).into()
    });
    let button = input::button(app.say(INSERT), Some(Message::Open)).stop();
    let button = button.expanded(state.open);
    let button = Popover::new(button, app.say(INSERT), panel, Message::Close);
    let hollow = Message::Hollow(!state.hollow);
    let hollow = input::checkbox(app.say(HOLLOW), state.hollow, Some(hollow));
    let written = if state.written.is_empty() {
        app.say(WRITTEN)
    } else {
        &state.written
    };
    let here = column![signs(&state.here[language], Message::Here), hollow];
    row![
        part(IN_PAGE, here.spacing(space::MEDIUM)).max_width(300),
        part(
            BUTTON,
            column![button, text(written), note(app.say(HELP), body)]
                .spacing(space::MEDIUM)
                .width(Fill)
        )
        .max_width(260),
    ]
    .spacing(space::HUGE)
    .into()
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::pages::Page;

    fn rig(language: usize, size: (f32, f32)) -> Rig<App, Message> {
        load_font(rcubes::icon::FONT);
        let app = App {
            language,
            page: Page::Signs,
            ..App::default()
        };
        Rig::new(app, App::view, App::update, size)
    }

    fn open(rig: &mut Rig<App, Message>) {
        let button = rig.find(INSERT[rig.app.language]);
        rig.click(button);
        assert!(rig.app.pages.signs.open);
    }

    #[test]
    fn what_is_taken_stands_first() {
        let mut rig = rig(1, (1000.0, 700.0));
        open(&mut rig);
        rig.write("summe");
        rig.named(Named::Enter);
        let state = &rig.app.pages.signs;
        assert_eq!((&*state.written, state.open), ("∑", false));
        assert_eq!(state.here[0].found().next(), Some("∑"));
        // By the English name, too.
        open(&mut rig);
        rig.write("arrow left");
        rig.named(Named::Enter);
        assert_eq!(rig.app.pages.signs.last[..2], ["←", "∑"]);
    }

    #[test]
    fn each_click_on_a_sign_in_the_page_takes_that_one() {
        let mut rig = rig(0, (1000.0, 700.0));
        // The second of those used last, so it would go to the first place.
        let euro = rig.find("€");
        rig.click(euro);
        rig.click(euro);
        assert_eq!(rig.app.pages.signs.written, "€€");
        // With a search the person is done with that.
        rig.write("s");
        rig.named(Named::Escape);
        assert_eq!(rig.app.pages.signs.here[0].found().next(), Some("€"));
    }

    #[test]
    fn what_is_open_can_be_read_in_every_language() {
        let mut found = Vec::new();
        for (language, tongue) in LANGUAGES.iter().enumerate() {
            for (width, height) in crate::checks::WINDOWS {
                for scale in rcubes_test::SCALES {
                    let mut rig = rig(language, (width / scale, height / scale));
                    let theme = rig.app.theme();
                    open(&mut rig);
                    let faults = rig.misfits(&theme).into_iter();
                    let which = |fault| format!("{tongue}, {width} at {scale}: {fault}");
                    found.extend(faults.map(which));
                }
            }
        }
        assert!(found.is_empty(), "\n{}\n", found.join("\n"));
    }
}
