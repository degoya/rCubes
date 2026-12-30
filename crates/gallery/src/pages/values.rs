//! Values with a field of their own: two ends on one line, a span of days, a font and a path.

use std::sync::LazyLock;

use iced::widget::{column, row, text};
use iced::{Element, Font, font};
use rcubes::date::{self, SpanError, Weekday};
use rcubes::focus::{Marked, assign};
use rcubes::input::{self, Numbers, Separators};
use rcubes::pick::{self, Face};
use rcubes::text::{heading, muted};
use rcubes::theme::space;

use super::date::{Language, TODAY_IS, Typed};
use crate::app::{App, Texts};

const RANGE: Texts = [
    "Two ends on one line",
    "Zwei Enden auf einer Linie",
    "Deux bornes sur une ligne",
    "Dos extremos en una línea",
];
const RANGE_HINT: Texts = [
    "Drag an end, or the part between them for both. With the keys, Ctrl moves both.",
    "Ein Ende ziehen, oder den Teil dazwischen für beide. Mit den Tasten bewegt Strg beide.",
    "Faites glisser une borne, ou la partie entre elles pour les deux. Au clavier, Ctrl déplace les deux.",
    "Arrastra un extremo, o la parte intermedia para ambos. Con las teclas, Ctrl mueve los dos.",
];
const PRICE: Texts = ["Price", "Preis", "Prix", "Precio"];
const PRICES: [Texts; 2] = [
    [
        "Lowest price",
        "Niedrigster Preis",
        "Prix minimal",
        "Precio mínimo",
    ],
    [
        "Highest price",
        "Höchster Preis",
        "Prix maximal",
        "Precio máximo",
    ],
];
const GLOW: Texts = [
    "Glow moves between",
    "Leuchten bewegt sich von",
    "L’éclat varie entre",
    "El brillo varía entre",
];
const GLOWS: [Texts; 2] = [
    [
        "Glow at the start",
        "Leuchten am Anfang",
        "Éclat au début",
        "Brillo al inicio",
    ],
    [
        "Glow at the end",
        "Leuchten am Ende",
        "Éclat à la fin",
        "Brillo al final",
    ],
];
const LOCKED: Texts = ["Disabled", "Gesperrt", "Désactivé", "Desactivado"];

const HOLIDAY: Texts = ["Holiday", "Urlaub", "Vacances", "Vacaciones"];
const FROM: Texts = ["From", "Von", "Du", "Desde"];
const TO: Texts = ["To", "Bis", "Au", "Hasta"];
const SPAN_HINT: Texts = [
    "It cannot begin or end on a Sunday. One day may stay empty.",
    "Er kann nicht an einem Sonntag beginnen oder enden. Ein Tag darf leer bleiben.",
    "Elles ne peuvent ni commencer ni finir un dimanche. Un jour peut rester vide.",
    "No pueden empezar ni terminar en domingo. Un día puede quedar vacío.",
];
const NO_DAY: Texts = [
    "There is no such day.",
    "Diesen Tag gibt es nicht.",
    "Ce jour n’existe pas.",
    "Ese día no existe.",
];
const BACKWARDS: Texts = [
    "The last day is before the first one.",
    "Der letzte Tag liegt vor dem ersten.",
    "Le dernier jour précède le premier.",
    "El último día es anterior al primero.",
];

const FONT: Texts = ["Font", "Schriftart", "Police", "Fuente"];
const SEARCH: Texts = [
    "Search for a font",
    "Schriftart suchen",
    "Chercher une police",
    "Buscar una fuente",
];
const NOTHING: Texts = [
    "Nothing found",
    "Nichts gefunden",
    "Aucun résultat",
    "Nada encontrado",
];
const MISSING: Texts = [
    "not installed",
    "nicht installiert",
    "absente",
    "no instalada",
];
const SIZE: Texts = ["Size", "Größe", "Taille", "Tamaño"];
const SAMPLE: Texts = [
    "The quick brown fox jumps over the lazy dog.",
    "Zwölf Boxkämpfer jagen Viktor quer über den großen Sylter Deich.",
    "Portez ce vieux whisky au juge blond qui fume.",
    "El veloz murciélago hindú comía feliz cardillo y kiwi.",
];

const FOLDER: Texts = [
    "Folder for pictures",
    "Ordner für Bilder",
    "Dossier des images",
    "Carpeta de imágenes",
];
const BROWSE: Texts = ["Browse …", "Durchsuchen …", "Parcourir…", "Examinar…"];
const FOLDER_HINT: Texts = [
    "The gallery opens no window here: the button takes the folder of the example.",
    "Die Beispiele öffnen hier kein Fenster: Der Knopf nimmt den Ordner des Beispiels.",
    "La galerie n’ouvre pas de fenêtre ici : le bouton prend le dossier de l’exemple.",
    "La galería no abre aquí ninguna ventana: el botón toma la carpeta del ejemplo.",
];
const NO_FOLDER: Texts = [
    "There is no such folder. Look for it with the button.",
    "Diesen Ordner gibt es nicht. Mit dem Knopf danach suchen.",
    "Ce dossier n’existe pas. Cherchez-le avec le bouton.",
    "Esa carpeta no existe. Búscala con el botón.",
];

const EXAMPLE: &str = "/media/pictures/2027";

/// All that have a letter, because each letter counts for the whole page.
const LETTERS: [Texts; 8] = [PRICE, GLOW, FROM, TO, FONT, SIZE, FOLDER, BROWSE];

/// A program asks the system. Here they are always the same, or the pictures were others on each
/// machine. What is not installed is drawn with the font of the program.
static FACES: LazyLock<Vec<Face>> = LazyLock::new(|| {
    let slanted = Font {
        style: font::Style::Italic,
        ..Font::with_name("Fira Sans")
    };
    let named = |name| Face::new(name, Font::with_name(name));
    vec![
        Face::new(
            "App Icons",
            rcubes::icon::Glyph::from(rcubes::icon::Icon::Info).font,
        )
        .symbols(),
        named("Arial"),
        named("DejaVu Serif"),
        named("Fira Sans"),
        Face::new("Fira Sans Italic", slanted),
        named("Georgia"),
        named("Liberation Mono"),
        named("Noto Sans"),
    ]
});

pub struct State {
    price: [f64; 2],
    glow: [f64; 2],
    span: [Typed; 2],
    font: String,
    size: String,
    folder: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            price: [20.0, 65.0],
            glow: [80.0, 30.0],
            span: [6, 13].map(|days| Typed::new(TODAY_IS.plus_days(days))),
            font: "Fira Sans Italic".to_owned(),
            size: "18".to_owned(),
            folder: "/media/old".to_owned(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Price([f64; 2]),
    Glow([f64; 2]),
    /// In the language with this number.
    Span(usize, [String; 2]),
    Font(Face),
    Size(String),
    Folder(String),
    Browse,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Price(price) => self.price = price,
            Message::Glow(glow) => self.glow = glow,
            Message::Span(language, texts) => {
                for (typed, text) in self.span.iter_mut().zip(texts) {
                    typed.set(language, text);
                }
            }
            Message::Font(face) => face.name().clone_into(&mut self.font),
            Message::Size(size) => self.size = size,
            Message::Folder(folder) => self.folder = folder,
            Message::Browse => EXAMPLE.clone_into(&mut self.folder),
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let marked = assign(&LETTERS.map(|texts| app.say(texts)));
    let [price, glow, from, to, face, size, folder, browse] = marked.as_slice() else {
        unreachable!("one for each word");
    };
    let part = |name, content| column![heading(app.say(name), body), content].spacing(space::SMALL);
    let left = column![
        part(RANGE, ranges(app, [price, glow])),
        part(HOLIDAY, span(app, [from, to])),
    ];
    let right = column![
        part(FONT, fonts(app, [face, size])),
        part(FOLDER, path(app, [folder, browse])),
    ];
    let all = row![
        left.spacing(space::HUGE).width(300),
        right.spacing(space::HUGE).width(360),
    ];
    all.spacing(space::HUGE)
        .wrap()
        .vertical_spacing(space::HUGE)
        .into()
}

fn ranges<'a>(app: &'a App, [price, glow]: [&Marked; 2]) -> Element<'a, Message> {
    let state = &app.pages.values;
    let language = app.language;
    let euros = move |value: f64| {
        if language == 0 {
            format!("€{value}")
        } else {
            format!("{value}\u{a0}€")
        }
    };
    let percent = |value: f64| format!("{value}\u{a0}%");
    let named = |names: [Texts; 2]| names.map(|texts| app.say(texts));
    let [from, to] = state.glow;
    column![
        input::range(
            price.clone(),
            named(PRICES),
            state.price,
            0.0..=100.0,
            euros
        )
        .step(5.0)
        .fine(1.0)
        .usual([0.0, 100.0])
        .on_change(Message::Price),
        input::range(glow.clone(), named(GLOWS), state.glow, 0.0..=100.0, percent)
            .step(5.0)
            .crossing()
            .now(Some(f64::midpoint(from, to)))
            .shows(format!("{from} → {to}\u{a0}%"))
            .on_change(Message::Glow),
        input::range(
            app.say(LOCKED),
            named(PRICES),
            state.price,
            0.0..=100.0,
            euros
        ),
        text(app.say(RANGE_HINT)).style(muted),
    ]
    .spacing(space::MEDIUM)
    .into()
}

fn span<'a>(app: &'a App, names: [&Marked; 2]) -> Element<'a, Message> {
    let language = app.language;
    let dates = Language(language).dates();
    let texts = app
        .pages
        .values
        .span
        .each_ref()
        .map(|typed| &*typed.0[language]);
    let wrong = dates.span(texts, TODAY_IS).err().map(|wrong| match wrong {
        SpanError::Backwards => app.say(BACKWARDS),
        SpanError::First | SpanError::Last => app.say(NO_DAY),
    });
    let month = move || {
        let month = date::month(app.say(HOLIDAY), None, TODAY_IS, Language(language));
        let month = month.closed(|day| day.weekday() == Weekday::Sunday);
        if language == 0 {
            month.first(Weekday::Sunday)
        } else {
            month
        }
    };
    date::span(names.map(Clone::clone), texts, dates, month)
        .error(wrong)
        .help(app.say(SPAN_HINT))
        .on_input(move |texts| Message::Span(language, texts))
        .into()
}

fn fonts<'a>(app: &'a App, [face, size]: [&Marked; 2]) -> Element<'a, Message> {
    let state = &app.pages.values;
    let numbers = Numbers::new(Separators::ENGLISH).between(6.0..=72.0);
    let points = numbers.read(&state.size).unwrap_or(18.0) as f32;
    pick::font(face.clone(), &FACES, &state.font, Message::Font)
        .placeholder(app.say(SEARCH))
        .empty(app.say(NOTHING))
        .missing(app.say(MISSING))
        .size(input::number(size.clone(), &state.size, numbers).on_input(Message::Size))
        .sample(app.say(SAMPLE), points)
        .into()
}

fn path<'a>(app: &'a App, [folder, browse]: [&Marked; 2]) -> Element<'a, Message> {
    let text = &app.pages.values.folder;
    let button = input::button(browse.clone(), Some(Message::Browse));
    pick::path(folder.clone(), text, button)
        .error((text != EXAMPLE).then(|| app.say(NO_FOLDER)))
        .help(app.say(FOLDER_HINT))
        .on_input(Message::Folder)
        .into()
}

#[cfg(test)]
mod tests {
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::LANGUAGES;
    use crate::pages::Page;

    #[test]
    fn a_path_is_taken_in_every_language() {
        load_font(rcubes::icon::FONT);
        for language in 0..LANGUAGES.len() {
            let app = App {
                language,
                page: Page::Values,
                ..App::default()
            };
            let mut rig = Rig::new(app, App::view, App::update, (1200.0, 900.0));
            let button = rig.find(BROWSE[language]);
            rig.click(button);
            assert_eq!(rig.app.pages.values.folder, EXAMPLE);
            let texts = rig.texts();
            let wrong = NO_FOLDER[language];
            assert!(!texts.iter().any(|(words, _)| words == wrong));
        }
    }
}
