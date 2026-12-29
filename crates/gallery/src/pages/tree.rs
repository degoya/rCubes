//! Folders in a tree, and the pictures of the chosen one as tiles.

use std::collections::BTreeSet;

use iced::widget::{column, container, row, space, text};
use iced::{Color, Element, Fill};
use rcubes::icon::{Icon, icon};
use rcubes::list::{Arrows, Chosen, Event, Keys};
use rcubes::text::{note, shortened};
use rcubes::theme::space as room;
use rcubes::tiles::Tiles;
use rcubes::tree::{Level, Tree, open_rows};

use crate::app::{App, Texts};

const FOLDERS: Texts = ["Folders", "Ordner", "Dossiers", "Carpetas"];
const PICTURES: Texts = ["Pictures", "Bilder", "Images", "Imágenes"];
const HELP: Texts = [
    "Right opens a folder and goes into it, Left closes it and goes out. The arrows lead in all directions through the pictures.",
    "Rechts öffnet einen Ordner und geht hinein, links schließt ihn und geht hinaus. Durch die Bilder führen die Pfeile in alle Richtungen.",
    "Droite ouvre un dossier et y entre, Gauche le ferme et en sort. Les flèches mènent dans toutes les directions entre les images.",
    "Derecha abre una carpeta y entra, Izquierda la cierra y sale. Las flechas llevan en todas direcciones por las imágenes.",
];

/// How deep each is, and its name. What is in one follows it.
const ALL: [(usize, &str); 9] = [
    (0, "2026"),
    (1, "Harbour"),
    (1, "Mountains"),
    (2, "Hut"),
    (2, "Summit"),
    (1, "Garden"),
    (0, "2025"),
    (1, "Lake"),
    (0, "Scans"),
];

pub struct State {
    open: BTreeSet<usize>,
    folder: Chosen<usize>,
    picture: Chosen<usize>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            open: [0, 2].into(),
            folder: Chosen::one(1),
            picture: Chosen::one(0),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Folder(Event<usize>),
    Picture(Event<usize>),
}

fn has_more(folder: usize) -> bool {
    let next = ALL.get(folder + 1);
    next.is_some_and(|(depth, _)| *depth > ALL[folder].0)
}

impl State {
    fn shown(&self) -> Vec<usize> {
        let is_open = |folder: usize| self.open.contains(&folder);
        open_rows(ALL.len(), |folder| ALL[folder].0, is_open)
    }

    /// Each folder has another number of them.
    fn count(&self) -> usize {
        self.folder.cursor().map_or(0, |folder| 5 + folder * 7 % 11)
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Folder(event) => {
                if let Event::Turn { key, open } = event {
                    if open {
                        self.open.insert(key);
                    } else {
                        self.open.remove(&key);
                    }
                    return;
                }
                let before = self.folder.cursor().copied();
                let shown = self.shown();
                let keys = Keys::from(&shown[..]);
                self.folder.follow(&event, Arrows::Choose, &keys);
                if self.folder.cursor().copied() != before {
                    self.picture = Chosen::one(0);
                }
            }
            Message::Picture(event) => {
                let keys = Keys::new(self.count(), |at| at);
                self.picture.follow(&event, Arrows::Choose, &keys);
            }
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.tree;
    let shown = state.shown();
    let keys = {
        let shown = shown.clone();
        Keys::new(shown.len(), move |row| shown[row])
    };
    let level = {
        let shown = shown.clone();
        move |row: usize| Level {
            depth: ALL[shown[row]].0,
            open: has_more(shown[row]).then(|| state.open.contains(&shown[row])),
        }
    };
    let names = shown.clone();
    let name = move |row: usize| ALL[names[row]].1.to_owned();
    let line = move |at: usize| {
        let name = shortened(ALL[shown[at]].1);
        row![icon(Icon::Folder, 16), name]
            .spacing(room::SMALL)
            .align_y(iced::Center)
            .into()
    };
    let tree = Tree::new(app.say(FOLDERS), keys, &state.folder, level, name, line)
        .on_event(Message::Folder)
        .single();

    let picture = |at: usize, width: f32| {
        let green = 90.0 + (at * 37 % 110) as f32;
        // fixed-colour: it stands for a photo
        let color = Color::from_rgb(0.35, green / 255.0, 0.6);
        let art = container(space()).width(width).height(width);
        let art = art.style(move |_| container::background(color));
        column![art, shortened(format!("{}.png", at + 1))]
            .spacing(room::TINY)
            .into()
    };
    let keys = Keys::new(state.count(), |at| at);
    let name = |at: usize| format!("{}.png", at + 1);
    let tiles = Tiles::new(app.say(PICTURES), keys, &state.picture, name, picture)
        .on_event(Message::Picture);

    column![
        text(app.say(FOLDERS)),
        container(tree).height(200),
        text(app.say(PICTURES)),
        container(tiles).height(240),
        note(app.say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(room::MEDIUM)
    .width(Fill)
    .into()
}
