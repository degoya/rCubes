//! Sizes of text, shortened text in narrow and wide room, and names that hide something.

use iced::widget::{Column, column, container, text};
use iced::{Element, Theme};
use rcubes::icon::{self, Icon};
use rcubes::text::{Cut, Size, heading, muted, note, shortened, title};
use rcubes::theme::{Colors, RADIUS, Role, space};

use super::Message;
use crate::app::{App, Texts};

const SENTENCE: Texts = [
    "The report of the third quarter lies in the folder of the department.",
    "Der Bericht über das dritte Quartal liegt im Ordner der Abteilung.",
    "Le rapport du troisième trimestre se trouve dans le dossier du service.",
    "El informe del tercer trimestre está en la carpeta del departamento.",
];
const FILE: Texts = [
    "Minutes of the meeting on Monday 👨‍👩‍👧 final.docx",
    "Protokoll der Besprechung am Montag 👨‍👩‍👧 endgültig.docx",
    "Compte rendu de la réunion de lundi 👨‍👩‍👧 définitif.docx",
    "Acta de la reunión del lunes 👨‍👩‍👧 definitiva.docx",
];
const CUTS: [(Cut, Texts, Texts); 4] = [
    (
        Cut::End,
        [
            "The end goes",
            "Das Ende geht",
            "La fin part",
            "Se va el final",
        ],
        SENTENCE,
    ),
    (
        Cut::Middle,
        [
            "The middle goes, the ending stays",
            "Die Mitte geht, die Endung bleibt",
            "Le milieu part, l’extension reste",
            "Se va el centro, queda la extensión",
        ],
        FILE,
    ),
    (
        Cut::Start,
        [
            "The start goes",
            "Der Anfang geht",
            "Le début part",
            "Se va el principio",
        ],
        SENTENCE,
    ),
    (
        Cut::Lines(2),
        [
            "At most two lines",
            "Höchstens zwei Zeilen",
            "Deux lignes au plus",
            "Dos líneas como máximo",
        ],
        SENTENCE,
    ),
];
const WIDTHS: [f32; 3] = [110.0, 220.0, 600.0];
/// A turned ending, one behind many blanks, and one behind a character without a picture.
const TRICKS: [&str; 3] = [
    "photo\u{202e}gpj.exe",
    "bill.pdf                                        .exe",
    "notes.txt\u{200b}.scr",
];

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let sizes = column![
        title(app.say(["Title", "Titel", "Titre", "Título"]), body),
        heading(
            app.say(["Heading", "Überschrift", "Intertitre", "Encabezado"]),
            body
        ),
        text(app.say(["Body", "Fließtext", "Texte courant", "Texto normal"])),
        note(app.say(["Note", "Hinweis", "Remarque", "Nota"]), body),
        note(
            app.say([
                "Muted note",
                "Blasser Hinweis",
                "Remarque discrète",
                "Nota tenue"
            ]),
            body
        )
        .style(muted),
    ]
    .spacing(space::TINY);

    let cuts = CUTS.map(|(cut, name, words)| {
        let boxes = WIDTHS.map(|width| {
            container(shortened(app.say(words)).cut(cut))
                .max_width(width)
                .padding([space::TINY, space::SMALL])
                .style(frame)
                .into()
        });
        column![note(app.say(name), body).style(muted)]
            .push(Column::with_children(boxes).spacing(space::TINY))
            .spacing(space::TINY)
            .into()
    });

    let names = TRICKS.map(|name| {
        let name = shortened(name).cut(Cut::Middle);
        icon::labelled(Icon::File, body, name).into()
    });

    let part = |name, content| column![heading(app.say(name), body), content].spacing(space::SMALL);
    column![
        sizes,
        part(
            ["Shortened", "Gekürzt", "Raccourci", "Acortado"],
            Column::with_children(cuts).spacing(space::MEDIUM)
        ),
        part(
            [
                "Shortened headings",
                "Gekürzte Überschriften",
                "Titres raccourcis",
                "Títulos acortados",
            ],
            column![shortened(app.say(SENTENCE)).size(Size::Title)]
                .push(shortened(app.say(SENTENCE)).size(Size::Note).style(muted))
        ),
        part(
            [
                "Names that hide something",
                "Namen, die etwas verbergen",
                "Noms qui cachent quelque chose",
                "Nombres que ocultan algo",
            ],
            Column::with_children(names).spacing(space::TINY)
        ),
    ]
    .spacing(space::HUGE)
    .into()
}

/// Shows how much room a text has.
fn frame(theme: &Theme) -> container::Style {
    let edge = Colors::of(theme).get(Role::Border);
    container::Style::default().border(iced::border::rounded(RADIUS).color(edge).width(1))
}
