//! A ribbon over a folder of photos.

use iced::Color;
use iced::Element;
use iced::widget::{Row, column, text};
use rcubes::float::Entry;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::ribbon::{self, Command, Display, Group, Quick, Ribbon, Tab, Typing, Words};
use rcubes::text::muted;
use rcubes::theme::space;

use crate::app::{App, Texts};

const LABEL: Texts = ["Commands", "Befehle", "Commandes", "Órdenes"];
const ALL: Texts = [
    "All tabs",
    "Alle Tabs",
    "Tous les onglets",
    "Todas las pestañas",
];
const MORE: Texts = [
    "More commands",
    "Weitere Befehle",
    "Autres commandes",
    "Más órdenes",
];
const FOLD: Texts = [
    "Hide the commands",
    "Befehle ausblenden",
    "Masquer les commandes",
    "Ocultar las órdenes",
];
const UNFOLD: Texts = [
    "Show the commands",
    "Befehle einblenden",
    "Afficher les commandes",
    "Mostrar las órdenes",
];
const BRING: Texts = [
    "Show the ribbon",
    "Menüband einblenden",
    "Afficher le ruban",
    "Mostrar la cinta",
];
const PUT: Texts = [
    "Put the ribbon away",
    "Menüband ausblenden",
    "Masquer le ruban",
    "Ocultar la cinta",
];
const UP: Texts = ["Scroll up", "Nach oben", "Vers le haut", "Hacia arriba"];
const DOWN: Texts = ["Scroll down", "Nach unten", "Vers le bas", "Hacia abajo"];
const QUICK: Texts = [
    "Quick access",
    "Schnellzugriff",
    "Accès rapide",
    "Acceso rápido",
];
const HINT: Texts = [
    "Make the window narrower and see what gives way. Alt or F10 shows letters: the first one leads to a tab, the next ones to a command.",
    "Das Fenster schmaler machen und zusehen, was Platz macht. Alt oder F10 zeigt Buchstaben: Der erste führt zu einem Tab, die nächsten zu einem Befehl.",
    "Rétrécissez la fenêtre et observez ce qui cède la place. Alt ou F10 affiche des lettres : la première mène à un onglet, les suivantes à une commande.",
    "Estreche la ventana y vea qué cede el sitio. Alt o F10 muestra letras: la primera lleva a una pestaña y las siguientes, a una orden.",
];
const LAST: Texts = [
    "Last command:",
    "Letzter Befehl:",
    "Dernière commande\u{a0}:",
    "Última orden:",
];

const FILE: Texts = ["File", "Datei", "Fichier", "Archivo"];
const TABS: [(Page, Texts, &str); 2] = [
    (Page::Start, ["Start", "Start", "Accueil", "Inicio"], "S"),
    (Page::View, ["View", "Ansicht", "Affichage", "Vista"], "V"),
];
const OPEN: Texts = ["Open", "Öffnen", "Ouvrir", "Abrir"];
const SAVE: Texts = ["Save", "Speichern", "Enregistrer", "Guardar"];

const NEW: Texts = ["New", "Neu", "Nouveau", "Nuevo"];
const ALBUM: Texts = ["New album", "Neues Album", "Nouvel album", "Álbum nuevo"];
const IMPORT: Texts = ["Import", "Importieren", "Importer", "Importar"];
const IMPORT_FROM: Texts = [
    "Import from",
    "Importieren von",
    "Importer depuis",
    "Importar desde",
];
const CAMERA: Texts = ["Camera", "Kamera", "Appareil photo", "Cámara"];
const FOLDER: Texts = ["Folder", "Ordner", "Dossier", "Carpeta"];

const EDIT: Texts = ["Edit", "Bearbeiten", "Modifier", "Editar"];
const CUT: Texts = ["Cut", "Ausschneiden", "Couper", "Cortar"];
const COPY: Texts = ["Copy", "Kopieren", "Copier", "Copiar"];
const PASTE: Texts = ["Paste", "Einfügen", "Coller", "Pegar"];
const RENAME: Texts = ["Rename", "Umbenennen", "Renommer", "Renombrar"];
const DELETE: Texts = ["Delete", "Löschen", "Supprimer", "Eliminar"];
const UNDO: Texts = ["Undo", "Rückgängig", "Annuler", "Deshacer"];

const GIVE: Texts = ["Give away", "Weitergeben", "Partager", "Compartir"];
const SHARE: Texts = [
    "Share album",
    "Album teilen",
    "Partager l’album",
    "Compartir álbum",
];
const PRINT: Texts = ["Print", "Drucken", "Imprimer", "Imprimir"];
const EXPORT: Texts = ["Export", "Exportieren", "Exporter", "Exportar"];
const PRINTER: Texts = [
    "Settings of the printer",
    "Druckereinstellungen",
    "Réglages de l’imprimante",
    "Ajustes de la impresora",
];

const SHOW: Texts = ["Show", "Anzeigen", "Afficher", "Mostrar"];
const NAMES: Texts = ["Names", "Namen", "Noms", "Nombres"];
const DATES: Texts = ["Dates", "Daten", "Dates", "Fechas"];
const LOCKED: Texts = ["Only locked", "Nur gesperrte", "Verrouillées", "Bloqueadas"];
const ORDER: Texts = ["Order", "Reihenfolge", "Ordre", "Orden"];
const SORT: Texts = ["Sort by", "Sortieren nach", "Trier par", "Ordenar por"];
const SORTS: [Texts; 2] = [
    ["Name", "Name", "Nom", "Nombre"],
    ["Date", "Datum", "Date", "Fecha"],
];

const STEPS: Texts = ["Steps", "Schritte", "Étapes", "Pasos"];
const ALL_STEPS: Texts = [
    "All steps",
    "Alle Schritte",
    "Toutes les étapes",
    "Todos los pasos",
];
/// What somebody put together, with names of any length.
const OWN: [(Texts, Icon); 5] = [
    (
        [
            "Smaller for the web",
            "Kleiner für das Web",
            "Réduire pour le web",
            "Reducir para la web",
        ],
        Icon::Export,
    ),
    (
        [
            "Copy to the family album",
            "Ins Familienalbum kopieren",
            "Copier dans l’album de famille",
            "Copiar al álbum familiar",
        ],
        Icon::Copy,
    ),
    (
        [
            "Print twice",
            "Zweimal drucken",
            "Imprimer deux fois",
            "Imprimir dos veces",
        ],
        Icon::Print,
    ),
    (["Lock", "Sperren", "Verrouiller", "Bloquear"], Icon::Lock),
    (
        [
            "Send by mail",
            "Per E-Mail senden",
            "Envoyer par e-mail",
            "Enviar por correo",
        ],
        Icon::Share,
    ),
];

const LABEL_GROUP: Texts = ["Label", "Beschriftung", "Étiquette", "Etiqueta"];
const COLOUR: Texts = ["Colour", "Farbe", "Couleur", "Color"];
const COLOURS: [(Texts, Color); 4] = [
    (
        ["Red", "Rot", "Rouge", "Rojo"],
        // fixed-colour: somebody chooses it, it is not of the theme
        Color::from_rgb8(196, 43, 28),
    ),
    (
        ["Green", "Grün", "Vert", "Verde"],
        // fixed-colour: somebody chooses it, it is not of the theme
        Color::from_rgb8(16, 124, 16),
    ),
    (
        ["Blue", "Blau", "Bleu", "Azul"],
        // fixed-colour: somebody chooses it, it is not of the theme
        Color::from_rgb8(0, 95, 184),
    ),
    (
        ["Yellow", "Gelb", "Jaune", "Amarillo"],
        // fixed-colour: somebody chooses it, it is not of the theme
        Color::from_rgb8(234, 179, 8),
    ),
];
const SIZE: Texts = ["Size", "Größe", "Taille", "Tamaño"];
const SIZES: [&str; 5] = ["10", "12", "14", "18", "24"];

const FORM: Texts = ["Ribbon", "Menüband", "Ruban", "Cinta"];
const ONE_ROW: Texts = ["One row", "Eine Zeile", "Une ligne", "Una fila"];
const BELOW: Texts = [
    "Quick access below",
    "Schnellzugriff unten",
    "Accès rapide en bas",
    "Acceso rápido abajo",
];
const AWAY: Texts = ["Put away", "Ausblenden", "Masquer", "Ocultar"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Start,
    View,
}

pub struct State {
    ribbon: ribbon::State<Page>,
    /// Names, dates, only what is locked.
    shown: [bool; 3],
    sorted: usize,
    colour: usize,
    size: String,
    /// What stands in the field of the size while it is open.
    typed: String,
    one_row: bool,
    /// The bar for quick access is below the band.
    below: bool,
    last: Option<Texts>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            ribbon: ribbon::State::new(Page::Start),
            shown: [true, false, false],
            sorted: 0,
            colour: 0,
            size: "14".to_owned(),
            typed: "14".to_owned(),
            one_row: false,
            below: false,
            last: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Ribbon(ribbon::Event<Page>),
    Did(Texts),
    Show(usize),
    Sort(usize),
    Colour(usize),
    Type(String),
    Size(String),
    OneRow,
    Below,
    Away,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Ribbon(event) => {
                self.ribbon.update(event);
                if self.ribbon.opened().is_none() {
                    self.typed.clone_from(&self.size);
                }
            }
            Message::Did(what) => self.last = Some(what),
            Message::Show(which) => self.shown[which] = !self.shown[which],
            Message::Sort(by) => self.sorted = by,
            Message::Colour(which) => {
                self.colour = which;
                self.ribbon.close();
            }
            Message::Type(typed) => self.typed = typed,
            Message::Size(size) => {
                if size.parse::<u8>().is_ok() {
                    self.size = size;
                }
                self.typed.clone_from(&self.size);
            }
            Message::OneRow => {
                self.one_row = !self.one_row;
                self.ribbon.close();
            }
            Message::Below => self.below = !self.below,
            Message::Away => self.ribbon.show(match self.ribbon.display() {
                Display::Away => Display::All,
                _ => Display::Away,
            }),
        }
    }
}

fn command<'a>(app: &App, what: Texts, icon: Icon, letters: &str) -> Command<'a, Message> {
    let command = Command::new(what[0], app.say(what), icon, Some(Message::Did(what)));
    command.letters(letters)
}

fn entry(app: &App, what: Texts) -> rcubes::float::Item<Message> {
    Entry::new(app.say(what), Some(Message::Did(what))).into()
}

fn start(app: &App) -> Vec<Group<'_, Message>> {
    let import = command(app, IMPORT, Icon::Import, "I");
    let import = import.menu(app.say(IMPORT_FROM), || {
        vec![entry(app, CAMERA), entry(app, FOLDER)]
    });
    let undo = Command::new(UNDO[0], app.say(UNDO), Icon::Undo, None);
    vec![
        Group::new(app.say(NEW))
            .large(command(app, ALBUM, Icon::FolderAdd, "N"))
            .large(import),
        Group::new(app.say(EDIT))
            .quiet([
                command(app, CUT, Icon::Cut, "X"),
                command(app, COPY, Icon::Copy, "C"),
                command(app, PASTE, Icon::Paste, "P"),
            ])
            .stack([
                command(app, RENAME, Icon::Rename, "R"),
                command(app, DELETE, Icon::Delete, "D"),
                undo.letters("U"),
            ]),
        Group::new(app.say(GIVE))
            .large(command(app, SHARE, Icon::Share, "A"))
            .large(command(app, PRINT, Icon::Print, "K"))
            .large(command(app, EXPORT, Icon::Export, "E"))
            .launcher(command(app, PRINTER, Icon::Settings, "S")),
        Group::new(app.say(STEPS)).gallery(
            Command::new(ALL_STEPS[0], app.say(ALL_STEPS), Icon::More, None).letters("T"),
            OWN.map(|(what, icon)| command(app, what, icon, "")),
        ),
    ]
}

fn look(app: &App) -> Vec<Group<'_, Message>> {
    let state = &app.pages.ribbon;
    let boxes = [(NAMES, "N"), (DATES, "D"), (LOCKED, "L")];
    let boxes = boxes
        .into_iter()
        .enumerate()
        .map(|(which, (what, letters))| {
            let shows = Command::new(
                what[0],
                app.say(what),
                Icon::Show,
                Some(Message::Show(which)),
            );
            shows.check(state.shown[which]).letters(letters)
        });
    let sort = Command::new(SORT[0], app.say(SORT), Icon::Sort, None)
        .menu(app.say(SORT), move || {
            let sorts = SORTS.iter().enumerate();
            let entry = |(by, what): (usize, &Texts)| {
                let entry = Entry::new(app.say(*what), Some(Message::Sort(by)));
                entry.checked(by == state.sorted).into()
            };
            sorts.map(entry).collect()
        })
        .field(150.0, app.say(SORTS[state.sorted]));
    vec![
        Group::new(app.say(SHOW)).stack(boxes),
        Group::new(app.say(ORDER)).rows([[sort.letters("O")]]),
        label(app),
        form(app),
    ]
}

/// A colour from a panel, and a size that can be typed.
fn label(app: &App) -> Group<'_, Message> {
    let state = &app.pages.ribbon;
    let colour = Command::new(COLOUR[0], app.say(COLOUR), Icon::Theme, None)
        .panel(app.say(COLOUR))
        .stroke(COLOURS[state.colour].1)
        .letters("C");
    let size = Command::new(SIZE[0], app.say(SIZE), Icon::Rename, None)
        .menu(app.say(SIZE), move || {
            let entry = |size: &str| {
                let entry = Entry::new(size, Some(Message::Size(size.to_owned())));
                entry.checked(size == state.size).into()
            };
            SIZES.map(entry).into()
        })
        .plain_field(64.0, state.size.clone())
        .typing(Typing::new(state.typed.clone(), Message::Type).on_submit(Message::Size))
        .letters("Z");
    Group::new(app.say(LABEL_GROUP)).rows([[size], [colour]])
}

/// What the ribbon itself looks like.
fn form(app: &App) -> Group<'_, Message> {
    let state = &app.pages.ribbon;
    let away = state.ribbon.display() == Display::Away;
    let boxes = [
        (ONE_ROW, Message::OneRow, state.one_row, "E"),
        (BELOW, Message::Below, state.below, "Q"),
        (AWAY, Message::Away, away, "W"),
    ];
    Group::new(app.say(FORM)).stack(boxes.map(|(what, message, on, letters)| {
        let shows = Command::new(what[0], app.say(what), Icon::Show, Some(message));
        shows.check(on).letters(letters)
    }))
}

fn colours(app: &App) -> Element<'_, Message> {
    let patches = COLOURS.iter().enumerate().map(|(which, (what, _))| {
        let words = app.say(*what);
        input::button(words, Some(Message::Colour(which))).into()
    });
    Row::with_children(patches).spacing(space::SMALL).into()
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.ribbon;
    let words = Words::new(app.say(LABEL))
        .all_tabs(app.say(ALL))
        .more(app.say(MORE))
        .fold(app.say(FOLD))
        .unfold(app.say(UNFOLD))
        .show(app.say(BRING))
        .hide(app.say(PUT))
        .scroll(app.say(UP), app.say(DOWN))
        .alt("Alt");
    let tabs = TABS.map(|(page, title, letters)| Tab::new(page, app.say(title)).letters(letters));
    let groups = match state.ribbon.tab() {
        Page::Start => start(app),
        Page::View => look(app),
    };
    let file = Command::new(FILE[0], app.say(FILE), Icon::File, None)
        .menu(app.say(FILE), || vec![entry(app, OPEN), entry(app, SAVE)])
        .letters("F");
    let quick = [
        command(app, SAVE, Icon::Save, "1"),
        command(app, PRINT, Icon::Print, "2"),
    ];
    let quick = if state.below {
        Quick::below(app.say(QUICK), quick)
    } else {
        Quick::above(app.say(QUICK), quick)
    };
    let last = state.last.map_or("–", |last| app.say(last));
    column![
        Ribbon::new(words, &state.ribbon, tabs.into(), groups, Message::Ribbon)
            .first(file)
            .quick(quick)
            .one_row(state.one_row)
            .panel(COLOUR[0], || colours(app)),
        text!("{} {last}", app.say(LAST)),
        text(app.say(HINT)).style(muted),
    ]
    .spacing(space::MEDIUM)
    .into()
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message};

    fn rig(language: usize) -> Rig<App, Message> {
        load_font(rcubes::icon::FONT);
        let app = App {
            language,
            page: crate::pages::Page::Ribbon,
            ..App::default()
        };
        Rig::new(app, App::view, App::update, (1000.0, 700.0))
    }

    #[test]
    fn letters_lead_to_a_command_in_each_language() {
        for language in 0..LANGUAGES.len() {
            let mut rig = rig(language);
            rig.named(Named::F10);
            rig.write("si");
            // The first entry of the menu that opened.
            rig.named(Named::Enter);
            assert_eq!(rig.app.pages.ribbon.last, Some(CAMERA), "{language}");
            rig.named(Named::F10);
            rig.write("sk");
            assert_eq!(rig.app.pages.ribbon.last, Some(PRINT), "{language}");
        }
    }

    #[test]
    fn the_ribbon_changes_its_form() {
        let mut rig = rig(0);
        let mut keys = |letters: &str| {
            rig.named(Named::F10);
            rig.write(letters);
            rig.frame();
            let state = &rig.app.pages.ribbon;
            (state.one_row, state.below, state.ribbon.is_away())
        };
        assert_eq!(keys("ve"), (true, false, false));
        assert_eq!(keys("vq"), (true, true, false));
        assert_eq!(keys("vw"), (true, true, true));
        // The letters bring it back, and the same command keeps it there.
        assert_eq!(keys("vw"), (true, true, false));
        assert_eq!(keys("ve"), (false, true, false));
    }

    #[test]
    fn a_size_is_typed_and_a_colour_comes_from_the_panel() {
        let mut rig = rig(0);
        rig.named(Named::F10);
        rig.write("vz");
        rig.write("16");
        rig.named(Named::Enter);
        assert_eq!(rig.app.pages.ribbon.size, "16");
        rig.named(Named::F10);
        rig.write("vc");
        let blue = rig.find("Blue");
        rig.click(blue);
        assert_eq!(rig.app.pages.ribbon.colour, 2);
        assert!(!rig.app.pages.ribbon.ribbon.is_open());
    }
}
