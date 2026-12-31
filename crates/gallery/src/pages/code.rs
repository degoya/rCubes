//! Source code to write, with colours, and with a bar to find and replace.

use std::ops::Range;

use iced::advanced::text::highlighter::{Format, Highlighter};
use iced::widget::{column, container, row};
use iced::{Element, Fill, Font, Theme};
use rcubes::code::{Action, Code, editor};
use rcubes::find::{Event, Find, Words, find_bar};
use rcubes::input;
use rcubes::theme::{Colors, Role, TEXT, space};

use crate::app::{App, Texts};

const TEXT_OF_IT: &str = "\
// How much water a bed needs, in litres.
fn water(bed: &Bed, rain: f32) -> f32 {
    let area = bed.width * bed.length;
    if bed.is_dry() {
        area * 12.0 - rain
    } else {
        0.0
    }
}

/* The gate has a bell.
   It rings once. */
fn open(gate: &mut Gate) {
    gate.open = true;
    gate.say(\"Come in!\");
}
";
const SOURCE: Texts = ["Source", "Quelltext", "Code source", "Código"];
const BLANKS: Texts = [
    "Show blanks",
    "Leerzeichen zeigen",
    "Afficher les espaces",
    "Mostrar espacios",
];
const FIXED: Texts = ["Read only", "Nur lesen", "Lecture seule", "Solo lectura"];
const FIND: Texts = ["Find", "Suchen", "Rechercher", "Buscar"];
const WITH: Texts = [
    "Replace with",
    "Ersetzen durch",
    "Remplacer par",
    "Reemplazar con",
];
const PREVIOUS: Texts = ["Previous", "Zurück", "Précédent", "Anterior"];
const NEXT: Texts = ["Next", "Weiter", "Suivant", "Siguiente"];
const REPLACE: Texts = ["Replace", "Ersetzen", "Remplacer", "Reemplazar"];
const ALL: Texts = [
    "Replace all",
    "Alle ersetzen",
    "Tout remplacer",
    "Reemplazar todo",
];
const CASE: Texts = [
    "Match case",
    "Groß und klein",
    "Respecter la casse",
    "Mayúsculas",
];
const WHOLE: Texts = [
    "Whole words",
    "Ganze Wörter",
    "Mots entiers",
    "Palabras completas",
];
const CLOSE: Texts = ["Close", "Schließen", "Fermer", "Cerrar"];
const COUNT: Texts = ["{} of {}", "{} von {}", "{} sur {}", "{} de {}"];

pub struct State {
    code: Code,
    find: Find,
    with: String,
    /// The bar is there.
    asks: bool,
    blanks: bool,
    fixed: bool,
}

impl Default for State {
    fn default() -> Self {
        let mut code = Code::new(TEXT_OF_IT);
        code.go_to(3);
        Self {
            code,
            find: Find::new("bed"),
            with: "field".into(),
            asks: true,
            blanks: false,
            fixed: false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Code(Action),
    Find(Event),
    Asks(bool),
    Blanks(bool),
    Fixed(bool),
}

impl State {
    pub fn update(&mut self, message: Message) {
        let Self {
            code, find, with, ..
        } = self;
        match message {
            Message::Code(action) => _ = code.act(action),
            Message::Asks(asks) => self.asks = asks,
            Message::Blanks(blanks) => self.blanks = blanks,
            Message::Fixed(fixed) => self.fixed = fixed,
            Message::Find(event) => match event {
                Event::Text(text) => find.text = text,
                Event::With(text) => *with = text,
                Event::Case(case) => find.case = case,
                Event::Whole(whole) => find.words = whole,
                Event::Next => _ = code.find(find, false),
                Event::Previous => _ = code.find(find, true),
                Event::Replace if !self.fixed => _ = code.replace_next(find, with),
                Event::All if !self.fixed => _ = code.replace_all(find, with),
                Event::Close => self.asks = false,
                _ => {}
            },
        }
    }
}

/// What a part of the text is.
#[derive(Debug, Clone, Copy)]
pub enum Part {
    Note,
    Text,
    Number,
    Word,
}

fn colour(part: &Part, theme: &Theme) -> Format<Font> {
    let colors = Colors::of(theme);
    let color = colors.get(match part {
        Part::Note => Role::Success,
        Part::Text => Role::Warning,
        Part::Number => Role::Danger,
        Part::Word => Role::Accent,
    });
    // Easy to read on the ground of the editor and on that of the selection.
    let grounds = [Role::Surface, Role::Selection].map(|role| colors.get(role));
    Format {
        color: Some(color.readable(&grounds, TEXT).into()),
        font: None,
    }
}

/// Knows as much of Rust as this page needs.
pub struct Rust {
    line: usize,
    /// Whether each line begins within a note.
    open: Vec<bool>,
}

impl Highlighter for Rust {
    type Settings = ();
    type Highlight = Part;
    type Iterator<'a> = std::vec::IntoIter<(Range<usize>, Part)>;

    fn new((): &()) -> Self {
        Self {
            line: 0,
            open: vec![false],
        }
    }

    fn update(&mut self, (): &()) {}

    fn change_line(&mut self, line: usize) {
        self.line = self.line.min(line);
        self.open.truncate(self.line + 1);
    }

    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        let (parts, open) = parts(line, self.open[self.line]);
        self.open.push(open);
        self.line += 1;
        parts.into_iter()
    }

    fn current_line(&self) -> usize {
        self.line
    }
}

/// The parts of a line, and whether a note goes on behind it.
fn parts(line: &str, mut open: bool) -> (Vec<(Range<usize>, Part)>, bool) {
    let mut parts = Vec::new();
    let mut at = 0;
    while let Some(first) = line[at..].chars().next() {
        let rest = &line[at..];
        let while_in = |wanted: fn(char) -> bool| {
            let end = rest.find(|one: char| !wanted(one));
            end.unwrap_or(rest.len())
        };
        let (long, part) = if open || rest.starts_with("/*") {
            let end = rest.find("*/").map(|end| end + 2);
            open = end.is_none();
            (end.unwrap_or(rest.len()), Some(Part::Note))
        } else if rest.starts_with("//") {
            (rest.len(), Some(Part::Note))
        } else if first == '"' {
            let end = rest[1..].find('"').map(|end| end + 2);
            (end.unwrap_or(rest.len()), Some(Part::Text))
        } else if first.is_ascii_digit() {
            let long = while_in(|one| one.is_ascii_digit() || one == '.');
            (long, Some(Part::Number))
        } else if first.is_alphabetic() {
            let long = while_in(|one| one.is_alphanumeric() || one == '_');
            let known = ["fn", "let", "if", "else", "mut", "true", "false"];
            (long, known.contains(&&rest[..long]).then_some(Part::Word))
        } else {
            (first.len_utf8(), None)
        };
        parts.extend(part.map(|part| (at..at + long, part)));
        at += long;
    }
    (parts, open)
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.code;
    let say = |texts| app.say(texts).to_owned();
    let words = Words {
        find: say(FIND),
        with: say(WITH),
        previous: say(PREVIOUS),
        next: say(NEXT),
        replace: say(REPLACE),
        all: say(ALL),
        case: say(CASE),
        whole: say(WHOLE),
        close: say(CLOSE),
    };
    let places = state.code.places(&state.find);
    let own = state.code.selection();
    let at = own.and_then(|own| places.iter().position(|place| *place == own));
    let at = at.map_or_else(|| "\u{2013}".into(), |at| (at + 1).to_string());
    let count = app.say(COUNT).replacen("{}", &at, 1);
    let bar = state.asks.then(|| {
        find_bar(&state.find, words, Message::Find)
            .replace(&state.with)
            .found(count.replacen("{}", &places.len().to_string(), 1))
    });
    let tick = |texts, on: bool, message: fn(bool) -> Message| {
        input::checkbox(app.say(texts), on, Some(message(!on)))
    };
    let ticks = row![
        tick(FIND, state.asks, Message::Asks),
        tick(BLANKS, state.blanks, Message::Blanks),
        tick(FIXED, state.fixed, Message::Fixed),
    ]
    .spacing(space::MEDIUM)
    .wrap();
    let mut code = editor(app.say(SOURCE), &state.code)
        .on_action(Message::Code)
        .highlight::<Rust>((), colour)
        .blanks(state.blanks)
        .read_only(state.fixed);
    if state.asks {
        code = code.found(&state.find);
    }
    column![ticks, bar, container(code).height(320).width(Fill)]
        .spacing(space::MEDIUM)
        .into()
}
