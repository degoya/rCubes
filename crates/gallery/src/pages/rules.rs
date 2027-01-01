//! Conditions that say which songs of a list show.

use iced::widget::{column, container, row, space as gap, text};
use iced::{Element, Fill};
use rcubes::date::{self, Day};
use rcubes::input::{self, Numbers, Separators};
use rcubes::rules::{Compare, Event, Field, Group, Kind, Rule, Rules, Value, Words};
use rcubes::text::note;
use rcubes::theme::space;

use super::date::Language;
use crate::app::{App, Texts};

const LABEL: Texts = [
    "Which songs",
    "Welche Songs",
    "Quels morceaux",
    "Qué canciones",
];
const ARTIST: Texts = ["Artist", "Interpret", "Artiste", "Artista"];
const YEAR: Texts = ["Year", "Jahr", "Année", "Año"];
const ADDED: Texts = ["Added", "Hinzugefügt", "Ajouté", "Añadida"];
const KIND: Texts = ["Genre", "Genre", "Genre", "Género"];
const LIVE: Texts = ["Live", "Live", "En concert", "En directo"];
const IS: Texts = ["is", "ist", "est", "es"];
const CONTAINS: Texts = ["contains", "enthält", "contient", "contiene"];
const AFTER: Texts = ["is after", "ist nach", "est après", "es posterior a"];
const BEFORE: Texts = ["is before", "ist vor", "est avant", "es anterior a"];
const KINDS: [(&str, Texts); 3] = [
    ("folk", ["Folk", "Folk", "Folk", "Folk"]),
    ("jazz", ["Jazz", "Jazz", "Jazz", "Jazz"]),
    ("rock", ["Rock", "Rock", "Rock", "Rock"]),
];
const CHECK: Texts = ["Check", "Prüfen", "Vérifier", "Comprobar"];
const FOUND: Texts = [
    "Songs found",
    "Songs gefunden",
    "Morceaux trouvés",
    "Canciones encontradas",
];
const HELP: Texts = [
    "Alt and an arrow move a line, also into a group and out. Enter goes to its fields, Delete takes it away.",
    "Alt und ein Pfeil verschieben eine Zeile, auch in eine Gruppe und heraus. Enter geht in ihre Felder, Entf nimmt sie weg.",
    "Alt et une flèche déplacent une ligne, aussi dans un groupe et hors de lui. Entrée va à ses champs, Suppr l’enlève.",
    "Alt y una flecha mueven una línea, también a un grupo y fuera de él. Intro va a sus campos, Supr la quita.",
];

struct Song(&'static str, f64, Day, &'static str, bool);

fn songs() -> [Song; 4] {
    let day = |year, month, day| Day::new(year, month, day).unwrap_or(Day::MIN);
    [
        Song("Ada Lind", 1998.0, day(2024, 3, 1), "folk", false),
        Song("Bo Marten", 2011.0, day(2024, 5, 9), "jazz", true),
        Song("Cleo Vane", 2019.0, day(2025, 1, 20), "rock", false),
        Song("Ada Lind", 2021.0, day(2025, 8, 2), "folk", true),
    ]
}

fn fields(language: usize) -> Vec<Field> {
    let own = |texts: Texts| texts[language].to_owned();
    let is = || Compare::new("is", own(IS));
    let around = || {
        let after = Compare::new("after", own(AFTER));
        [after, Compare::new("before", own(BEFORE))]
    };
    let kinds = KINDS.map(|(name, texts)| (name.to_owned(), own(texts)));
    let years = Numbers::new(Separators::ENGLISH).between(1900.0..=2100.0);
    let artist = [Compare::new("contains", own(CONTAINS)), is()];
    vec![
        Field::new("artist", own(ARTIST), Kind::Text, artist),
        Field::new("year", own(YEAR), Kind::Number(years), around()),
        Field::new("added", own(ADDED), Kind::Day, around()),
        Field::new("kind", own(KIND), Kind::Choice(kinds.to_vec()), [is()]),
        Field::new("live", own(LIVE), Kind::YesNo, [is()]),
    ]
}

pub struct State {
    /// In each language.
    fields: [Vec<Field>; 4],
    rules: Group,
    state: rcubes::rules::State,
}

impl Default for State {
    fn default() -> Self {
        let rule = |field, compare, value| Rule::new(field, compare, value).into();
        let either = Group::any([
            rule("kind", "is", Value::Choice("folk".to_owned())),
            rule("live", "is", Value::Yes(true)),
        ]);
        Self {
            fields: [0, 1, 2, 3].map(fields),
            rules: Group::all([rule("year", "after", Value::Number(2000.0)), either.into()]),
            state: rcubes::rules::State::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Rules(Event),
    Check,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Rules(event) => _ = self.state.update(&mut self.rules, event),
            // The names of the fields are the same in each language.
            Message::Check => _ = self.state.check(&self.rules, &self.fields[0]),
        }
    }
}

/// Whether a song fits a single condition.
fn fits(Song(artist, year, added, kind, live): &Song, rule: &Rule) -> bool {
    match (rule.compare.as_str(), &rule.value) {
        ("contains", Value::Text(part)) => artist.to_lowercase().contains(&part.to_lowercase()),
        ("is", Value::Text(name)) => artist == name,
        ("after", Value::Number(than)) => year > than,
        ("before", Value::Number(than)) => year < than,
        ("after", Value::Day(than)) => added > than,
        ("before", Value::Day(than)) => added < than,
        (_, Value::Choice(wanted)) => kind == wanted,
        (_, Value::Yes(wanted)) => live == wanted,
        _ => false,
    }
}

fn words(app: &App) -> Words {
    let own = |texts: Texts| app.say(texts).to_owned();
    Words {
        and: own(["and", "und", "et", "y"]),
        or: own(["or", "oder", "ou", "o"]),
        joined: own(["Joined by", "Verbunden mit", "Relié par", "Unido por"]),
        add: own(["Condition", "Bedingung", "Condition", "Condición"]),
        add_group: own(["Group", "Gruppe", "Groupe", "Grupo"]),
        remove: own(["Remove", "Entfernen", "Enlever", "Quitar"]),
        group: own(["Group", "Gruppe", "Groupe", "Grupo"]),
        field: own(["Field", "Feld", "Champ", "Campo"]),
        compare: own(["Comparison", "Vergleich", "Comparaison", "Comparación"]),
        value: own(["Value", "Wert", "Valeur", "Valor"]),
        yes_no: [
            own(["yes", "ja", "oui", "sí"]),
            own(["no", "nein", "non", "no"]),
        ],
        choose: own(["Choose", "Wählen", "Choisir", "Elegir"]),
        missing: [
            own([
                "Choose a field.",
                "Ein Feld wählen.",
                "Choisissez un champ.",
                "Elija un campo.",
            ]),
            own([
                "Choose a comparison.",
                "Einen Vergleich wählen.",
                "Choisissez une comparaison.",
                "Elija una comparación.",
            ]),
            own([
                "A value is missing.",
                "Hier fehlt ein Wert.",
                "Il manque une valeur.",
                "Falta un valor.",
            ]),
        ],
        unreadable: own([
            "This value does not fit.",
            "Dieser Wert passt nicht.",
            "Cette valeur ne convient pas.",
            "Este valor no sirve.",
        ]),
        empty: own([
            "Without a condition all songs show.",
            "Ohne Bedingung erscheinen alle Songs.",
            "Sans condition, tous les morceaux s’affichent.",
            "Sin condiciones se ven todas las canciones.",
        ]),
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.rules;
    let language = Language(app.language);
    let today = Day::new(2025, 9, 1).unwrap_or(Day::MIN);
    let month = move || date::month(ADDED[language.0], None, today, language);
    let (fields, rules) = (&state.fields[app.language], &state.rules);
    let block = Rules::new(
        app.say(LABEL),
        words(app),
        fields,
        rules,
        &state.state,
        Message::Rules,
    )
    .days(language.dates(), month)
    .deepest(3);
    let found = songs()
        .iter()
        .filter(|song| rules.holds(|rule| fits(song, rule)))
        .count();
    column![
        container(block).height(340),
        row![
            input::button(app.say(CHECK), Some(Message::Check)),
            gap().width(Fill),
        ],
        text(format!("{}: {found}", app.say(FOUND))),
        note(app.say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(space::MEDIUM)
    .width(Fill)
    .into()
}
