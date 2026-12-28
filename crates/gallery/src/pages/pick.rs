//! Colours to pick: a picker in the page, and one that a button opens.
//!
//! fixed-colour: these are the colours that somebody chooses from

use iced::widget::{column, container, row, scrollable, text};
use iced::{Element, Padding};
use rcubes::float::Popover;
use rcubes::focus::{Label, Marked, assign};
use rcubes::icon::Icon;
use rcubes::input::{self, ColorWords, PickedColor};
use rcubes::text::{heading, muted};
use rcubes::theme::{Rgb, space};

use crate::app::{App, Texts};

const IN_PAGE: Texts = [
    "In the page",
    "In der Seite",
    "Dans la page",
    "En la página",
];
const HINT: Texts = [
    "With Shift, arrows and drags go in smaller steps.",
    "Mit Umschalt gehen Pfeiltasten und Ziehen in kleineren Schritten.",
    "Avec Maj, les flèches et le glissement vont par pas plus petits.",
    "Con Mayús, las flechas y el arrastre van en pasos más pequeños.",
];
const BUTTON: Texts = [
    "Behind a button",
    "Hinter einem Knopf",
    "Derrière un bouton",
    "Tras un botón",
];
const LINE: Texts = [
    "Colour of the lines",
    "Farbe der Linien",
    "Couleur des lignes",
    "Color de las líneas",
];
const UNDO: Texts = ["Undo", "Rückgängig", "Annuler", "Deshacer"];
const LOCKED: Texts = ["Disabled", "Gesperrt", "Désactivé", "Desactivado"];

const SHADE: Texts = [
    "Saturation and brightness",
    "Sättigung und Helligkeit",
    "Saturation et luminosité",
    "Saturación y brillo",
];
const HUE: Texts = ["Hue", "Farbton", "Teinte", "Tono"];
const HEX: Texts = [
    "Hex value",
    "Hex-Wert",
    "Valeur hexadécimale",
    "Valor hexadecimal",
];
const WRONG: Texts = [
    "Please a colour such as #1db954.",
    "Bitte eine Farbe wie #1db954.",
    "Une couleur, par exemple #1db954.",
    "Un color, por ejemplo #1db954.",
];
const GIVEN: Texts = ["Suggestions", "Vorschläge", "Suggestions", "Sugerencias"];
const USED: Texts = [
    "Used last",
    "Zuletzt benutzt",
    "Utilisées récemment",
    "Usados recientemente",
];
const COLORS: [(Rgb, Texts); 8] = [
    (Rgb([179, 38, 30]), ["Red", "Rot", "Rouge", "Rojo"]),
    (
        Rgb([232, 113, 10]),
        ["Orange", "Orange", "Orange", "Naranja"],
    ),
    (Rgb([251, 188, 4]), ["Yellow", "Gelb", "Jaune", "Amarillo"]),
    (Rgb([27, 112, 56]), ["Green", "Grün", "Vert", "Verde"]),
    (Rgb([31, 95, 191]), ["Blue", "Blau", "Bleu", "Azul"]),
    (
        Rgb([123, 63, 181]),
        ["Violet", "Violett", "Violet", "Violeta"],
    ),
    (Rgb([0, 0, 0]), ["Black", "Schwarz", "Noir", "Negro"]),
    (Rgb([255, 255, 255]), ["White", "Weiß", "Blanc", "Blanco"]),
];

/// All that have a letter, because each letter counts for the whole page.
const LETTERS: [Texts; 3] = [HEX, LINE, UNDO];

pub struct State {
    /// In the page, and behind the button.
    picked: [PickedColor; 2],
    /// The colours before the change that is going on.
    before: Option<[Rgb; 2]>,
    undo: Vec<[Rgb; 2]>,
    used: Vec<Rgb>,
    open: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            picked: [Rgb([29, 185, 84]), Rgb([31, 95, 191])].map(PickedColor::from),
            before: None,
            undo: Vec::new(),
            used: vec![Rgb([29, 185, 84]), Rgb([230, 200, 170])],
            open: false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Pick(usize, PickedColor),
    Picked,
    Open,
    Close,
    Undo,
}

impl State {
    fn colors(&self) -> [Rgb; 2] {
        self.picked.each_ref().map(PickedColor::rgb)
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Pick(which, picked) => {
                self.before.get_or_insert(self.colors());
                self.picked[which] = picked;
            }
            Message::Picked => self.end(),
            Message::Open => self.open = true,
            Message::Close => {
                self.end();
                self.open = false;
                input::remember_color(&mut self.used, self.picked[1].rgb());
            }
            Message::Undo => {
                if let Some(before) = self.undo.pop() {
                    for (picked, color) in self.picked.iter_mut().zip(before) {
                        picked.set(color);
                    }
                }
            }
        }
    }

    /// The change is over, also when the popover closes in the middle of it.
    fn end(&mut self) {
        let before = self.before.take();
        self.undo
            .extend(before.filter(|before| *before != self.colors()));
    }
}

/// A picker with the suggestions. Without a place to tell it is disabled.
fn picker<'a>(
    app: &'a App,
    picked: &'a PickedColor,
    hex: impl Into<Marked>,
    which: Option<usize>,
) -> input::ColorPicker<'a, Message> {
    let words = ColorWords {
        shade: app.say(SHADE).to_owned(),
        hue: app.say(HUE).to_owned(),
        hex: hex.into(),
        wrong: app.say(WRONG).to_owned(),
    };
    let colors = COLORS.map(|(color, name)| (color, app.say(name)));
    let picker = input::color_picker(words, picked).swatches(app.say(GIVEN), colors);
    match which {
        Some(which) => picker
            .on_change(move |picked| Message::Pick(which, picked))
            .on_end(Message::Picked),
        None => picker,
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.pick;
    let body = iced::Settings::default().default_text_size;
    let part = |name, content| column![heading(app.say(name), body), content].spacing(space::SMALL);
    let marked = assign(&LETTERS.map(|texts| app.say(texts)));
    let [hex, line, undo] = marked.as_slice() else {
        unreachable!("one for each word");
    };
    let [here, behind] = &state.picked;

    let value = behind.rgb();
    let shown = |on_press| {
        let known = COLORS.iter().find(|(color, _)| *color == value);
        let words = known.map_or(value.to_string(), |(_, name)| app.say(*name).to_owned());
        input::color_button(&line.text, value, words, on_press).stop()
    };
    let panel = state.open.then(|| {
        let used = state.used.iter().map(|color| (*color, color.to_string()));
        let picker = picker(app, behind, app.say(HEX), Some(1)).swatches(app.say(USED), used);
        // Room for the ring, and for the bar when the window is low.
        let room = Padding::new(space::TINY).right(space::LARGE);
        scrollable(container(picker).padding(room)).into()
    });
    let button = Popover::new(
        shown(Some(Message::Open))
            .letter(line.letter)
            .expanded(state.open),
        &line.text,
        panel,
        Message::Close,
    );
    let undone = (!state.undo.is_empty()).then_some(Message::Undo);
    let behind_button = column![
        column![Label::new(line.clone()), button].spacing(space::TINY),
        input::button(undo.clone(), undone).icon(Icon::Undo),
    ];

    row![
        part(
            IN_PAGE,
            column![
                picker(app, here, hex.clone(), Some(0)),
                text(app.say(HINT)).style(muted),
            ]
            .spacing(space::MEDIUM)
            .max_width(248)
        ),
        column![
            part(BUTTON, behind_button.spacing(space::MEDIUM)),
            part(
                LOCKED,
                column![shown(None), picker(app, here, app.say(HEX), None)].spacing(space::MEDIUM)
            ),
        ]
        .spacing(space::HUGE)
    ]
    .spacing(space::HUGE * 2.0)
    .wrap()
    .into()
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes::access::{self, Node};
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::pages::Page;

    fn rig(language: usize, size: (f32, f32)) -> Rig<App, Message> {
        load_font(rcubes::icon::FONT);
        let app = App {
            language,
            page: Page::Pick,
            ..App::default()
        };
        Rig::new(app, App::view, App::update, size)
    }

    fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
        rig.result(access::tree()).unwrap_or_default()
    }

    /// Goes with Tab to the button and opens it.
    fn open(rig: &mut Rig<App, Message>) {
        let label = LINE[rig.app.language];
        let is_there = |node: &Node| node.focused && node.info.label == label;
        while !nodes(rig).iter().any(is_there) {
            rig.named(Named::Tab);
        }
        rig.named(Named::Enter);
        assert!(rig.app.pages.pick.open);
    }

    #[test]
    fn the_keyboard_reaches_everything_in_every_language() {
        for language in 0..LANGUAGES.len() {
            for size in [(1000.0, 700.0), (500.0, 350.0)] {
                let mut rig = rig(language, size);
                let all = nodes(&mut rig);
                assert!(all.len() > 30, "{}", all.len());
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

    /// The same windows as in `checks`, at 100 to 200 percent.
    #[test]
    fn what_is_open_can_be_read_in_every_language() {
        let mut found = Vec::new();
        for (language, tongue) in LANGUAGES.iter().enumerate() {
            for (width, height) in crate::checks::WINDOWS {
                for scale in rcubes_test::SCALES {
                    let mut rig = rig(language, (width / scale, height / scale));
                    let theme = rig.app.theme();
                    open(&mut rig);
                    assert_eq!(rig.restless(), None);
                    let faults = rig.misfits(&theme).into_iter();
                    found.extend(
                        faults.map(|fault| format!("{tongue}, {width} at {scale}: {fault}")),
                    );
                }
            }
        }
        assert!(found.is_empty(), "\n{}\n", found.join("\n"));
    }

    #[test]
    fn what_was_picked_is_remembered_and_can_be_undone() {
        let mut rig = rig(0, (1000.0, 700.0));
        open(&mut rig);
        let before = rig.app.pages.pick.colors();
        rig.named(Named::End);
        rig.named(Named::PageUp);
        // Before the keys have come to rest.
        rig.named(Named::Escape);
        let state = &rig.app.pages.pick;
        let after = state.colors();
        assert_ne!(after, before);
        assert_eq!((state.used[0], state.undo.len()), (after[1], 1));
        let undo = rig.find(UNDO[0]);
        rig.click(undo);
        assert_eq!(rig.app.pages.pick.colors(), before);
    }
}
