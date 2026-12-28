//! Dialogs over the page, and rows of buttons.

use iced::widget::{column, container, row, text};
use iced::{Element, Fill, Theme};
use rcubes::focus::{Marked, assign};
use rcubes::input;
use rcubes::layout::{Buttons, Dialog, dialog, question};
use rcubes::text::{heading, muted};
use rcubes::theme::{Colors, RADIUS, space};

use crate::app::{App, Texts};

const DIALOGS: Texts = ["Dialogs", "Dialoge", "Dialogues", "Diálogos"];
const BEHIND: Texts = [
    "What is written here stays while a dialog is open, with its caret.",
    "Was hier steht, bleibt samt Schreibmarke, während ein Dialog offen ist.",
    "Ce qui est écrit ici reste, curseur compris, tant qu’un dialogue est ouvert.",
    "Lo escrito aquí permanece, con su cursor, mientras hay un diálogo abierto.",
];
const NOTE: Texts = ["Note", "Notiz", "Note", "Nota"];
const LAST: Texts = ["Last:", "Zuletzt:", "Dernier :", "Último:"];

const CANCEL: Texts = ["Cancel", "Abbrechen", "Annuler", "Cancelar"];
const CLOSE: Texts = ["Close", "Schließen", "Fermer", "Cerrar"];
const HELP: Texts = ["Help", "Hilfe", "Aide", "Ayuda"];
const APPLY: Texts = ["Apply", "Übernehmen", "Appliquer", "Aplicar"];
const OK: Texts = ["OK", "OK", "OK", "Aceptar"];

const DELETE: Texts = [
    "Delete the folder",
    "Ordner löschen",
    "Supprimer le dossier",
    "Eliminar la carpeta",
];
const DELETE_ASK: Texts = [
    "Delete “Letters”?",
    "„Briefe“ löschen?",
    "Supprimer « Lettres » ?",
    "¿Eliminar «Cartas»?",
];
const DELETE_WORDS: Texts = [
    "The 12 files in it are deleted for good. Nobody can bring them back.",
    "Die 12 Dateien darin werden endgültig gelöscht. Niemand kann sie zurückholen.",
    "Les 12 fichiers qu’il contient seront supprimés définitivement. Personne ne pourra les récupérer.",
    "Los 12 archivos que contiene se eliminarán para siempre. Nadie podrá recuperarlos.",
];

const SAVE: Texts = ["Save", "Speichern", "Enregistrer", "Guardar"];
const LEAVE: Texts = [
    "Leave the letter",
    "Brief verlassen",
    "Quitter la lettre",
    "Salir de la carta",
];
const SAVE_ASK: Texts = [
    "Save the letter?",
    "Brief speichern?",
    "Enregistrer la lettre ?",
    "¿Guardar la carta?",
];
const SAVE_WORDS: Texts = [
    "It was changed two minutes ago.",
    "Er wurde vor zwei Minuten geändert.",
    "Elle a été modifiée il y a deux minutes.",
    "Se modificó hace dos minutos.",
];
const DISCARD: Texts = [
    "Don’t save",
    "Nicht speichern",
    "Ne pas enregistrer",
    "No guardar",
];

const RENAME: Texts = ["Rename", "Umbenennen", "Renommer", "Cambiar nombre"];
const NAME: Texts = ["New name", "Neuer Name", "Nouveau nom", "Nombre nuevo"];
const NAME_HELP: Texts = [
    "Enter a name.",
    "Einen Namen eingeben.",
    "Saisissez un nom.",
    "Escriba un nombre.",
];

const TERMS: Texts = [
    "Read a long text",
    "Langen Text lesen",
    "Lire un long texte",
    "Leer un texto largo",
];
const TERMS_TITLE: Texts = [
    "What changes",
    "Was sich ändert",
    "Ce qui change",
    "Qué cambia",
];
const TERMS_WORDS: Texts = [
    "This paragraph stands here many times, so that the text is higher than the window. It scrolls, and the buttons stay where they are.",
    "Dieser Absatz steht hier viele Male, damit der Text höher als das Fenster ist. Er rollt, und die Knöpfe bleiben, wo sie sind.",
    "Ce paragraphe figure ici plusieurs fois pour que le texte dépasse la fenêtre. Il défile et les boutons restent à leur place.",
    "Este párrafo aparece aquí muchas veces para que el texto sea más alto que la ventana. Se desplaza y los botones quedan en su sitio.",
];

const SURPRISE: Texts = [
    "Ask unexpectedly",
    "Überraschend fragen",
    "Demander par surprise",
    "Preguntar por sorpresa",
];
const SURPRISE_ASK: Texts = [
    "Overwrite the file?",
    "Datei überschreiben?",
    "Remplacer le fichier ?",
    "¿Sobrescribir el archivo?",
];
const SURPRISE_WORDS: Texts = [
    "“Report.pdf” is there already. This question ignores the keys until they have rested for a moment.",
    "„Bericht.pdf“ gibt es schon. Diese Frage überhört die Tasten, bis sie kurz geruht haben.",
    "« Rapport.pdf » existe déjà. Cette question ignore les touches jusqu’à une courte pause.",
    "«Informe.pdf» ya existe. Esta pregunta ignora las teclas hasta una breve pausa.",
];
const OVERWRITE: Texts = ["Overwrite", "Überschreiben", "Remplacer", "Sobrescribir"];
const KEEP: Texts = [
    "Keep both",
    "Beide behalten",
    "Garder les deux",
    "Conservar ambos",
];

const ROWS: Texts = [
    "Rows of buttons",
    "Knopfreihen",
    "Rangées de boutons",
    "Filas de botones",
];
const ARROWS: Texts = [
    "The arrows go from one button to the next.",
    "Die Pfeiltasten gehen von Knopf zu Knopf.",
    "Les flèches vont d’un bouton à l’autre.",
    "Las flechas van de un botón a otro.",
];

/// A dialog that can be open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Open {
    Delete,
    Save,
    Rename,
    Terms,
    Surprise,
}

impl Open {
    pub const ALL: [Self; 5] = [
        Self::Delete,
        Self::Save,
        Self::Rename,
        Self::Terms,
        Self::Surprise,
    ];

    fn words(self) -> Texts {
        match self {
            Self::Delete => DELETE,
            Self::Save => LEAVE,
            Self::Rename => RENAME,
            Self::Terms => TERMS,
            Self::Surprise => SURPRISE,
        }
    }
}

#[derive(Default)]
pub struct State {
    pub open: Option<Open>,
    note: String,
    name: String,
    last: Option<Texts>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Open(Open),
    Answer(Texts),
    /// A button that leaves the dialog open.
    Did(Texts),
    Note(String),
    Name(String),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Open(open) => self.open = Some(open),
            Message::Answer(answer) => {
                self.open = None;
                self.last = Some(answer);
            }
            Message::Did(what) => self.last = Some(what),
            Message::Note(note) => self.note = note,
            Message::Name(name) => self.name = name,
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.dialog;
    let body = iced::Settings::default().default_text_size;
    let words = Open::ALL.map(|open| app.say(open.words()));
    let marked = assign(&[&words[..], &[app.say(NOTE)]].concat());
    let (names, note) = marked.split_at(words.len());
    let opens = Open::ALL.into_iter().zip(names);
    let opens =
        opens.map(|(open, name)| input::button(name.clone(), Some(Message::Open(open))).into());
    let note = input::field(note[0].clone(), &state.note)
        .help(app.say(BEHIND))
        .width(360)
        .on_input(Message::Note);
    let last = state.last.map_or("", |last| app.say(last));
    let dialogs = column![
        heading(app.say(DIALOGS), body),
        row(opens).spacing(space::MEDIUM).wrap(),
        note,
        text(format!("{} {last}", app.say(LAST))),
    ];
    let framed = |width: u32, buttons: Buttons<Message>| {
        container(buttons)
            .padding(space::MEDIUM)
            .max_width(width)
            .style(frame)
    };
    let rows = column![
        heading(app.say(ROWS), body),
        text(app.say(ARROWS)).style(muted),
        framed(560, all(app)),
        framed(230, all(app)),
    ];
    column![dialogs.spacing(space::MEDIUM), rows.spacing(space::MEDIUM)]
        .spacing(space::HUGE)
        .width(Fill)
        .into()
}

/// Every place that a row knows.
fn all(app: &App) -> Buttons<Message> {
    let did = |texts| Some(Message::Did(texts));
    Buttons::new()
        .apart(app.say(HELP), did(HELP))
        .apply(app.say(APPLY), None)
        .cancel(app.say(CANCEL), Message::Did(CANCEL))
        .accept(app.say(OK), did(OK))
}

/// What lies over the window now.
pub fn over(app: &App) -> Option<Element<'_, Message>> {
    let state = &app.pages.dialog;
    let answer = |texts| Some(Message::Answer(texts));
    let marks = |all: &[Texts]| -> Vec<Marked> {
        assign(&all.iter().map(|texts| app.say(*texts)).collect::<Vec<_>>())
    };
    let shown: Dialog<'_, Message> = match state.open? {
        Open::Delete => {
            let words = marks(&[DELETE, CANCEL]);
            question(app.say(DELETE_ASK), app.say(DELETE_WORDS)).buttons(
                Buttons::new()
                    .danger(words[0].clone(), answer(DELETE))
                    .cancel(words[1].clone(), Message::Answer(CANCEL)),
            )
        }
        Open::Save => {
            let words = marks(&[SAVE, DISCARD, CANCEL, HELP]);
            question(app.say(SAVE_ASK), app.say(SAVE_WORDS)).buttons(
                Buttons::new()
                    .accept(words[0].clone(), answer(SAVE))
                    .other(words[1].clone(), answer(DISCARD))
                    .cancel(words[2].clone(), Message::Answer(CANCEL))
                    .apart(words[3].clone(), Some(Message::Did(HELP))),
            )
        }
        Open::Rename => {
            let words = marks(&[NAME, RENAME, CANCEL]);
            let missing = state.name.trim().is_empty();
            let name = input::field(words[0].clone(), &state.name)
                .help(app.say(NAME_HELP))
                .on_input(Message::Name);
            dialog(app.say(RENAME), name).buttons(
                Buttons::new()
                    .accept(words[1].clone(), answer(RENAME).filter(|_| !missing))
                    .cancel(words[2].clone(), Message::Answer(CANCEL)),
            )
        }
        Open::Terms => question(
            app.say(TERMS_TITLE),
            [app.say(TERMS_WORDS); 14].join("\n\n"),
        )
        .buttons(Buttons::new().accept(app.say(OK), answer(OK))),
        Open::Surprise => {
            let words = marks(&[OVERWRITE, KEEP]);
            question(app.say(SURPRISE_ASK), app.say(SURPRISE_WORDS))
                .buttons(
                    Buttons::new()
                        .danger(words[0].clone(), answer(OVERWRITE))
                        .other(words[1].clone(), answer(KEEP)),
                )
                .unasked()
        }
    };
    let shown = shown.close(app.say(CLOSE), Message::Answer(CLOSE));
    Some(shown.into())
}

fn frame(theme: &Theme) -> container::Style {
    let edge = Colors::of(theme).get(rcubes::theme::Role::Border);
    container::Style::default().border(iced::border::rounded(RADIUS).color(edge).width(1))
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes::access;
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::checks::WINDOWS;
    use crate::pages::Page;

    fn rig(language: usize, open: Option<Open>) -> Rig<App, Message> {
        load_font(rcubes::icon::FONT);
        let mut app = App {
            language,
            page: Page::Dialog,
            ..App::default()
        };
        app.pages.dialog.open = open;
        Rig::new(app, App::view, App::update, WINDOWS[0])
    }

    #[test]
    fn every_dialog_can_be_read_and_keeps_its_buttons() {
        for (language, tongue) in LANGUAGES.iter().enumerate() {
            for open in Open::ALL {
                let mut rig = rig(language, Some(open));
                let theme = rig.app.theme();
                let found = rig.misfits_in(&theme, &WINDOWS);
                assert!(found.is_empty(), "{open:?}, {tongue}\n{}", found.join("\n"));
                // In the field for the name the caret blinks.
                if open != Open::Rename {
                    assert_eq!(rig.restless(), None);
                }
                // The smallest: 1366 x 768 dots at 200 percent.
                rig.resize((683.0, 384.0));
                let all = rig.result(access::tree()).unwrap_or_default();
                let dialog = all
                    .iter()
                    .position(|node| node.info.role == access::Role::Dialog);
                for node in &all[dialog.expect("open")..] {
                    let end = node.bounds.y + node.bounds.height;
                    assert!(node.bounds.y >= 0.0 && end <= 384.0, "{tongue}: {node:?}");
                }
            }
        }
    }

    #[test]
    fn a_dialog_opens_and_closes_with_the_keyboard() {
        let mut rig = rig(0, None);
        let focused = |rig: &mut Rig<App, Message>| {
            let all = rig.result(access::tree()).unwrap_or_default();
            let focused = all.into_iter().find(|node| node.focused);
            focused.map(|node| node.info.label).unwrap_or_default()
        };
        while focused(&mut rig) != DELETE[0] {
            rig.named(Named::Tab);
        }
        rig.named(Named::Enter);
        assert_eq!(rig.app.pages.dialog.open, Some(Open::Delete));
        assert_eq!(focused(&mut rig), CANCEL[0], "the safe answer");
        rig.named(Named::Enter);
        assert_eq!(rig.app.pages.dialog.open, None);
        assert_eq!(rig.app.pages.dialog.last, Some(CANCEL));
        assert_eq!(focused(&mut rig), DELETE[0]);
    }
}
