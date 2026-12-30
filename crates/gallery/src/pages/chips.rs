//! Fields that help with typing, and entries that stand as small chips.

use iced::Color;
use iced::Element;
use iced::widget::{column, text};
use rcubes::chips::{self, Chip, Chips, Event};
use rcubes::filter::Filters;
use rcubes::float::{Several, Suggest, Suggestions};
use rcubes::focus::{Label, Marked, assign};
use rcubes::input;
use rcubes::list::Hand;
use rcubes::text::{heading, muted};
use rcubes::theme::space;

use crate::app::{App, Texts};

const FREE: Texts = ["Suggestions", "Vorschläge", "Suggestions", "Sugerencias"];
const PLACE: Texts = ["Place", "Ort", "Lieu", "Lugar"];
const PLACE_HELP: Texts = [
    "Choose a place or type one of your own.",
    "Einen Ort wählen oder einen eigenen eintippen.",
    "Choisissez un lieu ou saisissez le vôtre.",
    "Elija un lugar o escriba uno propio.",
];
const PLACES: [Texts; 6] = [
    [
        "Meeting room",
        "Besprechungsraum",
        "Salle de réunion",
        "Sala de reuniones",
    ],
    [
        "Small meeting room",
        "Kleiner Besprechungsraum",
        "Petite salle de réunion",
        "Sala de reuniones pequeña",
    ],
    ["Library", "Bibliothek", "Bibliothèque", "Biblioteca"],
    ["Canteen", "Kantine", "Cantine", "Cantina"],
    ["Garden", "Garten", "Jardin", "Jardín"],
    ["Workshop", "Werkstatt", "Atelier", "Taller"],
];
const SEVERAL: Texts = [
    "Several values",
    "Mehrere Werte",
    "Plusieurs valeurs",
    "Varios valores",
];
const DAYS: Texts = ["Days", "Tage", "Jours", "Días"];
const DAY: [Texts; 7] = [
    ["Monday", "Montag", "Lundi", "Lunes"],
    ["Tuesday", "Dienstag", "Mardi", "Martes"],
    ["Wednesday", "Mittwoch", "Mercredi", "Miércoles"],
    ["Thursday", "Donnerstag", "Jeudi", "Jueves"],
    ["Friday", "Freitag", "Vendredi", "Viernes"],
    ["Saturday", "Samstag", "Samedi", "Sábado"],
    ["Sunday", "Sonntag", "Dimanche", "Domingo"],
];
const OF: Texts = ["of", "von", "sur", "de"];
const NO_DAY: Texts = ["No day", "Kein Tag", "Aucun jour", "Ningún día"];
const NOTHING: Texts = [
    "Nothing found",
    "Nichts gefunden",
    "Rien trouvé",
    "Nada encontrado",
];
const CHIPS: Texts = [
    "Entries in a field",
    "Einträge in einem Feld",
    "Entrées dans un champ",
    "Entradas en un campo",
];
const LABELS: Texts = ["Labels", "Etiketten", "Étiquettes", "Etiquetas"];
const LABELS_HELP: Texts = [
    "Enter or a comma ends an entry. Several can be pasted at once.",
    "Eingabe oder ein Komma beendet einen Eintrag. Mehrere lassen sich auf einmal einfügen.",
    "Entrée ou une virgule termine une entrée. On peut en coller plusieurs à la fois.",
    "Intro o una coma termina una entrada. Se pueden pegar varias a la vez.",
];
const KNOWN: [Texts; 6] = [
    ["Travel", "Reise", "Voyage", "Viaje"],
    ["Invoice", "Rechnung", "Facture", "Factura"],
    ["Holiday", "Urlaub", "Vacances", "Vacaciones"],
    ["Project", "Projekt", "Projet", "Proyecto"],
    ["Family", "Familie", "Famille", "Familia"],
    ["Urgent", "Dringend", "Urgent", "Urgente"],
];
const NEW: Texts = ["new", "neu", "nouveau", "nueva"];
const TOO_LONG: Texts = ["too long", "zu lang", "trop long", "demasiado larga"];
const REMOVE: Texts = ["Remove", "Entfernen", "Retirer", "Quitar"];
const LOCKED: Texts = ["Disabled", "Gesperrt", "Désactivé", "Desactivado"];
const MOVING: Texts = [
    "From one field to another",
    "Von einem Feld ins andere",
    "D’un champ à l’autre",
    "De un campo a otro",
];
const GUESTS: [Texts; 2] = [
    ["Must come", "Muss kommen", "Doit venir", "Debe venir"],
    ["May come", "Kann kommen", "Peut venir", "Puede venir"],
];
const MOVING_HELP: Texts = [
    "Drag a name to the other field, or cut it with Ctrl+X and paste it there.",
    "Einen Namen in das andere Feld ziehen, oder mit Strg+X ausschneiden und dort einfügen.",
    "Faites glisser un nom dans l’autre champ, ou coupez-le avec Ctrl+X et collez-le là.",
    "Arrastre un nombre al otro campo, o córtelo con Ctrl+X y péguelo allí.",
];
const LINE: Texts = [
    "In one line",
    "In einer Zeile",
    "Sur une ligne",
    "En una línea",
];
/// The colours of the labels, readable as a square on light and dark.
const COLOURS: [(u8, u8, u8); 6] = [
    (0x3B, 0x82, 0xC4),
    (0x3D, 0x91, 0x4F),
    (0xC2, 0x6A, 0x1A),
    (0x94, 0x62, 0xC9),
    (0xC4, 0x4F, 0x8A),
    (0xD0, 0x4A, 0x3C),
];
const FILTERS: Texts = [
    "Filters that are set",
    "Gesetzte Filter",
    "Filtres actifs",
    "Filtros activos",
];
const FILTER: [Texts; 4] = [
    ["Kind: picture", "Art: Bild", "Type : image", "Tipo: imagen"],
    [
        "Since last week",
        "Seit letzter Woche",
        "Depuis la semaine dernière",
        "Desde la semana pasada",
    ],
    [
        "Larger than 1 MB",
        "Größer als 1 MB",
        "Plus de 1 Mo",
        "Más de 1 MB",
    ],
    [
        "With a label",
        "Mit Etikett",
        "Avec une étiquette",
        "Con etiqueta",
    ],
];
const CLEAR: Texts = [
    "Remove all",
    "Alle entfernen",
    "Tout retirer",
    "Quitar todos",
];
const NO_FILTER: Texts = [
    "No filter is set.",
    "Kein Filter ist gesetzt.",
    "Aucun filtre n’est actif.",
    "No hay ningún filtro activo.",
];

/// All that have a letter, because each letter counts for the whole page.
const LETTERS: [Texts; 3] = [PLACE, DAYS, LABELS];

/// More letters than this are too many for a label.
const LONGEST: usize = 20;

pub struct State {
    place: String,
    days: Vec<usize>,
    /// The labels of one language. A program has only one.
    labels: [Vec<String>; 4],
    typed: String,
    /// Those that must come and those that may, and what is typed for them.
    guests: [Vec<String>; 2],
    guest: [String; 2],
    /// From which field, which chip, and the hand.
    held: Option<(usize, usize, Hand)>,
    filters: Vec<usize>,
}

impl Default for State {
    fn default() -> Self {
        let labels = std::array::from_fn(|language| {
            let known = KNOWN[..2].iter().map(|texts| texts[language].to_owned());
            known.chain(["2026".to_owned()]).collect()
        });
        Self {
            place: String::new(),
            days: vec![0, 2, 4],
            labels,
            typed: String::new(),
            guests: [&["Ada", "Ben", "Cleo"][..], &["Dora"]]
                .map(|names| names.iter().map(|name| (*name).to_owned()).collect()),
            guest: Default::default(),
            held: None,
            filters: (0..FILTER.len()).collect(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Place(String),
    Day(usize, bool),
    Labels(usize, Event),
    Guests(usize, Event),
    Remove(usize),
    Clear,
}

/// A day with its name in the language of the window. Which one it is says the number.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Day(usize, &'static str);

impl std::fmt::Display for Day {
    fn fmt(&self, form: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        form.write_str(self.1)
    }
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Place(place) => self.place = place,
            Message::Day(day, true) => {
                self.days.push(day);
                self.days.sort_unstable();
            }
            Message::Day(day, false) => self.days.retain(|one| *one != day),
            Message::Labels(language, event) => {
                event.apply(&mut self.labels[language], &mut self.typed);
            }
            Message::Guests(at, event) => self.guests(at, event),
            Message::Remove(at) => {
                self.filters.remove(at);
            }
            Message::Clear => self.filters.clear(),
        }
    }

    fn guests(&mut self, at: usize, event: Event) {
        match event {
            Event::Take { at: chip, hand } => self.held = Some((at, chip, hand)),
            Event::Put => {
                if let Some((from, chip, _)) = self.held.take() {
                    let name = self.guests[from].remove(chip);
                    self.guests[at].push(name);
                }
            }
            Event::LetGo => self.held = None,
            event => event.apply(&mut self.guests[at], &mut self.guest[at]),
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let part = |name, content| column![heading(app.say(name), body), content].spacing(space::SMALL);
    let marked = assign(&LETTERS.map(|texts| app.say(texts)));
    let [place, days, labels] = marked.as_slice() else {
        unreachable!("one for each word");
    };
    column![
        part(FREE, free(app, place)),
        part(SEVERAL, several(app, days)),
        part(CHIPS, chips(app, labels)),
        part(MOVING, guests(app)),
        part(LINE, line(app)),
        part(FILTERS, filters(app)),
    ]
    .spacing(space::HUGE)
    .max_width(400)
    .into()
}

fn free<'a>(app: &'a App, label: &Marked) -> Element<'a, Message> {
    let field = input::field(label.clone(), &app.pages.chips.place)
        .help(app.say(PLACE_HELP))
        .on_input(Message::Place);
    let places = PLACES.map(|texts| app.say(texts)).to_vec();
    Suggest::new(field, Suggestions::of(places)).into()
}

fn several<'a>(app: &'a App, label: &Marked) -> Element<'a, Message> {
    let days = |days: &[usize]| -> Vec<_> {
        let day = |day: &usize| Day(*day, app.say(DAY[*day]));
        days.iter().map(day).collect()
    };
    let chosen = &app.pages.chips.days;
    let all = days(&[0, 1, 2, 3, 4, 5, 6]);
    let words = format!("{} {} {}", chosen.len(), app.say(OF), all.len());
    let toggle = |day: Day, on| Message::Day(day.0, on);
    let mut field = Several::new(label.clone(), all, days(chosen), toggle)
        .placeholder(app.say(NO_DAY))
        .empty(app.say(NOTHING));
    // The names, as long as there are few of them.
    if chosen.len() > 3 {
        field = field.words(words);
    }
    column![Label::new(label.clone()), field]
        .spacing(space::TINY)
        .into()
}

fn chips<'a>(app: &'a App, label: &Marked) -> Element<'a, Message> {
    let language = app.language;
    let labels = &app.pages.chips.labels[language];
    let known = KNOWN.map(|texts| app.say(texts));
    let chip = |label: &'a String| {
        let chip = Chip::new(label);
        if label.chars().count() > LONGEST {
            chip.wrong(app.say(TOO_LONG))
        } else if known.contains(&label.as_str()) {
            chip
        } else {
            chip.note(app.say(NEW))
        }
    };
    let field = |label: Marked| {
        let chips: Vec<_> = labels.iter().map(chip).collect();
        let say = move |event| Message::Labels(language, event);
        Chips::new(label, chips, &app.pages.chips.typed, say).cross(app.say(REMOVE))
    };
    let free = known.into_iter();
    let free: Vec<_> = free
        .filter(|name| labels.iter().all(|label| label != name))
        .collect();
    let help = field(label.clone()).help(app.say(LABELS_HELP));
    let locked = field(Marked::from(app.say(LOCKED))).enabled(false);
    column![Suggest::chips(help, Suggestions::of(free)), locked]
        .spacing(space::LARGE)
        .into()
}

fn guests(app: &App) -> Element<'_, Message> {
    let state = &app.pages.chips;
    let field = |at: usize| {
        let chips: Vec<_> = state.guests[at].iter().map(Chip::new).collect();
        let say = move |event| Message::Guests(at, event);
        Chips::new(app.say(GUESTS[at]), chips, &state.guest[at], say)
            .cross(app.say(REMOVE))
            .moves(state.held.as_ref().map(|(_, _, hand)| hand))
    };
    column![field(0), field(1).help(app.say(MOVING_HELP))]
        .spacing(space::MEDIUM)
        .into()
}

fn line(app: &App) -> Element<'_, Message> {
    let chips = KNOWN.iter().zip(COLOURS).map(|(name, (red, green, blue))| {
        // fixed-colour: somebody chooses it for a label, it is not of the theme
        Chip::new(app.say(*name)).color(Color::from_rgb8(red, green, blue))
    });
    chips::line(app.say(LINE), chips.collect::<Vec<_>>(), None)
}

fn filters(app: &App) -> Element<'_, Message> {
    let set = &app.pages.chips.filters;
    let chips: Vec<_> = set
        .iter()
        .map(|at| Chip::new(app.say(FILTER[*at])))
        .collect();
    let none = set
        .is_empty()
        .then(|| text(app.say(NO_FILTER)).style(muted));
    let bar = Filters::new(app.say(FILTERS), chips, app.say(REMOVE), Message::Remove);
    column![bar.clear(app.say(CLEAR), Message::Clear), none].into()
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes::access;
    use rcubes_test::Rig;

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::pages::Page;

    fn rig(language: usize, size: (f32, f32)) -> Rig<App, Message> {
        let app = App {
            language,
            page: Page::Chips,
            ..App::default()
        };
        Rig::new(app, App::view, App::update, size)
    }

    fn focused(rig: &mut Rig<App, Message>) -> String {
        let all = rig.result(access::tree()).expect("the controls");
        let mut all = all.into_iter().filter(|node| node.focused);
        let one = all.next().expect("a stop").info.label;
        assert!(all.next().is_none(), "two parts have the focus");
        one
    }

    /// Goes on with Tab until this one has the focus.
    fn go(rig: &mut Rig<App, Message>, label: Texts) {
        let label = label[rig.app.language];
        for _ in 0..80 {
            rig.named(Named::Tab);
            if focused(rig) == label {
                return;
            }
        }
        panic!("Tab does not reach {label}");
    }

    #[test]
    fn every_language_has_enough_letters() {
        for language in 0..LANGUAGES.len() {
            let marked = assign(&LETTERS.map(|texts| texts[language]));
            assert!(marked.iter().all(|one| one.letter.is_some()), "{marked:?}");
        }
    }

    /// The same windows as in `checks`, at 100 to 200 percent, with each list open.
    #[test]
    fn what_is_open_can_be_read_in_every_language() {
        let mut found = Vec::new();
        for (language, tongue) in LANGUAGES.iter().enumerate() {
            for (width, height) in crate::checks::WINDOWS {
                for scale in rcubes_test::SCALES {
                    for field in [PLACE, DAYS, LABELS] {
                        let mut rig = rig(language, (width / scale, height / scale));
                        let theme = rig.app.theme();
                        go(&mut rig, field);
                        rig.named(Named::ArrowDown);
                        let name = field[language];
                        let all = rig.result(access::tree()).expect("the controls");
                        assert!(
                            all.iter()
                                .any(|node| node.info.state.expanded == Some(true)),
                            "{tongue}, {name}, {width} at {scale} is not open"
                        );
                        let faults = rig.misfits(&theme).into_iter();
                        found.extend(
                            faults.map(|fault| {
                                format!("{tongue}, {name}, {width} at {scale}: {fault}")
                            }),
                        );
                    }
                }
            }
        }
        assert!(found.is_empty(), "\n{}\n", found.join("\n"));
    }

    #[test]
    fn a_text_of_ones_own_stays_and_a_suggestion_is_taken() {
        let mut rig = rig(0, (1000.0, 900.0));
        go(&mut rig, PLACE);
        rig.write("lib");
        rig.named(Named::Enter);
        assert_eq!(rig.app.pages.chips.place, "lib");
        rig.write("r");
        rig.named(Named::ArrowDown);
        rig.named(Named::Enter);
        assert_eq!(rig.app.pages.chips.place, "Library");
    }

    #[test]
    fn labels_come_and_go() {
        let mut rig = rig(0, (1000.0, 900.0));
        go(&mut rig, LABELS);
        rig.write("Garden,");
        assert_eq!(
            rig.app.pages.chips.labels[0].last().map(String::as_str),
            Some("Garden")
        );
        rig.named(Named::Backspace);
        rig.named(Named::Backspace);
        assert_eq!(rig.app.pages.chips.labels[0].len(), 3);
    }

    #[test]
    fn a_guest_goes_to_the_other_field() {
        let mut rig = rig(0, (1000.0, 1400.0));
        let (ben, dora) = (rig.find("Ben"), rig.find("Dora"));
        rig.hold(ben, iced::mouse::Button::Left);
        rig.point(iced::Point::new(dora.x + 150.0, dora.y));
        rig.let_go(iced::mouse::Button::Left);
        assert_eq!(rig.app.pages.chips.guests[0], ["Ada", "Cleo"]);
        assert_eq!(rig.app.pages.chips.guests[1], ["Dora", "Ben"]);
    }

    #[test]
    fn the_last_filter_leaves_a_word() {
        let mut rig = rig(0, (1000.0, 900.0));
        go(&mut rig, FILTER[0]);
        for _ in FILTER {
            rig.named(Named::Delete);
        }
        rig.find("No filter is set.");
    }
}
