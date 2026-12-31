//! What a program has to say: messages, toasts, progress, a pane with nothing in it, counts and parts
//! that fold.

use std::time::{Duration, Instant};

use iced::widget::{button, column, container, row, stack, text};
use iced::{Center, Element, Fill, Theme};
use rcubes::focus::{Marked, Stop};
use rcubes::notice::{
    Amount, Bar, Event, Kind, Notice, Pane, Progress, Toast, Toasts, badge, collapsible, empty,
};
use rcubes::text::heading;
use rcubes::theme::{Colors, Density, RADIUS, Role, space};

use crate::app::{App, Texts};

const MESSAGES: Texts = ["Messages", "Meldungen", "Messages", "Mensajes"];
/// The kind, its name, what is said and what can be done about it.
const NOTICES: [(Kind, Texts, Texts, Option<Texts>); 4] = [
    (
        Kind::Info,
        ["Information", "Hinweis", "Information", "Información"],
        [
            "A new version is there.",
            "Eine neue Version ist da.",
            "Une nouvelle version est disponible.",
            "Hay una versión nueva.",
        ],
        None,
    ),
    (
        Kind::Warning,
        ["Warning", "Warnung", "Avertissement", "Aviso"],
        [
            "The disk is almost full.",
            "Der Datenträger ist fast voll.",
            "Le disque est presque plein.",
            "El disco está casi lleno.",
        ],
        Some(["Clean up", "Aufräumen", "Nettoyer", "Limpiar"]),
    ),
    (
        Kind::Danger,
        ["Error", "Fehler", "Erreur", "Error"],
        [
            "Two files could not be saved because the network drive does not answer.",
            "Zwei Dateien wurden nicht gespeichert, weil das Netzlaufwerk nicht antwortet.",
            "Deux fichiers n’ont pas été enregistrés, car le lecteur réseau ne répond pas.",
            "No se guardaron dos archivos porque la unidad de red no responde.",
        ],
        Some(["Try again", "Noch einmal", "Réessayer", "Intentar de nuevo"]),
    ),
    (
        Kind::Success,
        ["Done", "Erledigt", "Terminé", "Hecho"],
        [
            "The backup is complete.",
            "Die Sicherung ist fertig.",
            "La sauvegarde est terminée.",
            "La copia de seguridad está lista.",
        ],
        None,
    ),
];
const PUT_AWAY: Texts = [
    "Put the messages away",
    "Meldungen weglegen",
    "Ranger les messages",
    "Apartar los mensajes",
];
const BACK: Texts = [
    "Show the messages again",
    "Meldungen wieder zeigen",
    "Réafficher les messages",
    "Mostrar de nuevo los mensajes",
];

const TOASTS: Texts = [
    "Short word with a way back",
    "Kurzer Hinweis mit Rückweg",
    "Bref message avec retour",
    "Aviso breve con vuelta atrás",
];
const DELETE: Texts = [
    "Delete a file",
    "Eine Datei löschen",
    "Supprimer un fichier",
    "Eliminar un archivo",
];
const UNDO: Texts = ["&Undo", "&Rückgängig", "&Annuler", "&Deshacer"];
const CLOSE: Texts = ["Close", "Schließen", "Fermer", "Cerrar"];
const LEFT: Texts = [
    "Files deleted:",
    "Gelöschte Dateien:",
    "Fichiers supprimés :",
    "Archivos eliminados:",
];

const PROGRESS: Texts = ["Progress", "Fortschritt", "Progression", "Progreso"];
const SAVING: Texts = [
    "Saving video",
    "Video wird gespeichert",
    "Enregistrement de la vidéo",
    "Guardando vídeo",
];
const TIME: Texts = [
    "37%, about 2 minutes left",
    "37 %, noch etwa 2 Minuten",
    "37 %, encore 2 minutes environ",
    "37 %, faltan unos 2 minutos",
];
const CANCEL: Texts = ["Cancel", "Abbrechen", "Annuler", "Cancelar"];
const SEARCHING: Texts = [
    "Searching the network",
    "Netzwerk wird durchsucht",
    "Recherche sur le réseau",
    "Buscando en la red",
];
const SEARCH: Texts = [
    "Search the network",
    "Netzwerk durchsuchen",
    "Rechercher sur le réseau",
    "Buscar en la red",
];
const COPIED: Texts = [
    "Copying photos",
    "Fotos werden kopiert",
    "Copie des photos",
    "Copiando fotos",
];
const ALL_COPIED: Texts = [
    "Done, 240 photos",
    "Fertig, 240 Fotos",
    "Terminé, 240 photos",
    "Hecho, 240 fotos",
];

const EMPTY: Texts = ["Empty view", "Leere Ansicht", "Vue vide", "Vista vacía"];
const NOTHING: Texts = [
    "No songs here yet.",
    "Hier sind noch keine Lieder.",
    "Pas encore de chansons ici.",
    "Aún no hay canciones aquí.",
];
const ADD: Texts = [
    "Add songs",
    "Lieder hinzufügen",
    "Ajouter des chansons",
    "Añadir canciones",
];

const PANES: Texts = [
    "Loading and error",
    "Laden und Fehler",
    "Chargement et erreur",
    "Carga y error",
];
const LOADING: Texts = [
    "Loading the songs",
    "Lieder werden geladen",
    "Chargement des chansons",
    "Cargando las canciones",
];
const FAILED: Texts = [
    "The songs could not be loaded.",
    "Die Lieder konnten nicht geladen werden.",
    "Impossible de charger les chansons.",
    "No se pudieron cargar las canciones.",
];
const REASON: Texts = [
    "The network drive does not answer.",
    "Das Netzlaufwerk antwortet nicht.",
    "Le lecteur réseau ne répond pas.",
    "La unidad de red no responde.",
];
const AGAIN: Texts = [
    "&Try again",
    "&Noch einmal",
    "&Réessayer",
    "&Intentar de nuevo",
];

const COUNTS: Texts = ["Counts", "Zähler", "Compteurs", "Contadores"];
const UNREAD: Texts = ["Unread", "Ungelesen", "Non lus", "Sin leer"];

const FOLDING: Texts = ["Folding", "Aufklappen", "Déplier", "Desplegar"];
const DETAILS: Texts = ["Details", "Einzelheiten", "Détails", "Detalles"];
const INSIDE: Texts = [
    "What not everybody needs stands here.",
    "Hier steht, was nicht jeder braucht.",
    "Ici se trouve ce dont tout le monde n’a pas besoin.",
    "Aquí está lo que no todos necesitan.",
];

fn more(language: usize, count: usize) -> String {
    match language {
        1 => format!("und {count} weitere"),
        2 => format!("et {count} de plus"),
        3 => format!("y {count} más"),
        _ => format!("and {count} more"),
    }
}

fn deleted(language: usize, file: usize) -> String {
    match language {
        1 => format!("„Bericht {file}.pdf“ wurde gelöscht."),
        2 => format!("« Rapport {file}.pdf » a été supprimé."),
        3 => format!("Se eliminó «Informe {file}.pdf»."),
        _ => format!("“Report {file}.pdf” was deleted."),
    }
}

/// What the button of a toast does.
#[derive(Debug, Clone, Copy)]
struct Restore;

#[derive(Default)]
pub struct State {
    /// The messages stand below each other.
    all: bool,
    away: bool,
    toasts: Toasts<Restore>,
    /// How many files are gone, and how many were ever deleted.
    gone: usize,
    named: usize,
    searching: bool,
    open: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    All,
    Away(bool),
    /// In this language, because a toast keeps its words.
    Delete(usize),
    Toast(Event),
    Search(bool),
    Fold,
    /// A button that only shows itself.
    Nothing,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::All => self.all = !self.all,
            Message::Away(away) => self.away = away,
            Message::Delete(language) => {
                self.gone += 1;
                self.named += 1;
                let undo = Marked::parse(UNDO[language]);
                let toast = Toast::new(deleted(language, self.named)).action(undo, Restore);
                self.toasts.push(toast, Instant::now());
            }
            Message::Toast(event) => {
                if let Some(Restore) = self.toasts.update(event, Instant::now()) {
                    self.gone -= 1;
                }
            }
            Message::Search(on) => self.searching = on,
            Message::Fold => self.open = !self.open,
            Message::Nothing => {}
        }
    }
}

fn press<'a>(words: &'a str, message: Message) -> Element<'a, Message> {
    let shown = button(words).on_press(message.clone());
    Stop::button(shown, words, Some(message)).into()
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let part = |name, content| column![heading(app.say(name), body), content].spacing(space::SMALL);
    column![
        part(MESSAGES, messages(app)),
        part(TOASTS, toasts(app)),
        part(PROGRESS, progress(app)),
        part(EMPTY, nothing(app)),
        part(PANES, panes(app)),
        part(COUNTS, counts(app)),
        part(FOLDING, folding(app)),
    ]
    .spacing(space::HUGE)
    .width(Fill)
    .into()
}

fn messages(app: &App) -> Element<'_, Message> {
    let state = &app.pages.notice;
    let notices = NOTICES
        .iter()
        .filter(|_| !state.away)
        .map(|(kind, name, words, action)| {
            let notice = Notice::new(*kind, app.say(*name), app.say(*words));
            match action {
                Some(action) => notice.action(Marked::parse(app.say(*action)), Message::Nothing),
                None => notice,
            }
        });
    let bar = Bar::new(notices)
        .more(|count| more(app.language, count), state.all, Message::All)
        .close(app.say(PUT_AWAY), Message::Away(true));
    let back = state
        .away
        .then(|| press(app.say(BACK), Message::Away(false)));
    column![bar, back].into()
}

/// A frame in place of the window, because the toast lies at its foot.
fn toasts(app: &App) -> Element<'_, Message> {
    let state = &app.pages.notice;
    let delete = press(app.say(DELETE), Message::Delete(app.language));
    let page = column![delete, text(format!("{} {}", app.say(LEFT), state.gone))];
    let page = container(page.spacing(space::SMALL))
        .padding(space::LARGE)
        .width(Fill)
        .height(200);
    let toast = state
        .toasts
        .view(app.say(CLOSE), Density::Normal, Message::Toast);
    container(stack![page, toast]).style(frame).into()
}

fn progress(app: &App) -> Element<'_, Message> {
    let marked = |words| Marked::parse(app.say(words));
    let known = Progress::new(app.say(SAVING), Amount::Part(0.37))
        .words(app.say(TIME))
        .button(marked(CANCEL), Message::Nothing);
    let search: Element<'_, _> = if app.pages.notice.searching {
        Progress::new(app.say(SEARCHING), Amount::Unknown)
            .button(marked(CANCEL), Message::Search(false))
            .into()
    } else {
        press(app.say(SEARCH), Message::Search(true))
    };
    let done = Progress::new(app.say(COPIED), Amount::Done)
        .words(app.say(ALL_COPIED))
        .button(marked(CLOSE), Message::Nothing);
    column![known, search, done].spacing(space::LARGE).into()
}

fn nothing(app: &App) -> Element<'_, Message> {
    let add = (Marked::parse(app.say(ADD)), Message::Nothing);
    let pane = empty(app.say(NOTHING), Some(add), Density::Normal);
    container(pane).height(140).style(frame).into()
}

fn panes(app: &App) -> Element<'_, Message> {
    // At once, because nobody waits for anything here.
    let loading = Pane::loading(app.say(LOADING)).after(Duration::ZERO);
    let failed = Pane::failed(app.say(FAILED))
        .reason(app.say(REASON))
        .button(Marked::parse(app.say(AGAIN)), Message::Nothing);
    let framed = |pane: Element<'static, Message>| container(pane).height(210).style(frame);
    // Below each other, because a narrow window has no room for words in half of it.
    column![framed(loading.into()), framed(failed.into())]
        .spacing(space::LARGE)
        .into()
}

fn counts(app: &App) -> Element<'_, Message> {
    let counts = [3, 99, 1240].map(|count| {
        let badge = badge(count, 99, app.say(UNREAD));
        row![text(app.say(UNREAD)), badge]
            .spacing(space::SMALL)
            .align_y(Center)
            .into()
    });
    row(counts).spacing(space::HUGE).wrap().into()
}

fn folding(app: &App) -> Element<'_, Message> {
    let inside = app.pages.notice.open.then(|| app.say(INSIDE).into());
    collapsible(app.say(DETAILS), inside, Density::Normal, Message::Fold)
}

fn frame(theme: &Theme) -> container::Style {
    let edge = Colors::of(theme).get(Role::Border);
    container::Style::default().border(iced::border::rounded(RADIUS).color(edge).width(1))
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes::access::{self, Node};
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::checks::WINDOWS;
    use crate::pages::Page;

    /// Everything open, running and said that the page does not show by itself.
    fn busy(look: usize, language: usize) -> App {
        load_font(rcubes::icon::FONT);
        let mut app = App {
            look,
            language,
            page: Page::Notice,
            ..App::default()
        };
        let state = &mut app.pages.notice;
        (state.all, state.open) = (true, true);
        state.update(super::Message::Search(true));
        state.update(super::Message::Delete(language));
        app
    }

    #[test]
    fn what_opens_can_be_read_too() {
        for (language, tongue) in LANGUAGES.iter().enumerate() {
            let app = busy(0, language);
            let theme = app.theme();
            let mut rig = Rig::new(app, App::view, App::update, (1280.0, 800.0));
            let found = rig.misfits_in(&theme, &WINDOWS);
            assert!(found.is_empty(), "{tongue}\n{}", found.join("\n"));
        }
    }

    #[test]
    fn the_keyboard_reaches_everything_and_undoes() {
        let mut rig = Rig::new(busy(0, 0), App::view, App::update, (1280.0, 800.0));
        let all: Vec<Node> = rig.result(access::tree()).unwrap_or_default();
        let controls = all.iter().filter(|node| {
            !matches!(
                node.info.role,
                access::Role::Status | access::Role::Progress
            )
        });
        for wanted in controls {
            rig.named(Named::Tab);
            let now = rig.result(access::tree()).unwrap_or_default();
            let focused = now.iter().find(|node| node.focused);
            assert_eq!(focused.map(|node| &node.info), Some(&wanted.info));
            if wanted.info.label == "Undo" {
                break;
            }
        }
        assert_eq!(rig.app.pages.notice.gone, 1);
        rig.named(Named::Enter);
        assert_eq!(rig.app.pages.notice.gone, 0);
        assert_eq!(rig.app.pages.notice.toasts.shown(), None);
    }

    #[test]
    fn only_the_search_moves() {
        let mut app = busy(0, 0);
        let state = &mut app.pages.notice;
        state.toasts.clear();
        let mut rig: Rig<App, Message> = Rig::new(app, App::view, App::update, (1280.0, 1600.0));
        assert!(rig.restless().is_some());
        rig.app.pages.notice.searching = false;
        assert_eq!(rig.restless(), None);
    }
}
