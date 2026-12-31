//! What stands beside each other to mix sound: upright sliders, meters, a button to hold.

use iced::Element;
use iced::widget::{column, container, row, text};
use rcubes::disc::{Turn, disc};
use rcubes::focus::{Marked, assign};
use rcubes::input;
use rcubes::look::{self, DiscStyle};
use rcubes::meter::{Level, meter};
use rcubes::pads::{empty, pad, pads};
use rcubes::text::{heading, muted};
use rcubes::theme::{Colors, EDGE, RADIUS, Rgb, Role, space};
use rcubes::wave::{self, Beats, Hold, Mark, Peaks, Span};

use crate::app::{App, Texts};

const CHANNELS: Texts = ["Two channels", "Zwei Kanäle", "Deux canaux", "Dos canales"];
const VOICE: Texts = ["Voice", "Stimme", "Voix", "Voz"];
const MUSIC: Texts = ["Music", "Musik", "Musique", "Música"];
const LEVEL: Texts = ["Level", "Pegel", "Niveau", "Nivel"];
const BLEND: Texts = ["Blend", "Überblenden", "Fondu", "Mezcla"];
const TALK: Texts = ["Talk", "Sprechen", "Parler", "Hablar"];
const TALKS: Texts = [
    "The microphone is open.",
    "Das Mikrofon ist offen.",
    "Le micro est ouvert.",
    "El micrófono está abierto.",
];
const QUIET: Texts = [
    "Hold the button to talk.",
    "Zum Sprechen den Knopf halten.",
    "Maintenez le bouton pour parler.",
    "Mantén pulsado el botón para hablar.",
];
const HINT: Texts = [
    "A drag stops in the middle for a moment, with Shift it does not. A click on a meter puts its lamp out.",
    "Ziehen hält in der Mitte kurz an, mit Umschalt nicht. Ein Klick auf den Pegel löscht sein Licht.",
    "Le glissement s’arrête un instant au milieu, sauf avec Maj. Un clic sur le niveau éteint son voyant.",
    "Al arrastrar se detiene un momento en el centro, con Mayús no. Un clic en el nivel apaga su luz.",
];
const SOUND: Texts = ["Sound", "Klang", "Son", "Sonido"];
const PLACE: Texts = ["Place", "Stelle", "Position", "Posición"];
const DRAG: Texts = [
    "Drag the upper picture like a record, the wheel shows more or less. The lower one leads elsewhere.",
    "Das obere Bild wie eine Platte ziehen, das Rad zeigt mehr oder weniger. Das untere führt woandershin.",
    "Faites glisser l’image du haut comme un disque, la molette montre plus ou moins. Celle du bas mène ailleurs.",
    "Arrastra la imagen de arriba como un disco, la rueda muestra más o menos. La de abajo lleva a otro lugar.",
];
const SOUNDS: Texts = ["Sounds", "Klänge", "Sons", "Sonidos"];
const EMPTY: Texts = ["Empty", "Leer", "Vide", "Vacío"];
const FILL: Texts = [
    "An empty key takes a sound, the right button clears it.",
    "Eine leere Taste nimmt einen Klang auf, die rechte Maustaste leert sie.",
    "Une touche vide prend un son, le bouton droit l’efface.",
    "Una tecla vacía toma un sonido, el botón derecho la vacía.",
];
const RECORD: Texts = ["Record", "Platte", "Disque", "Disco"];
const OWN: Texts = [
    "Own look",
    "Eigenes Aussehen",
    "Apparence propre",
    "Aspecto propio",
];
const LOCKED: Texts = ["Disabled", "Gesperrt", "Désactivé", "Desactivado"];

const MARKS: [(f64, &str); 5] = [
    (6.0, "+6"),
    (-48.0, "\u{2212}48"),
    (0.0, "0"),
    (-12.0, "\u{2212}12"),
    (-24.0, "\u{2212}24"),
];

pub struct State {
    gains: [f64; 2],
    /// How loud each side of a channel is before its slider.
    sounds: [[f32; 2]; 2],
    lamps: [bool; 2],
    blend: f64,
    talks: bool,
    peaks: Peaks,
    at: f64,
    view: f64,
    angle: f64,
    filled: [bool; 8],
    plays: Option<usize>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            gains: [-6.0, 0.0],
            sounds: [[-9.0, -12.0], [1.0, 3.0]],
            lamps: [false, true],
            blend: -20.0,
            talks: false,
            peaks: invented(60),
            at: 14.7,
            view: 8.0,
            angle: 25.0,
            filled: [true, true, false, true, false, false, false, false],
            plays: Some(1),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Gain(usize, f64),
    LampOut(usize),
    Blend(f64),
    Talk(bool),
    Hold(Hold),
    Turn(Turn),
    Pad(usize, bool),
    Clear(usize),
    Show(f64),
    GoTo(f64),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Gain(which, gain) => {
                self.gains[which] = gain;
                self.lamps[which] |= self.sounds[which][1] + gain as f32 > 0.0;
            }
            Message::LampOut(which) => self.lamps[which] = false,
            Message::Blend(blend) => self.blend = blend,
            Message::Talk(talks) => self.talks = talks,
            Message::Hold(Hold::By(seconds)) => {
                self.at = (self.at + seconds).clamp(0.0, self.peaks.seconds());
            }
            Message::Hold(Hold::Start | Hold::End) => {}
            Message::Turn(Turn::By { degrees, .. } | Turn::Step(degrees)) => self.angle += degrees,
            Message::Turn(Turn::Start { .. } | Turn::End { .. }) => {}
            Message::Pad(nth, true) if !self.filled[nth] => self.filled[nth] = true,
            Message::Pad(nth, down) => self.plays = down.then_some(nth),
            Message::Clear(nth) => self.filled[nth] = false,
            Message::Show(seconds) => self.view = seconds,
            Message::GoTo(second) => self.at = second,
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.mixer;
    let body = iced::Settings::default().default_text_size;
    let marked = assign(&[VOICE, MUSIC, BLEND, TALK].map(|texts| app.say(texts)));
    let [voice, music, blend, talk] = marked.as_slice() else {
        unreachable!("one for each word");
    };
    let sides = [app.say(VOICE), app.say(MUSIC)];
    let blender = |label: Marked| {
        input::slider(
            label,
            state.blend,
            -100.0..=100.0,
            format!("{:+}", state.blend),
        )
        .step(5.0)
        .usual(0.0)
        .zero(0.0)
        .marks([(-100.0, sides[0]), (100.0, sides[1]), (0.0, "")])
        .thick(44.0)
    };
    let said = if state.talks { TALKS } else { QUIET };
    column![
        heading(app.say(CHANNELS), body),
        row![
            channel(app, 0, voice.clone()),
            channel(app, 1, music.clone())
        ]
        .spacing(space::HUGE)
        // Below each other in a narrow window.
        .wrap(),
        blender(blend.clone()).on_change(Message::Blend),
        blender(app.say(LOCKED).into()),
        row![
            input::hold(
                input::button(talk.clone(), Some(())).on(state.talks),
                Message::Talk
            ),
            text(app.say(said)),
        ]
        .spacing(space::MEDIUM)
        .align_y(iced::Center),
        text(app.say(HINT)).style(muted),
        heading(app.say(SOUND), body),
        sound(app),
        text(app.say(DRAG)).style(muted),
        disc(app.say(RECORD), state.angle)
            .words(format!("{:.0}°", state.angle.rem_euclid(360.0)))
            .mark(Some(60.0))
            .on_turn(Message::Turn),
        heading(app.say(SOUNDS), body),
        keys(app),
        text(app.say(FILL)).style(muted),
        heading(app.say(OWN), body),
        own(app),
    ]
    .spacing(space::LARGE)
    .max_width(400)
    .into()
}

/// A drum, a bass and a hat that nobody ever heard.
pub fn invented(seconds: usize) -> Peaks {
    let point = |at: usize| {
        let (beat, time) = (at % 100, at as f64 / 200.0);
        let fades = |after: usize, long: f64| (-(after as f64) / long).exp();
        let part = 0.55 + 0.45 * (time / 9.0).sin().abs();
        let low = fades(beat, 14.0) * 230.0 * part;
        let middle = (60.0 + 50.0 * (time * 2.1).sin() * (time * 0.7).cos()) * part;
        let high = fades((at + 50) % 100, 7.0) * 150.0 * part;
        let peak = low.max(middle).max(high) + 14.0;
        [peak, low, middle, high].map(|loud| loud.clamp(0.0, 255.0) as u8)
    };
    Peaks::new(200.0, (0..seconds * 200).map(point))
}

fn keys(app: &App) -> Element<'_, Message> {
    let state = &app.pages.mixer;
    let keys = state.filled.iter().enumerate().map(|(nth, filled)| {
        let number = (nth + 1).to_string();
        if *filled {
            let name = format!("{} {}", app.say(SOUND), nth + 1);
            pad(number, name).on(state.plays == Some(nth))
        } else {
            empty(number, app.say(EMPTY))
        }
    });
    pads(app.say(SOUNDS), 2, keys)
        .on_hold(Message::Pad)
        .on_other(Message::Clear)
        .into()
}

/// The same with a look that a program could give them.
fn own(app: &App) -> Element<'_, Message> {
    let state = &app.pages.mixer;
    // fixed-colour: a record is black in every look
    let (black, grey) = (Rgb([18, 18, 20]), Rgb([44, 44, 48]));
    // fixed-colour: each key has its own
    let colors = [
        [200, 90, 20],
        [20, 140, 110],
        [90, 110, 220],
        [180, 60, 120],
    ]
    .map(Rgb);
    let record = look::Disc::new(move |theme, status| DiscStyle {
        rim: grey.into(),
        face: black.into(),
        // fixed-colour: on black in every look
        edge: Rgb([140, 140, 146]).into(),
        // fixed-colour: as the edge
        notches: Rgb([140, 140, 146]).into(),
        grooves: Some(grey.into()),
        // fixed-colour: as the edge
        shine: Some(iced::Color::from_rgba8(255, 255, 255, 0.35)),
        pointer: colors[0].readable(&[black], EDGE).into(),
        ..DiscStyle::of(theme, status)
    });
    let full = look::Pads::new(|theme, status| {
        let colors = Colors::of(theme);
        let own = status.color.unwrap_or(colors.get(Role::Surface));
        let edge = if status.held || status.hovered {
            colors.get(Role::Text)
        } else {
            colors.field_border()
        };
        let edge = iced::border::rounded(RADIUS).width(1).color(edge);
        container::background(iced::Color::from(own))
            .color(own.on())
            .border(edge)
    });
    let keys = colors.iter().enumerate().map(|(nth, color)| {
        let name = format!("{} {}", app.say(OWN), nth + 1);
        pad((nth + 1).to_string(), name).color(*color)
    });
    let level = Level {
        now: -8.0,
        peak: -5.0,
        over: false,
    };
    let mark = Mark {
        at: 12.0,
        color: colors[1],
        words: "1".into(),
    };
    column![
        wave::running(
            format!("{}, {}", app.say(OWN), app.say(SOUND)),
            &state.peaks,
            state.at
        )
        .height(72)
        .bands([colors[0], colors[1], colors[2]])
        .curve(|loud| loud * loud)
        .marks([mark])
        .flags_below()
        .pin(Some((16.0, colors[0]))),
        meter(app.say(LEVEL), [level, level])
            .steps(4.0)
            .words("\u{2212}8\u{a0}dB"),
        disc(
            format!("{}, {}", app.say(OWN), app.say(RECORD)),
            state.angle
        )
        .size(160.0)
        .look(record)
        .on_turn(Message::Turn),
        pads(app.say(OWN), 4, keys)
            .height(32.0)
            .look(full.number(18.0))
            .on_hold(|_, _| Message::Talk(false)),
    ]
    .spacing(space::MEDIUM)
    .into()
}

fn sound(app: &App) -> Element<'_, Message> {
    let state = &app.pages.mixer;
    let mark = |at, color, words: &str| Mark {
        at,
        color,
        words: words.into(),
    };
    let marks = [
        mark(12.0, Rgb([200, 90, 20]), "1"), // fixed-colour: a mark has its own
        mark(16.0, Rgb([20, 140, 110]), "2"), // fixed-colour: a mark has its own
    ];
    let beats = Beats::Even {
        first: 0.0,
        long: 0.5,
        bar: 4,
    };
    let round = Span {
        from: 16.0,
        to: 18.0,
        on: true,
    };
    column![
        wave::running(app.say(SOUND), &state.peaks, state.at)
            .view(state.view)
            .beats(beats)
            .marks(marks.clone())
            .span(Some(round))
            .on_hold(Message::Hold)
            .on_view(2.0..=32.0, Message::Show),
        wave::whole(app.say(PLACE), &state.peaks, state.at)
            .words(format!("{:.0}\u{a0}s", state.at))
            .marks(marks)
            .on_seek(Message::GoTo),
    ]
    .spacing(space::SMALL)
    .into()
}

fn channel<'a>(app: &'a App, which: usize, label: Marked) -> Element<'a, Message> {
    let state = &app.pages.mixer;
    let gain = state.gains[which];
    let levels = state.sounds[which].map(|sound| Level {
        now: sound + gain as f32,
        peak: sound + gain as f32 + 2.0,
        over: state.lamps[which],
    });
    let name = format!("{} {}", app.say(LEVEL), label.text);
    let words = |value: f64| format!("{value:.0}\u{a0}dB").replace('-', "\u{2212}");
    row![
        input::slider(label, gain, -48.0..=6.0, words(gain))
            .on_change(move |gain| Message::Gain(which, gain))
            .usual(0.0)
            .upright(200)
            .thick(44.0),
        // Below the label of the slider.
        column![
            text(""),
            meter(name, levels)
                .words(words(f64::from(levels[1].now)))
                .marks(MARKS)
                .on_reset(Message::LampOut(which))
                .upright(200),
        ]
        .spacing(space::TINY),
    ]
    .spacing(space::SMALL)
    .into()
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use iced::mouse::Button;
    use rcubes::access;
    use rcubes_test::Rig;

    use super::*;
    use crate::app::Message;
    use crate::pages::Page;

    fn rig(language: usize, size: (f32, f32)) -> Rig<App, Message> {
        let app = App {
            language,
            page: Page::Mixer,
            ..App::default()
        };
        Rig::new(app, App::view, App::update, size)
    }

    #[test]
    fn the_keyboard_reaches_everything_in_every_language() {
        for (language, sound) in SOUND.iter().enumerate() {
            let mut rig = rig(language, (500.0, 350.0));
            let all = rig.result(access::tree()).expect("the page");
            let open: Vec<_> = all
                .into_iter()
                .filter(|node| !node.info.state.disabled)
                // The running sound has no keys, the whole one below it does the same.
                .filter(|node| node.info.label != *sound)
                .filter(|node| node.info.label != format!("{}, {sound}", OWN[language]))
                // A meter without a lamp to put out only shows.
                .filter(|node| node.info.role != access::Role::Progress)
                // The grid of keys has a name and is one stop, the first key.
                .filter(|node| node.info.role != access::Role::Group)
                .filter(|node| {
                    !node
                        .info
                        .label
                        .starts_with(['2', '3', '4', '5', '6', '7', '8'])
                })
                .collect();
            assert!(open.len() > 10);
            for wanted in open {
                rig.named(Named::Tab);
                let now = rig.result(access::tree()).expect("the page");
                let now = now.into_iter().find(|node| node.focused);
                assert_eq!(now.map(|node| node.info.label), Some(wanted.info.label));
            }
        }
    }

    #[test]
    fn the_microphone_is_open_while_the_button_is_held() {
        let mut rig = rig(0, (1000.0, 700.0));
        let talk = rig.find("Talk");
        rig.hold(talk, Button::Left);
        assert!(rig.app.pages.mixer.talks);
        rig.find("The microphone is open.");
        rig.let_go(Button::Left);
        assert!(!rig.app.pages.mixer.talks);
    }

    #[test]
    fn a_loud_channel_turns_its_lamp_on_again() {
        let mut state = State::default();
        state.update(super::Message::LampOut(1));
        assert!(!state.lamps[1]);
        state.update(super::Message::Gain(1, -20.0));
        assert!(!state.lamps[1]);
        state.update(super::Message::Gain(1, 2.0));
        assert!(state.lamps[1]);
    }
}
