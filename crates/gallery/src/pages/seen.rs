//! A picture that can be enlarged, and a place for files.

use std::path::Path;
use std::sync::LazyLock;

use iced::widget::{column, container, row, text};
use iced::{Alignment, Element, Fill};
use rcubes::drop::{Files, area};
use rcubes::icon::Icon;
use rcubes::image::{Handle, View, viewer};
use rcubes::input::{icon_button, zoom};
use rcubes::text::{heading, muted};
use rcubes::theme::space;

use crate::app::{App, Texts};

const PICTURE: Texts = ["Picture", "Bild", "Image", "Imagen"];
const HILLS: Texts = [
    "Hills in the evening",
    "Hügel am Abend",
    "Collines le soir",
    "Colinas al atardecer",
];
const HOW: Texts = [
    "Ctrl with the wheel enlarges it, and so do two fingers, Plus and Minus. The hand moves it.",
    "Strg mit dem Mausrad vergrößert es, ebenso zwei Finger, Plus und Minus. Die Hand verschiebt es.",
    "Ctrl et la molette l’agrandissent, ainsi que deux doigts, Plus et Moins. La main le déplace.",
    "Ctrl con la rueda lo amplía, y también dos dedos, Más y Menos. La mano lo mueve.",
];
const SMALLER: Texts = ["Smaller", "Kleiner", "Plus petit", "Más pequeño"];
const LARGER: Texts = ["Larger", "Größer", "Plus grand", "Más grande"];
const FIT: Texts = ["Fit", "Einpassen", "Ajuster", "Ajustar"];
const TURN: Texts = ["Turn", "Drehen", "Pivoter", "Girar"];
const FILES: Texts = [
    "Files from another program",
    "Dateien aus einem anderen Programm",
    "Fichiers d’un autre programme",
    "Archivos de otro programa",
];
const DRAG: Texts = [
    "Drag pictures here",
    "Bilder hierher ziehen",
    "Faites glisser des images ici",
    "Arrastre imágenes aquí",
];
const LET_GO: Texts = [
    "Let go to add them",
    "Loslassen, um sie hinzuzufügen",
    "Relâchez pour les ajouter",
    "Suelte para añadirlas",
];
const CHOOSE: Texts = [
    "Choose files...",
    "Dateien auswählen...",
    "Choisir des fichiers...",
    "Elegir archivos...",
];
const FITS: Texts = [
    "PNG and JPEG fit here.",
    "PNG und JPEG passen hier.",
    "PNG et JPEG conviennent ici.",
    "Aquí caben PNG y JPEG.",
];
const REFUSED: Texts = [
    "is no picture",
    "ist kein Bild",
    "n’est pas une image",
    "no es una imagen",
];
const CAME: Texts = ["Added:", "Hinzugefügt:", "Ajouté :", "Añadido:"];
/// The button opens no window here. It stands for one.
const SAMPLE: &str = "garden.png";

#[derive(Default)]
pub struct State {
    view: View,
    came: Vec<String>,
    refused: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    View(View),
    Came(Files),
    Choose,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::View(view) => self.view = view,
            Message::Came(files) => {
                self.came.extend(files.taken.iter().map(|file| name(file)));
                let refused = files.refused.iter();
                self.refused = refused.map(|(file, _)| name(file)).collect();
            }
            Message::Choose => {
                self.came.push(SAMPLE.to_owned());
                self.refused.clear();
            }
        }
    }
}

fn name(file: &Path) -> String {
    let name = file.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

fn is_picture(file: &Path) -> bool {
    let end = file.extension().unwrap_or_default();
    ["png", "jpg", "jpeg"]
        .iter()
        .any(|one| end.eq_ignore_ascii_case(one))
}

/// Hills in the evening, made of nothing but numbers.
pub fn hills() -> Handle {
    const WIDE: u16 = 480;
    const HIGH: u16 = 300;
    static HILLS: LazyLock<Handle> = LazyLock::new(|| {
        let mut dots = Vec::with_capacity(usize::from(WIDE) * usize::from(HIGH) * 4);
        for y in 0..HIGH {
            for x in 0..WIDE {
                dots.extend(hill(
                    f32::from(x) / f32::from(HIGH),
                    f32::from(y) / f32::from(HIGH),
                ));
            }
        }
        Handle::from_rgba(WIDE.into(), HIGH.into(), dots)
    });
    HILLS.clone()
}

/// The colour at a place of it.
fn hill(x: f32, y: f32) -> [u8; 4] {
    // Each hill: how high it is, how it swings, and its colour. The last one is the nearest.
    const HILLS: [(f32, f32, f32, [f32; 3]); 3] = [
        (0.55, 0.06, 5.0, [120.0, 130.0, 168.0]),
        (0.68, 0.07, 3.6, [84.0, 116.0, 116.0]),
        (0.84, 0.05, 6.3, [44.0, 76.0, 62.0]),
    ];
    let sky = [
        246.0 - 60.0 * (1.0 - y),
        190.0 - 40.0 * (1.0 - y),
        150.0 + 60.0 * (1.0 - y),
    ];
    let far = ((x - 1.12).powi(2) + (y - 0.34).powi(2)).sqrt();
    let mut color = if far < 0.09 {
        [255.0, 236.0, 178.0]
    } else {
        sky
    };
    for (high, swing, quick, of_hill) in HILLS {
        if y > high + swing * (x * quick + high * 9.0).sin() {
            color = of_hill;
        }
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "between 0 and 255"
    )]
    let [red, green, blue] = color.map(|part| part.round() as u8);
    [red, green, blue, 255]
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let part = |name, content| column![heading(app.say(name), body), content].spacing(space::SMALL);
    column![part(PICTURE, picture(app)), part(FILES, files(app))]
        .spacing(space::HUGE)
        .max_width(480)
        .into()
}

fn picture(app: &App) -> Element<'_, Message> {
    let view = app.pages.seen.view;
    let ways = [
        view.can_farther().then(|| Message::View(view.farther())),
        view.can_nearer().then(|| Message::View(view.nearer())),
    ];
    let names = [app.say(SMALLER), app.say(LARGER)];
    let zoom = zoom(format!("{} %", view.percent()), names, ways).fit(
        app.say(FIT),
        view.fit,
        Some(Message::View(view.fitted())),
    );
    let turn = icon_button(
        Icon::Turn,
        app.say(TURN),
        Some(Message::View(view.turned(true))),
    );
    let turn = rcubes::float::Tooltip::new(turn, app.say(TURN));
    let above = row![zoom, turn]
        .spacing(space::MEDIUM)
        .align_y(Alignment::Center);
    let shown = viewer(app.say(HILLS), hills(), view, Message::View);
    column![
        above,
        container(shown).width(Fill).height(240),
        text(app.say(HOW)).style(muted),
    ]
    .spacing(space::SMALL)
    .into()
}

fn files(app: &App) -> Element<'_, Message> {
    let state = &app.pages.seen;
    let reason = app.say(REFUSED);
    let error =
        (!state.refused.is_empty()).then(|| format!("{} {reason}", state.refused.join(", ")));
    let place = area(app.say(DRAG), app.say(LET_GO), Message::Came)
        .takes(move |file| {
            is_picture(file)
                .then_some(())
                .ok_or_else(|| format!("{} {reason}", name(file)))
        })
        .button(app.say(CHOOSE), Message::Choose)
        .help(app.say(FITS))
        .error(error);
    let came = (!state.came.is_empty())
        .then(|| text(format!("{} {}", app.say(CAME), state.came.join(", "))));
    column![place, came].spacing(space::SMALL).into()
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use iced::{Event, window};
    use rcubes_test::Rig;

    use super::*;
    use crate::app::Message as Whole;
    use crate::pages::Page;

    fn rig() -> Rig<App, Whole> {
        let app = App {
            page: Page::Seen,
            ..App::default()
        };
        Rig::new(app, App::view, App::update, (1000.0, 900.0))
    }

    #[test]
    fn the_button_enlarges_the_picture_that_fits() {
        let mut rig = rig();
        rig.frame();
        let before = rig.app.pages.seen.view;
        assert!(before.fit);
        for _ in 0..80 {
            let all = rig.result(rcubes::access::tree()).expect("the controls");
            if all
                .iter()
                .any(|node| node.focused && node.info.label == "Larger")
            {
                break;
            }
            rig.named(Named::Tab);
        }
        rig.named(Named::Enter);
        let after = rig.app.pages.seen.view;
        assert!(!after.fit && after.scale > before.scale, "{after:?}");
    }

    #[test]
    fn a_file_comes_and_another_one_does_not() {
        let mut rig = rig();
        let files = ["one.PNG", "two.txt"]
            .map(|file| Event::Window(window::Event::FileDropped(file.into())));
        rig.together(&files);
        rig.frame();
        rig.find("Added: one.PNG");
        rig.find("two.txt is no picture");
    }
}
