//! Clips of a film on tracks, with a mark for what is seen now.

use std::collections::BTreeSet;

use iced::widget::{column, row, text};
use iced::{Color, Element};
use rcubes::focus::{Marked, assign};
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::text::{heading, muted};
use rcubes::theme::space;
use rcubes::timeline::{
    self, Axis, Block, Change, Event, Placed, Snap, Switch, TIMES, Track, View, clock,
};

use crate::app::{App, Texts};

const FILM: Texts = ["Film", "Film", "Film", "Película"];
const HINT: Texts = [
    "Drag clips and their ends; with Ctrl a copy moves, with Alt nothing snaps, and Escape puts all back. Ctrl and the wheel zoom. Tab leads into the timeline, the arrows to the clips, and with Alt the arrows move a clip.",
    "Clips und ihre Enden ziehen; mit Strg bewegt sich eine Kopie, mit Alt rastet nichts ein, und Escape legt alles zurück. Strg und das Rad vergrößern. Tab führt in die Zeitleiste, die Pfeile zu den Clips, und mit Alt bewegen die Pfeile einen Clip.",
    "Faites glisser les clips et leurs bords ; avec Ctrl une copie se déplace, avec Alt rien n’est aimanté, et Échap annule. Ctrl et la molette zooment. Tab mène à la frise, les flèches aux clips, et avec Alt les flèches déplacent un clip.",
    "Arrastre los clips y sus extremos; con Ctrl se mueve una copia, con Alt nada se ajusta y Escape lo deshace. Ctrl y la rueda amplían. Tab lleva a la línea de tiempo, las flechas a los clips, y con Alt las flechas mueven un clip.",
];
const TRACK: Texts = ["Tracks", "Spuren", "Pistes", "Pistas"];
const HIDE: Texts = ["Hide", "Ausblenden", "Masquer", "Ocultar"];
const ROWS: [Texts; 4] = [
    ["Titles", "Titel", "Titres", "Títulos"],
    ["Pictures", "Bilder", "Images", "Imágenes"],
    ["Voice", "Stimme", "Voix", "Voz"],
    ["Music", "Musik", "Musique", "Música"],
];
const ICONS: [Icon; 4] = [Icon::Rename, Icon::Picture, Icon::User, Icon::Play];
const WHOLE: Texts = ["All in sight", "Alles zeigen", "Tout afficher", "Ver todo"];
const UNDO: Texts = ["Undo", "Rückgängig", "Annuler", "Deshacer"];
const LETTERS: [Texts; 2] = [WHOLE, UNDO];

/// The track, the ends in milliseconds and the name of each clip at the start.
const CLIPS: [(usize, u32, u32, Texts); 7] = [
    (
        0,
        1000,
        5000,
        ["The garden", "Der Garten", "Le jardin", "El jardín"],
    ),
    (0, 26_000, 30_000, ["The end", "Ende", "Fin", "Fin"]),
    (1, 0, 9000, ["Gate", "Tor", "Portail", "Puerta"]),
    (1, 9000, 18_000, ["Roses", "Rosen", "Roses", "Rosas"]),
    (1, 18_000, 30_000, ["Evening", "Abend", "Soir", "Tarde"]),
    (
        2,
        6000,
        16_000,
        ["She tells", "Sie erzählt", "Elle raconte", "Ella cuenta"],
    ),
    (3, 0, 30_000, ["Piano", "Klavier", "Piano", "Piano"]),
];

/// Half a minute.
const AXIS: Axis = Axis::new(30_000.0).closest(500.0);

/// The clips of each track have a colour of their own. The block moves it until it can be seen.
const COLOURS: [[u8; 3]; 4] = [
    [189, 47, 110],
    [184, 90, 16],
    [10, 127, 146],
    [107, 73, 207],
];

fn colour([red, green, blue]: [u8; 3]) -> Color {
    // fixed-colour: they tell the tracks apart in every look
    Color::from_rgb8(red, green, blue)
}

#[derive(Debug, Clone, PartialEq)]
struct Clip {
    id: u32,
    track: usize,
    from: f64,
    to: f64,
    name: Texts,
}

pub struct State {
    clips: Vec<Clip>,
    chosen: Vec<u32>,
    hidden: BTreeSet<usize>,
    track: Option<usize>,
    now: f64,
    view: View,
    undo: Vec<Vec<Clip>>,
}

impl Default for State {
    fn default() -> Self {
        let clips = CLIPS.into_iter().zip(1..);
        let clips = clips.map(|((track, from, to, name), id)| Clip {
            id,
            track,
            from: from.into(),
            to: to.into(),
            name,
        });
        Self {
            clips: clips.collect(),
            chosen: vec![4],
            hidden: BTreeSet::from([2]),
            track: None,
            now: 12_000.0,
            view: View::whole(&AXIS),
            undo: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Timeline(Event<usize, u32>),
    Whole,
    Undo,
}

/// A clip stays on its track, and what lies in the way of what is moved gets shorter or goes.
fn allowed(clips: &[Clip], mut change: Change<usize, u32>) -> Option<Change<usize, u32>> {
    let mut own = change.blocks.iter();
    let known = |id: u32| clips.iter().find(|clip| clip.id == id);
    if own.any(|new| known(new.block).is_none_or(|clip| clip.track != new.track)) {
        for new in &mut change.blocks {
            new.track = known(new.block)?.track;
        }
    }
    let moved = change.blocks.clone();
    let stays = |clip: &&Clip| moved.iter().all(|new| new.copy || new.block != clip.id);
    for clip in clips.iter().filter(stays) {
        let (mut from, mut to) = (clip.from, clip.to);
        for new in moved.iter().filter(|new| new.track == clip.track) {
            if new.from <= from && new.to > from {
                from = new.to;
            } else if new.from > from && new.from < to {
                to = new.from;
            }
        }
        if (from, to) != (clip.from, clip.to) {
            change.blocks.push(Placed {
                block: clip.id,
                track: clip.track,
                from,
                to,
                copy: false,
            });
        }
    }
    Some(change)
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Whole => self.view = View::whole(&AXIS),
            Message::Undo => {
                if let Some(before) = self.undo.pop() {
                    self.clips = before;
                }
            }
            Message::Timeline(event) => match event {
                Event::View(view) => self.view = view,
                Event::Seek { at, .. } => self.now = at,
                Event::Choose(chosen) => self.chosen = chosen,
                Event::Track(track) => self.track = Some(track),
                Event::Switch { track, on, .. } => {
                    if on {
                        self.hidden.insert(track);
                    } else {
                        self.hidden.remove(&track);
                    }
                }
                Event::Change(change) => self.change(change),
                _ => {}
            },
        }
    }

    fn change(&mut self, change: Change<usize, u32>) {
        self.undo.push(self.clips.clone());
        for new in change.blocks {
            let Some(at) = self.clips.iter().position(|clip| clip.id == new.block) else {
                continue;
            };
            let clip = Clip {
                from: new.from,
                to: new.to,
                track: new.track,
                ..self.clips[at].clone()
            };
            if new.copy {
                let last = self.clips.iter().map(|clip| clip.id).max();
                let id = last.unwrap_or(0) + 1;
                self.clips.push(Clip { id, ..clip });
            } else {
                self.clips[at] = clip;
            }
        }
        self.clips.retain(|clip| clip.to > clip.from);
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let state = &app.pages.timeline;
    let tracks = ROWS.iter().enumerate().map(|(at, name)| {
        let hidden = state.hidden.contains(&at);
        Track::new(at, app.say(*name))
            .icon(ICONS[at])
            .color(colour(COLOURS[at]))
            .share(if at == 1 { 1.5 } else { 1.0 })
            .chosen(state.track == Some(at))
            .quiet(hidden)
            .switches([Switch::icon(app.say(HIDE), Icon::Hide, hidden).warns()])
    });
    let blocks = state.clips.iter().map(|clip| {
        let name = app.say(clip.name);
        Block::new(clip.id, clip.track, clip.from, clip.to, name)
    });
    let snaps = (0..30).map(|second| Snap {
        at: f64::from(second) * 1000.0,
        pull: timeline::Pull::Weak,
    });
    let shown = timeline::timeline(
        app.say(FILM),
        AXIS,
        state.view,
        tracks.collect(),
        blocks.collect(),
    )
    .chosen(state.chosen.iter().copied())
    .now(state.now)
    .steps(TIMES)
    .names(|at, step| clock(at, usize::from(step < 1000.0)))
    .words(|from, to| {
        if from == to {
            clock(from, 2)
        } else {
            format!("{} – {}", clock(from, 2), clock(to, 2))
        }
    })
    .snaps(snaps)
    .rule(|change| allowed(&state.clips, change))
    .on_event(Message::Timeline)
    .height(260);
    let marked = assign(&LETTERS.map(|texts| app.say(texts)));
    let letter = |at: usize| marked.get(at).cloned().unwrap_or_else(|| Marked::from(""));
    let undo = (!state.undo.is_empty()).then_some(Message::Undo);
    column![
        heading(app.say(TRACK), body),
        shown,
        row![
            input::button(letter(0), Some(Message::Whole)).icon(Icon::Fit),
            input::button(letter(1), undo).icon(Icon::Undo),
        ]
        .spacing(space::SMALL)
        .wrap(),
        text(app.say(HINT)).style(muted),
    ]
    .spacing(space::MEDIUM)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcubes::timeline::Deed;

    fn moved(id: u32, from: f64, to: f64, copy: bool) -> Change<usize, u32> {
        Change {
            deed: Deed::Move,
            held: id,
            blocks: vec![Placed {
                block: id,
                track: 0,
                from,
                to,
                copy,
            }],
        }
    }

    #[test]
    fn what_lies_in_the_way_gives_way() {
        let mut state = State::default();
        // The roses move to the left over the end of the gate, on their own track.
        let change = allowed(&state.clips, moved(4, 5000.0, 14_000.0, false));
        state.change(change.expect("room"));
        let ends = |state: &State, id| {
            let clip = state.clips.iter().find(|clip| clip.id == id);
            clip.map(|clip| (clip.track, clip.from, clip.to))
        };
        assert_eq!(ends(&state, 3), Some((1, 0.0, 5000.0)));
        assert_eq!(ends(&state, 4), Some((1, 5000.0, 14_000.0)));
        // A copy over all of the gate takes its place.
        let change = allowed(&state.clips, moved(5, 0.0, 12_000.0, true));
        state.change(change.expect("room"));
        assert_eq!(ends(&state, 3), None);
        assert_eq!(ends(&state, 4), Some((1, 12_000.0, 14_000.0)));
        assert_eq!(ends(&state, 5), Some((1, 18_000.0, 30_000.0)));
        state.update(Message::Undo);
        state.update(Message::Undo);
        assert_eq!(state.clips, State::default().clips);
    }
}
