//! What the pointer does with a board.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use iced_core::keyboard::Modifiers;
use iced_core::mouse::{self, Button};
use iced_core::time::{Duration, Instant};
use iced_core::touch::Finger;
use iced_core::{Font, Point, Rectangle, Shell, Size, Vector, text};
use iced_widget::graphics::geometry;

use super::change::{Guide, Magnets, stretched};
use super::pen::Drawn;
use super::view;
use super::widget::Surface;
use super::{Change, Deed, Event, Grip, Item, Placed, Plan, View};
use crate::clock::{Click, now};

/// Points that the mouse may shake before a click becomes a drag.
const SHAKE: f32 = 4.0;
/// The same for a finger.
const SHAKE_FINGER: f32 = 8.0;
/// Points from which a neighbour pulls.
const REACH: f32 = 6.0;
/// So near to a grip it is taken, with the mouse and with a finger.
const NEAR: [f32; 2] = [7.0, 16.0];
/// So near to a line it is pressed.
const THIN: f32 = 4.0;
/// The pen notes a point when it has gone so far.
const WAY: f32 = 1.5;
/// An item that is seen smaller than this has only the grip at its lower right corner.
const SMALL: f32 = 36.0;
/// This near to a side the board moves along.
const EDGE: f32 = 24.0;
/// It does so this often while the pointer rests there.
const SOON: Duration = Duration::from_millis(16);
/// How much of the board a notch of the wheel moves it, in points.
const NOTCH: f32 = 60.0;

/// What the pointer holds.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Hold<K> {
    /// Items, by the one below the pointer and the point of the board where it was taken.
    Items { key: K, at: Point },
    /// A grip of an item.
    Grip { key: K, grip: Grip, at: Point },
    /// A frame around items, from a point of the board, and what was chosen before.
    Frame { at: Point, before: Vec<K> },
    /// The pen. Its way is in the hand.
    Pen,
    /// The board itself, and what was in sight.
    View(Plan),
    /// The overview: what it showed, how far beside the middle it was taken, and what was in sight.
    Map {
        area: Rectangle,
        off: Vector,
        was: View,
    },
    /// Nothing that moves.
    Still,
}

pub(super) struct Drag<K> {
    pub hold: Hold<K>,
    pub start: Point,
    pub moved: bool,
    /// None is the mouse.
    finger: Option<Finger>,
    button: Button,
    /// Without a move this one is no longer chosen, or for a finger it is.
    turns: Option<K>,
    /// Without a move only what lies below the pointer stays chosen.
    alone: bool,
}

/// What letting go would do, and what pulls.
pub(super) struct Trial<K> {
    pub change: Change<K>,
    pub guides: Vec<Guide>,
}

/// Two fingers, where each of them is.
type Two = [(Finger, Point); 2];

pub(super) struct Hand<K> {
    /// Which board it is, so that another one at this place does not go on with it.
    pub who: String,
    pub focused: bool,
    /// The last thing was a key, so it is shown where the keys are.
    pub by_keys: bool,
    pub cursor: Option<K>,
    /// As the program knows them, or will after the messages that are under way.
    pub view: View,
    pub chosen: HashSet<K>,
    /// The view of the program that was answered already, and for which size.
    pub answered: Option<(View, Size)>,
    /// The program knew how large the pages are.
    pub knew: bool,
    /// The area that is shown as a whole, and the view that came of it. While that is in sight it goes
    /// along with the size of the board.
    pub fits: Option<(View, View)>,
    pub drag: Option<Drag<K>>,
    pub trial: Option<Trial<K>>,
    /// What the pen has drawn so far.
    pub drawn: Option<Drawn>,
    click: Option<Click>,
    /// Where the pointer is on the board.
    pub at: Point,
    /// Where the mouse is over the board, for the rulers.
    pub over: Option<Point>,
    pub modifiers: Modifiers,
    /// The first finger, where it is, and from where the event says it is to there, because of what is
    /// scrolled.
    first: Option<(Finger, Point, Vector)>,
    pub two: Option<Two>,
    /// When the board moves along the next time.
    next: Option<Instant>,
    /// How far the wheel has gone beyond the end of a page.
    pub turned: f32,
    /// The names as they fit, by what they depend on.
    pub fitted: RefCell<HashMap<u64, (String, f32)>>,
}

impl<K> Hand<K> {
    pub fn new(who: &str, view: View) -> Self {
        Self {
            who: who.to_owned(),
            focused: false,
            by_keys: false,
            cursor: None,
            view,
            chosen: HashSet::new(),
            answered: None,
            knew: false,
            fits: None,
            drag: None,
            trial: None,
            drawn: None,
            click: None,
            at: Point::ORIGIN,
            over: None,
            modifiers: Modifiers::empty(),
            first: None,
            two: None,
            next: None,
            turned: 0.0,
            fitted: RefCell::default(),
        }
    }

    /// Whether something is held, so that Escape puts it back.
    pub fn holds(&self) -> bool {
        self.drag.is_some()
    }

    pub fn holds_with(&self, finger: Option<Finger>) -> bool {
        self.drag.as_ref().is_some_and(|drag| drag.finger == finger)
    }

    pub fn holds_by(&self, button: Button) -> bool {
        self.drag
            .as_ref()
            .is_some_and(|drag| drag.finger.is_none() && drag.button == button)
    }
}

impl<K, Message, R> Surface<'_, K, Message, R>
where
    K: Clone + Eq + Hash + 'static,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    pub(super) fn plan(&self, view: View, size: Size) -> Plan {
        let whole = (self.whole, self.own.sheets.is_some());
        Plan::new(view, size, whole, self.own.zooms)
    }

    pub(super) fn number(&self, key: &K) -> Option<usize> {
        self.own.items.iter().position(|item| item.key == *key)
    }

    pub(super) fn tell(&self, event: Event<K>, shell: &mut Shell<'_, Message>) {
        if let Some(on_event) = &self.own.on_event {
            shell.publish(on_event(event));
        }
    }

    /// Tells the program what is in sight, when that is something else than before.
    pub(super) fn show(
        &self,
        hand: &mut Hand<K>,
        size: Size,
        view: View,
        shell: &mut Shell<'_, Message>,
    ) {
        self.shows_anew(hand, size, view, shell);
    }

    /// The same, and whether it is.
    pub(super) fn shows_anew(
        &self,
        hand: &mut Hand<K>,
        size: Size,
        view: View,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let plan = self.plan(view, size);
        // A wish that is seen like this already stays one.
        let is_new = plan != self.plan(hand.view, size);
        let view = plan.view();
        if is_new {
            hand.view = view;
            self.tell(Event::View(view), shell);
            shell.request_redraw();
        }
        is_new
    }

    pub(super) fn choose(
        &self,
        hand: &mut Hand<K>,
        chosen: HashSet<K>,
        shell: &mut Shell<'_, Message>,
    ) {
        if chosen == hand.chosen {
            return;
        }
        let keys = self.own.items.iter().map(|item| &item.key);
        let keys = keys.filter(|key| chosen.contains(key)).cloned();
        self.tell(Event::Choose(keys.collect()), shell);
        hand.chosen = chosen;
        shell.request_redraw();
    }

    /// The topmost item at a point of the board. One that is chosen is held also where it is clear.
    pub(super) fn item_at(&self, hand: &Hand<K>, plan: &Plan, at: Point) -> Option<usize> {
        let near = THIN / plan.zoom;
        let covers = |item: &Item<'_, K>| {
            item.covers(at, near)
                || item.points.is_empty()
                    && hand.chosen.contains(&item.key)
                    && item.holds(item.place, at)
        };
        let items = self.own.items.iter();
        items
            .rev()
            .position(covers)
            .map(|from_top| self.own.items.len() - 1 - from_top)
    }

    /// The only chosen item, which has grips.
    pub(super) fn gripped(&self, hand: &Hand<K>) -> Option<usize> {
        let is_fixed = self.own.on_event.is_none() || self.own.sheets.is_some();
        if is_fixed || hand.chosen.len() != 1 {
            return None;
        }
        hand.chosen.iter().next().and_then(|key| self.number(key))
    }

    /// The grips of an item that is seen there, each with its place.
    pub(super) fn grips(item: &Item<'_, K>, place: Rectangle, plan: &Plan) -> Vec<(Grip, Point)> {
        if let [from, to] = item.points[..] {
            return vec![(Grip::To, plan.point(to)), (Grip::From, plan.point(from))];
        }
        let grips = Self::corners(place).iter();
        grips.map(|grip| (*grip, grip.point(place))).collect()
    }

    fn corners(place: Rectangle) -> &'static [Grip] {
        let short = place.width.min(place.height);
        if short < SMALL {
            &Grip::ALL[..1]
        } else {
            &Grip::ALL
        }
    }

    fn grip_at(&self, hand: &Hand<K>, plan: &Plan, by_finger: bool) -> Option<(usize, Grip)> {
        let number = self.gripped(hand)?;
        let item = &self.own.items[number];
        let near = NEAR[usize::from(by_finger)];
        let grips = Self::grips(item, plan.place(item.place), plan).into_iter();
        let grips = grips.map(|(grip, at)| (grip, at.distance(hand.at)));
        let (best, far) = grips.min_by(|one, two| one.1.total_cmp(&two.1))?;
        (far <= near).then_some((number, best))
    }

    /// The pointer goes down at `hand.at`, with a finger or without.
    pub(super) fn press(
        &self,
        hand: &mut Hand<K>,
        size: Size,
        (finger, button): (Option<Finger>, Button),
        shell: &mut Shell<'_, Message>,
    ) {
        let plan = self.plan(hand.view, size);
        hand.by_keys = false;
        let mut drag = Drag {
            hold: Hold::Still,
            start: hand.at,
            moved: false,
            finger,
            button,
            turns: None,
            alone: false,
        };
        if button == Button::Middle {
            drag.hold = Hold::View(plan);
            hand.drag = Some(drag);
            return;
        }
        if self.is_on_ruler(hand.at) {
            hand.drag = Some(drag);
            return;
        }
        let click = Click::new(hand.at, Button::Left, hand.click);
        hand.click = Some(click);
        let more = hand.modifiers.command() || hand.modifiers.shift();
        // Who pulls a page twice in a row opens nothing.
        let is_sheet = self.own.sheets.is_some();
        let twice = click.is_double && !more && !is_sheet;
        let at = plan.at(hand.at);
        if let Some(map) = self.map(&plan).filter(|map| map.place.contains(hand.at)) {
            // Taken in what is in sight, that does not jump.
            let there = map.at(hand.at);
            let seen = plan.seen();
            let off = if seen.contains(there) {
                plan.middle - there
            } else {
                Vector::ZERO
            };
            drag.hold = Hold::Map {
                area: map.of,
                off,
                was: hand.view,
            };
            drag.moved = true;
            hand.drag = Some(drag);
            self.drag(hand, size, shell);
            return;
        }
        let grip = self.grip_at(hand, &plan, finger.is_some());
        if let Some((number, grip)) = grip.filter(|_| !more && !twice) {
            let key = self.own.items[number].key.clone();
            drag.hold = Hold::Grip { key, grip, at };
            hand.drag = Some(drag);
            return;
        }
        if self.own.pen.is_some() {
            drag.hold = Hold::Pen;
            hand.drawn = Some(Drawn::new(at, hand.modifiers.shift()));
            hand.drag = Some(drag);
            shell.request_redraw();
            return;
        }
        // A finger moves the board, unless it lies on what is chosen already.
        let pans = finger.is_some() || is_sheet;
        let mut chosen = None;
        if let Some(number) = self.item_at(hand, &plan, at) {
            let key = self.own.items[number].key.clone();
            hand.cursor = Some(key.clone());
            let known = hand.chosen.contains(&key);
            if twice {
                chosen = Some(HashSet::from([key.clone()]));
                let item = Some(key);
                self.tell(Event::Open { item, at }, shell);
            } else if pans && (!known || is_sheet) {
                // It is chosen when the finger goes up without having moved.
                drag.hold = Hold::View(plan);
                drag.turns = Some(key);
            } else {
                match (known, more) {
                    (true, true) => drag.turns = Some(key.clone()),
                    (true, false) => drag.alone = true,
                    (false, true) => {
                        let mut all = hand.chosen.clone();
                        all.insert(key.clone());
                        chosen = Some(all);
                    }
                    (false, false) => chosen = Some(HashSet::from([key.clone()])),
                }
                drag.hold = Hold::Items { key, at };
            }
        } else if twice {
            self.tell(Event::Open { item: None, at }, shell);
        } else if pans {
            drag.hold = Hold::View(plan);
            drag.alone = !is_sheet;
        } else {
            let before = hand.chosen.iter().cloned().collect();
            if !more {
                chosen = Some(HashSet::new());
            }
            drag.hold = Hold::Frame { at, before };
            drag.alone = !more;
        }
        if let Some(chosen) = chosen {
            self.choose(hand, chosen, shell);
        }
        hand.drag = Some(drag);
    }

    /// The other button goes down.
    pub(super) fn other(
        &self,
        hand: &mut Hand<K>,
        size: Size,
        corner: Vector,
        shell: &mut Shell<'_, Message>,
    ) {
        let plan = self.plan(hand.view, size);
        hand.by_keys = false;
        if self
            .map(&plan)
            .is_some_and(|map| map.place.contains(hand.at))
        {
            return;
        }
        let at = plan.at(hand.at);
        let item = self.item_at(hand, &plan, at);
        let item = item.map(|number| &self.own.items[number].key);
        if let Some(key) = item {
            hand.cursor = Some(key.clone());
            if !hand.chosen.contains(key) {
                self.choose(hand, HashSet::from([key.clone()]), shell);
            }
        }
        let place = hand.at + corner;
        let item = item.cloned();
        self.tell(Event::Menu { item, at, place }, shell);
    }

    /// The pointer is at `hand.at` now, or the board has moved below it.
    pub(super) fn drag(&self, hand: &mut Hand<K>, size: Size, shell: &mut Shell<'_, Message>) {
        let Some(drag) = &mut hand.drag else {
            return;
        };
        if !drag.moved {
            let shake = if drag.finger.is_some() {
                SHAKE_FINGER
            } else {
                SHAKE
            };
            if drag.start.distance(hand.at) < shake {
                return;
            }
            drag.moved = true;
        }
        let hold = drag.hold.clone();
        let from_start = hand.at - drag.start;
        self.along(hand, size, &hold, shell);
        let plan = self.plan(hand.view, size);
        let at = plan.at(hand.at);
        match hold {
            Hold::View(was) => {
                let there = was.shifted(from_start * -1.0);
                self.show(hand, size, there, shell);
            }
            Hold::Map { area, off, .. } => {
                let there = self.map_of(area, size).at(hand.at) + off;
                let zoom = plan.zoom;
                let there = View::At {
                    middle: there,
                    zoom,
                };
                self.show(hand, size, there, shell);
            }
            Hold::Items { key, at: from } => {
                let trial = self.moves(hand, &plan, &key, at - from);
                hand.trial = trial;
                shell.request_redraw();
            }
            Hold::Grip {
                key,
                grip,
                at: from,
            } => {
                let trial = self.sizes(hand, &plan, &key, (grip, at - from));
                hand.trial = trial;
                shell.request_redraw();
            }
            Hold::Frame { at: from, before } => {
                let frame = between(from, at);
                let alone = hand.drag.as_ref().is_some_and(|drag| drag.alone);
                let items = self.own.items.iter();
                let touched = items.filter(|item| item.place.intersects(&frame));
                let touched = touched.map(|item| item.key.clone());
                let before = before.into_iter().filter(|_| !alone);
                let chosen = touched.chain(before).collect();
                self.choose(hand, chosen, shell);
                shell.request_redraw();
            }
            Hold::Pen => {
                if let Some(drawn) = &mut hand.drawn {
                    drawn.is_even = hand.modifiers.shift();
                    let last = drawn.points.last();
                    if last.is_none_or(|last| last.distance(at) * plan.zoom >= WAY) {
                        drawn.points.push(at);
                    }
                }
                shell.request_redraw();
            }
            Hold::Still => {}
        }
    }

    /// An item in another place. A line goes there with all its points.
    fn placed(item: &Item<'_, K>, place: Rectangle) -> Placed<K> {
        Placed {
            item: item.key.clone(),
            place,
            points: stretched(&item.points, item.place, place),
        }
    }

    /// A line with one end somewhere else.
    fn bent(item: &Item<'_, K>, grip: Grip, to: Point) -> Placed<K> {
        let mut points = item.points.clone();
        let end = if grip == Grip::From {
            points.first_mut()
        } else {
            points.last_mut()
        };
        if let Some(end) = end {
            *end = to;
        }
        Placed {
            item: item.key.clone(),
            place: view::spanned(&points),
            points,
        }
    }

    fn magnets<'m>(
        &self,
        hand: &Hand<K>,
        plan: &Plan,
        others: &'m mut Vec<Rectangle>,
        stays: impl Fn(&K) -> bool,
    ) -> Magnets<'m> {
        let seen = plan.seen();
        let items = self.own.items.iter();
        let items = items.filter(|item| stays(&item.key) && item.place.intersects(&seen));
        others.extend(items.map(|item| item.place));
        Magnets {
            others,
            grid: self.own.grid,
            reach: REACH / plan.zoom,
            off: !self.own.snapping || hand.modifiers.alt(),
        }
    }

    /// What comes of the way that the pen went.
    pub(super) fn sketch(&self, drawn: &Drawn) -> Option<Item<'_, K>> {
        let item = self.own.pen.as_ref().and_then(|pen| pen(drawn))?;
        item.is_sane().then_some(item)
    }

    fn allowed(&self, change: Change<K>) -> Option<Change<K>> {
        let mut change = match &self.own.rule {
            Some(rule) => rule(change)?,
            None => change,
        };
        change.items.retain(|placed| view::is_sane(placed.place));
        (!change.items.is_empty()).then_some(change)
    }

    /// What it would do to drag the chosen items so far.
    fn moves(&self, hand: &Hand<K>, plan: &Plan, key: &K, by: Vector) -> Option<Trial<K>> {
        let held = self.own.items[self.number(key)?].place;
        let goes = |one: &K| hand.chosen.contains(one) || one == key;
        let items = self.own.items.iter().filter(|item| goes(&item.key));
        let all = view::around(items.clone().map(|item| item.place))?;
        let mut others = Vec::new();
        let magnets = self.magnets(hand, plan, &mut others, |one| !goes(one));
        let by = magnets.moves(by, held, all);
        let items = items.map(|item| Self::placed(item, item.place + by));
        let change = self.allowed(Change {
            deed: Deed::Move,
            held: key.clone(),
            items: items.collect(),
        })?;
        let all = view::around(change.items.iter().map(|placed| placed.place))?;
        let guides = magnets.guides(all);
        Some(Trial { change, guides })
    }

    /// What it would do to drag a grip so far.
    fn sizes(
        &self,
        hand: &Hand<K>,
        plan: &Plan,
        key: &K,
        (grip, by): (Grip, Vector),
    ) -> Option<Trial<K>> {
        let item = &self.own.items[self.number(key)?];
        let mut others = Vec::new();
        let magnets = self.magnets(hand, plan, &mut others, |one| one != key);
        let placed = match (&item.points[..], grip) {
            ([from, to], Grip::From | Grip::To) => {
                let (end, other) = if grip == Grip::From {
                    (*from, *to)
                } else {
                    (*to, *from)
                };
                let there = if hand.modifiers.shift() {
                    let way = Drawn {
                        points: vec![other, end + by],
                        ..Drawn::new(other, true)
                    };
                    way.ends()[1]
                } else {
                    magnets.point(end + by)
                };
                Self::bent(item, grip, there)
            }
            _ => Self::placed(item, magnets.sized(item.place, grip, by, self.own.least)),
        };
        let change = self.allowed(Change {
            deed: Deed::Size(grip),
            held: key.clone(),
            items: vec![placed],
        })?;
        let guides = change.items.first().map(|one| magnets.guides(one.place));
        let guides = guides.unwrap_or_default();
        Some(Trial { change, guides })
    }

    /// The same by a key: at once, and without a neighbour that pulls.
    pub(super) fn nudge(
        &self,
        key: &K,
        chosen: &HashSet<K>,
        (deed, by): (Deed, Vector),
        shell: &mut Shell<'_, Message>,
    ) {
        let goes = |one: &K| match deed {
            Deed::Move => one == key || chosen.contains(key) && chosen.contains(one),
            Deed::Size(_) => one == key,
        };
        let magnets = Magnets {
            others: &[],
            grid: 0.0,
            reach: 0.0,
            off: true,
        };
        let items = self.own.items.iter().filter(|item| goes(&item.key));
        let items = items.map(|item| match (deed, &item.points[..]) {
            (Deed::Move, _) => Self::placed(item, item.place + by),
            (Deed::Size(_), [_, to]) => Self::bent(item, Grip::To, *to + by),
            (Deed::Size(grip), _) => {
                Self::placed(item, magnets.sized(item.place, grip, by, self.own.least))
            }
        });
        let change = self.allowed(Change {
            deed,
            held: key.clone(),
            items: items.collect(),
        });
        if let Some(change) = change {
            self.tell(Event::Change(change), shell);
        }
    }

    /// How far the board moves along because the pointer is near to a side.
    fn beyond(hold: &Hold<K>, at: Point, size: Size) -> Vector {
        if !matches!(
            hold,
            Hold::Items { .. } | Hold::Grip { .. } | Hold::Frame { .. } | Hold::Pen
        ) {
            return Vector::ZERO;
        }
        let one = |at: f32, size: f32| {
            let edge = EDGE.min(size / 4.0);
            let by = (at - (size - edge)).max(0.0) - (edge - at).max(0.0);
            by.clamp(-2.0 * EDGE, 2.0 * EDGE) * 0.4
        };
        Vector::new(one(at.x, size.width), one(at.y, size.height))
    }

    fn along(
        &self,
        hand: &mut Hand<K>,
        size: Size,
        hold: &Hold<K>,
        shell: &mut Shell<'_, Message>,
    ) {
        let by = Self::beyond(hold, hand.at, size);
        if by != Vector::ZERO {
            let there = self.plan(hand.view, size).shifted(by);
            self.show(hand, size, there, shell);
        }
    }

    /// A new picture is there. At the sides the board goes on while the pointer rests.
    pub(super) fn goes_on(&self, hand: &mut Hand<K>, size: Size, shell: &mut Shell<'_, Message>) {
        let moved = hand.drag.as_ref().filter(|drag| drag.moved);
        let by = moved.map(|drag| Self::beyond(&drag.hold, hand.at, size));
        if by.is_none_or(|by| by == Vector::ZERO) {
            hand.next = None;
            return;
        }
        if hand.next.is_none_or(|next| next <= now()) {
            let before = hand.view;
            self.drag(hand, size, shell);
            if hand.view == before {
                // Nothing more is there.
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
    pub(super) fn let_go(&self, hand: &mut Hand<K>, shell: &mut Shell<'_, Message>) {
        let Some(drag) = hand.drag.take() else {
            return;
        };
        shell.request_redraw();
        if let Some(trial) = hand.trial.take() {
            self.tell(Event::Change(trial.change), shell);
            return;
        }
        if let Some(drawn) = hand.drawn.take() {
            if self.sketch(&drawn).is_some() {
                self.tell(Event::Draw(drawn), shell);
            }
            return;
        }
        if drag.moved {
            return;
        }
        match (drag.hold, drag.turns) {
            // A finger that only tapped.
            (Hold::View(_), Some(key)) => self.choose(hand, HashSet::from([key]), shell),
            (Hold::View(_), None) if drag.alone => self.choose(hand, HashSet::new(), shell),
            (Hold::Items { .. }, Some(key)) => {
                let mut chosen = hand.chosen.clone();
                chosen.remove(&key);
                self.choose(hand, chosen, shell);
            }
            // A click on one of several chosen items means only this one.
            (Hold::Items { key, .. }, None) if drag.alone => {
                self.choose(hand, HashSet::from([key]), shell);
            }
            _ => {}
        }
    }

    /// Puts back what is held, as if nothing had happened.
    pub(super) fn cancel(&self, hand: &mut Hand<K>, size: Size, shell: &mut Shell<'_, Message>) {
        let Some(drag) = hand.drag.take() else {
            return;
        };
        shell.request_redraw();
        hand.trial = None;
        hand.drawn = None;
        match drag.hold {
            Hold::Frame { before, .. } => {
                self.choose(hand, before.into_iter().collect(), shell);
            }
            Hold::View(was) => self.show(hand, size, was.view(), shell),
            Hold::Map { was, .. } => self.show(hand, size, was, shell),
            _ => {}
        }
    }

    /// So many notches of the wheel.
    pub(super) fn wheel(
        &self,
        hand: &mut Hand<K>,
        size: Size,
        (x, y): (f32, f32),
        shell: &mut Shell<'_, Message>,
    ) {
        let plan = self.plan(hand.view, size);
        let view = if hand.modifiers.command() {
            plan.zoomed(1.25_f32.powf(y), hand.at, self.own.zooms)
        } else {
            // A wheel without a sideways axis goes sideways with Shift.
            let (x, y) = if hand.modifiers.shift() && x == 0.0 {
                (y, 0.0)
            } else {
                (x, y)
            };
            plan.shifted(Vector::new(-x, -y) * NOTCH)
        };
        let is_plain = hand.modifiers.is_empty() && !hand.holds();
        let moves = self.shows_anew(hand, size, view, shell);
        if self.own.sheets.is_some() && is_plain {
            if moves {
                hand.turned = 0.0;
            } else {
                self.wheel_turns(hand, y, shell);
            }
        }
        // What is held goes along.
        if let Some(Hold::View(was)) = hand.drag.as_mut().map(|drag| &mut drag.hold) {
            *was = self.plan(hand.view, size);
            if let Some(drag) = &mut hand.drag {
                drag.start = hand.at;
            }
        } else if hand.holds() {
            self.drag(hand, size, shell);
        }
    }

    /// A finger goes down at `hand.at`. The second one ends what the first one did.
    pub(super) fn touches(
        &self,
        hand: &mut Hand<K>,
        size: Size,
        (finger, at): (Finger, Point),
        shell: &mut Shell<'_, Message>,
    ) {
        let offset = hand.at - at;
        match hand.first {
            None => {
                hand.first = Some((finger, hand.at, offset));
                self.press(hand, size, (Some(finger), Button::Left), shell);
            }
            Some((first, place, _)) if hand.two.is_none() && first != finger => {
                let pans = hand.drag.as_ref();
                if !pans.is_some_and(|drag| matches!(drag.hold, Hold::View(_))) {
                    self.cancel(hand, size, shell);
                }
                hand.drag = None;
                hand.two = Some([(first, place), (finger, hand.at)]);
            }
            Some(_) => {}
        }
    }

    /// A finger moves. Two of them take hold of two points of the board.
    pub(super) fn finger(
        &self,
        hand: &mut Hand<K>,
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
        let middle = |two: &Two| {
            let [one, other] = [two[0].1, two[1].1];
            Point::new((one.x + other.x) / 2.0, (one.y + other.y) / 2.0)
        };
        let far = |two: &Two| two[0].1.distance(two[1].1).max(24.0);
        let plan = self.plan(hand.view, size);
        let by = far(&after) / far(&before);
        let view = plan.zoomed(by, middle(&before), self.own.zooms);
        // What was between them stays between them.
        let there = self.plan(view, size);
        let view = there.shifted(middle(&before) - middle(&after));
        hand.two = Some(after);
        self.show(hand, size, view, shell);
        true
    }

    /// A finger goes up, or is lost.
    pub(super) fn lifted(
        &self,
        hand: &mut Hand<K>,
        size: Size,
        (finger, lost): (Finger, bool),
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let is_one = |two: Two| two.iter().any(|(id, _)| *id == finger);
        if hand.two.is_some_and(is_one) {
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
            self.let_go(hand, shell);
        }
        true
    }

    /// How the pointer looks.
    pub(super) fn looks(
        &self,
        hand: &Hand<K>,
        size: Size,
        at: Option<Point>,
    ) -> mouse::Interaction {
        use mouse::Interaction;
        if self.own.on_event.is_none() {
            return Interaction::default();
        }
        if let Some(drag) = &hand.drag {
            return match &drag.hold {
                Hold::Pen => Interaction::Crosshair,
                Hold::Items { .. } if drag.moved && hand.trial.is_none() => Interaction::NotAllowed,
                Hold::Items { .. } | Hold::View(_) | Hold::Map { .. } if drag.moved => {
                    Interaction::Grabbing
                }
                Hold::Grip { grip, .. } => grip.looks(),
                _ => Interaction::default(),
            };
        }
        let Some(at) = at else {
            return Interaction::default();
        };
        let plan = self.plan(hand.view, size);
        if self.is_on_ruler(at) {
            return Interaction::default();
        }
        if self.map(&plan).is_some_and(|map| map.place.contains(at)) {
            return Interaction::Pointer;
        }
        let number = self.gripped(hand);
        let grip = number.and_then(|number| {
            let item = &self.own.items[number];
            let mut grips = Self::grips(item, plan.place(item.place), &plan).into_iter();
            grips.find(|(_, there)| there.distance(at) <= NEAR[0])
        });
        if let Some((grip, _)) = grip {
            return grip.looks();
        }
        if self.own.pen.is_some() {
            return Interaction::Crosshair;
        }
        if self.item_at(hand, &plan, plan.at(at)).is_some() {
            Interaction::Grab
        } else {
            Interaction::default()
        }
    }
}

/// The area between two corners.
pub(super) fn between(one: Point, other: Point) -> Rectangle {
    let corner = Point::new(one.x.min(other.x), one.y.min(other.y));
    let size = Size::new((one.x - other.x).abs(), (one.y - other.y).abs());
    Rectangle::new(corner, size)
}
