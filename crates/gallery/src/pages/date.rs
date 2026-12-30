//! A day, typed in a field or chosen in a month.

use iced::Element;
use iced::widget::{column, text};
use rcubes::date::{self, Dates, Day, Month, WeekRule, Weekday, Words};
use rcubes::focus::{Marked, assign};
use rcubes::input::Field;
use rcubes::text::{heading, muted};
use rcubes::theme::space;

use crate::app::{App, Texts};

const TRIP: Texts = ["Trip", "Reise", "Voyage", "Viaje"];
const START: Texts = ["Start", "Beginn", "Début", "Inicio"];
const END: Texts = ["End", "Ende", "Fin", "Fin"];
const LOCKED: Texts = ["Disabled", "Gesperrt", "Désactivé", "Desactivado"];
const HINT: Texts = [
    "Type a day, also a short one such as 5, or open the month with F4.",
    "Einen Tag eintippen, auch kurz wie 5, oder mit F4 den Monat öffnen.",
    "Saisissez un jour, même court comme 5, ou ouvrez le mois avec F4.",
    "Escribe un día, también corto como 5, o abre el mes con F4.",
];
const NO_DAY: Texts = [
    "There is no such day.",
    "Diesen Tag gibt es nicht.",
    "Ce jour n’existe pas.",
    "Ese día no existe.",
];
const TOO_EARLY: Texts = [
    "The end is not before the start.",
    "Das Ende liegt nicht vor dem Beginn.",
    "La fin n’est pas avant le début.",
    "El fin no es anterior al inicio.",
];
const DELIVERY: Texts = [
    "Day of delivery",
    "Tag der Lieferung",
    "Jour de livraison",
    "Día de entrega",
];
const NO_SUNDAY: Texts = [
    "Nothing comes on a Sunday, and nothing before today.",
    "Sonntags kommt nichts, und auch nichts vor heute.",
    "Rien n’arrive le dimanche, ni avant aujourd’hui.",
    "Los domingos no llega nada, ni antes de hoy.",
];
const PREVIOUS: Texts = [
    "Previous month",
    "Voriger Monat",
    "Mois précédent",
    "Mes anterior",
];
const NEXT: Texts = [
    "Next month",
    "Nächster Monat",
    "Mois suivant",
    "Mes siguiente",
];
const TODAY: Texts = ["today", "heute", "aujourd’hui", "hoy"];

const MONTHS: [[&str; 12]; 4] = [
    [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    [
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ],
    [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ],
    [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ],
];

const WEEKDAYS: [[&str; 7]; 4] = [
    [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ],
    [
        "Montag",
        "Dienstag",
        "Mittwoch",
        "Donnerstag",
        "Freitag",
        "Samstag",
        "Sonntag",
    ],
    [
        "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
    ],
    [
        "lunes",
        "martes",
        "miércoles",
        "jueves",
        "viernes",
        "sábado",
        "domingo",
    ],
];

const PATTERNS: Texts = ["MM/dd/yyyy", "dd.MM.yyyy", "dd/MM/yyyy", "dd/MM/yyyy"];

/// A real program asks the clock. Here it stands still, or the pictures were others each day.
pub(super) const TODAY_IS: Day = match Day::new(2027, 3, 9) {
    Some(day) => day,
    None => Day::MIN,
};

/// The place of a language in the texts.
#[derive(Clone, Copy)]
pub(super) struct Language(pub usize);

impl Language {
    fn say(self, texts: Texts) -> String {
        texts[self.0].to_owned()
    }

    pub(super) fn month_name(self, day: Day) -> &'static str {
        MONTHS[self.0][day.month() as usize - 1]
    }

    pub(super) fn dates(self) -> Dates {
        Dates::new(PATTERNS[self.0])
    }
}

impl Words for Language {
    fn month(&self, day: Day) -> String {
        let (name, year) = (self.month_name(day), day.year());
        if self.0 == 3 {
            format!("{name} de {year}")
        } else {
            format!("{name} {year}")
        }
    }

    fn day(&self, day: Day) -> String {
        let weekday = WEEKDAYS[self.0][day.weekday() as usize];
        let (name, year, day) = (self.month_name(day), day.year(), day.day());
        match self.0 {
            0 => format!("{weekday}, {name} {day}, {year}"),
            1 => format!("{weekday}, {day}. {name} {year}"),
            2 => format!("{weekday} {day} {name} {year}"),
            _ => format!("{weekday}, {day} de {name} de {year}"),
        }
    }

    fn weekday(&self, weekday: Weekday) -> String {
        let name = WEEKDAYS[self.0][weekday as usize];
        name.chars().take(2).collect()
    }

    fn previous(&self) -> String {
        self.say(PREVIOUS)
    }

    fn next(&self) -> String {
        self.say(NEXT)
    }

    fn today(&self) -> String {
        self.say(TODAY)
    }
}

/// What was typed, in the order of each language.
pub(super) struct Typed(pub [String; 4]);

impl Typed {
    pub(super) fn new(day: Day) -> Self {
        Self([0, 1, 2, 3].map(|language| Language(language).dates().write(day)))
    }

    pub(super) fn set(&mut self, language: usize, text: String) {
        if let Some(day) = Language(language).dates().read(&text, TODAY_IS) {
            *self = Self::new(day);
        }
        self.0[language] = text;
    }
}

pub struct State {
    start: Typed,
    end: Typed,
    locked: Typed,
    delivery: Option<Day>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            start: Typed::new(TODAY_IS.plus_days(15)),
            end: Typed::new(TODAY_IS.plus_days(22)),
            locked: Typed::new(TODAY_IS),
            delivery: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    /// In the language with this number.
    Start(usize, String),
    End(usize, String),
    Delivery(Day),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Start(language, text) => self.start.set(language, text),
            Message::End(language, text) => self.end.set(language, text),
            Message::Delivery(day) => self.delivery = Some(day),
        }
    }
}

fn month<'a>(app: &App, label: &str, chosen: Option<Day>) -> Month<'a, Message> {
    let language = Language(app.language);
    let month = date::month(label, chosen, TODAY_IS, language);
    if app.language == 0 {
        month.first(Weekday::Sunday)
    } else {
        month
    }
}

/// Without a message it is disabled.
fn field<'a>(app: &App, label: Marked, typed: &'a Typed, least: Day) -> Field<'a, Message> {
    let month = month(app, &label.text, None).least(least);
    let dates = Language(app.language).dates();
    date::field(label, &typed.0[app.language], dates, month)
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let (state, language) = (&app.pages.date, app.language);
    let dates = Language(language).dates();
    let marked = assign(&[START, END].map(|texts| app.say(texts)));
    let [start_label, end_label] = marked.as_slice() else {
        unreachable!("one for each word");
    };
    let read = |typed: &Typed| dates.read(&typed.0[language], TODAY_IS);
    let (start, end) = (read(&state.start), read(&state.end));
    let no_day = |day: Option<Day>| day.is_none().then(|| app.say(NO_DAY));
    let from = field(app, start_label.clone(), &state.start, Day::MIN)
        .help(app.say(HINT))
        .error(no_day(start))
        .on_input(move |text| Message::Start(language, text));
    let least = start.unwrap_or(TODAY_IS);
    let too_early = end.is_some_and(|end| end < least);
    let to = field(app, end_label.clone(), &state.end, least)
        .error(no_day(end).or(too_early.then(|| app.say(TOO_EARLY))))
        .on_input(move |text| Message::End(language, text));
    let off = field(app, app.say(LOCKED).into(), &state.locked, Day::MIN);
    let rule = if app.language == 0 {
        WeekRule::FirstDay
    } else {
        WeekRule::FourDays
    };
    let delivery = month(app, app.say(DELIVERY), state.delivery)
        .weeks(rule)
        .least(TODAY_IS)
        .closed(|day| day.weekday() == Weekday::Sunday)
        .on_choose(Message::Delivery);
    let fields = column![heading(app.say(TRIP), body), from, to, off]
        .spacing(space::MEDIUM)
        .width(220);
    let month = column![
        heading(app.say(DELIVERY), body),
        delivery,
        text(app.say(NO_SUNDAY)).style(muted),
    ]
    .spacing(space::MEDIUM)
    .width(280);
    iced::widget::row![fields, month]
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
    fn a_day_is_typed_or_chosen_in_every_language() {
        load_font(rcubes::icon::FONT);
        for (language, wanted) in ["03/05/2027", "05.03.2027", "05/03/2027", "05/03/2027"]
            .iter()
            .enumerate()
        {
            let app = App {
                language,
                page: Page::Date,
                ..App::default()
            };
            let mut rig = Rig::new(app, App::view, App::update, (1000.0, 700.0));
            // The field is right below its label.
            let field = rig.find(START[language]) + Vector::new(0.0, 28.0);
            rig.click(field);
            rig.named(Named::F4);
            rig.named(Named::Home);
            for _ in 0..4 {
                rig.named(Named::ArrowRight);
            }
            rig.named(Named::Enter);
            let typed = &rig.app.pages.date.start.0;
            assert_eq!(typed[language], *wanted);
            // Whoever changes the language sees the same day.
            assert_eq!(typed[1], "05.03.2027");
        }
        assert_eq!(LANGUAGES.len(), 4);
    }
}
