//! Ready words in English, German, French and Spanish, for a program that takes them.
//!
//! The blocks have no words of their own, and a program without this feature `words` has none of these. With it
//! [`Language`] says what blocks ask for: the days and months of a [`date::month`] and of a
//! [`calendar`](crate::calendar::calendar), the menu of the text fields, the tools of the text editor and so on.
//! [`Word`] has the usual words of buttons and fields.
//!
//! ```
//! use rcubes::words::{Language, Word};
//!
//! let language = Language::of("de-AT").unwrap_or(Language::English);
//! assert_eq!(language, Language::AustrianGerman);
//! assert_eq!(language.say(Word::Close), "Schließen");
//! assert_eq!(language.out_of(3.5, 5), "3,5 von 5");
//! ```
//!
//! What a program wants to say in another way it changes afterwards, because the words of most blocks are
//! public fields.

mod blocks;
mod general;
#[cfg(test)]
mod tests;

pub use general::Word;

use crate::date::{self, Dates, Day, Weekday};
use crate::input::{NumberError, Separators};
use crate::time::{Time, Times};

/// One text in English, German, French and Spanish. The compiler sees that none is missing.
type Texts = [&'static str; 4];

/// A language that the words are there in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Language {
    /// As in Britain, with the day before the month and 24 hours.
    #[default]
    English,
    /// The same words but for a few letters, with the month before the day, 12 hours, and weeks that begin on
    /// Sunday.
    AmericanEnglish,
    /// German as in Germany.
    German,
    /// German as in Austria: the same words, but the first month is called Jänner.
    AustrianGerman,
    /// German as in Switzerland and Liechtenstein: the same words with ss for ß, and numbers such as 1'500.25.
    SwissGerman,
    /// French as in France.
    French,
    /// Spanish as in Spain.
    Spanish,
    /// Spanish as in Mexico, the United States and most countries around the Caribbean: the same words, but
    /// numbers such as 1,500.25, 12 hours, and weeks that begin on Sunday.
    MexicanSpanish,
}

const MONTHS: [Texts; 12] = [
    ["January", "Januar", "janvier", "enero"],
    ["February", "Februar", "février", "febrero"],
    ["March", "März", "mars", "marzo"],
    ["April", "April", "avril", "abril"],
    ["May", "Mai", "mai", "mayo"],
    ["June", "Juni", "juin", "junio"],
    ["July", "Juli", "juillet", "julio"],
    ["August", "August", "août", "agosto"],
    ["September", "September", "septembre", "septiembre"],
    ["October", "Oktober", "octobre", "octubre"],
    ["November", "November", "novembre", "noviembre"],
    ["December", "Dezember", "décembre", "diciembre"],
];
const WEEKDAYS: [Texts; 7] = [
    ["Monday", "Montag", "lundi", "lunes"],
    ["Tuesday", "Dienstag", "mardi", "martes"],
    ["Wednesday", "Mittwoch", "mercredi", "miércoles"],
    ["Thursday", "Donnerstag", "jeudi", "jueves"],
    ["Friday", "Freitag", "vendredi", "viernes"],
    ["Saturday", "Samstag", "samedi", "sábado"],
    ["Sunday", "Sonntag", "dimanche", "domingo"],
];
/// The keys that a keyboard names in another way somewhere, by their name in a
/// [`Chord`](crate::shortcut::Chord).
const KEYS: [(&str, Texts); 27] = [
    ("Ctrl", ["Ctrl", "Strg", "Ctrl", "Ctrl"]),
    ("Shift", ["Shift", "Umschalt", "Maj", "Mayús"]),
    ("Alt", ["Alt", "Alt", "Alt", "Alt"]),
    ("ArrowDown", ["Down", "Nach unten", "Bas", "Abajo"]),
    ("ArrowLeft", ["Left", "Nach links", "Gauche", "Izquierda"]),
    ("ArrowRight", ["Right", "Nach rechts", "Droite", "Derecha"]),
    ("ArrowUp", ["Up", "Nach oben", "Haut", "Arriba"]),
    (
        "Backspace",
        ["Backspace", "Rücktaste", "Retour arrière", "Retroceso"],
    ),
    ("ContextMenu", ["Menu", "Menü", "Menu", "Menú"]),
    ("Delete", ["Delete", "Entf", "Suppr", "Supr"]),
    ("End", ["End", "Ende", "Fin", "Fin"]),
    ("Enter", ["Enter", "Eingabe", "Entrée", "Intro"]),
    ("Escape", ["Esc", "Esc", "Échap", "Esc"]),
    ("Home", ["Home", "Pos1", "Début", "Inicio"]),
    ("Insert", ["Insert", "Einfg", "Inser", "Insert"]),
    ("NumAdd", ["Num +", "Num +", "Num +", "Num +"]),
    ("NumDivide", ["Num /", "Num /", "Num /", "Num /"]),
    ("NumMultiply", ["Num *", "Num *", "Num *", "Num *"]),
    (
        "NumSubtract",
        [
            "Num \u{2212}",
            "Num \u{2212}",
            "Num \u{2212}",
            "Num \u{2212}",
        ],
    ),
    ("PageDown", ["Page Down", "Bild ab", "Page suiv.", "Av Pág"]),
    ("PageUp", ["Page Up", "Bild auf", "Page préc.", "Re Pág"]),
    ("Pause", ["Pause", "Pause", "Pause", "Pausa"]),
    (
        "PrintScreen",
        ["Print Screen", "Druck", "Impr. écran", "Impr Pant"],
    ),
    (
        "ScrollLock",
        ["Scroll Lock", "Rollen", "Arrêt défil.", "Bloq Despl"],
    ),
    ("Space", ["Space", "Leertaste", "Espace", "Espacio"]),
    ("Tab", ["Tab", "Tab", "Tab", "Tab"]),
    ("Plus", ["+", "+", "+", "+"]),
];
/// What Americans write in another way.
const AMERICAN: [(&str, &str); 3] = [
    ("Centre", "Center"),
    ("cancelled", "canceled"),
    (
        "Enter a colour such as #1db954.",
        "Enter a color such as #1db954.",
    ),
];
/// What Austrians write in another way.
const AUSTRIAN: [(&str, &str); 1] = [("Januar", "Jänner")];
/// What the Swiss write in another way: they have no ß.
const SWISS: [(&str, &str); 7] = [
    ("Schließen", "Schliessen"),
    ("Größe", "Grösse"),
    ("Vergrößern", "Vergrössern"),
    ("Einzug vergrößern", "Einzug vergrössern"),
    ("Diese Zahl ist zu groß.", "Diese Zahl ist zu gross."),
    (
        "Groß- und Kleinschreibung beachten",
        "Gross- und Kleinschreibung beachten",
    ),
    (
        "Die Pfeiltasten bewegen es, mit Umschalt ändern sie die Größe",
        "Die Pfeiltasten bewegen es, mit Umschalt ändern sie die Grösse",
    ),
];
/// Where Spanish is written with a decimal point, by the data of CLDR 48. `419` is Latin America as a whole.
const SPANISH_WITH_POINT: [&str; 13] = [
    "419", "bz", "cu", "do", "gt", "hn", "mx", "ni", "pa", "pe", "pr", "sv", "us",
];

/// The text, or what stands for it in the list.
fn replaced(text: &'static str, others: &[(&str, &'static str)]) -> &'static str {
    let other = others.iter().find(|(usual, _)| *usual == text);
    other.map_or(text, |(_, other)| other)
}

impl Language {
    /// All of them.
    pub const ALL: [Self; 8] = [
        Self::English,
        Self::AmericanEnglish,
        Self::German,
        Self::AustrianGerman,
        Self::SwissGerman,
        Self::French,
        Self::Spanish,
        Self::MexicanSpanish,
    ];

    /// The language of a tag as systems and files have it, such as `de`, `fr-CA` or `es_ES.UTF-8`. Of a list
    /// such as `it:de_AT:en` it is the first one that is there. `None` when there is none.
    ///
    /// - `en-US` is [`AmericanEnglish`](Self::AmericanEnglish), all other English is [`English`](Self::English).
    /// - `de-AT` is [`AustrianGerman`](Self::AustrianGerman), `de-CH` and `de-LI` are
    ///   [`SwissGerman`](Self::SwissGerman).
    /// - `es-419`, `es-BZ`, `es-CU`, `es-DO`, `es-GT`, `es-HN`, `es-MX`, `es-NI`, `es-PA`, `es-PE`, `es-PR`,
    ///   `es-SV` and `es-US` are [`MexicanSpanish`](Self::MexicanSpanish), all other Spanish is
    ///   [`Spanish`](Self::Spanish).
    ///
    /// Some countries get words that are right with days, times or signs of numbers that are not theirs:
    ///
    /// - `en-ZA` and English in countries of Europe with a decimal comma, such as `en-DE`, get the decimal point.
    ///   A field reads "1,500" there as 1500 and not as 1.5.
    /// - `fr-CH` gets the numbers of France, so that a field does not read "1'500". `fr-CA` gets days such as
    ///   24/03/2027 and weeks from Monday.
    /// - `en-CA` gets days such as 24/03/2027, and `en-CA`, `en-IN` and `en-AU` get 24 hours. A field does not
    ///   read "12,34,567" as in India.
    /// - `es-PA` and `es-PR` get the day before the month.
    ///
    /// A program for them takes [`Separators`], [`Dates`] and [`Times`] of its own.
    pub fn of(tag: &str) -> Option<Self> {
        tag.split(':').find_map(Self::of_one)
    }

    fn of_one(tag: &str) -> Option<Self> {
        let tag = tag.trim().to_ascii_lowercase();
        let mut parts = tag.split(['-', '_', '.', '@']);
        let language = parts.next()?;
        let parts: Vec<_> = parts.collect();
        let is_in = |places: &[&str]| parts.iter().any(|part| places.contains(part));
        Some(match language {
            "en" if is_in(&["us"]) => Self::AmericanEnglish,
            "en" => Self::English,
            "de" if is_in(&["at"]) => Self::AustrianGerman,
            "de" if is_in(&["ch", "li"]) => Self::SwissGerman,
            "de" => Self::German,
            "fr" => Self::French,
            "es" if is_in(&SPANISH_WITH_POINT) => Self::MexicanSpanish,
            "es" => Self::Spanish,
            _ => return None,
        })
    }

    /// Its tag, which [`of`](Self::of) reads: `en`, `en-US`, `de`, `de-AT`, `de-CH`, `fr`, `es` or `es-MX`.
    pub fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::AmericanEnglish => "en-US",
            Self::German => "de",
            Self::AustrianGerman => "de-AT",
            Self::SwissGerman => "de-CH",
            Self::French => "fr",
            Self::Spanish => "es",
            Self::MexicanSpanish => "es-MX",
        }
    }

    /// What its own speakers call it, for a choice of languages.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::AmericanEnglish => "English (US)",
            Self::German => "Deutsch",
            Self::AustrianGerman => "Deutsch (Österreich)",
            Self::SwissGerman => "Deutsch (Schweiz)",
            Self::French => "Français",
            Self::Spanish => "Español",
            Self::MexicanSpanish => "Español (México)",
        }
    }

    fn pick(self, texts: Texts) -> &'static str {
        let [english, german, french, spanish] = texts;
        match self {
            Self::English => english,
            Self::AmericanEnglish => replaced(english, &AMERICAN),
            Self::German => german,
            Self::AustrianGerman => replaced(german, &AUSTRIAN),
            Self::SwissGerman => replaced(german, &SWISS),
            Self::French => french,
            Self::Spanish | Self::MexicanSpanish => spanish,
        }
    }

    /// The same as text of its own, for the words of a block.
    fn own(self, texts: Texts) -> String {
        self.pick(texts).to_owned()
    }

    /// A usual word.
    pub fn say(self, word: Word) -> &'static str {
        self.pick(word.texts())
    }

    /// The name of the month of a day, as it stands in the middle of a sentence.
    pub fn month_name(self, day: Day) -> &'static str {
        self.pick(MONTHS[(day.month() as usize - 1) % MONTHS.len()])
    }

    /// The name of a day of the week, as it stands in the middle of a sentence.
    pub fn weekday_name(self, weekday: Weekday) -> &'static str {
        self.pick(WEEKDAYS[weekday as usize])
    }

    /// The day of the week that a week begins with: Monday as in Britain, Germany, France and Spain, and Sunday
    /// for [`AmericanEnglish`](Self::AmericanEnglish) and [`MexicanSpanish`](Self::MexicanSpanish). In other
    /// countries with the same language it can be another one, such as Sunday in Canada.
    pub fn first_weekday(self) -> Weekday {
        match self {
            Self::AmericanEnglish | Self::MexicanSpanish => Weekday::Sunday,
            _ => Weekday::Monday,
        }
    }

    /// How a day is written in numbers. A program that asks the system for its format takes that instead.
    pub fn dates(self) -> Dates {
        Dates::new(match self {
            Self::AmericanEnglish => "MM/dd/yyyy",
            Self::German | Self::AustrianGerman | Self::SwissGerman => "dd.MM.yyyy",
            Self::English | Self::French | Self::Spanish | Self::MexicanSpanish => "dd/MM/yyyy",
        })
    }

    /// How a time of day is written. A program that asks the system for its format takes that instead.
    pub fn times(self) -> Times {
        let (pattern, noon) = match self {
            Self::AmericanEnglish => ("h:mm tt", ["AM", "PM"]),
            Self::Spanish => ("H:mm", ["AM", "PM"]),
            Self::MexicanSpanish => ("h:mm tt", ["a.m.", "p.m."]),
            _ => ("HH:mm", ["AM", "PM"]),
        };
        Times::new(pattern, noon)
    }

    /// The signs in a number.
    pub fn separators(self) -> Separators {
        match self {
            Self::English | Self::AmericanEnglish | Self::MexicanSpanish => Separators::ENGLISH,
            Self::German | Self::AustrianGerman => Separators::GERMAN,
            Self::SwissGerman => Separators::SWISS,
            Self::French => Separators::FRENCH,
            Self::Spanish => Separators::SPANISH,
        }
    }

    fn number(self, value: f64) -> String {
        let point = self.separators().point.to_string();
        value.to_string().replace('.', &point)
    }

    /// "3.5 of 5", for [`stars`](crate::input::stars) and for places in a row. The value has two places behind
    /// the point at most, so that an average is "3.67 of 5".
    pub fn out_of(self, value: f64, count: usize) -> String {
        let of = self.pick(["of", "von", "sur", "de"]);
        let short = format!("{value:.2}").parse().unwrap_or(value);
        // Nobody means -0.
        format!("{} {of} {count}", self.number(short + 0.0))
    }

    /// "Step 2 of 4", for the [`steps`](crate::layout::steps) of a wizard.
    pub fn step_of(self, step: usize, count: usize) -> String {
        let name = self.pick(["Step", "Schritt", "Étape", "Paso"]);
        let of = self.pick(["of", "von", "sur", "de"]);
        format!("{name} {step} {of} {count}")
    }

    /// "Enter a number from 1 to 100."
    pub fn between(self, low: f64, high: f64) -> String {
        let (low, high) = (self.number(low), self.number(high));
        match self {
            Self::English | Self::AmericanEnglish => {
                format!("Enter a number from {low} to {high}.")
            }
            Self::German | Self::AustrianGerman | Self::SwissGerman => {
                format!("Eine Zahl von {low} bis {high} eingeben.")
            }
            Self::French => format!("Saisissez un nombre de {low} à {high}."),
            Self::Spanish | Self::MexicanSpanish => {
                format!("Escriba un número del {low} al {high}.")
            }
        }
    }

    /// What is wrong with a text that should be a number, for the error of a field.
    pub fn number_error(self, error: NumberError) -> &'static str {
        self.pick(match error {
            NumberError::Unfinished => [
                "Enter a number.",
                "Eine Zahl eingeben.",
                "Saisissez un nombre.",
                "Escriba un número.",
            ],
            NumberError::Unreadable => [
                "This is not a number.",
                "Das ist keine Zahl.",
                "Ce n’est pas un nombre.",
                "Esto no es un número.",
            ],
            NumberError::TooSmall => [
                "This number is too small.",
                "Diese Zahl ist zu klein.",
                "Ce nombre est trop petit.",
                "Este número es demasiado pequeño.",
            ],
            NumberError::TooLarge => [
                "This number is too large.",
                "Diese Zahl ist zu groß.",
                "Ce nombre est trop grand.",
                "Este número es demasiado grande.",
            ],
        })
    }

    /// The name of a key as it stands on the keyboard, for [`Chord::shown`](crate::shortcut::Chord::shown) and all
    /// others that ask for one: `chord.shown(|key| language.key(key))`.
    pub fn key(self, key: &str) -> Option<String> {
        let texts = KEYS.iter().find(|(name, _)| *name == key)?.1;
        Some(self.own(texts))
    }

    /// The day in full without its weekday: "24 March 2027".
    fn long(self, day: Day) -> String {
        let (date, year) = (self.first(day), day.year());
        match self {
            Self::AmericanEnglish => format!("{date}, {year}"),
            Self::Spanish | Self::MexicanSpanish => format!("{date} de {year}"),
            _ => format!("{date} {year}"),
        }
    }

    /// The day with its month: "24 March".
    fn first(self, day: Day) -> String {
        let (month, day) = (self.month_name(day), day.day());
        match (self, day) {
            (Self::English, _) => format!("{day} {month}"),
            (Self::AmericanEnglish, _) => format!("{month} {day}"),
            (Self::German | Self::AustrianGerman | Self::SwissGerman, _) => {
                format!("{day}. {month}")
            }
            // Only the first one is counted as in a row.
            (Self::French, 1) => format!("1er {month}"),
            (Self::French, _) => format!("{day} {month}"),
            (Self::Spanish | Self::MexicanSpanish, _) => format!("{day} de {month}"),
        }
    }
}

/// Its own [`name`](Self::name).
impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

const TODAY: Texts = ["today", "heute", "aujourd’hui", "hoy"];

impl date::Words for Language {
    fn month(&self, day: Day) -> String {
        let (name, year) = (self.month_name(day), day.year());
        match self {
            Self::Spanish | Self::MexicanSpanish => format!("{name} de {year}"),
            _ => format!("{name} {year}"),
        }
    }

    fn day(&self, day: Day) -> String {
        let weekday = self.weekday_name(day.weekday());
        match self {
            Self::French => format!("{weekday} {}", self.long(day)),
            _ => format!("{weekday}, {}", self.long(day)),
        }
    }

    fn weekday(&self, weekday: Weekday) -> String {
        self.weekday_name(weekday).chars().take(2).collect()
    }

    fn previous(&self) -> String {
        self.own([
            "Previous month",
            "Voriger Monat",
            "Mois précédent",
            "Mes anterior",
        ])
    }

    fn next(&self) -> String {
        self.own([
            "Next month",
            "Nächster Monat",
            "Mois suivant",
            "Mes siguiente",
        ])
    }

    fn today(&self) -> String {
        self.own(TODAY)
    }
}

impl crate::calendar::Words for Language {
    fn day(&self, day: Day) -> String {
        date::Words::day(self, day)
    }

    fn date(&self, day: Day) -> String {
        self.dates().write(day)
    }

    fn first_of_month(&self, day: Day) -> String {
        self.first(day)
    }

    fn weekday(&self, weekday: Weekday) -> String {
        let short = |count| self.weekday_name(weekday).chars().take(count);
        match self {
            Self::German | Self::AustrianGerman | Self::SwissGerman => short(2).collect(),
            Self::French => short(3).chain(['.']).collect(),
            _ => short(3).collect(),
        }
    }

    fn time(&self, time: Time) -> String {
        self.times().write(time)
    }

    fn all_day(&self) -> String {
        self.own(["all day", "ganztägig", "toute la journée", "todo el día"])
    }

    fn more(&self, count: usize) -> String {
        let more = match count {
            1 => ["more", "weiterer", "autre", "más"],
            _ => ["more", "weitere", "autres", "más"],
        };
        format!("{count} {}", self.pick(more))
    }

    fn untitled(&self) -> String {
        self.own(["(no title)", "(kein Titel)", "(sans titre)", "(sin título)"])
    }

    fn today(&self) -> String {
        self.own(TODAY)
    }

    fn nothing(&self) -> String {
        self.own([
            "no events",
            "keine Termine",
            "aucun événement",
            "ningún evento",
        ])
    }

    fn held(&self, held: crate::calendar::Held) -> String {
        use crate::calendar::Held;

        self.own(match held {
            Held::Busy => return String::new(),
            Held::Free => ["free", "frei", "libre", "libre"],
            Held::Tentative => ["tentative", "mit Vorbehalt", "provisoire", "provisional"],
            Held::Away => ["away", "abwesend", "absent", "ausente"],
            Held::Elsewhere => ["elsewhere", "woanders", "ailleurs", "en otro lugar"],
        })
    }

    fn asked(&self) -> String {
        self.own([
            "not answered",
            "nicht beantwortet",
            "sans réponse",
            "sin responder",
        ])
    }

    fn cancelled(&self) -> String {
        self.own(["cancelled", "abgesagt", "annulé", "cancelado"])
    }
}
