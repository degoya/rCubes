//! Tracks with blocks on an axis, such as the clips of a film or the tasks of a plan.
//!
//! The axis counts in plain numbers, and the program gives the names for the ruler, so it can be
//! milliseconds as well as days. The program keeps tracks, blocks, what is chosen and the [`View`];
//! the timeline sends an [`Event`] for everything that somebody wants. While something is dragged it
//! shows what letting go would do, and only then it sends the [`Change`]. What is allowed the program
//! says with [`Timeline::rule`].
//!
//! What moves all the time, such as the mark for now, lies in a layer of its own. All else is painted
//! once and stays until something in it changes, so thousands of blocks cost little.
//!
//! It needs the feature `timeline`.

mod change;
mod hand;
mod keys;
mod paint;
mod part;
mod plan;
mod ruler;
#[cfg(test)]
mod tests;
mod view;
mod widget;

use std::collections::HashMap;
use std::hash::Hash;

use iced_core::keyboard::Modifiers;
use iced_core::widget::Id;
use iced_core::{Font, Length, Point, Rectangle, Theme, mouse, text};
use iced_widget::canvas::Frame;
use iced_widget::graphics::geometry;

use crate::Element;
use crate::icon::Glyph;
use crate::look;

pub use change::{Change, Deed, End, Placed, Pull, Snap};
pub use part::{Block, Sign, Switch, Track};
pub use plan::Plan;
pub use ruler::{TIMES, clock};
pub use view::{Axis, View};

/// What lies at a place of a timeline.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Spot<T, B> {
    /// The ruler, or the part of the program below the tracks.
    Ruler,
    /// A block.
    Block(B),
    /// A track where it has no block.
    Free(T),
    /// The name of a track.
    Track(T),
    /// Nothing of all this.
    Nothing,
}

/// What somebody did on a timeline.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Event<T, B> {
    /// Something else is to be in sight.
    View(View),
    /// The mark for now is to go there.
    Seek {
        /// Where to.
        at: f64,
        /// The hand has let go. Before that it may come many times.
        done: bool,
    },
    /// Only these blocks are to be chosen.
    Choose(Vec<B>),
    /// Letting go now would do this, or nothing. Only a program that shows it elsewhere, too, needs
    /// it; the timeline shows it itself.
    Try(Option<Change<T, B>>),
    /// The blocks are to be changed like this. It is what was seen, after the
    /// [rule](Timeline::rule) of the program.
    Change(Change<T, B>),
    /// A double click, or Enter: the block or the track is to be opened, or on a free place there is to
    /// be a new one.
    Open {
        /// What was meant.
        spot: Spot<T, B>,
        /// The place on the axis.
        at: f64,
    },
    /// A right click, or the menu key. A block is chosen by then.
    Menu {
        /// What was meant.
        spot: Spot<T, B>,
        /// The place on the axis.
        at: f64,
        /// Where the menu belongs, in the window.
        place: Point,
    },
    /// The name of a track was pressed.
    Track(T),
    /// A switch of a track is to be on or off. A drag over several tracks sends one for each.
    Switch {
        /// The track.
        track: T,
        /// Which of its switches, from 0 on.
        which: usize,
        /// How it is to be.
        on: bool,
    },
    /// The button above the names was pressed.
    Corner,
    /// The pointer did something with what the program holds itself, see [`Timeline::owns`].
    Own(Touch),
}

/// What the pointer does with something that the program draws and holds itself.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Touch {
    /// What it does.
    pub kind: TouchKind,
    /// Where it is, in points from the upper left of the timeline.
    pub at: Point,
    /// The keys that are held.
    pub modifiers: Modifiers,
    /// Where everything lies at this moment.
    pub plan: Plan,
}

/// What the pointer does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TouchKind {
    /// It went down.
    Press,
    /// It went down for the second time.
    Twice,
    /// It moved, or the timeline below it did.
    Move,
    /// It came up.
    Release,
    /// Escape was pressed: all is to be as it was before.
    Cancel,
}

/// What a program can paint itself, for [`Timeline::paint`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Part<'p, B> {
    /// Below the blocks: lines through all tracks, or what stands in the part below them.
    Ground,
    /// On a block, below its edge and its name.
    Block(&'p B, Rectangle),
    /// Over the picture of a block, still below its edge and its name.
    Edge(&'p B, Rectangle),
    /// Over everything but the mark for now. It is painted anew with each picture.
    Over,
}

type Send<'a, T, B, Message> = Box<dyn Fn(Event<T, B>) -> Message + 'a>;
type Rule<'a, T, B> = Box<dyn Fn(Change<T, B>) -> Option<Change<T, B>> + 'a>;
type Owns<'a> = Box<dyn Fn(&Plan, Point) -> Option<mouse::Interaction> + 'a>;
type Paints<'a, B, R> = Box<dyn Fn(Part<'_, B>, &mut Frame<R>, &Theme, &Plan) + 'a>;
type Words<'a> = Box<dyn Fn(f64, f64) -> String + 'a>;

/// The part below the tracks that the program paints.
struct Foot {
    share: f32,
    icon: Option<Glyph>,
    name: String,
}

/// Tracks with blocks on an axis, made by [`timeline`].
pub struct Timeline<'a, T, B, Message, R = iced_widget::Renderer>
where
    R: geometry::Renderer,
{
    label: String,
    axis: Axis,
    view: View,
    tracks: Vec<Track<T>>,
    blocks: Vec<Block<'a, T, B>>,
    /// The number of each track.
    rows: HashMap<T, usize>,
    chosen: Vec<B>,
    now: Option<f64>,
    end: Option<f64>,
    snaps: Vec<Snap>,
    snapping: bool,
    steps: Vec<(f64, u32)>,
    names: Words<'a>,
    words: Words<'a>,
    corner: Option<(Glyph, String)>,
    foot: Option<Foot>,
    paint: Option<(u64, Paints<'a, B, R>)>,
    owns: Option<Owns<'a>>,
    rule: Option<Rule<'a, T, B>>,
    on_event: Option<Send<'a, T, B, Message>>,
    id: Option<Id>,
    width: Length,
    height: Length,
    look: look::Timeline,
}

/// A timeline with these tracks from top to bottom. The label says what it is to whoever cannot see
/// it. It only shows its blocks until [`Timeline::on_event`] gives it a message.
///
/// The key of a track and that of a block are what the program knows them by. A block on a track that
/// is not there is not seen. Where blocks of a track lie over each other, the last one is on top.
pub fn timeline<'a, T, B, Message, R>(
    label: impl Into<String>,
    axis: Axis,
    view: View,
    tracks: Vec<Track<T>>,
    blocks: Vec<Block<'a, T, B>>,
) -> Timeline<'a, T, B, Message, R>
where
    T: Clone + Eq + Hash,
    R: geometry::Renderer,
{
    let tracked = tracks.iter().enumerate();
    Timeline {
        label: label.into(),
        axis,
        view,
        rows: tracked.map(|(at, track)| (track.key.clone(), at)).collect(),
        tracks,
        blocks,
        chosen: Vec::new(),
        now: None,
        end: None,
        snaps: Vec::new(),
        snapping: true,
        steps: Vec::new(),
        names: Box::new(|at, _| plain(at)),
        words: Box::new(|from, to| {
            if from == to {
                plain(from)
            } else {
                format!("{} – {}", plain(from), plain(to))
            }
        }),
        corner: None,
        foot: None,
        paint: None,
        owns: None,
        rule: None,
        on_event: None,
        id: None,
        width: Length::Fill,
        height: Length::Fill,
        look: look::Timeline::usual(),
    }
}

/// A number without the digits that are only rounding.
fn plain(at: f64) -> String {
    let near = (at * 1000.0).round() / 1000.0;
    // No minus before a zero.
    format!("{}", near + 0.0)
}

impl<'a, T, B, Message, R> Timeline<'a, T, B, Message, R>
where
    R: geometry::Renderer,
{
    /// The blocks that are chosen.
    #[must_use]
    pub fn chosen(mut self, chosen: impl IntoIterator<Item = B>) -> Self {
        self.chosen = chosen.into_iter().collect();
        self
    }

    /// The mark for now. Nothing else is painted again when only this moves.
    #[must_use]
    pub fn now(mut self, now: impl Into<Option<f64>>) -> Self {
        self.now = now.into();
        self
    }

    /// Behind this place everything is pale, and the mark for now goes no further.
    #[must_use]
    pub fn end(mut self, end: impl Into<Option<f64>>) -> Self {
        self.end = end.into();
        self
    }

    /// Places that pull the ends of a block that is dragged. The ends of the other blocks, the mark
    /// for now and both ends of the axis do it by themselves.
    #[must_use]
    pub fn snaps(mut self, snaps: impl IntoIterator<Item = Snap>) -> Self {
        self.snaps = snaps.into_iter().collect();
        self
    }

    /// Whether anything pulls, for a switch of the program. While Alt is held nothing does.
    #[must_use]
    pub fn snapping(mut self, snapping: bool) -> Self {
        self.snapping = snapping;
        self
    }

    /// The distances that two marks with a name may have, from small to large, and into how many parts
    /// each is divided, such as [`TIMES`]. Else they are 1, 2 and 5 with zeros.
    #[must_use]
    pub fn steps(mut self, steps: impl IntoIterator<Item = (f64, u32)>) -> Self {
        let steps = steps.into_iter().filter(|(far, _)| *far > 0.0);
        self.steps = steps.collect();
        self
    }

    /// The names on the ruler, from the place and the distance to the next name. Else they are the
    /// numbers. They have room for about ten letters.
    #[must_use]
    pub fn names(mut self, names: impl Fn(f64, f64) -> String + 'a) -> Self {
        self.names = Box::new(names);
        self
    }

    /// Words for a part of the axis: where a block begins and ends while it is dragged and for whoever
    /// cannot see it, or for the mark for now, where both are the same.
    #[must_use]
    pub fn words(mut self, words: impl Fn(f64, f64) -> String + 'a) -> Self {
        self.words = Box::new(words);
        self
    }

    /// A button above the names, such as one for a new track.
    #[must_use]
    pub fn corner(mut self, icon: impl Into<Glyph>, name: impl Into<String>) -> Self {
        self.corner = Some((icon.into(), name.into()));
        self
    }

    /// A part below the tracks that the program [paints](Self::paint), as high as a track with this
    /// share.
    #[must_use]
    pub fn foot(
        mut self,
        share: f32,
        icon: Option<impl Into<Glyph>>,
        name: impl Into<String>,
    ) -> Self {
        self.foot = Some(Foot {
            share: share.max(0.0),
            icon: icon.map(Into::into),
            name: name.into(),
        });
        self
    }

    /// Paints what the program wants to show itself, see [`Part`]. What it painted stays until
    /// `stamp`, the tracks, the blocks or the view are others, so everything else that it depends on
    /// has to be in the stamp.
    #[must_use]
    pub fn paint(
        mut self,
        stamp: impl Hash,
        paint: impl Fn(Part<'_, B>, &mut Frame<R>, &Theme, &Plan) + 'a,
    ) -> Self {
        self.paint = Some((crate::focus::key(stamp), Box::new(paint)));
        self
    }

    /// Whether the program itself holds what lies at a point, and how the pointer looks there. Then
    /// the timeline does nothing but to send [`Event::Own`] until the pointer comes up.
    #[must_use]
    pub fn owns(mut self, owns: impl Fn(&Plan, Point) -> Option<mouse::Interaction> + 'a) -> Self {
        self.owns = Some(Box::new(owns));
        self
    }

    /// What is allowed. It gets each change that somebody tries out and gives back what is to come of
    /// it: the same, another one, also with more blocks that give way, or nothing.
    #[must_use]
    pub fn rule(mut self, rule: impl Fn(Change<T, B>) -> Option<Change<T, B>> + 'a) -> Self {
        self.rule = Some(Box::new(rule));
        self
    }

    /// What is sent when somebody does something.
    #[must_use]
    pub fn on_event(mut self, on_event: impl Fn(Event<T, B>) -> Message + 'a) -> Self {
        self.on_event = Some(Box::new(on_event));
        self
    }

    /// The name for iced's `focus`, and for operations that look for the timeline.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How wide it is, else as wide as there is room.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// How high it is, else as high as there is room.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Timeline) -> Self {
        self.look = look;
        self
    }
}

impl<'a, T, B, Message, R> From<Timeline<'a, T, B, Message, R>> for Element<'a, Message, R>
where
    T: Clone + Eq + Hash + 'static,
    B: Clone + Eq + Hash + 'static,
    Message: 'a,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    fn from(timeline: Timeline<'a, T, B, Message, R>) -> Self {
        Self::new(widget::Board::new(timeline))
    }
}
