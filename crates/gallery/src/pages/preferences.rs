//! Settings as lines in cards, with areas in the header and a line that waits.

use iced::gradient::Linear;
use iced::widget::{column, container};
use iced::{Color, Element, Fill, Radians};
use rcubes::float::{Combo, Select};
use rcubes::icon::Icon;
use rcubes::input::{self, switch};
use rcubes::layout::{Entry, Group, Settings, card, columns, lines};
use rcubes::look;
use rcubes::notice::{Kind, note};
use rcubes::tabs::{Tab, Tabs};
use rcubes::theme::{Colors, Role, space};

use crate::app::{App, Texts};

const AREAS: Texts = ["Areas", "Bereiche", "Sections", "Secciones"];
const AREA: [Texts; 2] = [
    ["Look", "Aussehen", "Apparence", "Apariencia"],
    ["Keys", "Tasten", "Touches", "Teclas"],
];
const MORE: Texts = [
    "All areas",
    "Alle Bereiche",
    "Toutes les sections",
    "Todas las secciones",
];
const BACKDROP: Texts = ["Background", "Hintergrund", "Arrière-plan", "Fondo"];
const SCENE: Texts = ["Picture", "Bild", "Image", "Imagen"];
const SCENE_ABOUT: Texts = [
    "It lies behind the lists.",
    "Es liegt hinter den Listen.",
    "Elle se trouve derrière les listes.",
    "Está detrás de las listas.",
];
const NOTHING: Texts = [
    "Nothing found",
    "Nichts gefunden",
    "Rien trouvé",
    "No se encontró nada",
];
const GROUPS: [Texts; 4] = [
    ["Favourites", "Favoriten", "Favoris", "Favoritos"],
    ["Sky", "Himmel", "Ciel", "Cielo"],
    ["Water", "Wasser", "Eau", "Agua"],
    ["Woods", "Wald", "Forêt", "Bosque"],
];
const NAMES: [Texts; 7] = [
    ["No picture", "Kein Bild", "Aucune image", "Ninguna imagen"],
    ["Morning", "Morgen", "Matin", "Mañana"],
    ["Evening", "Abend", "Soir", "Atardecer"],
    ["Lake", "See", "Lac", "Lago"],
    ["Surf", "Brandung", "Ressac", "Oleaje"],
    ["Clearing", "Lichtung", "Clairière", "Claro"],
    ["Moss", "Moos", "Mousse", "Musgo"],
];
const MOVES: Texts = ["Moves", "Bewegt sich", "Animé", "En movimiento"];
const MOVES_ABOUT: Texts = [
    "Slowly, and only while the window is in front.",
    "Langsam, und nur solange das Fenster vorn ist.",
    "Lentement, et seulement quand la fenêtre est devant.",
    "Despacio, y solo mientras la ventana está delante.",
];
const LISTS: Texts = ["Lists", "Listen", "Listes", "Listas"];
const ROWS: Texts = [
    "Height of a row",
    "Zeilenhöhe",
    "Hauteur de ligne",
    "Altura de fila",
];
const HEIGHTS: [Texts; 2] = [
    ["Low", "Niedrig", "Basse", "Baja"],
    ["High", "Hoch", "Haute", "Alta"],
];
const STRIPES: Texts = ["Stripes", "Streifen", "Bandes", "Franjas"];
const GRID: Texts = ["Grid", "Raster", "Grille", "Rejilla"];
const SNAPS: Texts = [
    "Snap to the lines",
    "An den Linien einrasten",
    "Aligner sur les lignes",
    "Ajustar a las líneas",
];
const DEVICE: Texts = [
    "Buttons of the device",
    "Knöpfe des Geräts",
    "Boutons de l’appareil",
    "Botones del dispositivo",
];
const HINT: Texts = ["Hint", "Hinweis", "Remarque", "Nota"];
const HINT_WORDS: Texts = [
    "What a button did before is forgotten as soon as you press it here.",
    "Was ein Knopf vorher tat, ist vergessen, sobald du ihn hier drückst.",
    "Ce que faisait un bouton est oublié dès que vous appuyez dessus ici.",
    "Lo que hacía un botón se olvida en cuanto lo pulsa aquí.",
];
const DEEDS: [Texts; 3] = [
    ["Play", "Abspielen", "Lecture", "Reproducir"],
    ["Stop", "Anhalten", "Arrêt", "Detener"],
    ["Next", "Weiter", "Suivant", "Siguiente"],
];
const ASSIGN: Texts = ["Assign", "Zuweisen", "Attribuer", "Asignar"];
const WAITS: Texts = ["Waiting …", "Wartet …", "En attente …", "Esperando …"];
const CANCEL: Texts = ["Cancel", "Abbrechen", "Annuler", "Cancelar"];

/// The colours above and below of each picture but the first.
const SKIES: [[[u8; 3]; 2]; 6] = [
    [[0x7f, 0xb4, 0xe6], [0xfc, 0xe0, 0xa8]],
    [[0x3b, 0x2f, 0x63], [0xf0, 0x82, 0x5a]],
    [[0x9c, 0xc9, 0xdd], [0x2c, 0x62, 0x86]],
    [[0xd8, 0xec, 0xee], [0x1f, 0x86, 0x92]],
    [[0xe4, 0xee, 0xa6], [0x56, 0x8a, 0x3c]],
    [[0x5d, 0x84, 0x42], [0x24, 0x3c, 0x22]],
];

/// So wide is a card at least.
const COLUMN: f32 = 340.0;

pub struct State {
    area: usize,
    scene: usize,
    moves: bool,
    row: usize,
    stripes: bool,
    grid: bool,
    open: bool,
    snaps: bool,
    waits: Option<usize>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            area: 0,
            scene: 2,
            moves: false,
            row: 0,
            stripes: true,
            grid: true,
            open: true,
            snaps: false,
            waits: Some(1),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Area(usize),
    Scene(usize),
    Moves(bool),
    Row(usize),
    Stripes(bool),
    Grid(bool),
    Open(bool),
    Snaps(bool),
    Waits(Option<usize>),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Area(area) => self.area = area,
            Message::Scene(scene) => self.scene = scene,
            Message::Moves(on) => self.moves = on,
            Message::Row(row) => self.row = row,
            Message::Stripes(on) => self.stripes = on,
            Message::Grid(on) => self.grid = on,
            Message::Open(open) => self.open = open,
            Message::Snaps(on) => self.snaps = on,
            Message::Waits(at) => self.waits = at,
        }
    }
}

/// A picture with its name and the group in which it stands. It is the same one in two groups.
#[derive(Debug, Clone)]
struct Scene {
    at: usize,
    name: &'static str,
    group: &'static str,
}

impl PartialEq for Scene {
    fn eq(&self, other: &Self) -> bool {
        self.at == other.at
    }
}

impl std::fmt::Display for Scene {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.name)
    }
}

/// A value with its name in the language of the page.
#[derive(Debug, Clone, PartialEq)]
struct Choice(usize, &'static str);

impl std::fmt::Display for Choice {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.1)
    }
}

/// Colours that stand for a picture.
fn painted<'a>(at: usize) -> Option<Element<'a, std::convert::Infallible>> {
    let [above, below] = SKIES.get(at.checked_sub(1)?)?.map(|[red, green, blue]| {
        // fixed-colour: it is a picture
        Color::from_rgb8(red, green, blue)
    });
    let fade = Linear::new(Radians(std::f32::consts::PI));
    let fade = fade.add_stop(0.0, above).add_stop(1.0, below);
    let place = container("").width(Fill).height(Fill);
    Some(place.style(move |_| container::background(fade)).into())
}

fn scenes(app: &App) -> Vec<Scene> {
    let of = |at: usize, group: &'static str| Scene {
        at,
        name: app.say(NAMES[at]),
        group,
    };
    let [favourites, groups @ ..] = GROUPS.map(|words| app.say(words));
    let first = [of(0, ""), of(2, favourites), of(5, favourites)];
    let all = (1..NAMES.len()).map(|at| of(at, groups[(at - 1) / 2]));
    first.into_iter().chain(all).collect()
}

fn look(app: &App) -> Element<'_, Message> {
    let state = &app.pages.preferences;
    let all = scenes(app);
    let chosen = all.iter().find(|scene| scene.at == state.scene).cloned();
    let scene = Combo::new(app.say(SCENE), all, chosen, |scene| {
        Message::Scene(scene.at)
    })
    .empty(app.say(NOTHING))
    .groups(|scene| scene.group.to_owned())
    .details(|scene| match scene.at {
        0 => String::new(),
        at => format!("{at}"),
    })
    .pictures((48.0, 27.0), |scene| painted(scene.at));
    let heights = [0, 1].map(|at| Choice(at, app.say(HEIGHTS[at])));
    let height = heights[state.row].clone();
    let rows = Select::new(app.say(ROWS), heights, Some(height), |Choice(at, _)| {
        Message::Row(at)
    });
    let tick = |words, on: bool, message: fn(bool) -> Message| {
        Entry::tick(switch(app.say(words), on, Some(message(!on))))
    };
    Settings::new([
        Group::new(
            app.say(BACKDROP),
            [
                Entry::combo(scene).about(app.say(SCENE_ABOUT)),
                tick(MOVES, state.moves, Message::Moves).about(app.say(MOVES_ABOUT)),
            ],
        )
        .icon(Icon::Picture),
        Group::new(
            app.say(LISTS),
            [
                Entry::select(rows),
                tick(STRIPES, state.stripes, Message::Stripes),
            ],
        )
        .icon(Icon::Table),
    ])
    .cards(COLUMN)
    .into()
}

fn keys(app: &App) -> Element<'_, Message> {
    let state = &app.pages.preferences;
    let deeds = DEEDS.iter().enumerate().map(|(at, words)| {
        let assign = input::button(app.say(ASSIGN), Some(Message::Waits(Some(at))));
        Entry::button(app.say(*words), assign).waits(
            state.waits == Some(at),
            app.say(WAITS),
            app.say(CANCEL),
            Message::Waits(None),
        )
    });
    let hint = note(Kind::Info, app.say(HINT), app.say(HINT_WORDS));
    let device = card(column![lines(deeds), hint].spacing(space::MEDIUM))
        .title(app.say(DEVICE))
        .icon(Icon::Keyboard);
    let snaps = switch(
        app.say(SNAPS),
        state.snaps,
        Some(Message::Snaps(!state.snaps)),
    );
    let accent = |theme: &iced::Theme| Colors::of(theme).get(Role::Accent).into();
    let grid = card(Entry::tick(snaps))
        .title(app.say(GRID))
        .icon(Icon::Table)
        .head(switch(app.say(GRID), state.grid, Some(Message::Grid(!state.grid))).bare())
        .folds(state.open, Message::Open(!state.open))
        .look(look::Card::default().edge(3.0, accent));
    columns([device, grid], COLUMN).into()
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.preferences;
    let icons = [Icon::Theme, Icon::Keyboard];
    let areas = AREA.iter().zip(icons).enumerate();
    let areas = areas.map(|(at, (words, icon))| Tab::new(at, app.say(*words)).icon(icon));
    let areas = Tabs::new(app.say(AREAS), areas.collect(), state.area, Message::Area)
        .more(app.say(MORE))
        .look(look::Tabs::areas());
    let content = if state.area == 0 {
        look(app)
    } else {
        keys(app)
    };
    column![areas, content].spacing(space::LARGE).into()
}

#[cfg(test)]
mod tests {
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::checks::WINDOWS;
    use crate::pages::Page;

    #[test]
    fn both_areas_can_be_read_in_every_language() {
        load_font(rcubes::icon::FONT);
        for (language, tongue) in LANGUAGES.iter().enumerate() {
            for (area, open) in [(0, true), (1, true), (1, false)] {
                let mut app = App {
                    language,
                    page: Page::Preferences,
                    ..App::default()
                };
                app.pages.preferences.area = area;
                app.pages.preferences.open = open;
                let mut rig: Rig<App, Message> = Rig::new(app, App::view, App::update, WINDOWS[0]);
                let theme = rig.app.theme();
                let found = rig.misfits_in(&theme, &WINDOWS);
                assert!(found.is_empty(), "{area}, {tongue}\n{}", found.join("\n"));
            }
        }
    }
}
