//! People with their pictures, and stars to rate something.

use std::sync::LazyLock;

use iced::widget::{column, row, text};
use iced::{Center, Element};
use rcubes::image::Handle;
use rcubes::input;
use rcubes::person::{person, photo};
use rcubes::text::{heading, muted};
use rcubes::theme::{Rgb, space};

use crate::app::{App, Texts};
use crate::pages::seen::hills;

/// The hills as a round picture, made once.
fn face() -> Option<Handle> {
    static FACE: LazyLock<Option<Handle>> = LazyLock::new(|| match hills() {
        Handle::Rgba {
            width,
            height,
            pixels,
            ..
        } => photo(width, height, &pixels, 80),
        _ => None,
    });
    FACE.clone()
}

const PEOPLE: Texts = ["People", "Personen", "Personnes", "Personas"];
/// Invented ones. The last one has no letter.
const NAMES: [&str; 6] = [
    "Mia Example",
    "Ben van Sample",
    "Émile Zoé",
    "王小明",
    "محمد علي",
    "🦊",
];
const SIZES: [f32; 4] = [24.0, 32.0, 48.0, 64.0];
const RATE: Texts = ["Stars", "Sterne", "Étoiles", "Estrellas"];
const RATING: Texts = ["Rating", "Bewertung", "Évaluation", "Valoración"];
const HALVES: Texts = ["With halves", "Mit halben", "Avec des demies", "Con medias"];
const FINGER: Texts = [
    "For a finger",
    "Für einen Finger",
    "Pour un doigt",
    "Para un dedo",
];
const AVERAGE: Texts = ["Average", "Durchschnitt", "Moyenne", "Media"];
const LOCKED: Texts = ["Disabled", "Gesperrt", "Désactivé", "Desactivado"];
const OF: Texts = ["{} of 5", "{} von 5", "{} sur 5", "{} de 5"];
const HINT: Texts = [
    "A press on the last full star takes all back. The arrows and the digits work, too.",
    "Ein Druck auf den letzten vollen Stern nimmt alle zurück. Auch die Pfeiltasten und Ziffern gehen.",
    "Un appui sur la dernière étoile pleine les retire toutes. Les flèches et les chiffres fonctionnent aussi.",
    "Al pulsar la última estrella llena se quitan todas. También funcionan las flechas y las cifras.",
];

pub struct State {
    whole: f64,
    half: f64,
    large: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            whole: 4.0,
            half: 2.5,
            large: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Whole(f64),
    Half(f64),
    Large(f64),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Whole(value) => self.whole = value,
            Message::Half(value) => self.half = value,
            Message::Large(value) => self.large = value,
        }
    }
}

/// "3.5 of 5" as the language writes it.
fn words(app: &App, value: f64) -> String {
    let value = value.to_string();
    let value = if app.language == 0 {
        value
    } else {
        value.replace('.', ",")
    };
    app.say(OF).replace("{}", &value)
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let state = &app.pages.people;
    let people = NAMES.iter().enumerate().map(|(nth, name)| {
        let picture = (nth == 1).then(face).flatten();
        let face = person(*name).size(40.0).beside_name().picture(picture);
        row![face, text(*name)]
            .spacing(space::MEDIUM)
            .align_y(Center)
            .into()
    });
    let sizes = SIZES.map(|size| person(NAMES[0]).size(size).into());
    let stars = |label: Texts, value| input::stars(app.say(label), value, words(app, value));
    // fixed-colour: gold, which many programs have for stars
    let gold = Rgb([0xf2, 0xb0, 0x1e]);
    column![
        heading(app.say(PEOPLE), body),
        column(people).spacing(space::SMALL),
        row(sizes).spacing(space::MEDIUM).align_y(Center),
        heading(app.say(RATE), body),
        stars(RATING, state.whole).on_change(Message::Whole),
        stars(HALVES, state.half).halves().on_change(Message::Half),
        stars(FINGER, state.large)
            .size(36.0)
            .on_change(Message::Large),
        stars(AVERAGE, 4.3).size(16.0).tint(gold).read_only(),
        stars(LOCKED, 3.0),
        text(app.say(HINT)).style(muted),
    ]
    .spacing(space::MEDIUM)
    .max_width(440)
    .into()
}

#[cfg(test)]
mod tests {
    use iced::Point;
    use rcubes::access::{self, Role};
    use rcubes_test::{Rig, load_font};

    use crate::app::{App, Message};
    use crate::pages::Page;

    #[test]
    fn a_press_on_a_star_is_said_in_the_language() {
        load_font(rcubes::icon::FONT);
        let app = App {
            language: 1,
            page: Page::People,
            ..App::default()
        };
        let mut rig: Rig<App, Message> = Rig::new(app, App::view, App::update, (1000.0, 1100.0));
        let nodes = rig.result(access::tree()).unwrap_or_default();
        let half = nodes
            .iter()
            .filter(|node| node.info.role == Role::Slider)
            .nth(1)
            .expect("the second row of stars");
        let place = half.bounds;
        rig.click(Point::new(
            place.x + place.width * 0.65,
            place.y + place.height / 2.0,
        ));
        assert_eq!(rig.app.pages.people.half, 3.5);
        rig.find("3,5 von 5");
    }
}
