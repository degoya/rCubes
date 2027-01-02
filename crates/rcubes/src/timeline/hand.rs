//! What the pointer does with a timeline.

use std::collections::HashSet;
use std::hash::Hash;

use iced_core::keyboard::Modifiers;
use iced_core::mouse::{self, Button};
use iced_core::time::{Duration, Instant};
use iced_core::touch::Finger;
use iced_core::{Point, Rectangle, Shell, Size, Vector};
use iced_widget::graphics::geometry;

use super::change::{Laid, Magnets, Wish, attempt, laid, reaches};
use super::keys::At;
use super::plan::{BAR, GAP, Sizes, grip};
use super::widget::{Board, Kept};
use super::{Change, End, Event, Plan, Spot, Touch, TouchKind, View};
use crate::clock::{Click, now};

/// Points that the mouse may shake before a click becomes a drag.
const SHAKE: f32 = 4.0;
/// The same for a finger.
const SHAKE_FINGER: f32 = 8.0;
/// Points from which a magnet pulls.
const REACH: f32 = 8.0;
/// This near to a side the timeline moves along, and this near above and below.
const EDGE: (f32, f32) = (28.0, 10.0);
/// It does so this often while the pointer rests there.
const SOON: Duration = Duration::from_millis(16);

/// What lies at a point, by numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Where {
    /// The ruler or the part of the program. Both lead to a place on the axis.
    Axis,
    Block(usize, Option<End>),
    Free(usize),
    Head(usize),
    Switch(usize, usize),
    Corner,
    /// The bar that scrolls the tracks.
    Bar,
    Nothing,
}

/// What the pointer holds.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Hold<B> {
    /// Blocks, by the one below the pointer, and the place where it was taken.
    Blocks { key: B, at: f64 },
    /// An end of a block, and how far beside it the pointer is.
    End { key: B, end: End, off: f64 },
    /// The mark for now, and where it was before.
    Now(Option<f64>),
    /// The bar beside the tracks, and how far they were scrolled.
    Bar(f32),
    /// A switch, the state that all tracks on the way get, and the last of them.
    Switch { which: usize, on: bool, row: usize },
    /// A frame around blocks, from a place and a height as if nothing were scrolled, and what was
    /// chosen before.
    Frame { at: f64, y: f32, before: Vec<B> },
    /// The view, by a finger.
    View(View),
    /// Something of the program.
    Own(mouse::Interaction),
    /// Nothing that moves.
    Still,
}

pub(super) struct Drag<B> {
    pub hold: Hold<B>,
    pub start: Point,
    pub moved: bool,
    /// None is the mouse.
    finger: Option<Finger>,
    /// A press on a chosen block with Ctrl. Without a move it is no longer chosen.
    drops: Option<B>,
    /// Without a move only the block below the pointer stays chosen.
    alone: bool,
}

/// What letting go would do, and the place that pulls.
pub(super) struct Trial<T, B> {
    pub change: Change<T, B>,
    pub guide: Option<f64>,
}

/// Two fingers, where each of them is.
type Two = [(Finger, Point); 2];

pub(super) struct Hand<T, B, R: geometry::Renderer> {
    /// Which timeline it is, so that another one at this place does not go on with it.
    pub who: String,
    pub focused: bool,
    /// The last thing was a key, so it is shown where the keys are.
    pub by_keys: bool,
    pub cursor: Option<At<T, B>>,
    /// As the program knows them, or will after the messages that are under way.
    pub view: View,
    pub chosen: HashSet<B>,
    pub now: Option<f64>,
    pub drag: Option<Drag<B>>,
    pub trial: Option<Trial<T, B>>,
    /// Counts the trials, for what is painted.
    pub tried: u64,
    pub click: Option<Click>,
    /// Where the pointer is in the timeline.
    pub at: Point,
    pub modifiers: Modifiers,
    /// The first finger, where it is, and from where the event says it is to there, because of what is
    /// scrolled.
    first: Option<(Finger, Point, Vector)>,
    pub two: Option<Two>,
    /// When the timeline moves along the next time.
    next: Option<Instant>,
    pub layers: [Kept<R>; 6],
}

impl<T, B, R: geometry::Renderer> Hand<T, B, R> {
    pub fn new(who: &str, view: View) -> Self {
        Self {
            who: who.to_owned(),
            focused: false,
            by_keys: false,
            cursor: None,
            view,
            chosen: HashSet::new(),
            now: None,
            drag: None,
            trial: None,
            tried: 0,
            click: None,
            at: Point::ORIGIN,
            modifiers: Modifiers::empty(),
            first: None,
            two: None,
            next: None,
            layers: Default::default(),
        }
    }

    /// Whether something is held, so that Escape puts it back.
    pub fn holds(&self) -> bool {
        self.drag.is_some()
    }

    pub fn holds_with(&self, finger: Option<Finger>) -> bool {
        self.drag.as_ref().is_some_and(|drag| drag.finger == finger)
    }

    /// Whether copies of the blocks would go there.
    pub fn copies(&self) -> bool {
        let change = self.change();
        change.is_some_and(|change| change.blocks.iter().any(|placed| placed.copy))
    }

    /// The change that is seen.
    pub fn change(&self) -> Option<&Change<T, B>> {
        self.trial.as_ref().map(|trial| &trial.change)
    }
}

impl<T, B, Message, R> Board<'_, T, B, Message, R>
where
    T: Clone + Eq + Hash + 'static,
    B: Clone + Eq + Hash + 'static,
    R: geometry::Renderer + 'static,
{
    pub(super) fn plan(&self, view: View, size: Size) -> Plan {
        let shares: Vec<f32> = self.own.tracks.iter().map(|track| track.share).collect();
        let foot = self.own.foot.as_ref().map_or(0.0, |foot| foot.share);
        let sizes = Sizes {
            strip: self.own.look.strip,
            row: self.own.look.row,
        };
        Plan::new(size, view.kept(&self.own.axis), &shares, foot, sizes)
    }

    /// Where all blocks lie, also while some of them are held.
    pub(super) fn laid(&self, hand: &Hand<T, B, R>) -> Vec<Laid> {
        laid(&self.own.blocks, &self.own.rows, hand.change())
    }

    pub(super) fn whereabouts(
        &self,
        hand: &Hand<T, B, R>,
        plan: &Plan,
        at: Point,
        finger: bool,
    ) -> Where {
        let row = plan.row_at(at.y);
        if at.x < plan.names {
            let Some(row) = row else {
                let is_corner = at.y < plan.ruler && self.own.corner.is_some();
                return if is_corner {
                    Where::Corner
                } else {
                    Where::Nothing
                };
            };
            let count = self.own.tracks[row].switches.len();
            let place = plan.rows().nth(row).unwrap_or_default();
            let switches = plan.switches(place, count);
            let near =
                |place: &Rectangle| (place.x - 1.5..place.x + place.width + 1.5).contains(&at.x);
            return match switches.iter().position(near) {
                Some(which) => Where::Switch(row, which),
                None => Where::Head(row),
            };
        }
        if at.x >= plan.size.width - BAR && row.is_some() && plan.bar().is_some() {
            return Where::Bar;
        }
        let Some(row) = row else {
            let field = plan.field();
            let is_beside = at.y >= field.y && at.y < field.y + field.height;
            return if is_beside {
                Where::Nothing
            } else {
                Where::Axis
            };
        };
        let place = plan.rows().nth(row).unwrap_or_default();
        let laid = self.laid(hand);
        let near = laid.iter().filter(|one| one.row == row).filter_map(|one| {
            let place = plan.block(place, one.from, one.to);
            let (within, end) = grip(place, at.x, finger)?;
            Some((within, one.block, end))
        });
        // Where two blocks meet, each half of the border belongs to its own block.
        match near.max_by_key(|(within, ..)| *within) {
            Some((_, block, end)) => Where::Block(block, end),
            None => Where::Free(row),
        }
    }

    pub(super) fn spot(&self, place: Where) -> Spot<T, B> {
        let track = |row: usize| self.own.tracks[row].key.clone();
        match place {
            Where::Axis => Spot::Ruler,
            Where::Block(at, _) => Spot::Block(self.own.blocks[at].key.clone()),
            Where::Free(row) => Spot::Free(track(row)),
            Where::Head(row) | Where::Switch(row, _) => Spot::Track(track(row)),
            Where::Corner | Where::Bar | Where::Nothing => Spot::Nothing,
        }
    }

    pub(super) fn tell(&self, event: Event<T, B>, shell: &mut Shell<'_, Message>) {
        if let Some(on_event) = &self.own.on_event {
            shell.publish(on_event(event));
        }
    }

    pub(super) fn show(
        &self,
        hand: &mut Hand<T, B, R>,
        view: View,
        shell: &mut Shell<'_, Message>,
    ) {
        let view = view.kept(&self.own.axis);
        if view != hand.view {
            hand.view = view;
            self.tell(Event::View(view), shell);
        }
    }

    pub(super) fn choose(
        &self,
        hand: &mut Hand<T, B, R>,
        chosen: HashSet<B>,
        shell: &mut Shell<'_, Message>,
    ) {
        if chosen != hand.chosen {
            // In the order of the program.
            let keys = self.own.blocks.iter().map(|block| &block.key);
            let keys = keys.filter(|key| chosen.contains(key)).cloned().collect();
            hand.chosen = chosen;
            self.tell(Event::Choose(keys), shell);
        }
    }

    /// Where the mark for now can go.
    pub(super) fn moment(&self, at: f64) -> f64 {
        let end = self.own.end.unwrap_or(self.own.axis.length);
        at.min(end).max(0.0)
    }

    pub(super) fn seek(
        &self,
        hand: &mut Hand<T, B, R>,
        at: f64,
        done: bool,
        shell: &mut Shell<'_, Message>,
    ) {
        let at = self.moment(at);
        hand.now = Some(at);
        self.tell(Event::Seek { at, done }, shell);
    }

    fn touch(&self, kind: TouchKind, hand: &Hand<T, B, R>, plan: &Plan) -> Event<T, B> {
        Event::Own(Touch {
            kind,
            at: hand.at,
            modifiers: hand.modifiers,
            plan: plan.clone(),
        })
    }

    /// The pointer goes down at `hand.at`, with a finger or without.
    pub(super) fn press(
        &self,
        hand: &mut Hand<T, B, R>,
        size: Size,
        finger: Option<Finger>,
        shell: &mut Shell<'_, Message>,
    ) {
        let (at, plan) = (hand.at, self.plan(hand.view, size));
        let click = Click::new(at, Button::Left, hand.click);
        hand.click = Some(click);
        hand.by_keys = false;
        let twice = click.is_double;
        let more = hand.modifiers.command();
        let mut drag = Drag {
            hold: Hold::Still,
            start: at,
            moved: false,
            finger,
            drops: None,
            alone: false,
        };
        let owned = self.own.owns.as_ref().and_then(|owns| owns(&plan, at));
        if let Some(looks) = owned {
            let kind = if twice {
                TouchKind::Twice
            } else {
                TouchKind::Press
            };
            drag.hold = Hold::Own(looks);
            hand.drag = Some(drag);
            self.tell(self.touch(kind, hand, &plan), shell);
            return;
        }
        let place = self.whereabouts(hand, &plan, at, finger.is_some());
        let on_axis = plan.at(at.x);
        // A finger scrolls, unless it lies on what is chosen already.
        let pans = finger.is_some();
        let mut chosen = None;
        match place {
            Where::Corner => self.tell(Event::Corner, shell),
            Where::Nothing if pans => drag.hold = Hold::View(hand.view),
            Where::Nothing => {
                if at.x >= plan.names {
                    chosen = (!more).then(HashSet::new);
                }
            }
            Where::Bar => drag.hold = Hold::Bar(plan.view.top),
            Where::Head(row) => {
                let key = self.own.tracks[row].key.clone();
                hand.cursor = Some(At::Head(key.clone()));
                self.tell(Event::Track(key.clone()), shell);
                if twice {
                    let spot = Spot::Track(key);
                    self.tell(Event::Open { spot, at: on_axis }, shell);
                } else if pans {
                    drag.hold = Hold::View(hand.view);
                }
            }
            Where::Switch(row, which) => {
                let track = &self.own.tracks[row];
                let on = !track.switches[which].on;
                let track = track.key.clone();
                hand.cursor = Some(At::Switch(track.clone(), which));
                self.tell(Event::Switch { track, which, on }, shell);
                drag.hold = Hold::Switch { which, on, row };
            }
            Where::Axis => {
                hand.cursor = Some(At::Now);
                if self.own.now.is_some() {
                    drag.hold = Hold::Now(hand.now);
                    drag.moved = true;
                    self.seek(hand, on_axis, false, shell);
                }
            }
            Where::Free(row) => {
                let key = self.own.tracks[row].key.clone();
                hand.cursor = Some(At::Free(key.clone()));
                if twice && !more {
                    let spot = Spot::Free(key);
                    self.tell(Event::Open { spot, at: on_axis }, shell);
                } else if pans {
                    drag.hold = Hold::View(hand.view);
                    drag.alone = true;
                } else {
                    if !more {
                        chosen = Some(HashSet::new());
                    }
                    drag.hold = Hold::Frame {
                        at: on_axis,
                        y: at.y + plan.view.top,
                        before: if more {
                            hand.chosen.iter().cloned().collect()
                        } else {
                            Vec::new()
                        },
                    };
                }
            }
            Where::Block(block, end) => {
                let block = &self.own.blocks[block];
                let key = block.key.clone();
                hand.cursor = Some(At::Block(key.clone()));
                let known = hand.chosen.contains(&key);
                if twice && !more {
                    chosen = Some(HashSet::from([key.clone()]));
                    let spot = Spot::Block(key);
                    self.tell(Event::Open { spot, at: on_axis }, shell);
                } else if pans && !known {
                    // It is chosen when the finger goes up without having moved.
                    drag.hold = Hold::View(hand.view);
                    drag.drops = Some(key);
                } else {
                    match (known, more) {
                        (true, true) => drag.drops = Some(key.clone()),
                        (false, true) => {
                            let mut all = hand.chosen.clone();
                            all.insert(key.clone());
                            chosen = Some(all);
                        }
                        (false, false) => chosen = Some(HashSet::from([key.clone()])),
                        (true, false) => drag.alone = true,
                    }
                    drag.hold = match end.filter(|_| !more) {
                        Some(end) => {
                            let place = match end {
                                End::Start => block.from,
                                End::End => block.to,
                            };
                            let off = on_axis - place;
                            Hold::End { key, end, off }
                        }
                        None => Hold::Blocks { key, at: on_axis },
                    };
                }
            }
        }
        if let Some(chosen) = chosen {
            self.choose(hand, chosen, shell);
        }
        hand.drag = Some(drag);
    }

    /// The other button goes down.
    pub(super) fn other(
        &self,
        hand: &mut Hand<T, B, R>,
        size: Size,
        corner: Vector,
        shell: &mut Shell<'_, Message>,
    ) {
        let plan = self.plan(hand.view, size);
        let place = self.whereabouts(hand, &plan, hand.at, false);
        hand.by_keys = false;
        match place {
            Where::Block(block, _) => {
                let key = &self.own.blocks[block].key;
                hand.cursor = Some(At::Block(key.clone()));
                if !hand.chosen.contains(key) {
                    self.choose(hand, HashSet::from([key.clone()]), shell);
                }
            }
            Where::Head(row) | Where::Switch(row, _) => {
                let key = self.own.tracks[row].key.clone();
                hand.cursor = Some(At::Head(key.clone()));
                self.tell(Event::Track(key), shell);
            }
            _ => {}
        }
        let event = Event::Menu {
            spot: self.spot(place),
            at: plan.at(hand.at.x),
            place: hand.at + corner,
        };
        self.tell(event, shell);
    }

    /// The pointer is at `hand.at` now, or the timeline has moved below it.
    pub(super) fn drag(
        &self,
        hand: &mut Hand<T, B, R>,
        size: Size,
        shell: &mut Shell<'_, Message>,
    ) {
        let at = hand.at;
        let Some(drag) = &mut hand.drag else {
            return;
        };
        let shake = match drag.finger {
            Some(_) => SHAKE_FINGER,
            None => SHAKE,
        };
        if matches!(drag.hold, Hold::Own(_)) {
            drag.moved = true;
        }
        drag.moved |= drag.start.distance(at) > shake;
        if !drag.moved {
            return;
        }
        // To take it again at once is no double click.
        hand.click = None;
        self.along(hand, size, shell);
        let plan = self.plan(hand.view, size);
        let on_axis = plan.at(at.x);
        let Some(drag) = &mut hand.drag else {
            return;
        };
        let wish = match &mut drag.hold {
            Hold::Still => return,
            Hold::Own(_) => {
                let event = self.touch(TouchKind::Move, hand, &plan);
                return self.tell(event, shell);
            }
            Hold::Now(_) => return self.seek(hand, on_axis, false, shell),
            Hold::View(was) => {
                let way = at - drag.start;
                let view = View {
                    top: (was.top - way.y).clamp(0.0, plan.beyond()),
                    ..was.shifted(-plan.far(way.x), &self.own.axis)
                };
                return self.show(hand, view, shell);
            }
            Hold::Bar(top) => {
                let field = plan.field().height;
                let by = (at.y - drag.start.y) * (field + plan.beyond()) / field.max(1.0);
                let top = (*top + by).clamp(0.0, plan.beyond());
                return self.show(hand, View { top, ..plan.view }, shell);
            }
            Hold::Switch { which, on, row } => {
                let (which, on, last) = (*which, *on, *row);
                let field = plan.field();
                let y = at.y.max(field.y).min(field.y + field.height - 1.0);
                let Some(now) = plan.row_at(y) else {
                    return;
                };
                *row = now;
                let mut way: Vec<_> = (last.min(now)..=last.max(now)).collect();
                way.retain(|row| *row != last);
                if now < last {
                    way.reverse();
                }
                for row in way {
                    let track = &self.own.tracks[row];
                    if track.switches.get(which).is_some_and(|one| one.on != on) {
                        let track = track.key.clone();
                        self.tell(Event::Switch { track, which, on }, shell);
                    }
                }
                return;
            }
            Hold::Frame {
                at: from,
                y,
                before,
            } => {
                let corner = Point::new(plan.x(*from), *y - plan.view.top);
                let mut chosen: HashSet<B> = before.iter().cloned().collect();
                chosen.extend(self.within(&plan, corner, at));
                return self.choose(hand, chosen, shell);
            }
            Hold::Blocks { key, at: from } => {
                let row = plan
                    .row_at(at.y)
                    .map(|row| self.own.tracks[row].key.clone());
                let wish = Wish::Move(on_axis - *from, row, hand.modifiers.command());
                (key.clone(), wish)
            }
            Hold::End { key, end, off } => (key.clone(), Wish::Trim(*end, on_axis - *off)),
        };
        let (key, wish) = wish;
        let is_free = !self.own.snapping || hand.modifiers.alt();
        let trial = self.tries(hand, &key, wish, plan.far(REACH), is_free);
        let same = match (&trial, &hand.trial) {
            (Some(new), Some(old)) => new.change == old.change,
            (None, None) => true,
            _ => false,
        };
        if !same {
            hand.tried += 1;
            let change = trial.as_ref().map(|trial| trial.change.clone());
            self.tell(Event::Try(change), shell);
        }
        hand.trial = trial;
        shell.request_redraw();
    }

    /// What comes of a wish after the rule of the program.
    pub(super) fn tries(
        &self,
        hand: &Hand<T, B, R>,
        key: &B,
        wish: Wish<T>,
        reach: f64,
        is_free: bool,
    ) -> Option<Trial<T, B>> {
        let axis = &self.own.axis;
        let mut own = vec![0.0, axis.length];
        own.extend(hand.now.map(|now| axis.near(now.max(0.0))));
        let magnets = Magnets {
            snaps: &self.own.snaps,
            own,
            reach,
            off: is_free,
        };
        let held = (&self.own.blocks[..], key);
        let (change, guide) = attempt(held, &hand.chosen, wish, &magnets, axis)?;
        let change = match &self.own.rule {
            Some(rule) => rule(change)?,
            None => change,
        };
        // Only a place that the block really reached is shown.
        let guide = guide.filter(|at| reaches(&change, *at));
        Some(Trial { change, guide })
    }

    /// The blocks that a frame between two points touches.
    fn within(&self, plan: &Plan, a: Point, b: Point) -> Vec<B> {
        let corner = Point::new(a.x.min(b.x), a.y.min(b.y));
        let size = Size::new((a.x - b.x).abs().max(1.0), (a.y - b.y).abs().max(1.0));
        let frame = Rectangle::new(corner, size);
        let (rows, field): (Vec<_>, _) = (plan.rows().collect(), plan.field());
        let laid = laid(&self.own.blocks, &self.own.rows, None);
        let touched = laid.iter().filter(|one| {
            let place = plan.block(rows[one.row], one.from, one.to);
            let place = place.intersection(&field);
            place.is_some_and(|place| place.intersects(&frame))
        });
        let keys = touched.map(|one| self.own.blocks[one.block].key.clone());
        keys.collect()
    }

    /// How far the pointer is beyond the edges where the timeline moves along: sideways as a share of
    /// what is in sight, and up or down in points.
    fn beyond(&self, hand: &Hand<T, B, R>, plan: &Plan) -> (f64, f32) {
        let Some(hold) = hand.drag.as_ref().map(|drag| &drag.hold) else {
            return (0.0, 0.0);
        };
        let field = plan.field();
        let down = match hold {
            Hold::Blocks { .. } | Hold::Frame { .. } | Hold::Switch { .. } => {
                let near = EDGE.1;
                let below = hand.at.y - (field.y + field.height - near);
                let above = field.y + near - hand.at.y;
                (below.max(0.0) - above.max(0.0)).clamp(-near, near) * 0.4
            }
            _ => 0.0,
        };
        let still = matches!(
            hold,
            Hold::Bar(_) | Hold::Switch { .. } | Hold::View(_) | Hold::Still
        );
        let near = EDGE.0;
        let right = hand.at.x - (plan.size.width - near);
        let left = plan.names + near - hand.at.x;
        let aside = match (right > 0.0, left > 0.0) {
            _ if still => 0.0,
            (true, _) => right,
            (_, true) => -left,
            _ => 0.0,
        };
        (f64::from((aside / near).clamp(-2.0, 2.0)) * 0.008, down)
    }

    /// At the edges the timeline moves along.
    fn along(&self, hand: &mut Hand<T, B, R>, size: Size, shell: &mut Shell<'_, Message>) {
        let plan = self.plan(hand.view, size);
        let (aside, down) = self.beyond(hand, &plan);
        if aside == 0.0 && down == 0.0 {
            return;
        }
        let view = hand.view.shifted(aside * hand.view.span, &self.own.axis);
        let top = (plan.view.top + down).clamp(0.0, plan.beyond());
        self.show(hand, View { top, ..view }, shell);
    }

    /// A new picture is there. At the edges the timeline goes on while the pointer rests.
    pub(super) fn goes_on(
        &self,
        hand: &mut Hand<T, B, R>,
        size: Size,
        shell: &mut Shell<'_, Message>,
    ) {
        if !hand.drag.as_ref().is_some_and(|drag| drag.moved) {
            return;
        }
        if self.beyond(hand, &self.plan(hand.view, size)) == (0.0, 0.0) {
            hand.next = None;
            return;
        }
        if hand.next.is_none_or(|next| next <= now()) {
            let before = hand.view;
            self.drag(hand, size, shell);
            if hand.view == before {
                // The end of the axis.
                hand.next = None;
                return;
            }
            hand.next = Some(now() + SOON);
        }
        if let Some(next) = hand.next {
            shell.request_redraw_at(next);
        }
    }

    /// The pointer goes up. What is seen counts.
    pub(super) fn let_go(
        &self,
        hand: &mut Hand<T, B, R>,
        size: Size,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(drag) = hand.drag.take() else {
            return;
        };
        shell.request_redraw();
        if let Some(trial) = hand.trial.take() {
            hand.tried += 1;
            self.tell(Event::Change(trial.change), shell);
            return;
        }
        match drag.hold {
            Hold::Own(_) => {
                let plan = self.plan(hand.view, size);
                self.tell(self.touch(TouchKind::Release, hand, &plan), shell);
            }
            Hold::Now(_) => {
                let at = self.plan(hand.view, size).at(hand.at.x);
                self.seek(hand, at, true, shell);
            }
            Hold::View(_) if !drag.moved => {
                // A finger that only tapped.
                if let Some(key) = drag.drops {
                    self.choose(hand, HashSet::from([key]), shell);
                } else if drag.alone {
                    self.choose(hand, HashSet::new(), shell);
                }
            }
            Hold::Blocks { key, .. } | Hold::End { key, .. } if !drag.moved => {
                if let Some(key) = drag.drops {
                    let mut chosen = hand.chosen.clone();
                    chosen.remove(&key);
                    self.choose(hand, chosen, shell);
                } else if drag.alone {
                    // A click on one of several chosen blocks means only this one.
                    self.choose(hand, HashSet::from([key]), shell);
                }
            }
            _ => {}
        }
    }

    /// Puts back what is held, as if nothing had happened.
    pub(super) fn cancel(
        &self,
        hand: &mut Hand<T, B, R>,
        size: Size,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(drag) = hand.drag.take() else {
            return;
        };
        shell.request_redraw();
        if hand.trial.take().is_some() {
            hand.tried += 1;
            self.tell(Event::Try(None), shell);
        }
        match drag.hold {
            Hold::Own(_) => {
                let plan = self.plan(hand.view, size);
                self.tell(self.touch(TouchKind::Cancel, hand, &plan), shell);
            }
            Hold::Now(Some(was)) => self.seek(hand, was, true, shell),
            Hold::Frame { before, .. } => {
                self.choose(hand, before.into_iter().collect(), shell);
            }
            Hold::View(was) => self.show(hand, was, shell),
            _ => {}
        }
    }

    /// So many notches of the wheel.
    pub(super) fn wheel(
        &self,
        hand: &mut Hand<T, B, R>,
        size: Size,
        (x, y): (f32, f32),
        shell: &mut Shell<'_, Message>,
    ) {
        let plan = self.plan(hand.view, size);
        let axis = &self.own.axis;
        let zooms = hand.modifiers.command();
        let view = if zooms {
            let at = plan.at(hand.at.x.max(plan.names));
            plan.view.zoomed(0.8_f64.powf(y.into()), at, axis)
        } else if hand.at.x < plan.names || hand.modifiers.alt() {
            View {
                top: (plan.view.top - y * 40.0).clamp(0.0, plan.beyond()),
                ..plan.view
            }
        } else {
            // A wheel without a sideways axis scrolls sideways, too. Over the names it scrolls the
            // tracks.
            let by = if x == 0.0 { y } else { x };
            let by = -f64::from(by) * plan.view.span * 0.1;
            plan.view.shifted(by, axis)
        };
        self.show(hand, view, shell);
        // What is held goes along.
        if hand.holds() {
            self.drag(hand, size, shell);
        }
    }

    /// A finger goes down at `hand.at`. The second one ends what the first one did.
    pub(super) fn touches(
        &self,
        hand: &mut Hand<T, B, R>,
        size: Size,
        (finger, at): (Finger, Point),
        shell: &mut Shell<'_, Message>,
    ) {
        let offset = hand.at - at;
        match hand.first {
            None => {
                hand.first = Some((finger, hand.at, offset));
                self.press(hand, size, Some(finger), shell);
            }
            Some((first, place, _)) if hand.two.is_none() && first != finger => {
                if !matches!(
                    hand.drag.as_ref().map(|drag| &drag.hold),
                    Some(Hold::View(_))
                ) {
                    self.cancel(hand, size, shell);
                }
                hand.drag = None;
                hand.two = Some([(first, place), (finger, hand.at)]);
            }
            Some(_) => {}
        }
    }

    /// A finger moves. Two of them take hold of two places on the axis.
    pub(super) fn finger(
        &self,
        hand: &mut Hand<T, B, R>,
        size: Size,
        (finger, at): (Finger, Point),
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let Some((first, place, offset)) = &mut hand.first else {
            return false;
        };
        let at = at + *offset;
        if *first == finger {
            *place = at;
        }
        let Some(before) = hand.two else {
            if !hand.holds_with(Some(finger)) {
                return false;
            }
            hand.at = at;
            self.drag(hand, size, shell);
            return true;
        };
        let Some(one) = before.iter().position(|(id, _)| *id == finger) else {
            return false;
        };
        let mut after = before;
        after[one].1 = at;
        let middle = |two: &Two| (two[0].1.x + two[1].1.x) / 2.0;
        let far = |two: &Two| (two[0].1.x - two[1].1.x).abs().max(24.0);
        let plan = self.plan(hand.view, size);
        let axis = &self.own.axis;
        let held = plan.at(middle(&before));
        let by = f64::from(far(&before) / far(&after));
        let view = plan.view.zoomed(by, held, axis);
        // What was between them stays between them.
        let there = self.plan(view, size).at(middle(&after));
        let top = plan.view.top - (after[one].1.y - before[one].1.y) / 2.0;
        let view = View {
            top: top.clamp(0.0, plan.beyond()),
            ..view.shifted(held - there, axis)
        };
        hand.two = Some(after);
        self.show(hand, view, shell);
        true
    }

    /// A finger goes up, or is lost.
    pub(super) fn lifted(
        &self,
        hand: &mut Hand<T, B, R>,
        size: Size,
        finger: Finger,
        lost: bool,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let is_one = hand
            .two
            .is_some_and(|two| two.iter().any(|(id, _)| *id == finger));
        if is_one {
            hand.two = None;
            hand.first = None;
            return true;
        }
        if hand.first.is_none_or(|(first, ..)| first != finger) {
            return false;
        }
        hand.first = None;
        if lost {
            self.cancel(hand, size, shell);
        } else {
            self.let_go(hand, size, shell);
        }
        true
    }

    /// How the pointer looks.
    pub(super) fn looks(
        &self,
        hand: &Hand<T, B, R>,
        size: Size,
        at: Option<Point>,
    ) -> mouse::Interaction {
        use mouse::Interaction::{Copy, Grab, Grabbing, NotAllowed, Pointer, ResizingHorizontally};
        if self.own.on_event.is_none() {
            return mouse::Interaction::default();
        }
        if let Some(drag) = &hand.drag {
            return match &drag.hold {
                Hold::End { .. } | Hold::Now(_) => ResizingHorizontally,
                Hold::Blocks { .. } if drag.moved && hand.trial.is_none() => NotAllowed,
                Hold::Blocks { .. } if hand.copies() => Copy,
                Hold::Blocks { .. } | Hold::Bar(_) | Hold::View(_) => Grabbing,
                Hold::Switch { .. } => Pointer,
                Hold::Own(looks) => *looks,
                Hold::Frame { .. } | Hold::Still => mouse::Interaction::default(),
            };
        }
        let Some(at) = at else {
            return mouse::Interaction::default();
        };
        let plan = self.plan(hand.view, size);
        if let Some(looks) = self.own.owns.as_ref().and_then(|owns| owns(&plan, at)) {
            return looks;
        }
        match self.whereabouts(hand, &plan, at, false) {
            Where::Block(_, Some(_)) => ResizingHorizontally,
            Where::Block(_, None) | Where::Bar => Grab,
            Where::Head(_) | Where::Switch(..) | Where::Corner => Pointer,
            Where::Axis if self.own.now.is_some() => Pointer,
            _ => mouse::Interaction::default(),
        }
    }

    /// The height at which the sign beside a held block stands.
    pub(super) fn beside(plan: &Plan, place: Rectangle, size: f32) -> f32 {
        let above = place.y - 1.0 - size;
        if above > size / 2.0 {
            above
        } else {
            (place.y + place.height + GAP + size - 1.0).min(plan.size.height - size)
        }
    }
}
