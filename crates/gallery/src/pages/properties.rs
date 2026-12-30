//! What a thing is like, and names and values that somebody adds to.
//!
//! fixed-colour: it is the colour of a thing that somebody draws

use std::collections::BTreeSet;

use iced::widget::{column, container, text};
use iced::{Element, Fill};
use rcubes::input::{ColorWords, Numbers, Separators};
use rcubes::pairs::{self, New, Of, Pair, Pairs};
use rcubes::properties::{self, Group, Properties, Property, Value};
use rcubes::text::{heading, muted};
use rcubes::theme::{Density, Rgb, space};

use crate::app::{App, Texts};

const HOW: Texts = [
    "A letter, Enter or a double click changes a value. The arrow at the right brings the usual one back.",
    "Ein Buchstabe, Eingabe oder ein Doppelklick ändert einen Wert. Der Pfeil rechts holt den üblichen zurück.",
    "Une lettre, Entrée ou un double clic modifie une valeur. La flèche à droite rétablit la valeur habituelle.",
    "Una letra, Intro o un doble clic cambia un valor. La flecha de la derecha recupera el habitual.",
];
const HOW_PAIRS: Texts = [
    "What is typed in the last row becomes a new pair. Several lines come from the clipboard at once, and Alt with an arrow moves a pair.",
    "Was man in die letzte Zeile tippt, wird ein neues Paar. Aus der Zwischenablage kommen mehrere Zeilen auf einmal, und Alt mit einem Pfeil verschiebt ein Paar.",
    "Ce que l’on tape dans la dernière ligne devient une nouvelle paire. Plusieurs lignes viennent d’un coup du presse-papiers, et Alt avec une flèche déplace une paire.",
    "Lo que se escribe en la última fila se convierte en un par nuevo. Del portapapeles vienen varias líneas a la vez, y Alt con una flecha mueve un par.",
];
const HEADS: Texts = [
    "Names and values, small",
    "Namen und Werte, klein",
    "Noms et valeurs, compact",
    "Nombres y valores, compacto",
];
const SHAPE: Texts = ["Circle", "Kreis", "Cercle", "Círculo"];
const PROPERTY: Texts = ["Property", "Eigenschaft", "Propriété", "Propiedad"];
const NAME: Texts = ["Name", "Name", "Nom", "Nombre"];
const VALUE: Texts = ["Value", "Wert", "Valeur", "Valor"];
const RESET: Texts = ["Reset", "Zurücksetzen", "Rétablir", "Restablecer"];
const CHANGED: Texts = ["changed", "geändert", "modifié", "cambiado"];
const FOLDED: Texts = ["closed", "zugeklappt", "replié", "plegado"];
const ON: Texts = ["On", "An", "Activé", "Activado"];
const OFF: Texts = ["Off", "Aus", "Désactivé", "Desactivado"];
const SHOW: Texts = ["Show", "Anzeigen", "Afficher", "Mostrar"];
const HIDDEN: Texts = ["hidden", "verborgen", "masqué", "oculto"];
const HIDE: Texts = ["Hide", "Verbergen", "Masquer", "Ocultar"];
const WRONG: Texts = [
    "A number from 1 to 100, please",
    "Bitte eine Zahl von 1 bis 100",
    "Un nombre de 1 à 100, s’il vous plaît",
    "Un número de 1 a 100, por favor",
];
const LOOK: Texts = ["Look", "Aussehen", "Apparence", "Aspecto"];
const SERVER: Texts = ["Server", "Server", "Serveur", "Servidor"];
const WIDTH: Texts = ["Width", "Breite", "Largeur", "Anchura"];
const WIDTH_HELP: Texts = [
    "From edge to edge, without the line.",
    "Von Rand zu Rand, ohne die Linie.",
    "D’un bord à l’autre, sans le trait.",
    "De borde a borde, sin la línea.",
];
const LINE: Texts = ["Line", "Linie", "Trait", "Línea"];
const LINES: [Texts; 3] = [
    ["Solid", "Durchgezogen", "Continu", "Continua"],
    ["Dotted", "Gepunktet", "Pointillé", "Punteada"],
    ["Dashed", "Gestrichelt", "Tirets", "Discontinua"],
];
const COLOUR: Texts = ["Colour", "Farbe", "Couleur", "Color"];
const FILLED: Texts = ["Filled", "Gefüllt", "Rempli", "Relleno"];
const TOKEN: Texts = ["Token", "Token", "Jeton", "Token"];
const ADDRESS: Texts = ["Address", "Adresse", "Adresse", "Dirección"];
const NEW: Texts = ["New name", "Neuer Name", "Nouveau nom", "Nombre nuevo"];
const TOOLS: Texts = [
    "Change pairs",
    "Paare ändern",
    "Modifier les paires",
    "Cambiar los pares",
];
const UP: Texts = ["Move up", "Nach oben", "Monter", "Subir"];
const DOWN: Texts = ["Move down", "Nach unten", "Descendre", "Bajar"];
const REMOVE: Texts = ["Remove", "Entfernen", "Supprimer", "Quitar"];
const MORE: Texts = ["More", "Mehr", "Plus", "Más"];
const TWICE: Texts = [
    "This name is there twice.",
    "Diesen Namen gibt es zweimal.",
    "Ce nom existe deux fois.",
    "Este nombre está dos veces.",
];
const MISSING: Texts = [
    "The name is missing.",
    "Der Name fehlt.",
    "Le nom manque.",
    "Falta el nombre.",
];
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
const NO_COLOUR: Texts = [
    "Please a colour such as #1db954.",
    "Bitte eine Farbe wie #1db954.",
    "Une couleur, par exemple #1db954.",
    "Un color, por ejemplo #1db954.",
];
const SEPARATORS: [Separators; 4] = [
    Separators::ENGLISH,
    Separators::GERMAN,
    Separators::FRENCH,
    Separators::SPANISH,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum What {
    Look,
    Name,
    Width,
    Line,
    Colour,
    Filled,
    Server,
    Address,
    Token,
}

/// The values without the words of a language.
#[derive(Clone, PartialEq)]
struct Shape {
    /// The name that somebody gave it.
    name: Option<String>,
    width: f64,
    line: usize,
    colour: Rgb,
    is_filled: bool,
    token: String,
}

impl Default for Shape {
    fn default() -> Self {
        Self {
            name: None,
            width: 12.0,
            line: 0,
            colour: Rgb([31, 95, 191]),
            is_filled: true,
            token: "not-a-real-one".to_owned(),
        }
    }
}

struct Head {
    key: u32,
    name: String,
    value: String,
    is_on: bool,
}

pub struct State {
    shape: Shape,
    folded: BTreeSet<What>,
    /// Whether the token is seen, and the secret among the heads.
    shown: [bool; 2],
    properties: properties::State<What>,
    heads: Vec<Head>,
    next: u32,
    pairs: pairs::State<u32>,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            shape: Shape {
                width: 16.0,
                ..Shape::default()
            },
            folded: BTreeSet::new(),
            shown: [false; 2],
            properties: properties::State::at(What::Width),
            heads: Vec::new(),
            next: 0,
            pairs: pairs::State::at(0, Of::Name),
        };
        for (name, value, on) in [
            ("Accept", "text/html", true),
            ("Authorization", "not-a-real-one", true),
            ("Cache-Control", "no-cache", false),
            ("Accept", "image/png", true),
        ] {
            state.add(New {
                name: name.to_owned(),
                value: value.to_owned(),
                on,
            });
        }
        state
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Property(properties::Event<What>),
    /// With the words for a name that is not taken, in the language that is shown.
    Pair(pairs::Event<u32>, [&'static str; 2]),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Property(event) => self.property(event),
            Message::Pair(event, words) => self.pair(event, words),
        }
    }

    fn property(&mut self, event: properties::Event<What>) {
        use properties::Change;
        let shape = &mut self.shape;
        match self.properties.update(event) {
            Some(Change::Set(values)) => {
                for one in values {
                    match one {
                        (What::Name, Value::Text(name)) => shape.name = Some(name),
                        (What::Width, Value::Number(width, _)) => shape.width = width,
                        (What::Line, Value::Choice(_, Some(line))) => shape.line = line,
                        (What::Colour, Value::Color(colour)) => shape.colour = colour,
                        (What::Filled, Value::Tick(is_filled)) => shape.is_filled = is_filled,
                        (What::Token, Value::Text(token)) => shape.token = token,
                        _ => {}
                    }
                }
            }
            Some(Change::Reset(what)) => {
                let usual = Shape::default();
                match what {
                    What::Name => shape.name = usual.name,
                    What::Width => shape.width = usual.width,
                    What::Line => shape.line = usual.line,
                    What::Colour => shape.colour = usual.colour,
                    What::Filled => shape.is_filled = usual.is_filled,
                    What::Token => shape.token = usual.token,
                    What::Look | What::Server | What::Address => {}
                }
            }
            Some(Change::Fold { key, open }) => {
                if open {
                    self.folded.remove(&key);
                } else {
                    self.folded.insert(key);
                }
            }
            Some(Change::Show { shown, .. }) => self.shown[0] = shown,
            _ => {}
        }
    }

    fn pair(&mut self, event: pairs::Event<u32>, words: [&'static str; 2]) {
        use pairs::Change;
        match self.pairs.update(event) {
            Some(Change::Write { texts, ticks, new }) => {
                if let Some((key, Of::Name, name)) = self.pairs.typed()
                    && let Some(why) = self.wrong(*key, name)
                {
                    self.pairs.refuse(words[why]);
                    return;
                }
                for (key, of, text) in texts {
                    self.change(key, |head| match of {
                        Of::Name => head.name = text,
                        Of::Value => head.value = text,
                    });
                }
                for (key, is_on) in ticks {
                    self.change(key, |head| head.is_on = is_on);
                }
                for one in new {
                    self.add(one);
                }
            }
            Some(Change::Turn { keys, on }) => {
                for key in keys {
                    self.change(key, |head| head.is_on = on);
                }
            }
            Some(Change::Move { keys, place }) => {
                place.bring(&mut self.heads, &keys, |head| head.key);
            }
            Some(Change::Remove(keys)) => self.heads.retain(|head| !keys.contains(&head.key)),
            Some(Change::Show { shown, .. }) => self.shown[1] = shown,
            _ => {}
        }
    }

    /// Which of the words are true of a name: that it is missing, or there twice.
    fn wrong(&self, key: u32, name: &str) -> Option<usize> {
        let mut others = self.heads.iter().filter(|head| head.key != key);
        if name.is_empty() {
            Some(0)
        } else {
            others.any(|head| head.name == name).then_some(1)
        }
    }

    fn change(&mut self, key: u32, change: impl FnOnce(&mut Head)) {
        if let Some(head) = self.heads.iter_mut().find(|head| head.key == key) {
            change(head);
        }
    }

    fn add(&mut self, New { name, value, on }: New) {
        self.heads.push(Head {
            key: self.next,
            name,
            value,
            is_on: on,
        });
        self.next += 1;
    }
}

fn properties(app: &App) -> Properties<'_, What, Message> {
    let state = &app.pages.properties;
    let say = |texts| app.say(texts).to_owned();
    let secret = [SHOW, HIDDEN, HIDE].map(say);
    let words = properties::Words {
        name: say(PROPERTY),
        value: say(VALUE),
        reset: say(RESET),
        changed: say(CHANGED),
        folded: say(FOLDED),
        on: say(ON),
        off: say(OFF),
        secret,
        wrong: say(WRONG),
        color: ColorWords {
            shade: say(SHADE),
            hue: say(HUE),
            hex: app.say(HEX).into(),
            wrong: say(NO_COLOUR),
        },
    };
    let (shape, usual) = (&state.shape, Shape::default());
    let numbers = Numbers::new(SEPARATORS[app.language]).between(1.0..=100.0);
    let name = shape.name.clone().unwrap_or_else(|| say(SHAPE));
    let lines = LINES.map(say).to_vec();
    let look = [
        Property::new(What::Name, say(NAME), Value::Text(name)).changed(shape.name != usual.name),
        Property::new(
            What::Width,
            say(WIDTH),
            Value::Number(shape.width, numbers.units(&["mm"])),
        )
        .help(app.say(WIDTH_HELP))
        .changed(shape.width != usual.width),
        Property::new(
            What::Line,
            say(LINE),
            Value::Choice(lines, Some(shape.line)),
        )
        .changed(shape.line != usual.line),
        Property::new(What::Colour, say(COLOUR), Value::Color(shape.colour))
            .changed(shape.colour != usual.colour),
        Property::new(What::Filled, say(FILLED), Value::Tick(shape.is_filled))
            .changed(shape.is_filled != usual.is_filled),
    ];
    let address = Value::Text("cube.example.org".to_owned());
    let server = [
        Property::new(What::Address, say(ADDRESS), address).enabled(false),
        Property::new(What::Token, say(TOKEN), Value::Text(shape.token.clone()))
            .changed(shape.token != usual.token)
            .secret(state.shown[0]),
    ];
    let is_open = |group| !state.folded.contains(&group);
    let groups = [
        Group::new(What::Look, say(LOOK), look).open(is_open(What::Look)),
        Group::new(What::Server, say(SERVER), server).open(is_open(What::Server)),
    ];
    let label = app.say(SHAPE);
    Properties::new(label, words, groups, &state.properties, Message::Property)
}

fn pairs(app: &App) -> Pairs<'_, u32, Message> {
    let state = &app.pages.properties;
    let say = |texts| app.say(texts).to_owned();
    let words = pairs::Words {
        name: say(NAME),
        value: say(VALUE),
        on: say(ON),
        off: say(OFF),
        new: say(NEW),
        tools: say(TOOLS),
        up: say(UP),
        down: say(DOWN),
        remove: say(REMOVE),
        more: say(MORE),
        secret: [SHOW, HIDDEN, HIDE].map(say),
    };
    let wrong = [MISSING, TWICE].map(|texts| app.say(texts));
    let pairs = state.heads.iter().map(|head| {
        let why = state.wrong(head.key, &head.name);
        let pair = Pair::new(head.key, &head.name, &head.value)
            .on(head.is_on)
            .wrong(why.map(|why| wrong[why]));
        if head.name == "Authorization" {
            pair.secret(state.shown[1])
        } else {
            pair
        }
    });
    let label = app.say(HEADS);
    let tell = move |event| Message::Pair(event, wrong);
    Pairs::new(label, words, pairs, state.next, &state.pairs, tell).density(Density::Compact)
}

pub fn view(app: &App) -> Element<'_, Message> {
    let size = rcubes::text::Size::Body.of(16);
    column![
        text(app.say(HOW)).style(muted),
        container(properties(app)).width(Fill).height(400),
        heading(app.say(HEADS), size),
        text(app.say(HOW_PAIRS)).style(muted),
        container(pairs(app)).width(Fill).height(320),
    ]
    .spacing(space::LARGE)
    .max_width(480)
    .into()
}
