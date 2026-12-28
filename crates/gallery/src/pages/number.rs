//! Sliders and number fields.

use iced::Element;
use iced::widget::{column, text};
use rcubes::focus::{Marked, assign};
use rcubes::icon::Icon;
use rcubes::input::{self, NumberError, Numbers, Separators};
use rcubes::text::{heading, muted};
use rcubes::theme::space;

use crate::app::{App, Texts};

const SLIDERS: Texts = ["Sliders", "Regler", "Curseurs", "Controles deslizantes"];
const HINT: Texts = [
    "A double click or Delete brings back the usual value. With Shift it goes in small steps.",
    "Ein Doppelklick oder Entf bringt den üblichen Wert zurück. Mit Umschalt geht es in kleinen Schritten.",
    "Un double-clic ou Suppr rétablit la valeur habituelle. Avec Maj, les pas sont plus petits.",
    "Un doble clic o Supr recupera el valor habitual. Con Mayús, los pasos son más pequeños.",
];
const VOLUME: Texts = ["Volume", "Lautstärke", "Volume", "Volumen"];
const SPEED: Texts = ["Speed", "Tempo", "Vitesse", "Velocidad"];
const LOCKED: Texts = ["Disabled", "Gesperrt", "Désactivé", "Desactivado"];
const UNDO: Texts = ["Undo", "Rückgängig", "Annuler", "Deshacer"];

const FIELDS: Texts = [
    "Number fields",
    "Zahlenfelder",
    "Champs numériques",
    "Campos numéricos",
];
const SIZE: Texts = [
    "Largest size",
    "Höchste Größe",
    "Taille maximale",
    "Tamaño máximo",
];
const SIZE_HELP: Texts = [
    "From 1 to 2,000 GB",
    "Von 1 bis 2.000 GB",
    "De 1 à 2 000 Go",
    "De 1 a 2.000 GB",
];
const WARMTH: Texts = ["Temperature", "Temperatur", "Température", "Temperatura"];
const WARMTH_HELP: Texts = [
    "From −20 to 40 °C",
    "Von −20 bis 40 °C",
    "De −20 à 40 °C",
    "De −20 a 40 °C",
];
const COPIES: Texts = ["Copies", "Kopien", "Copies", "Copias"];

const UNREADABLE: Texts = [
    "Please a number such as 12.5.",
    "Bitte eine Zahl wie 12,5.",
    "Un nombre, par exemple 12,5.",
    "Un número, por ejemplo 12,5.",
];
const TOO_SMALL: Texts = [
    "This is too small.",
    "Das ist zu klein.",
    "C’est trop petit.",
    "Es demasiado pequeño.",
];
const TOO_LARGE: Texts = [
    "This is too large.",
    "Das ist zu groß.",
    "C’est trop grand.",
    "Es demasiado grande.",
];

/// How each language writes numbers.
const SEPARATORS: [Separators; 4] = [
    Separators::ENGLISH,
    Separators::GERMAN,
    Separators::FRENCH,
    Separators::SPANISH,
];
const GIGABYTES: [&[&str]; 4] = [&["GB"], &["GB"], &["Go", "GB"], &["GB"]];

/// All that have a letter, because each letter counts for the whole page.
const LETTERS: [Texts; 6] = [VOLUME, SPEED, UNDO, SIZE, WARMTH, COPIES];

pub struct State {
    /// Volume and speed.
    values: [f64; 2],
    /// The values before the change that is going on.
    before: Option<[f64; 2]>,
    undo: Vec<[f64; 2]>,
    /// The texts of the fields for each language, because each writes them in its own way. A
    /// program has one of them.
    fields: [[String; 3]; 4],
}

impl Default for State {
    fn default() -> Self {
        let sizes = ["1,234.5", "1.234,5", "1\u{202f}234,5", "1.234,5"];
        Self {
            values: [40.0, 1.2],
            before: None,
            undo: Vec::new(),
            fields: sizes.map(|size| [size, "−25", ""].map(str::to_owned)),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Slide(usize, f64),
    Slid,
    Undo,
    Type(usize, usize, String),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Slide(which, value) => {
                self.before.get_or_insert(self.values);
                self.values[which] = value;
            }
            Message::Slid => self.undo.extend(self.before.take()),
            Message::Undo => {
                if let Some(before) = self.undo.pop() {
                    self.values = before;
                }
            }
            Message::Type(language, which, text) => self.fields[language][which] = text,
        }
    }
}

/// Size, temperature and copies.
fn numbers(language: usize) -> [Numbers<'static>; 3] {
    let any = Numbers::new(SEPARATORS[language]);
    [
        any.between(1.0..=2000.0)
            .step(0.5)
            .units(GIGABYTES[language]),
        any.between(-20.0..=40.0).units(&["°C"]),
        any.between(1.0..=99.0),
    ]
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let part = |name, content| column![heading(app.say(name), body), content].spacing(space::SMALL);
    let marked = assign(&LETTERS.map(|texts| app.say(texts)));
    let [volume, speed, undo, size, warmth, copies] = marked.as_slice() else {
        unreachable!("one for each word");
    };
    column![
        part(SLIDERS, sliders(app, [volume, speed, undo])),
        part(FIELDS, fields(app, [size, warmth, copies])),
    ]
    .spacing(space::HUGE)
    .max_width(400)
    .into()
}

fn sliders<'a>(app: &'a App, [volume, speed, undo]: [&Marked; 3]) -> Element<'a, Message> {
    let state = &app.pages.number;
    let [loud, fast] = state.values;
    let numbers = Numbers::new(SEPARATORS[app.language]);
    let percent = format!("{}\u{a0}%", numbers.write(loud));
    let undone = (!state.undo.is_empty()).then_some(Message::Undo);
    column![
        input::slider(volume.clone(), loud, 0.0..=100.0, &percent)
            .step(5.0)
            .fine(1.0)
            .usual(80.0)
            .on_change(|value| Message::Slide(0, value))
            .on_end(Message::Slid),
        input::slider(
            speed.clone(),
            fast,
            0.5..=2.0,
            format!("{}\u{a0}×", numbers.write(fast)),
        )
        .step(0.1)
        .fine(0.01)
        .usual(1.0)
        .on_change(|value| Message::Slide(1, value))
        .on_end(Message::Slid),
        input::slider(app.say(LOCKED), loud, 0.0..=100.0, percent),
        text(app.say(HINT)).style(muted),
        input::button(undo.clone(), undone).icon(Icon::Undo),
    ]
    .spacing(space::MEDIUM)
    .into()
}

fn fields<'a>(app: &'a App, marked: [&Marked; 3]) -> Element<'a, Message> {
    let language = app.language;
    let texts = &app.pages.number.fields[language];
    let field = |which: usize| {
        let numbers = numbers(language)[which];
        let wrong = match numbers.read(&texts[which]) {
            Ok(_) | Err(NumberError::Unfinished) => None,
            Err(NumberError::Unreadable) => Some(UNREADABLE),
            Err(NumberError::TooSmall) => Some(TOO_SMALL),
            Err(NumberError::TooLarge) => Some(TOO_LARGE),
        };
        input::number(marked[which].clone(), &texts[which], numbers)
            .error(wrong.map(|words| app.say(words)))
            .on_input(move |text| Message::Type(language, which, text))
            .width(240)
    };
    column![
        field(0).help(app.say(SIZE_HELP)),
        field(1).help(app.say(WARMTH_HELP)),
        field(2).placeholder("1"),
        input::number(app.say(LOCKED), &texts[0], numbers(language)[0]).width(240),
    ]
    .spacing(space::LARGE)
    .into()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use iced::advanced::widget::operation::{Operation, Outcome, black_box};
    use iced::keyboard::key::Named;
    use rcubes::access::{self, Node};
    use rcubes_test::Rig;

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::pages::Page;

    fn rig(language: usize, size: (f32, f32)) -> Rig<App, Message> {
        let app = App {
            language,
            page: Page::Number,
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

    #[test]
    fn the_keyboard_reaches_everything_in_every_language() {
        for language in 0..LANGUAGES.len() {
            for size in [(1000.0, 700.0), (500.0, 350.0)] {
                let mut rig = rig(language, size);
                let all = nodes(&mut rig);
                assert!(all.len() > 14, "{}", all.len());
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

    #[test]
    fn each_language_reads_its_own_numbers() {
        let state = State::default();
        for (language, [size, warmth, copies]) in state.fields.iter().enumerate() {
            let [sizes, warmths, counts] = numbers(language);
            assert_eq!(sizes.read(size), Ok(1234.5));
            assert_eq!(sizes.read(&sizes.write(1234.5)), Ok(1234.5));
            assert_eq!(warmths.read(warmth), Err(NumberError::TooSmall));
            assert_eq!(counts.read(copies), Err(NumberError::Unfinished));
        }
    }

    #[test]
    fn one_change_is_one_thing_to_undo() {
        let mut rig = rig(1, (1000.0, 700.0));
        let line = nodes(&mut rig)
            .into_iter()
            .find(|node| node.info.label == "Lautstärke")
            .expect("the slider")
            .bounds;
        for _ in 0..3 {
            rig.wheel(line.center(), 1.0);
        }
        rig.now += Duration::from_secs(1);
        rig.frame();
        assert_eq!(rig.app.pages.number.values, [55.0, 1.2]);
        let undo = rig.find("Rückgängig");
        rig.click(undo);
        assert_eq!(rig.app.pages.number.values, [40.0, 1.2]);
        assert!(rig.app.pages.number.undo.is_empty());
    }
}
