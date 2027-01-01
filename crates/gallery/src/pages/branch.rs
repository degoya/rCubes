//! Fields that choose from a tree. What is in one folder comes only when it is asked for.

use iced::Element;
use iced::widget::column;
use rcubes::branch::{Branch, BranchField, Branches, Event, Outcome};
use rcubes::input;
use rcubes::text::{heading, note};
use rcubes::theme::space;

use crate::app::{App, Texts};

const ONE: Texts = ["One folder", "Ein Ordner", "Un dossier", "Una carpeta"];
const SEVERAL: Texts = [
    "Several subjects",
    "Mehrere Themen",
    "Plusieurs sujets",
    "Varios temas",
];
const OFF: Texts = ["Disabled", "Gesperrt", "Désactivé", "Desactivado"];
const SEARCH: Texts = ["Search", "Suchen", "Rechercher", "Buscar"];
const CLEAR: Texts = [
    "Clear the search",
    "Suche leeren",
    "Effacer la recherche",
    "Borrar la búsqueda",
];
const NOTHING: Texts = [
    "Nothing found",
    "Nichts gefunden",
    "Aucun résultat",
    "Nada encontrado",
];
const NONE: Texts = [
    "Nothing chosen",
    "Nichts gewählt",
    "Rien de choisi",
    "Nada elegido",
];
const LOADING: Texts = ["loading", "lädt", "chargement", "cargando"];
const SILENT: Texts = [
    "The archive does not answer",
    "Das Archiv antwortet nicht",
    "Les archives ne répondent pas",
    "El archivo no responde",
];
const HELP: Texts = [
    "What is in the archive is asked for when it is opened.",
    "Was im Archiv liegt, wird erst beim Öffnen geholt.",
    "Le contenu des archives n’est demandé qu’à l’ouverture.",
    "El contenido del archivo se pide al abrirlo.",
];

/// The key, the name, and in how many others it is.
type Known = (u32, Texts, usize);

const ARCHIVE: u32 = 7;
const FOLDERS: [Known; 7] = [
    (1, ["House", "Haus", "Maison", "Casa"], 0),
    (2, ["Kitchen", "Küche", "Cuisine", "Cocina"], 1),
    (3, ["Pantry", "Vorrat", "Provisions", "Despensa"], 2),
    (4, ["Cellar", "Keller", "Cave", "Sótano"], 1),
    (5, ["Garden", "Garten", "Jardin", "Jardín"], 0),
    (6, ["Shed", "Schuppen", "Remise", "Cobertizo"], 1),
    (ARCHIVE, ["Archive", "Archiv", "Archives", "Archivo"], 0),
];
const OLD: [Known; 2] = [
    (
        8,
        ["Last year", "Letztes Jahr", "L’an dernier", "Año pasado"],
        0,
    ),
    (9, ["Older", "Älter", "Plus ancien", "Más antiguo"], 0),
];
const SUBJECTS: [Known; 7] = [
    (1, ["Nature", "Natur", "Nature", "Naturaleza"], 0),
    (2, ["Birds", "Vögel", "Oiseaux", "Aves"], 1),
    (3, ["Trees", "Bäume", "Arbres", "Árboles"], 1),
    (4, ["Technology", "Technik", "Technique", "Técnica"], 0),
    (5, ["Bridges", "Brücken", "Ponts", "Puentes"], 1),
    (6, ["Clocks", "Uhren", "Horloges", "Relojes"], 1),
    (7, ["Other", "Anderes", "Autres", "Otros"], 0),
];

/// Each in every language, because the names stand in the tree.
pub struct State {
    folder: [Branches<u32>; 4],
    subjects: [Branches<u32>; 4],
    silent: bool,
}

fn branch(language: usize, (key, name, depth): Known) -> Branch<u32> {
    Branch::new(key, name[language], depth).keywords(name[0])
}

impl Default for State {
    fn default() -> Self {
        let folder = |language| {
            let all = FOLDERS.map(|known| match branch(language, known) {
                archive if known.0 == ARCHIVE => archive.later(),
                other => other,
            });
            Branches::new(all).chosen([3])
        };
        let subjects = |language| {
            let all = SUBJECTS.map(|known| match branch(language, known) {
                group if matches!(known.0, 1 | 4) => group.only_opens(),
                other => other,
            });
            Branches::new(all).several().chosen([2, 6])
        };
        Self {
            folder: std::array::from_fn(folder),
            subjects: std::array::from_fn(subjects),
            silent: false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    /// In which language.
    Folder(usize, Event<u32>),
    Subjects(usize, Event<u32>),
    Silent(bool),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Folder(language, event) => {
                let folder = &mut self.folder[language];
                let wants = matches!(folder.update(event), Some(Outcome::Wants(_)));
                if wants && !self.silent {
                    folder.fill(&ARCHIVE, OLD.map(|known| branch(language, known)));
                }
            }
            Message::Subjects(language, event) => {
                self.subjects[language].update(event);
            }
            Message::Silent(on) => {
                self.silent = on;
                if !on {
                    // Who opens it asks once more.
                    for folder in &mut self.folder {
                        folder.fail(&ARCHIVE);
                    }
                }
            }
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let (state, language) = (&app.pages.branch, app.language);
    let body = iced::Settings::default().default_text_size;
    let part = |name, content| column![heading(app.say(name), body), content].spacing(space::SMALL);
    let field = |name, branches, tell: fn(usize, Event<u32>) -> Message| {
        let clear = app.say(CLEAR);
        BranchField::new(app.say(name), clear, branches, move |event| {
            tell(language, event)
        })
        .placeholder(app.say(NONE))
        .search(app.say(SEARCH))
        .empty(app.say(NOTHING))
        .loading(app.say(LOADING))
    };
    let folder = &state.folder[language];
    let silent = Message::Silent(!state.silent);
    let silent = input::checkbox(app.say(SILENT), state.silent, Some(silent));
    let one = column![
        field(ONE, folder, Message::Folder),
        silent,
        note(app.say(HELP), body)
    ];
    let subjects = field(SEVERAL, &state.subjects[language], Message::Subjects);
    let off = field(OFF, folder, Message::Folder).enabled(false);
    column![
        part(ONE, Element::from(one.spacing(space::MEDIUM))),
        part(SEVERAL, subjects.into()),
        part(OFF, off.into()),
    ]
    .spacing(space::LARGE)
    .max_width(320)
    .into()
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::pages::Page;

    fn rig(language: usize, size: (f32, f32)) -> Rig<App, Message> {
        load_font(rcubes::icon::FONT);
        let app = App {
            language,
            page: Page::Branch,
            ..App::default()
        };
        Rig::new(app, App::view, App::update, size)
    }

    fn open(rig: &mut Rig<App, Message>) {
        let language = rig.app.language;
        let field = rig.app.pages.branch.folder[language].way(&3).join(" / ");
        let field = rig.find(&field);
        rig.click(field);
        assert!(rig.app.pages.branch.folder[language].is_open());
    }

    #[test]
    fn the_archive_comes_when_it_is_opened() {
        let mut rig = rig(1, (1000.0, 700.0));
        open(&mut rig);
        for key in [
            Named::End,
            Named::ArrowRight,
            Named::ArrowRight,
            Named::Enter,
        ] {
            rig.named(key);
        }
        let folder = &rig.app.pages.branch.folder[1];
        assert_eq!(folder.picked().collect::<Vec<_>>(), [&8]);
        rig.find("Archiv / Letztes Jahr");
    }

    #[test]
    fn what_is_open_can_be_read_in_every_language() {
        let mut found = Vec::new();
        for (language, tongue) in LANGUAGES.iter().enumerate() {
            for (width, height) in crate::checks::WINDOWS {
                for scale in rcubes_test::SCALES {
                    let mut rig = rig(language, (width / scale, height / scale));
                    let theme = rig.app.theme();
                    open(&mut rig);
                    let faults = rig.misfits(&theme).into_iter();
                    let which = |fault| format!("{tongue}, {width} at {scale}: {fault}");
                    found.extend(faults.map(which));
                }
            }
        }
        assert!(found.is_empty(), "\n{}\n", found.join("\n"));
    }
}
