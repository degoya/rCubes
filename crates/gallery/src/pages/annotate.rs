//! A picture with notes on it, and a part that is cut out.

use iced::widget::{column, row, text};
use iced::{Element, Fill, Point};
use rcubes::annotate::{self, Event, Kind, Mark, Notes, Tool};
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::text::note;
use rcubes::theme::{Rgb, space};

use super::seen::hills;
use crate::app::{App, Texts};

const LABEL: Texts = [
    "Hills in the evening",
    "Hügel am Abend",
    "Collines le soir",
    "Colinas al atardecer",
];
const CHOOSE: Texts = ["Choose", "Wählen", "Choisir", "Elegir"];
const CROP: Texts = ["Cut out", "Zuschneiden", "Recadrer", "Recortar"];
const CROPPED: Texts = [
    "Part to cut out",
    "Ausschnitt",
    "Partie à garder",
    "Parte recortada",
];
const SQUARE: Texts = ["Square", "Quadratisch", "Carré", "Cuadrado"];
const ALL: Texts = ["Show all", "Alles zeigen", "Tout afficher", "Mostrar todo"];
const UNDO: Texts = ["Undo", "Rückgängig", "Annuler", "Deshacer"];
const REDO: Texts = ["Redo", "Wiederholen", "Rétablir", "Rehacer"];
const REMOVE: Texts = ["Remove", "Entfernen", "Supprimer", "Eliminar"];
const WORDS: Texts = [
    "Words of the note",
    "Text der Anmerkung",
    "Texte de la note",
    "Texto de la nota",
];
const HELP: Texts = [
    "Take a tool and drag over the picture. Choose takes, moves and enlarges what is there. By keyboard: Enter puts a note in the middle, Alt with the arrows moves it, with Shift it gets larger, and Delete takes it away. A covered place is covered only on the screen.",
    "Nimm ein Werkzeug und zieh über das Bild. „Wählen“ nimmt, verschiebt und vergrößert, was da ist. Mit der Tastatur: Enter setzt eine Anmerkung in die Mitte, Alt mit den Pfeilen verschiebt sie, mit Umschalt wird sie größer, und Entf nimmt sie weg. Eine verdeckte Stelle ist nur auf dem Bildschirm verdeckt.",
    "Prends un outil et fais-le glisser sur l’image. « Choisir » prend, déplace et agrandit ce qui est là. Au clavier : Entrée pose une note au milieu, Alt avec les flèches la déplace, avec Maj elle s’agrandit, et Suppr l’enlève. Un endroit masqué ne l’est qu’à l’écran.",
    "Toma una herramienta y arrástrala sobre la imagen. «Elegir» toma, mueve y agranda lo que hay. Con el teclado: Intro pone una nota en el centro, Alt con las flechas la mueve, con Mayús se agranda, y Supr la quita. Un lugar tapado solo lo está en la pantalla.",
];

/// What a kind of note is called.
fn name(kind: Kind) -> Texts {
    match kind {
        Kind::Box => ["Box", "Rahmen", "Cadre", "Marco"],
        Kind::Round => ["Circle", "Kreis", "Cercle", "Círculo"],
        Kind::Line => ["Line", "Linie", "Ligne", "Línea"],
        Kind::Arrow => ["Arrow", "Pfeil", "Flèche", "Flecha"],
        Kind::Pen => ["Pen", "Stift", "Crayon", "Lápiz"],
        Kind::Text => ["Text", "Text", "Texte", "Texto"],
        Kind::Number => ["Number", "Nummer", "Numéro", "Número"],
        Kind::Cover => ["Cover", "Verdecken", "Masquer", "Tapar"],
        _ => ["Note", "Anmerkung", "Note", "Nota"],
    }
}

pub struct State {
    notes: Notes,
}

impl Default for State {
    fn default() -> Self {
        // fixed-colour: they are seen on this picture in every look
        let [red, black] = [[200, 30, 40], [0, 0, 0]].map(Rgb);
        let mark = |kind, from: (f32, f32), to: (f32, f32), color| Mark {
            kind,
            points: vec![from.into(), to.into()],
            color,
            width: 4.0,
            words: String::new(),
        };
        let numbered = |words: &str, (x, y): (f32, f32)| Mark {
            words: words.to_owned(),
            ..mark(Kind::Number, (x, y), (x + 32.0, y + 32.0), red)
        };
        let trail = [(40, 262), (62, 248), (90, 256), (118, 240), (150, 252)];
        let trail = trail.map(|(x, y): (u16, u16)| Point::new(x.into(), y.into()));
        let marks = [
            mark(Kind::Round, (300.0, 66.0), (372.0, 138.0), red),
            mark(Kind::Arrow, (232.0, 62.0), (296.0, 90.0), red),
            // The same in every language.
            Mark {
                words: "19:42".to_owned(),
                ..mark(Kind::Text, (150.0, 44.0), (228.0, 78.0), red)
            },
            Mark {
                points: trail.to_vec(),
                ..mark(Kind::Pen, (0.0, 0.0), (0.0, 0.0), red)
            },
            numbered("1", (170.0, 236.0)),
            numbered("2", (420.0, 150.0)),
            mark(Kind::Cover, (250.0, 238.0), (380.0, 266.0), black),
        ];
        Self {
            notes: Notes::new(480, 300).with(marks),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Notes(Event),
    Take(Tool),
    Write(String),
    Square(bool),
    All,
    Undo,
    Redo,
    Remove,
}

impl State {
    pub fn update(&mut self, message: Message) {
        let notes = &mut self.notes;
        match message {
            Message::Notes(event) => notes.update(event),
            Message::Take(tool) => notes.take(tool),
            Message::Write(words) => notes.write(words),
            Message::Square(is_square) => notes.set_ratio(is_square.then_some(1.0)),
            Message::All => notes.show(notes.whole()),
            Message::Undo => notes.undo(),
            Message::Redo => notes.redo(),
            Message::Remove => notes.remove(),
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let notes = &app.pages.annotate.notes;
    let tool = notes.tool();
    let of =
        |words, takes| input::button(app.say(words), Some(Message::Take(takes))).on(tool == takes);
    let kinds = Kind::ALL.map(|kind| of(name(kind), Tool::Draw(kind)).into());
    let tools = row![of(CHOOSE, Tool::Choose), of(CROP, Tool::Crop)]
        .extend(kinds)
        .spacing(space::SMALL)
        .wrap();
    let is_square = notes.ratio().is_some();
    let has_chosen = notes.chosen().next().is_some();
    let can_remove = if tool == Tool::Crop {
        notes.crop().is_some()
    } else {
        has_chosen
    };
    let size = notes
        .crop()
        .map(|part| text(format!("{:.0} × {:.0}", part.width, part.height)));
    let deeds = row![
        input::button(app.say(UNDO), notes.can_undo().then_some(Message::Undo)).icon(Icon::Undo),
        input::button(app.say(REDO), notes.can_redo().then_some(Message::Redo)).icon(Icon::Redo),
        input::button(app.say(REMOVE), can_remove.then_some(Message::Remove)).icon(Icon::Delete),
        input::button(app.say(ALL), Some(Message::All)),
        input::switch(
            app.say(SQUARE),
            is_square,
            Some(Message::Square(!is_square))
        ),
    ]
    .push(size)
    .spacing(space::SMALL)
    .align_y(iced::Center)
    .wrap();
    let words = notes
        .only()
        .filter(|mark| matches!(mark.kind, Kind::Text | Kind::Number));
    let words = words.map(|mark| {
        input::field(app.say(WORDS), mark.words.as_str())
            .on_input(Message::Write)
            .width(240)
    });
    let picture = annotate::annotate(app.say(LABEL), hills(), notes, Message::Notes)
        .names(|kind| app.say(name(kind)).to_owned())
        .crop_name(app.say(CROPPED))
        .height(380);
    column![tools, deeds, picture]
        .push(words)
        .push(note(
            app.say(HELP),
            iced::Settings::default().default_text_size,
        ))
        .spacing(space::MEDIUM)
        .width(Fill)
        .into()
}
