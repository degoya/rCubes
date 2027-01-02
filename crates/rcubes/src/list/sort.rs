//! Rows that are moved, with the pointer, a finger or the keyboard.

use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::{Duration, Instant};

use iced_core::alignment::Vertical;
use iced_core::keyboard::{self, Key as Pressed, Modifiers, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::text::{self, Paragraph};
use iced_core::widget::Operation;
use iced_core::{
    Border, Color, Event as Input, Font, Pixels, Point, Rectangle, Shell, Size, Theme, renderer,
    touch::{self, Finger},
    window,
};

use super::hand::{Places, Slot, State};
use super::place::{Gap, Place};
use super::{Event, List};
use crate::carry::{Effect, Here, Report};
use crate::icon::Icon;
use crate::text::{Cut, shorten};

mod nest;

pub(crate) use nest::Nested;

/// How far the pointer slips in a click before the row is dragged.
pub(crate) const SLIP: f32 = 5.0;
/// A finger that rests so long on a row takes it.
pub(crate) const REST: Duration = Duration::from_millis(500);
/// A handle, see `Pressed`, is held a little shorter, whatever holds it.
const HOLD: Duration = Duration::from_millis(400);
/// How near to an edge the list scrolls, and how many dots in a second at the very edge.
const EDGE: f32 = 56.0;
const SPEED: f32 = 900.0;
/// The most letters of a name at the pointer.
const LETTERS: usize = 40;

/// What is in the hand on its way from one list to another. The program keeps it from
/// [`Event::Take`] on, or makes one of its own for what does not come from a list, and forgets it
/// with [`Event::Move`], [`Event::Put`] and [`Event::LetGo`]. As long as a list is in the view that
/// takes it, that one notices when it is let go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hand {
    name: String,
    /// The list it comes from, 0 for none.
    from: u64,
    /// It was cut with the keyboard and waits to be put somewhere.
    by_keys: bool,
    /// What holds it, when that is no mouse.
    finger: Option<Finger>,
    /// It stays in the hand when the window is left, see `look::Drag::goes_on`.
    stays: bool,
    icon: Option<Icon>,
    count: usize,
    /// What may be done with it, the usual first. Empty when nobody has said that.
    effects: Vec<Effect>,
    /// The program wants no words at the pointer, see `look::Drag::no_words`.
    quiet: bool,
}

impl Hand {
    /// Something with this name that the pointer drags. The name stands beside it.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            from: 0,
            by_keys: false,
            finger: None,
            stays: false,
            icon: None,
            count: 1,
            effects: Vec::new(),
            quiet: false,
        }
    }

    /// A picture of what it is, for the sign at the pointer. What letting go does has a picture of its own, and
    /// that goes before this one.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// How many things it is. Out of a list it has the number of the rows already.
    #[must_use]
    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    /// What may be done with it, the usual first. With the keys of the system for the others somebody gets
    /// those, see [`Effect::asked`]. A goal can do [less](super::Goal::effects).
    #[must_use]
    pub fn effects(mut self, effects: impl IntoIterator<Item = Effect>) -> Self {
        self.effects = effects.into_iter().collect();
        self
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn how_many(&self) -> usize {
        self.count
    }

    pub(crate) fn picture(&self) -> Option<Icon> {
        self.icon
    }

    pub(crate) fn is_quiet(&self) -> bool {
        self.quiet
    }

    pub(crate) fn may(&self) -> &[Effect] {
        &self.effects
    }

    /// Out of the control with this number, by the keyboard or by whatever holds it.
    pub(crate) fn out_of(from: u64, name: String, by_keys: bool, finger: Option<Finger>) -> Self {
        Self {
            from,
            by_keys,
            finger,
            ..Self::new(name)
        }
    }

    /// The number of what it comes from, 0 for none.
    pub(crate) fn from(&self) -> u64 {
        self.from
    }

    /// Whether it was cut with the keyboard and waits.
    pub(crate) fn is_cut(&self) -> bool {
        self.by_keys
    }

    /// What holds it, when that is no mouse.
    pub(crate) fn finger(&self) -> Option<Finger> {
        self.finger
    }

    /// Whether whoever holds it lets go now.
    pub(crate) fn is_let_go(&self, event: &Input) -> bool {
        match event {
            Input::Window(window::Event::Unfocused) => !self.stays,
            Input::Mouse(mouse::Event::ButtonReleased(Button::Left)) => self.finger.is_none(),
            Input::Touch(
                touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
            ) => self.finger.is_none_or(|holder| holder == *id),
            _ => false,
        }
    }
}

type Words<'a, Key> = Rc<dyn Fn(&[Key], &Place<Key>) -> String + 'a>;

/// What a list does with rows that are moved.
pub(crate) struct Moves<'a, Key> {
    /// They can go to another place in it.
    pub sorts: bool,
    /// They can go elsewhere, and what is in the hand now.
    pub gives: Option<Option<&'a Hand>>,
    /// It takes what is in the hand.
    pub takes: Option<&'a Hand>,
    pub words: Option<Words<'a, Key>>,
    /// They are the rows of a tree, which go into each other.
    pub nested: Option<Nested<'a, Key>>,
}

impl<Key> Default for Moves<'_, Key> {
    fn default() -> Self {
        Self {
            sorts: false,
            gives: None,
            takes: None,
            words: None,
            nested: None,
        }
    }
}

impl<Key> Clone for Moves<'_, Key> {
    fn clone(&self) -> Self {
        Self {
            words: self.words.clone(),
            nested: self.nested.clone(),
            ..*self
        }
    }
}

/// The rows of this list that are in the hand.
pub(super) struct Carried<Key> {
    keys: Vec<Key>,
    /// Their numbers.
    rows: Vec<usize>,
    /// The same, to find one.
    all: BTreeSet<Key>,
    /// Where the first and the last one are, of how many rows of the list.
    ends: (usize, usize),
    len: usize,
}

/// What of a list's state is about moving rows.
pub(super) struct Sort<Key> {
    /// In the hand of the pointer or a finger.
    pub carried: Option<Carried<Key>>,
    /// Cut with the keyboard. It counts as long as the program has the hand.
    cut: Option<Carried<Key>>,
    /// The hand is empty. If the program does not know that by the next picture, it is told.
    ends: bool,
    scrolled: Option<Instant>,
    /// Where it was picked up, until the hand has moved from there: at an edge the list would else scroll it
    /// away from under a hand that only holds it.
    still: Option<Point>,
    /// Since when a finger rests on a row, or a handle is held.
    pub rests: Option<Instant>,
    opens: nest::Rest<Key>,
    /// Where the finger is that holds something, because the pointer may be at another one.
    at: Option<mouse::Cursor>,
    /// Where the hand was with the last event.
    hand_at: mouse::Cursor,
    /// A sign at the pointer shows what is in the hand.
    signed: bool,
}

impl<Key> Default for Sort<Key> {
    fn default() -> Self {
        Self {
            carried: None,
            cut: None,
            ends: false,
            scrolled: None,
            still: None,
            rests: None,
            opens: None,
            at: None,
            hand_at: mouse::Cursor::Unavailable,
            signed: false,
        }
    }
}

/// How fast the list goes on by itself, in dots in a second.
fn pull(cursor: mouse::Cursor, view: Rectangle) -> f32 {
    let Some(at) = cursor.land().position() else {
        return 0.0;
    };
    let edge = EDGE.min(view.height / 4.0).max(1.0);
    let up = (view.y + edge - at.y) / edge;
    let down = (at.y - (view.y + view.height - edge)) / edge;
    SPEED * (down.clamp(0.0, 1.0) - up.clamp(0.0, 1.0))
}

impl<Key, Message, R> List<'_, Key, Message, R>
where
    Key: Ord + Clone + 'static,
    R: iced_core::Renderer,
{
    /// Whether rows can be dragged at all.
    pub(super) fn drags(&self) -> bool {
        self.on_event.is_some() && (self.moves.sorts || self.moves.gives.is_some())
    }

    /// What the keyboard moves.
    fn all_chosen(&self) -> BTreeSet<Key> {
        if self.look.drag.alone {
            self.chosen.cursor().cloned().into_iter().collect()
        } else {
            self.chosen.among(&self.keys).into_iter().collect()
        }
    }

    /// Where the rows are, with the room below them where a drop counts.
    fn field(&self, places: &Places) -> Rectangle {
        Rectangle {
            height: places.rows.height + self.look.drag.below,
            ..places.rows
        }
    }

    /// What the pointer brings from elsewhere.
    pub(super) fn guest(&self) -> Option<&Hand> {
        let is_guest = |hand: &&Hand| !hand.by_keys && hand.from != self.who;
        self.moves.takes.filter(is_guest)
    }

    /// Whether the program thinks that the pointer has something in the hand.
    fn is_full(&self) -> bool {
        let gives = self.moves.gives.flatten();
        gives.or(self.moves.takes).is_some_and(|hand| !hand.by_keys)
    }

    /// Whether something is dragged here, so that no row is under the pointer.
    pub(super) fn is_busy(&self, state: &State<Key>) -> bool {
        state.sort.carried.is_some() || self.guest().is_some()
    }

    /// Whether Escape puts something back.
    pub(super) fn holds(&self, state: &State<Key>) -> bool {
        self.is_busy(state) || state.focused && self.cut().is_some()
    }

    /// Where the hand is: where its finger is, when another one moves, too.
    pub(super) fn follow(
        &self,
        state: &mut State<Key>,
        event: &Input,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) -> mouse::Cursor {
        if matches!(event, Input::Mouse(_)) {
            return cursor;
        }
        if self.guest().is_some() && state.sort.carried.is_none() {
            // Whoever brings something counts, and no finger that was here before.
            state.touch = None;
        }
        let of = match event {
            Input::Touch(
                touch::Event::FingerPressed { id, position }
                | touch::Event::FingerMoved { id, position }
                | touch::Event::FingerLifted { id, position }
                | touch::Event::FingerLost { id, position },
            ) => Some((*id, *position)),
            _ => None,
        };
        if let Some(touch) = &mut state.touch {
            if let Some((_, position)) = of.filter(|(id, _)| *id == touch.finger) {
                touch.seen = position;
            }
            let at = touch.seen + touch.moved + (viewport.position() - Point::ORIGIN);
            state.sort.at = Some(if viewport.contains(at) {
                mouse::Cursor::Available(at)
            } else {
                // As with the pointer: what is out of sight takes nothing.
                mouse::Cursor::Levitating(at)
            });
        } else if let Some(holder) = self.guest().and_then(|hand| hand.finger) {
            // Nobody knows how far a list is scrolled in which it did not go down.
            if of.is_some_and(|(id, _)| id == holder) {
                state.sort.at = Some(cursor);
            }
        } else {
            state.sort.at = None;
        }
        state.sort.at.unwrap_or(cursor)
    }

    /// The same, to draw it.
    pub(super) fn pointer(&self, state: &State<Key>, cursor: mouse::Cursor) -> mouse::Cursor {
        let at = state.sort.at.filter(|_| self.is_busy(state));
        at.unwrap_or(cursor)
    }

    /// The hand that the keyboard filled, whoever it is that gives or takes.
    fn cut(&self) -> Option<&Hand> {
        let gives = self.moves.gives.flatten();
        gives.or(self.moves.takes).filter(|hand| hand.by_keys)
    }

    fn gap(&self, places: &Places, cursor: mouse::Cursor) -> Option<Gap> {
        let at = cursor.position_over(self.field(places))?;
        if !places.rows.contains(at) {
            return self.plan().end();
        }
        let line = f64::from(self.look.below());
        self.plan().gap_at(places.inside(at.y), line)
    }

    /// The handle at a place, which another one can be let go on.
    fn goal(&self, places: &Places, cursor: mouse::Cursor) -> Option<usize> {
        let at = cursor.position_over(places.rows)?;
        self.row_at(places, at).filter(|row| self.is_handle(*row))
    }

    /// Whether a row is in the hand, and whether it is the handle that the hand is on.
    pub(super) fn in_hand(
        &self,
        state: &State<Key>,
        places: &Places,
        cursor: mouse::Cursor,
    ) -> (Option<usize>, Option<usize>) {
        let carried = state.sort.carried.as_ref();
        if self.moves.nested.is_some() {
            let into = carried.and_then(|carried| self.goes_into(carried, places, cursor));
            return (None, into);
        }
        carried
            .filter(|_| self.pressed.is_some())
            .map_or((None, None), |carried| {
                (Some(carried.ends.0), self.goal(places, cursor))
            })
    }

    /// Tells that a handle takes the place of another one: moved down it stands behind that one, moved up
    /// before it.
    fn let_go_on(
        &self,
        state: &mut State<Key>,
        carried: Carried<Key>,
        goal: usize,
        shell: &mut Shell<'_, Message>,
    ) {
        let own = carried.ends.0;
        let Some(other) = self.keys.get(goal).filter(|_| goal != own) else {
            return;
        };
        state.top = None;
        let place = if goal > own {
            Place::After(other)
        } else {
            Place::Before(other)
        };
        let keys = carried.keys;
        self.tell(Event::Move { keys, place }, shell);
    }

    /// The handle that a key leads another one to.
    fn next_handle(&self, own: usize, to_edge: bool, down: bool) -> Option<usize> {
        let is = |row: &usize| *row != own && self.is_handle(*row);
        let (mut above, mut below) = (0..own, own + 1..self.keys.len());
        match (to_edge, down) {
            (true, false) => above.find(is),
            (false, false) => above.rfind(is),
            (false, true) => below.find(is),
            (true, true) => below.rfind(is),
        }
    }

    fn place(&self, gap: Gap) -> Option<Place<Key>> {
        let group = self.plan().groups[gap.group];
        if gap.row < group.start + group.len {
            self.keys.get(gap.row).map(Place::Before)
        } else {
            self.keys.get(gap.row.checked_sub(1)?).map(Place::After)
        }
    }

    /// Where the hand is above this list, if rows from elsewhere can go there.
    fn target(&self, places: &Places, cursor: mouse::Cursor) -> Option<Place<Key>> {
        if self.keys.is_empty() {
            let at = cursor.position_over(self.field(places))?;
            let folded = self.plan().heading_at(places.inside(at.y)).is_some();
            return (!folded).then_some(Place::Alone);
        }
        self.place(self.gap(places, cursor)?)
    }

    /// Those of these rows that the list has now.
    fn carry(&self, all: BTreeSet<Key>) -> Option<Carried<Key>> {
        let len = self.keys.len();
        let mut rows = self.keys.found(all.iter()).unwrap_or_else(|| {
            let rows = (0..len).filter_map(|row| Some((row, self.keys.get(row)?)));
            rows.filter(|(_, key)| all.contains(key)).collect()
        });
        let mut is_out = self.outermost();
        rows.retain(|(row, _)| is_out(*row));
        let (rows, keys): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
        Some(Carried {
            ends: (*rows.first()?, *rows.last()?),
            all: keys.iter().cloned().collect(),
            keys,
            rows,
            len,
        })
    }

    /// The rows may have changed since they were taken.
    fn refresh(&self, state: &mut State<Key>, shell: &mut Shell<'_, Message>) {
        let Some(carried) = &state.sort.carried else {
            return;
        };
        let (first, last) = carried.ends;
        let same = carried.len == self.keys.len()
            && self.keys.get(first).as_ref() == carried.keys.first()
            && self.keys.get(last).as_ref() == carried.keys.last();
        if !same && let Some(carried) = state.sort.carried.take() {
            state.sort.carried = self.carry(carried.all);
            if state.sort.carried.is_none() {
                state.touch = None;
                self.goes_nowhere(shell);
                self.end(state, shell);
            }
        }
        let is_stuck = |carried: &Carried<Key>| !self.is_handle(carried.ends.0);
        if self.pressed.is_some() && state.sort.carried.as_ref().is_some_and(is_stuck) {
            state.touch = None;
            self.end(state, shell);
        }
    }

    fn rests(&self, carried: &Carried<Key>, gap: Gap) -> bool {
        self.plan().rests(gap, carried.ends, carried.keys.len())
    }

    /// Tells that rows go to a gap, and whether they do. Nothing is told when they stand there.
    fn bring(
        &self,
        state: &mut State<Key>,
        carried: Carried<Key>,
        gap: Gap,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if self.rests(&carried, gap) {
            return false;
        }
        let Some(place) = self.place(gap) else {
            return false;
        };
        // The row at the top may be one that goes away, and must not take the list along.
        state.top = None;
        let keys = carried.keys;
        self.tell(Event::Move { keys, place }, shell);
        true
    }

    /// Tells that rows of a list that only sorts are where they were. The others tell it with the next
    /// picture.
    fn goes_nowhere(&self, shell: &mut Shell<'_, Message>) {
        if self.tells_let_go && !self.is_full() {
            self.tell(Event::LetGo, shell);
        }
    }

    fn name_of(&self, keys: &[Key]) -> String {
        let first = keys.first().and_then(|key| self.keys.find(key));
        let name = first.map(|row| (self.name)(row)).unwrap_or_default();
        shortened(name, keys.len())
    }

    /// The pointer takes the row, and all that are chosen with it.
    pub(super) fn take(&self, state: &mut State<Key>, key: Key, shell: &mut Shell<'_, Message>) {
        let keys = if self.several && !self.look.drag.alone && self.chosen.contains(&key) {
            self.chosen.among(&self.keys).into_iter().collect()
        } else {
            BTreeSet::from([key])
        };
        let Some(carried) = self.carry(keys) else {
            return;
        };
        let finger = state.touch.as_ref().map(|touch| touch.finger);
        self.give(&carried.keys, (false, finger), shell);
        state.sort.carried = Some(carried);
        state.sort.scrolled = None;
        state.sort.still = None;
        state.over = None;
        state.click = None;
        shell.request_redraw();
    }

    fn give(
        &self,
        keys: &[Key],
        (by_keys, finger): (bool, Option<Finger>),
        shell: &mut Shell<'_, Message>,
    ) {
        if self.moves.gives.is_none() {
            return;
        }
        let hand = Hand {
            stays: self.look.drag.goes_on,
            quiet: self.look.drag.wordless,
            count: keys.len(),
            ..Hand::out_of(self.who, self.name_of(keys), by_keys, finger)
        };
        let keys = keys.to_vec();
        self.tell(Event::Take { keys, hand }, shell);
    }

    /// The hand lets go. Whether that was over this list: beside it, it may be for another one.
    pub(super) fn drop(
        &self,
        state: &mut State<Key>,
        cursor: mouse::Cursor,
        places: &Places,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let Some(carried) = state.sort.carried.take() else {
            return false;
        };
        self.end(state, shell);
        if self.pressed.is_some() {
            if let Some(goal) = self.goal(places, cursor) {
                self.let_go_on(state, carried, goal, shell);
            }
            return cursor.is_over(places.rows);
        }
        if self.moves.nested.is_some() {
            return self.drop_nested(state, carried, (places, cursor), shell);
        }
        let gap = self.gap(places, cursor).filter(|_| self.moves.sorts);
        if !gap.is_some_and(|gap| self.bring(state, carried, gap, shell)) {
            self.goes_nowhere(shell);
        }
        gap.is_some() || cursor.is_over(places.rows)
    }

    /// Nothing is moved.
    pub(super) fn end(&self, state: &mut State<Key>, shell: &mut Shell<'_, Message>) {
        if state.sort.carried.take().is_some() {
            self.goes_nowhere(shell);
        }
        state.sort.ends = true;
        shell.request_redraw();
    }

    /// Whether the event was one for the hand alone.
    pub(super) fn carried(
        &self,
        state: &mut State<Key>,
        event: &Input,
        cursor: mouse::Cursor,
        places: &Places,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if !self.drags() {
            state.sort.carried = None;
        }
        self.refresh(state, shell);
        state.sort.hand_at = cursor;
        if state.sort.carried.is_none() && self.guest().is_none() {
            state.sort.signed = false;
        }
        // Whoever holds it lets go now, also when that is no list.
        let hand = self.moves.gives.flatten().or(self.moves.takes);
        let stays =
            self.look.drag.goes_on && matches!(event, Input::Window(window::Event::Unfocused));
        let lets_go = !stays && hand.is_some_and(|hand| hand.is_let_go(event));
        if self.is_full() && lets_go {
            state.sort.ends = true;
            shell.request_redraw();
        }
        let holds = state.sort.carried.is_some();
        match event {
            Input::Mouse(mouse::Event::CursorMoved { .. })
            | Input::Touch(touch::Event::FingerMoved { .. }) => {
                if holds || self.guest().is_some() {
                    shell.request_redraw();
                } else if let Some(press) = &state.press
                    && press.drags
                    && self.pressed.is_none()
                    && self.drags()
                    && let Some(at) = cursor.land().position()
                    && at.distance(press.from) > SLIP
                {
                    let key = press.key.clone();
                    state.press = None;
                    self.take(state, key, shell);
                }
                false
            }
            // Its release was never heard.
            Input::Mouse(mouse::Event::ButtonPressed(Button::Left)) => {
                if holds {
                    state.touch = None;
                    self.end(state, shell);
                }
                if self.is_full() {
                    self.tell(Event::LetGo, shell);
                }
                false
            }
            Input::Mouse(mouse::Event::ButtonReleased(Button::Left))
                if holds && state.touch.is_none() =>
            {
                self.drop(state, cursor, places, shell)
            }
            // Another button.
            Input::Mouse(mouse::Event::ButtonPressed(_)) if holds => true,
            Input::Mouse(mouse::Event::ButtonReleased(Button::Left))
            | Input::Touch(touch::Event::FingerLifted { .. })
                if self.guest().is_some() && !shell.is_event_captured() && lets_go =>
            {
                shell.request_redraw();
                let Some(place) = self.target(places, cursor) else {
                    return false;
                };
                // Else it would be just out of sight above the row at the top.
                state.top = None;
                self.tell(Event::Put(place), shell);
                true
            }
            Input::Keyboard(keyboard::Event::KeyPressed { key, .. })
                if (holds || self.guest().is_some()) && *key == Pressed::Named(Named::Escape) =>
            {
                state.touch = None;
                self.end(state, shell);
                true
            }
            // What is held to be let go on something is given up outside of the window.
            Input::Mouse(mouse::Event::CursorLeft)
                if self.pressed.is_some() && state.touch.is_none() =>
            {
                state.press = None;
                if holds {
                    self.end(state, shell);
                }
                false
            }
            Input::Window(window::Event::Unfocused) if !self.look.drag.goes_on => {
                state.press = None;
                if holds {
                    state.touch = None;
                    self.end(state, shell);
                }
                false
            }
            Input::Window(window::Event::RedrawRequested(now)) => {
                self.tick(state, *now, cursor, places, shell);
                false
            }
            _ => false,
        }
    }

    /// The row that is picked up when it is held for long enough.
    fn held_down(&self, state: &State<Key>) -> Option<Key> {
        let key = match (&state.touch, &state.press) {
            (Some(touch), _) if !touch.scrolls => match &touch.on {
                Some(Slot::Row(_, key)) => key,
                _ => return None,
            },
            (None, Some(press)) if self.pressed.is_some() => &press.key,
            _ => return None,
        };
        let is_handle = || self.keys.find(key).is_some_and(|row| self.is_handle(row));
        (self.pressed.is_none() || is_handle()).then(|| key.clone())
    }

    fn tick(
        &self,
        state: &mut State<Key>,
        now: Instant,
        cursor: mouse::Cursor,
        places: &Places,
        shell: &mut Shell<'_, Message>,
    ) {
        if std::mem::take(&mut state.sort.ends) && self.is_full() {
            self.tell(Event::LetGo, shell);
        }
        if state.sort.carried.is_none()
            && self.drags()
            && let Some(key) = self.held_down(state)
        {
            let rest = if self.pressed.is_some() { HOLD } else { REST };
            let until = *state.sort.rests.get_or_insert(now) + rest;
            if now < until {
                shell.request_redraw_at(until);
            } else {
                state.press = None;
                if self.pressed.is_none() && !self.chosen.contains(&key) {
                    let (ctrl, shift) = (false, false);
                    let key = key.clone();
                    self.tell(Event::Click { key, ctrl, shift }, shell);
                }
                self.take(state, key, shell);
                state.sort.still = cursor.land().position();
            }
        }
        if let Some(from) = state.sort.still
            && cursor
                .land()
                .position()
                .is_some_and(|at| at.distance(from) > SLIP)
        {
            state.sort.still = None;
        }
        self.open_under(state, now, (places, cursor), shell);
        // On its way from elsewhere it does not scroll the list.
        let guest = self.guest().is_some() && self.gap(places, cursor).is_some();
        // Beside it the row may be on its way to another list.
        let here = self.moves.gives.is_none()
            || cursor.land().position().is_some_and(|at| {
                (places.rows.x..=places.rows.x + places.rows.width).contains(&at.x)
            });
        let own =
            state.sort.carried.is_some() && state.sort.still.is_none() && self.moves.sorts && here;
        let speed = if own || guest {
            pull(cursor, places.rows)
        } else {
            0.0
        };
        let ends = if speed < 0.0 {
            state.offset <= 0.0
        } else {
            state.offset >= places.extent.farthest()
        };
        if speed == 0.0 || ends {
            state.sort.scrolled = None;
            return;
        }
        if let Some(last) = state.sort.scrolled.replace(now) {
            let passed = now.duration_since(last).as_secs_f32().min(0.05);
            let way = mouse::ScrollDelta::Pixels {
                x: 0.0,
                y: -speed * passed,
            };
            let by = state.wheel.turn(way, 1.0, self.step(&places.extent));
            self.scroll_by(state, places, by, shell);
        }
        shell.request_redraw();
    }

    /// The keys that move rows: Alt with an arrow, and to cut and to put.
    pub(super) fn sort_key(
        &self,
        state: &mut State<Key>,
        key: &Pressed,
        modifiers: Modifiers,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if modifiers == Modifiers::ALT && self.moves.nested.is_some() {
            return self.nest_key(state, key, shell);
        }
        let named = |named| *key == Pressed::Named(named);
        if modifiers == Modifiers::ALT && self.moves.sorts {
            let plan = self.plan();
            let to_edge = named(Named::Home) || named(Named::End);
            let down = named(Named::ArrowDown) || named(Named::End);
            if !to_edge && !down && !named(Named::ArrowUp) {
                return false;
            }
            let Some(carried) = self.carry(self.all_chosen()) else {
                return false;
            };
            if let Some(on_step) = &self.on_step {
                state.top = None;
                shell.publish(on_step(!down, to_edge));
                state.followed = None;
                return true;
            }
            if self.pressed.is_some() {
                let own = carried.ends.0;
                if !self.is_handle(own) {
                    return false;
                }
                if let Some(goal) = self.next_handle(own, to_edge, down) {
                    self.let_go_on(state, carried, goal, shell);
                    state.followed = None;
                }
                return true;
            }
            let gap = match (to_edge, down) {
                (true, false) => plan.start(),
                (true, true) => plan.end(),
                (false, false) => plan.beside(carried.ends.0, false),
                (false, true) => plan.beside(carried.ends.1, true),
            };
            if let Some(gap) = gap {
                self.bring(state, carried, gap, shell);
                // The rows are to be in sight where they are then.
                state.followed = None;
            }
            return true;
        }
        if modifiers.is_empty() && named(Named::Escape) && self.cut().is_some() {
            self.tell(Event::LetGo, shell);
            return true;
        }
        let letter = |one: &str| {
            let is = |key: &str| key.eq_ignore_ascii_case(one);
            matches!(key, Pressed::Character(key) if is(key))
        };
        let above = modifiers == Modifiers::COMMAND.union(Modifiers::SHIFT);
        let below = modifiers == Modifiers::COMMAND;
        if below && letter("x") && self.moves.gives.is_some() {
            if let Some(carried) = self.carry(self.all_chosen()) {
                self.give(&carried.keys, (true, None), shell);
                state.sort.cut = Some(carried);
            }
            return true;
        }
        let Some(hand) = self.cut().filter(|_| (above || below) && letter("v")) else {
            return false;
        };
        let cursor = self.chosen.cursor().and_then(|key| self.keys.find(key));
        let plan = self.plan();
        // Behind the row of the cursor, or before it.
        let gap = match cursor {
            Some(row) => plan.group_of(row).map(|group| Gap {
                group,
                row: row + usize::from(below),
            }),
            None => plan.end(),
        };
        if hand.from == self.who {
            let cut = state.sort.cut.take();
            let cut = cut.and_then(|carried| self.carry(carried.all));
            if let Some((carried, gap)) = cut.zip(gap)
                && self.moves.sorts
            {
                self.bring(state, carried, gap, shell);
                state.followed = None;
            }
            self.tell(Event::LetGo, shell);
        } else if self.moves.takes.is_some() {
            state.top = None;
            let place = gap.and_then(|gap| self.place(gap));
            self.tell(Event::Put(place.unwrap_or(Place::Alone)), shell);
        }
        true
    }

    /// What the pointer shows while something is dragged.
    pub(super) fn grabbing(
        &self,
        state: &State<Key>,
        places: &Places,
        cursor: mouse::Cursor,
    ) -> Option<mouse::Interaction> {
        let own = state.sort.carried.is_some();
        if !own && self.guest().is_none() {
            return None;
        }
        if self.pressed.is_some() {
            // Elsewhere it is as if nothing was held.
            let goal = self.goal(places, cursor);
            return goal.map(|_| mouse::Interaction::Grabbing);
        }
        let carried = state.sort.carried.as_ref();
        let takes = if let Some(carried) = carried.filter(|_| self.moves.nested.is_some()) {
            self.aim(carried, places, cursor).is_some()
        } else if own {
            self.moves.sorts && self.gap(places, cursor).is_some()
        } else {
            self.target(places, cursor).is_some()
        };
        if takes {
            Some(mouse::Interaction::Grabbing)
        } else {
            own.then_some(mouse::Interaction::NotAllowed)
        }
    }

    /// Whether a row is in the hand.
    fn is_away(&self, state: &State<Key>, key: &Key) -> bool {
        let sort = &state.sort;
        let cut = || {
            let is_own = self.cut().is_some_and(|hand| hand.from == self.who);
            sort.cut.as_ref().filter(|_| is_own)
        };
        let away = sort.carried.as_ref().or_else(cut);
        away.is_some_and(|carried| carried.all.contains(key))
    }
}

pub(super) fn one_line<Words>(
    content: Words,
    height: f32,
    size: Pixels,
    font: Font,
) -> text::Text<Words, Font> {
    text::Text {
        content,
        bounds: Size::new(f32::INFINITY, height),
        size,
        line_height: text::LineHeight::default(),
        font,
        align_x: text::Alignment::Left,
        align_y: Vertical::Center,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::None,
    }
}

/// A name as it stands at the pointer, with how many more there are.
fn shortened(name: String, count: usize) -> String {
    let mut short: String = name.chars().take(LETTERS).collect();
    if short.len() < name.len() {
        short.push('…');
    }
    if count > 1 {
        short.push_str(&format!(" +{}", count - 1));
    }
    short
}

impl<Key, Message, R> List<'_, Key, Message, R>
where
    Key: Ord + Clone + 'static,
    R: text::Renderer<Font = Font>,
{
    /// What stands at the pointer: which number the row gets, and its name.
    fn words(&self, state: &State<Key>, places: &Places, cursor: mouse::Cursor) -> Option<String> {
        let Some(carried) = &state.sort.carried else {
            let place = self.target(places, cursor)?;
            if let Some(words) = &self.moves.words {
                return Some(words(&[], &place));
            }
            let name = shortened(self.guest()?.name.clone(), 1);
            let number = self.gap(places, cursor).map_or(0, |gap| gap.row) + 1;
            return Some(format!("{number}   {name}"));
        };
        if let Some(nested) = &self.moves.nested {
            let aim = self.aim(carried, places, cursor)?;
            let words = nested.words.as_ref();
            let words = words.map(|words| words(&carried.keys, &self.spot_of(&aim)));
            // It is looked for again with the next event.
            let name = || shortened((self.name)(carried.ends.0), carried.keys.len());
            return Some(words.unwrap_or_else(name));
        }
        let gap = self.gap(places, cursor)?;
        if let Some(words) = &self.moves.words {
            return Some(words(&carried.keys, &self.place(gap)?));
        }
        let own = carried.ends.0;
        // It is looked for again with the next event.
        let first = self.keys.get(own)?;
        if carried.keys.first() != Some(&first) {
            return None;
        }
        let name = shortened((self.name)(own), carried.keys.len());
        if carried.keys.len() > 1 {
            return Some(name);
        }
        let number = gap.row + usize::from(gap.row <= own);
        Some(format!("{number}   {name}"))
    }

    /// Says what is in the hand, and what would become of it where the pointer is.
    pub(super) fn tell_drag(
        &self,
        state: &mut State<Key>,
        places: &Places,
        bounds: Rectangle,
        operation: &mut dyn Operation,
    ) {
        if self.pressed.is_some() {
            // The handles show it themselves.
            return;
        }
        let at = state.sort.hand_at;
        let (own, guest) = (state.sort.carried.as_ref(), self.guest());
        let here = if let Some(carried) = own {
            let into = self.goes_into(carried, places, at);
            let (takes, rests) = if self.moves.nested.is_some() {
                let aim = self.aim(carried, places, at);
                (
                    aim.is_some(),
                    aim.is_some_and(|aim| self.stays_at(carried, &aim)),
                )
            } else {
                let gap = self.gap(places, at).filter(|_| self.moves.sorts);
                (
                    gap.is_some(),
                    gap.is_some_and(|gap| self.rests(carried, gap)),
                )
            };
            let effect = if into.is_some() {
                Effect::Move
            } else {
                Effect::Order
            };
            at.is_over(self.field(places)).then(|| Here {
                name: into.map(|row| (self.name)(row)),
                words: self.words(state, places, at),
                rests,
                refused: (!takes).then_some(None),
                ..Here::does(effect)
            })
        } else if guest.is_some() {
            self.target(places, at).map(|_| Here {
                words: self.words(state, places, at),
                ..Here::to(&self.label)
            })
        } else {
            return;
        };
        let given = self.moves.gives.flatten().filter(|hand| !hand.is_cut());
        let hand = match (given.or(guest), own) {
            (Some(hand), _) => hand.clone(),
            (None, Some(carried)) => {
                let finger = state.touch.as_ref().map(|touch| touch.finger);
                // The name is looked for only when the row is no longer where it was.
                let (own, first) = (carried.ends.0, carried.keys.first());
                let name = if self.keys.get(own).as_ref() == first {
                    (self.name)(own)
                } else {
                    self.name_of(&carried.keys[..carried.keys.len().min(1)])
                };
                let mut hand =
                    Hand::out_of(self.who, name, false, finger).count(carried.keys.len());
                hand.quiet = self.look.drag.wordless;
                hand
            }
            (None, None) => return,
        };
        let signed = &mut state.sort.signed;
        Report::Holds {
            hand: &hand,
            signed,
            look: Some(&self.look.drag),
        }
        .tell(operation, bounds);
        if let Some(here) = here {
            Report::Over(here).tell(operation, bounds);
        }
    }

    /// The pale rows, the line and the words at the pointer.
    pub(super) fn draw_hand(
        &self,
        state: &State<Key>,
        renderer: &mut R,
        theme: &Theme,
        places: &Places,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if self.pressed.is_some() {
            // The handles show it themselves.
            return;
        }
        let cut = state.sort.cut.is_some() && self.cut().is_some();
        if state.sort.carried.is_none() && !cut && self.guest().is_none() {
            return;
        }
        let look = &self.look.drag;
        let Some(seen) = self.field(places).intersection(viewport) else {
            return;
        };
        let style = look.paint.style(theme, ());
        let plan = self.plan();
        let below = self.look.below();
        let row_at = |row: usize| {
            let top = places.seen(plan.top_of(row)?);
            Some((top, plan.rows.at(row) as f32 - below))
        };
        let fill = |renderer: &mut R, bounds, radius: f32, color: Color| {
            let quad = renderer::Quad {
                bounds,
                border: Border::default().rounded(radius),
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, color);
        };
        let rows = places.rows.intersection(viewport).unwrap_or_default();
        let along = self.along(state.sort.carried.as_ref());
        renderer.with_layer(rows, |renderer| {
            for slot in &state.slots {
                if let Slot::Row(row, key) = slot
                    && (self.is_away(state, key) || along.iter().any(|away| away.contains(row)))
                    && let Some((y, height)) = row_at(*row)
                {
                    let bounds = Rectangle {
                        y,
                        height,
                        ..places.rows
                    };
                    fill(renderer, bounds, look.corners, style.cover);
                }
            }
        });
        if state.sort.carried.is_none() && self.guest().is_none() {
            return;
        }
        renderer.with_layer(seen, |renderer| {
            let area = places.rows;
            let gap = self.gap(places, cursor);
            let carried = state.sort.carried.as_ref();
            let alone = look.line_alone
                && carried.is_none()
                && matches!(self.target(places, cursor), Some(Place::Alone));
            let moves = match (gap, carried) {
                (Some(_), Some(carried)) if self.moves.nested.is_some() => {
                    let at = (places, cursor);
                    self.draw_aim(renderer, carried, at, seen.y, style.line);
                    false
                }
                (Some(gap), Some(carried)) => self.moves.sorts && !self.rests(carried, gap),
                (Some(_), None) => true,
                (None, _) => false,
            };
            let gap = gap.filter(|_| moves);
            if gap.is_some() || alone {
                let y = gap.and_then(|gap| {
                    let group = plan.groups[gap.group];
                    if gap.row < group.start + group.len {
                        row_at(gap.row).map(|(top, _)| top - 1.0)
                    } else {
                        let last = gap.row.checked_sub(1).and_then(row_at);
                        last.map(|(top, height)| top + height + 1.0)
                    }
                });
                // The first line would lie half beyond the list.
                let y = y.unwrap_or(area.y).max(seen.y + 2.0);
                let (thick, knob) = look.line;
                let line = Rectangle {
                    y: y - thick / 2.0,
                    height: thick,
                    ..area
                };
                fill(renderer, line, thick / 2.0, style.line);
                let knob =
                    Rectangle::new(Point::new(area.x, y - knob / 2.0), Size::new(knob, knob));
                fill(renderer, knob, knob.width / 2.0, style.line);
            }
            if state.sort.signed || look.wordless || carried.is_some() && !self.moves.sorts {
                return;
            }
            let Some((words, at)) = self.words(state, places, cursor).zip(cursor.position()) else {
                return;
            };
            let size = look.text.unwrap_or_else(|| renderer.default_size());
            let font = look.font.unwrap_or_else(|| renderer.default_font());
            let (height, sides) = look.words;
            let width = match look.letter {
                Some(letter) => words.chars().count() as f32 * letter + 24.0,
                None => {
                    let words = one_line(&*words, height, size, font);
                    R::Paragraph::with_text(words).min_width().ceil() + 2.0 * sides
                }
            };
            let width = width.min(area.width * 0.8);
            // Beside the pointer, so that the line stays in sight, but never beyond the list.
            let right = area.x + area.width - width;
            let low = seen.y + seen.height - height - 2.0;
            let bounds = Rectangle {
                x: (at.x + 16.0).min(right),
                y: (at.y + 12.0).min(low),
                width,
                height,
            };
            let card = renderer::Quad {
                bounds,
                border: style.words.border,
                shadow: style.words.shadow,
                ..renderer::Quad::default()
            };
            let none = Color::TRANSPARENT.into();
            renderer.fill_quad(card, style.words.background.unwrap_or(none));
            let color = style.words.text_color.unwrap_or(theme.palette().text);
            let from = Point::new(bounds.x + sides, bounds.center_y());
            let room = (width - 2.0 * sides).max(0.0);
            let short = look.letter.is_none().then(|| {
                shorten(&words, Cut::End, |part| {
                    let part = one_line(part, height, size, font);
                    R::Paragraph::with_text(part).min_width() <= room + 0.5
                })
            });
            let mut words = one_line(short.flatten().unwrap_or(words), height, size, font);
            // Where the width is only guessed, they go on below instead of beyond the card.
            words.bounds.width = if look.letter.is_some() {
                room
            } else {
                room + 1.0
            };
            renderer.fill_text(words, from, color, bounds);
        });
    }
}

#[cfg(test)]
mod tests;
