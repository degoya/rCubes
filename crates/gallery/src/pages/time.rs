//! A time of day, typed in a field or chosen from its list.

use iced::Element;
use iced::widget::column;
use rcubes::focus::{Marked, assign};
use rcubes::input::Field;
use rcubes::text::heading;
use rcubes::theme::space;
use rcubes::time::{self, Offers, Time, Times};

use crate::app::{App, Texts};

const MEETING: Texts = ["Meeting", "Besprechung", "Réunion", "Reunión"];
const START: Texts = ["Start", "Beginn", "Début", "Inicio"];
const END: Texts = ["End", "Ende", "Fin", "Fin"];
const LOCKED: Texts = ["Disabled", "Gesperrt", "Désactivé", "Desactivado"];
const HINT: Texts = [
    "Type a time, also a short one such as 9 or 930, or open the list with F4.",
    "Eine Uhrzeit eintippen, auch kurz wie 9 oder 930, oder mit F4 die Liste öffnen.",
    "Saisissez une heure, même courte comme 9 ou 930, ou ouvrez la liste avec F4.",
    "Escribe una hora, también corta como 9 o 930, o abre la lista con F4.",
];
const NO_TIME: Texts = [
    "There is no such time.",
    "Diese Uhrzeit gibt es nicht.",
    "Cette heure n’existe pas.",
    "Esa hora no existe.",
];
const TOO_EARLY: Texts = [
    "The end is not before the start.",
    "Das Ende liegt nicht vor dem Beginn.",
    "La fin n’est pas avant le début.",
    "El fin no es anterior al inicio.",
];
const SHIFT: Texts = [
    "Night shift",
    "Nachtschicht",
    "Poste de nuit",
    "Turno de noche",
];
const BREAK: Texts = ["Break", "Pause", "Pause", "Descanso"];
const AT_NIGHT: Texts = [
    "Between 10 PM and 6 AM, each quarter of an hour.",
    "Zwischen 22 und 6 Uhr, jede Viertelstunde.",
    "Entre 22 h et 6 h, tous les quarts d’heure.",
    "Entre las 22:00 y las 6:00, cada cuarto de hora.",
];

const fn at(hour: u32) -> Time {
    match Time::new(hour, 0) {
        Some(time) => time,
        None => Time::MIN,
    }
}

const NIGHT: (Time, Time) = (at(22), at(6));

/// How each language writes a time.
pub(super) fn times(language: usize) -> Times {
    let pattern = ["h:mm tt", "HH:mm", "HH:mm", "H:mm"][language];
    Times::new(pattern, ["AM", "PM"])
}

/// What was typed, in the way of each language.
struct Typed([String; 4]);

impl Typed {
    fn new(time: Time) -> Self {
        Self([0, 1, 2, 3].map(|language| times(language).write(time)))
    }

    fn set(&mut self, language: usize, text: String) {
        if let Some(time) = times(language).read(&text) {
            *self = Self::new(time);
        }
        self.0[language] = text;
    }
}

pub struct State {
    start: Typed,
    end: Typed,
    pause: Typed,
    locked: Typed,
}

impl Default for State {
    fn default() -> Self {
        Self {
            start: Typed::new(at(9)),
            end: Typed::new(at(10)),
            pause: Typed::new(at(1)),
            locked: Typed::new(at(12)),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    /// In the language with this number.
    Start(usize, String),
    End(usize, String),
    Pause(usize, String),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Start(language, text) => self.start.set(language, text),
            Message::End(language, text) => self.end.set(language, text),
            Message::Pause(language, text) => self.pause.set(language, text),
        }
    }
}

/// Without a message it is disabled.
fn field<'a>(
    app: &App,
    label: Marked,
    typed: &'a Typed,
    offers: Offers<'a, Message>,
) -> Field<'a, Message> {
    let language = app.language;
    time::field(label, &typed.0[language], times(language), offers)
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let (state, language) = (&app.pages.time, app.language);
    let marked = assign(&[START, END, BREAK].map(|texts| app.say(texts)));
    let [start_label, end_label, pause_label] = marked.as_slice() else {
        unreachable!("one for each word");
    };
    let read = |typed: &Typed| times(language).read(&typed.0[language]);
    let (start, end, pause) = (read(&state.start), read(&state.end), read(&state.pause));
    let no_time = |time: Option<Time>| time.is_none().then(|| app.say(NO_TIME));
    let from = field(app, start_label.clone(), &state.start, time::offers())
        .help(app.say(HINT))
        .error(no_time(start))
        .on_input(move |text| Message::Start(language, text));
    let least = start.unwrap_or(Time::MIN);
    let too_early = end.is_some_and(|end| end < least);
    let after = time::offers().least(least);
    let to = field(app, end_label.clone(), &state.end, after)
        .error(no_time(end).or(too_early.then(|| app.say(TOO_EARLY))))
        .on_input(move |text| Message::End(language, text));
    let (first, last) = NIGHT;
    let night = time::offers().least(first).most(last).step(15);
    let by_day = pause.is_some_and(|time| !time.is_between(first, last));
    let pause = field(app, pause_label.clone(), &state.pause, night)
        .help(app.say(AT_NIGHT))
        .error(no_time(pause).or(by_day.then(|| app.say(AT_NIGHT))))
        .on_input(move |text| Message::Pause(language, text));
    let off = field(app, app.say(LOCKED).into(), &state.locked, time::offers());
    let meeting = column![heading(app.say(MEETING), body), from, to, off]
        .spacing(space::MEDIUM)
        .width(220);
    let shift = column![heading(app.say(SHIFT), body), pause]
        .spacing(space::MEDIUM)
        .width(220);
    iced::widget::row![meeting, shift]
        .spacing(space::HUGE)
        .wrap()
        .vertical_spacing(space::HUGE)
        .into()
}

#[cfg(test)]
mod tests {
    use iced::Vector;
    use iced::keyboard::key::Named;
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::LANGUAGES;
    use crate::pages::Page;

    #[test]
    fn a_time_is_typed_or_chosen_in_every_language() {
        load_font(rcubes::icon::FONT);
        for (language, wanted) in ["9:30 PM", "21:30", "21:30", "21:30"].iter().enumerate() {
            let app = App {
                language,
                page: Page::Time,
                ..App::default()
            };
            let mut rig = Rig::new(app, App::view, App::update, (1000.0, 700.0));
            // The field is right below its label.
            let field = rig.find(START[language]) + Vector::new(0.0, 28.0);
            rig.click(field);
            rig.named(Named::End);
            for _ in 0..8 {
                rig.named(Named::Backspace);
            }
            rig.write("9 pm");
            rig.named(Named::F4);
            rig.named(Named::ArrowDown);
            rig.named(Named::Enter);
            let typed = &rig.app.pages.time.start.0;
            assert_eq!(typed[language], *wanted);
            // Whoever changes the language sees the same time.
            assert_eq!(typed[1], "21:30");
        }
        assert_eq!(LANGUAGES.len(), 4);
    }
}
