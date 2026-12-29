//! Knobs beside each other, as on a device for sound.

use iced::Element;
use iced::widget::{column, text};
use rcubes::focus::{Marked, assign};
use rcubes::icon::Icon;
use rcubes::input::{self, Knob, Numbers, Separators};
use rcubes::text::{heading, muted};
use rcubes::theme::space;

use crate::app::{App, Texts};

const ECHO: Texts = ["Echo", "Echo", "Écho", "Eco"];
const HINT: Texts = [
    "Drag up or down. With Shift it goes in small steps, a double click or Delete brings back the usual value. A number can be typed below the knob.",
    "Hoch oder runter ziehen. Mit Umschalt geht es in kleinen Schritten, ein Doppelklick oder Entf bringt den üblichen Wert zurück. Unter dem Regler lässt sich eine Zahl eintippen.",
    "Glissez vers le haut ou le bas. Avec Maj, les pas sont plus petits ; un double-clic ou Suppr rétablit la valeur habituelle. Un nombre peut être saisi sous le bouton.",
    "Arrastre hacia arriba o abajo. Con Mayús, los pasos son más pequeños; un doble clic o Supr recupera el valor habitual. Debajo se puede escribir un número.",
];
const AMOUNT: Texts = ["Amount", "Stärke", "Intensité", "Intensidad"];
const DELAY: Texts = ["Delay", "Verzögerung", "Retard", "Retardo"];
const BALANCE: Texts = ["Balance", "Balance", "Balance", "Balance"];
const PITCH: Texts = ["Pitch", "Tonhöhe", "Hauteur", "Tono"];
const NUMBER: Texts = ["number", "Zahl", "nombre", "número"];
const LOCKED: Texts = ["Disabled", "Gesperrt", "Désactivé", "Desactivado"];
const UNDO: Texts = ["Undo", "Rückgängig", "Annuler", "Deshacer"];

const SEPARATORS: [Separators; 4] = [
    Separators::ENGLISH,
    Separators::GERMAN,
    Separators::FRENCH,
    Separators::SPANISH,
];

/// All that have a letter, because each letter counts for the whole page.
const LETTERS: [Texts; 5] = [AMOUNT, DELAY, BALANCE, PITCH, UNDO];

/// The unit, the lowest and the highest value, the step, the fine step, the usual value and where
/// the arc begins.
const KNOBS: [(&str, [f64; 6]); 4] = [
    ("%", [0.0, 100.0, 1.0, 0.1, 35.0, 0.0]),
    ("ms", [0.0, 2000.0, 10.0, 1.0, 300.0, 0.0]),
    ("%", [-100.0, 100.0, 1.0, 0.1, 0.0, 0.0]),
    ("Hz", [20.0, 2000.0, 20.0, 1.0, 440.0, 440.0]),
];

pub struct State {
    values: [f64; 4],
    /// The values before the change that is going on.
    before: Option<[f64; 4]>,
    undo: Vec<[f64; 4]>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            values: [35.0, 450.0, -40.0, 1200.0],
            before: None,
            undo: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Turn(usize, f64),
    Turned,
    Undo,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Turn(which, value) => {
                self.before.get_or_insert(self.values);
                self.values[which] = value;
            }
            Message::Turned => self.undo.extend(self.before.take()),
            Message::Undo => {
                if let Some(before) = self.undo.pop() {
                    self.values = before;
                }
            }
        }
    }
}

/// Without a message it is disabled.
fn knob<'a>(app: &App, which: usize, label: impl Into<Marked>) -> Knob<'a, Message> {
    let (unit, [low, high, step, fine, usual, zero]) = KNOBS[which];
    let value = app.pages.knob.values[which];
    let numbers = Numbers::new(SEPARATORS[app.language]);
    let words = format!("{}\u{a0}{unit}", numbers.write(value));
    let label = label.into();
    let name = format!("{}: {}", label.text, app.say(NUMBER));
    input::knob(label, value, low..=high, words)
        .step(step)
        .fine(fine)
        .usual(usual)
        .zero(zero)
        .typed(name, numbers)
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let marked = assign(&LETTERS.map(|texts| app.say(texts)));
    let [names @ .., undo] = marked.as_slice() else {
        unreachable!("one for each word");
    };
    let turned = names.iter().enumerate().map(|(which, name)| {
        let knob = knob(app, which, name.clone());
        let knob = knob.on_change(move |value| Message::Turn(which, value));
        knob.on_end(Message::Turned).into()
    });
    let locked = knob(app, 0, app.say(LOCKED)).into();
    let undone = (!app.pages.knob.undo.is_empty()).then_some(Message::Undo);
    column![
        heading(app.say(ECHO), body),
        input::knobs(turned.chain([locked]), 100.0),
        text(app.say(HINT)).style(muted),
        input::button(undo.clone(), undone).icon(Icon::Undo),
    ]
    .spacing(space::MEDIUM)
    .max_width(440)
    .into()
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes::access::{self, Role};
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::pages::Page;

    fn rig(language: usize) -> Rig<App, Message> {
        load_font(rcubes::icon::FONT);
        let app = App {
            language,
            page: Page::Knob,
            ..App::default()
        };
        Rig::new(app, App::view, App::update, (1000.0, 700.0))
    }

    #[test]
    fn every_language_has_enough_letters() {
        for language in 0..LANGUAGES.len() {
            let marked = assign(&LETTERS.map(|texts| texts[language]));
            assert!(marked.iter().all(|one| one.letter.is_some()), "{marked:?}");
        }
    }

    #[test]
    fn a_turn_and_a_typed_number_can_be_undone() {
        let mut rig = rig(1);
        let nodes = rig.result(access::tree()).unwrap_or_default();
        let place = |role| {
            let node = nodes.iter().find(|node| node.info.role == role);
            node.expect("a knob with its field").bounds.center()
        };
        rig.wheel(place(Role::Slider), 2.0);
        rig.click(place(Role::Field));
        rig.write("12,5");
        rig.named(Named::Enter);
        assert_eq!(rig.app.pages.knob.values[0], 12.5);
        for _ in 0..2 {
            let undo = rig.find(UNDO[1]);
            rig.click(undo);
        }
        assert_eq!(rig.app.pages.knob.values[0], 35.0);
        assert!(rig.app.pages.knob.undo.is_empty());
    }
}
