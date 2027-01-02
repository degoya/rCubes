//! Events in days, weeks, a month and a list, and what somebody does with them.

use std::fmt;

use iced::widget::{column, container, row};
use iced::{Center, Element, Fill};
use rcubes::calendar::{
    self, Chosen, Entry, Event, Group, Held, Moment, Person, Slot, View, Words, Zone,
};
use rcubes::date::{Day, WeekRule, Weekday, Words as _};
use rcubes::float::Select;
use rcubes::icon::Icon;
use rcubes::input::{back_forward, switch};
use rcubes::text::note;
use rcubes::theme::{Density, Rgb, space};
use rcubes::time::Time;

use super::date::{Language, TODAY_IS};
use super::time::times;
use crate::app::{App, Texts};

const EVENTS: Texts = ["Events", "Termine", "Événements", "Eventos"];
const VIEW: Texts = ["View", "Ansicht", "Vue", "Vista"];
const VIEWS: [(View, Texts); 7] = [
    (View::Days(1), ["Day", "Tag", "Jour", "Día"]),
    (
        View::Days(3),
        ["Three days", "Drei Tage", "Trois jours", "Tres días"],
    ),
    (
        View::WorkWeek,
        [
            "Work week",
            "Arbeitswoche",
            "Semaine de travail",
            "Semana laboral",
        ],
    ),
    (View::Week, ["Week", "Woche", "Semaine", "Semana"]),
    (View::Month, ["Month", "Monat", "Mois", "Mes"]),
    (View::List, ["List", "Liste", "Liste", "Lista"]),
    (View::Plan, ["Plan", "Planung", "Planning", "Planificación"]),
];
const EARLIER: Texts = ["Earlier", "Früher", "Plus tôt", "Antes"];
const LATER: Texts = ["Later", "Später", "Plus tard", "Después"];
const BESIDE: Texts = [
    "Calendars side by side",
    "Kalender nebeneinander",
    "Agendas côte à côte",
    "Calendarios en paralelo",
];
const SMALL: Texts = [
    "Three days, compact, with a second time zone",
    "Drei Tage, klein, mit einer zweiten Zeitzone",
    "Trois jours, compact, avec un second fuseau horaire",
    "Tres días, compacto, con una segunda zona horaria",
];
const HINT: Texts = [
    "Drag an event or its edge. Drag over free hours and type a title.",
    "Einen Termin oder seinen Rand ziehen. Über freie Stunden ziehen und einen Titel tippen.",
    "Faites glisser un événement ou son bord. Glissez sur des heures libres et tapez un titre.",
    "Arrastra un evento o su borde. Arrastra sobre horas libres y escribe un título.",
];
const WORK: Texts = ["Work", "Arbeit", "Travail", "Trabajo"];
const HOME: Texts = ["Home", "Zuhause", "Maison", "Casa"];
const HERE: Texts = ["Here", "Hier", "Ici", "Aquí"];
const THERE: Texts = ["Tokyo", "Tokio", "Tokyo", "Tokio"];
const TITLES: [Texts; 9] = [
    ["Fair", "Messe", "Salon", "Feria"],
    ["Birthday", "Geburtstag", "Anniversaire", "Cumpleaños"],
    ["Planning", "Planung", "Planification", "Planificación"],
    ["Call", "Anruf", "Appel", "Llamada"],
    ["Visit", "Besuch", "Visite", "Visita"],
    ["Lunch", "Mittagessen", "Déjeuner", "Comida"],
    ["Workshop", "Werkstatt", "Atelier", "Taller"],
    ["Rehearsal", "Probe", "Répétition", "Ensayo"],
    ["Rent", "Miete", "Loyer", "Alquiler"],
];
const NEW: Texts = [
    "New event",
    "Neuer Termin",
    "Nouvel événement",
    "Nuevo evento",
];
const HALL: Texts = ["Hall 3", "Halle 3", "Hall 3", "Pabellón 3"];

const UNKNOWN: Texts = ["not known", "nicht bekannt", "inconnu", "sin datos"];
const ALL_DAY: Texts = ["all day", "ganztägig", "journée", "todo el día"];
const UNTITLED: Texts = ["(no title)", "(kein Titel)", "(sans titre)", "(sin título)"];
const NOTHING: Texts = [
    "no events",
    "keine Termine",
    "aucun événement",
    "sin eventos",
];
const ASKED: Texts = [
    "not answered",
    "nicht beantwortet",
    "sans réponse",
    "sin responder",
];
const CANCELLED: Texts = ["cancelled", "abgesagt", "annulé", "cancelado"];
const FREE: Texts = ["free", "frei", "libre", "libre"];
const TENTATIVE: Texts = ["tentative", "mit Vorbehalt", "provisoire", "provisional"];
const AWAY: Texts = ["away", "abwesend", "absent", "ausente"];
const ELSEWHERE: Texts = ["elsewhere", "woanders", "ailleurs", "en otro lugar"];

/// The texts of the calendar in a language.
struct Say(usize);

impl Say {
    fn say(&self, texts: Texts) -> String {
        texts[self.0].to_owned()
    }
}

impl Words for Say {
    fn day(&self, day: Day) -> String {
        Language(self.0).day(day)
    }

    fn date(&self, day: Day) -> String {
        Language(self.0).dates().write(day)
    }

    fn first_of_month(&self, day: Day) -> String {
        let (month, day) = (Language(self.0).month_name(day), day.day());
        match self.0 {
            0 => format!("{month} {day}"),
            1 => format!("{day}. {month}"),
            2 => format!("{day} {month}"),
            _ => format!("{day} de {month}"),
        }
    }

    fn weekday(&self, weekday: Weekday) -> String {
        Language(self.0).weekday(weekday)
    }

    fn time(&self, time: Time) -> String {
        times(self.0).write(time)
    }

    fn all_day(&self) -> String {
        self.say(ALL_DAY)
    }

    fn more(&self, count: usize) -> String {
        let more = ["more", "weitere", "de plus", "más"];
        format!("{count} {}", more[self.0])
    }

    fn untitled(&self) -> String {
        self.say(UNTITLED)
    }

    fn today(&self) -> String {
        Language(self.0).today()
    }

    fn nothing(&self) -> String {
        self.say(NOTHING)
    }

    fn held(&self, held: Held) -> String {
        match held {
            Held::Free => self.say(FREE),
            Held::Tentative => self.say(TENTATIVE),
            Held::Busy => String::new(),
            Held::Away => self.say(AWAY),
            Held::Elsewhere => self.say(ELSEWHERE),
        }
    }

    fn asked(&self) -> String {
        self.say(ASKED)
    }

    fn cancelled(&self) -> String {
        self.say(CANCELLED)
    }
}

pub struct State {
    view: View,
    day: Day,
    beside: bool,
    chosen: Chosen<usize>,
    /// In each language, so that a title is there in all of them.
    entries: [Vec<Entry<usize>>; 4],
    groups: [[Group; 2]; 4],
    /// Below the calendars of the plan.
    people: [[Person; 2]; 4],
    last: usize,
}

fn at(day: u32, hour: u32, minute: u32) -> Moment {
    let time = Time::new(hour, minute).unwrap_or(Time::MIN);
    // The page begins with the week of the 8th of March.
    let day = TODAY_IS.plus_days(day.cast_signed() - TODAY_IS.day().cast_signed());
    Moment { day, time }
}

fn entries(language: usize) -> Vec<Entry<usize>> {
    let title = |key: usize| TITLES[key][language];
    let entry = |key, from, to| Entry::new(key, title(key), from, to);
    let mut fair = Entry::days(0, title(0), at(10, 0, 0).day, at(12, 0, 0).day);
    fair.place = HALL[language].to_owned();
    let mut birthday = Entry::days(1, title(1), at(9, 0, 0).day, at(9, 0, 0).day);
    (birthday.held, birthday.calendar) = (Held::Free, 1);
    birthday.signs = vec![Icon::Refresh.into()];
    let mut planning = entry(2, at(9, 9, 0), at(9, 11, 0));
    planning.place = HALL[language].to_owned();
    let mut call = entry(3, at(9, 10, 0), at(9, 10, 30));
    call.held = Held::Tentative;
    let mut visit = entry(4, at(8, 9, 30), at(8, 11, 0));
    (visit.asked, visit.calendar) = (true, 1);
    let mut lunch = entry(5, at(10, 12, 0), at(10, 13, 0));
    lunch.cancelled = true;
    let mut workshop = entry(6, at(11, 8, 30), at(11, 12, 0));
    workshop.held = Held::Away;
    let mut rehearsal = entry(7, at(12, 12, 30), at(12, 14, 0));
    (rehearsal.held, rehearsal.calendar) = (Held::Elsewhere, 1);
    let mut rent = entry(8, at(8, 12, 0), at(8, 12, 30));
    // fixed-colour: the colour that somebody gave it
    (rent.locked, rent.color) = (true, Some(Rgb([0xb8, 0x52, 0x00])));
    rent.signs = vec![Icon::Lock.into()];
    vec![
        fair, birthday, planning, call, visit, lunch, workshop, rehearsal, rent,
    ]
}

fn people(language: usize) -> [Person; 2] {
    let mut away = Entry::new((), "", at(9, 13, 0), at(9, 15, 0));
    away.held = Held::Away;
    let call = Entry::new((), TITLES[3][language], at(9, 9, 30), at(9, 10, 30));
    let mut unknown = Person::new("Ben", Vec::new());
    unknown.note = Some(UNKNOWN[language].to_owned());
    [Person::new("Ada", vec![call, away]), unknown]
}

impl Default for State {
    fn default() -> Self {
        let group = |language: usize| {
            [
                // fixed-colour: the colour that somebody gave it
                Group::new(WORK[language], Rgb([0x1f, 0x62, 0xb5])),
                // fixed-colour: the colour that somebody gave it
                Group::new(HOME[language], Rgb([0x1e, 0x7b, 0x34])),
            ]
        };
        Self {
            view: View::Week,
            day: TODAY_IS,
            beside: false,
            chosen: Chosen::Nothing,
            entries: [0, 1, 2, 3].map(entries),
            groups: [0, 1, 2, 3].map(group),
            people: [0, 1, 2, 3].map(people),
            last: TITLES.len(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    View(View),
    Day(Day),
    Beside(bool),
    Calendar(Event<usize>),
}

impl State {
    /// A new one in each language, chosen at once.
    fn add(&mut self, slot: Slot, title: &str) {
        for (entries, new) in self.entries.iter_mut().zip(NEW) {
            let title = if title.is_empty() { new } else { title };
            let mut entry = Entry::new(self.last, title, slot.from(), slot.to());
            entry.whole = slot.minutes.is_none();
            entry.calendar = slot.calendar.unwrap_or(0);
            entries.push(entry);
        }
        self.chosen = Chosen::Events(vec![self.last]);
        self.last += 1;
    }

    fn each(&mut self, key: usize, change: impl Fn(&mut Entry<usize>)) {
        let all = self.entries.iter_mut().flatten();
        all.filter(|entry| entry.key == key).for_each(change);
    }

    pub fn update(&mut self, message: Message) {
        let event = match message {
            Message::View(view) => return self.view = view,
            Message::Day(day) => return self.day = day,
            Message::Beside(beside) => return self.beside = beside,
            Message::Calendar(event) => event,
        };
        match event {
            Event::Choose(chosen) => self.chosen = chosen,
            Event::Show { view, day } => (self.view, self.day) = (view, day),
            Event::Rest { day, .. } => (self.view, self.day) = (View::Days(1), day),
            Event::New { slot, title } | Event::Create { slot, title } => self.add(slot, &title),
            Event::Rename { key, title } => self.each(key, |entry| entry.title.clone_from(&title)),
            Event::Move {
                key,
                from,
                to,
                calendar,
                copy,
            } => {
                let key = if copy { self.copy(key) } else { key };
                self.each(key, |entry| {
                    (entry.from, entry.to) = (from, to);
                    entry.calendar = calendar.unwrap_or(entry.calendar);
                });
            }
            Event::Delete(keys) => {
                for entries in &mut self.entries {
                    entries.retain(|entry| !keys.contains(&entry.key));
                }
                self.chosen = Chosen::Nothing;
            }
            // A program opens its form or its menu here.
            _ => {}
        }
    }

    /// One like it, and its key.
    fn copy(&mut self, key: usize) -> usize {
        for entries in &mut self.entries {
            let found = entries.iter().find(|entry| entry.key == key);
            if let Some(mut copy) = found.cloned() {
                copy.key = self.last;
                entries.push(copy);
            }
        }
        self.last += 1;
        self.last - 1
    }
}

/// A view with its name.
#[derive(Clone, Copy, PartialEq)]
struct Named(View, &'static str);

impl fmt::Display for Named {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.1)
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let (state, language) = (&app.pages.calendar, app.language);
    let body = iced::Settings::default().default_text_size;
    let now = at(TODAY_IS.day(), 10, 40);
    let entries = &state.entries[language];
    let views = VIEWS.map(|(view, name)| Named(view, app.say(name)));
    let shown = views.iter().copied().find(|one| one.0 == state.view);
    let ways = [false, true].map(|on| Some(Message::Day(state.view.step(state.day, on))));
    let rule = if language == 0 {
        WeekRule::FirstDay
    } else {
        WeekRule::FourDays
    };
    let first = if language == 0 {
        Weekday::Sunday
    } else {
        Weekday::Monday
    };
    let events = calendar::calendar(
        app.say(EVENTS),
        state.view,
        state.day,
        now,
        entries,
        Say(language),
    )
    .calendars(&state.groups[language])
    .people(&state.people[language])
    .beside(state.beside)
    .first(first)
    .weeks(Some(rule))
    .chosen(state.chosen.clone())
    .on_event(Message::Calendar);
    let zone = Zone::new(app.say(THERE), |at| at.plus_minutes(8 * 60));
    let small = calendar::calendar(
        app.say(SMALL),
        View::Days(3),
        TODAY_IS,
        now,
        entries,
        Say(language),
    )
    .calendars(&state.groups[language])
    .zones(app.say(HERE), vec![zone])
    .density(Density::Compact)
    .chosen(state.chosen.clone())
    .on_event(Message::Calendar);
    let tools = row![
        back_forward([EARLIER, LATER].map(|texts| app.say(texts)), ways),
        Select::new(app.say(VIEW), views, shown, |at: Named| Message::View(at.0)).width(180),
        switch(
            app.say(BESIDE),
            state.beside,
            Some(Message::Beside(!state.beside))
        ),
    ]
    .spacing(space::MEDIUM)
    .align_y(Center);
    column![
        tools.wrap(),
        note(app.say(HINT), body),
        container(events).height(420),
        note(app.say(SMALL), body),
        container(small).height(260),
    ]
    .spacing(space::MEDIUM)
    .width(Fill)
    .into()
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key;
    use rcubes_test::Rig;

    use super::*;

    #[test]
    fn an_event_is_written_into_the_week_in_each_language() {
        let mut rig = Rig::new(
            App::default(),
            |app| rcubes::focus::Window::new(view(app)).into(),
            |app, message| {
                app.pages.calendar.update(message);
                iced::Task::none()
            },
            (700.0, 900.0),
        );
        // Both arrows, the view, the switch, and the calendar.
        for _ in 0..5 {
            rig.named(key::Named::Tab);
        }
        rig.named(key::Named::ArrowDown);
        rig.write("Tea");
        rig.named(key::Named::Enter);
        let state = &rig.app.pages.calendar;
        for entries in &state.entries {
            assert_eq!(
                entries.last().map(|entry| entry.title.as_str()),
                Some("Tea")
            );
        }
        rig.named(key::Named::Delete);
        let count = |app: &App| app.pages.calendar.entries[0].len();
        assert_eq!(count(&rig.app), TITLES.len());
    }
}
