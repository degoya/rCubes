//! The pointer on the days: a press chooses an event or a place, a drag moves an event, changes its
//! begin or its end, or chooses hours or days for a new one. Until the button is up only the picture
//! changes. Escape gives it up. Held beyond the last day or before the first, the days turn, and an
//! event goes into the next week or the one before.

use std::time::Duration;

use iced_core::keyboard::Modifiers;
use iced_core::time::Instant;
use iced_core::widget::Operation;
use iced_core::{Rectangle, Shell, window};

use super::entry::{DAY, Entry, Slot, between};
use super::picture::{Pointer, Told};
use super::scene::{Hit, Spot};
use super::widget::{Frame, State};
use super::writing::Writing;
use super::{Chosen, Event, Target, View};
use crate::carry::{Effect, Here, Report};
use crate::date::Day;
use crate::list::Hand;

/// The steps an event is moved in, and the least it lasts, in minutes.
pub(super) const STEP: i32 = 15;
/// The steps hours are chosen in.
pub(super) const SLOT: i32 = 30;
/// How long an event is held beyond the days before they turn, each time.
const HOLD: Duration = Duration::from_millis(700);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Move,
    Start,
    End,
    /// Hours or days for something new.
    Slot,
    /// An event that cannot be changed: it stays, and the program hears of the try.
    Locked,
}

/// What the button holds.
pub(super) struct Drag<Key> {
    kind: Kind,
    from: Hit,
    /// The event as it was, and as it shows.
    pub event: Option<(Entry<Key>, Entry<Key>)>,
    /// It went somewhere.
    pub moving: bool,
    /// It began in what was chosen already.
    again: bool,
    /// A copy goes along, and the event stays where it is.
    pub copies: bool,
    /// The calendar under it, where each has its own columns.
    over: Option<usize>,
    /// What was chosen before Ctrl and the press changed it: a drag changes nothing of it.
    before: Option<Chosen<Key>>,
    /// Where the pointer was last over a day.
    last: Hit,
    /// The side it is beyond, and when the days turn.
    edge: Option<(bool, Instant)>,
    /// They have turned: they are not those it began on.
    pub crossed: bool,
}

/// Whether `hit` lies in what is chosen for something new: its hours, or its days.
pub(super) fn inside(slot: Option<Slot>, hit: &Hit) -> bool {
    let (Some(slot), Some(day)) = (slot, hit.day) else {
        return false;
    };
    if !slot.has(day) || slot.calendar != hit.calendar {
        return false;
    }
    match (hit.spot, slot.span()) {
        (Spot::Hours(_) | Spot::Along { .. }, Some((from, to))) => {
            (from..to).contains(&hit.minute(SLOT))
        }
        // The program chose the whole day there.
        (Spot::Along { .. }, None) => true,
        (Spot::Day(_), None) => true,
        _ => false,
    }
}

/// From one place to another: whole slots of a day, or days.
fn slot(from: &Hit, to: &Hit) -> Option<Slot> {
    let (one, two) = (from.day?, to.day?);
    let slot = if matches!(from.spot, Spot::Hours(_) | Spot::Along { .. }) {
        // Hours stay in their day.
        let to = if one == two { to } else { from };
        let (a, b) = (from.minute(SLOT), to.minute(SLOT));
        Slot::with(one, (a.min(b), (a.max(b) + SLOT).min(DAY)))
    } else {
        Slot {
            last: one.max(two),
            ..Slot::day(one.min(two))
        }
    };
    let calendar = from.calendar;
    Some(Slot { calendar, ..slot })
}

impl<Key: Clone> Drag<Key> {
    /// Other keys are held: whether a copy of it goes along is another thing now.
    pub(super) fn holds_keys(&mut self, modifiers: Modifiers) -> bool {
        let copies = self.moving && self.kind == Kind::Move && copies(modifiers);
        let changed = copies != std::mem::replace(&mut self.copies, copies);
        self.lands();
        changed
    }

    /// A copy shows in the calendar that it goes to. What is moved stays in its own.
    fn lands(&mut self) {
        let over = self.over.filter(|_| self.copies);
        if let Some((entry, next)) = &mut self.event {
            next.calendar = over.unwrap_or(entry.calendar);
        }
    }

    /// Says which event is moved, whether a copy of it, and that one stays where it is.
    pub(super) fn tell(&self, bounds: Rectangle, operation: &mut dyn Operation) {
        let Some((entry, after)) = self.event.as_ref().filter(|_| self.moving) else {
            return;
        };
        let stays = (after.from, after.to) == (entry.from, entry.to);
        let elsewhere = self.copies && self.over.is_some_and(|over| over != entry.calendar);
        let here = match self.kind {
            // Letting go changes nothing.
            Kind::Move if stays && !elsewhere => Here {
                rests: true,
                ..Here::default()
            },
            Kind::Move if self.copies => Here::does(Effect::Copy),
            Kind::Move => Here::does(Effect::Move),
            Kind::Locked => Here::refuses(),
            Kind::Start | Kind::End | Kind::Slot => return,
        };
        Report::holds(&Hand::new(entry.title.clone()), operation, bounds);
        Report::Over(here).tell(operation, bounds);
    }

    /// The event as it is with the pointer at `to`.
    fn dragged(&self, entry: &Entry<Key>, to: &Hit) -> Entry<Key> {
        let days = self.from.day.zip(to.day);
        let days = days.map_or(0, |(from, to)| between(from, to));
        // Whole days stay whole, also where they stand over hours.
        let minutes = if entry.whole {
            0
        } else {
            to.minute(STEP) - self.from.minute(STEP)
        };
        // How long it is on the clock, and the least that stays.
        let room = (entry.to.since(entry.from) - STEP).max(0);
        let by = days * DAY + minutes;
        let next = match self.kind {
            Kind::Move => entry.moved(days, minutes, 0),
            Kind::Start => {
                let by = by.min(room);
                entry.moved(0, by, -by)
            }
            Kind::End => entry.moved(0, 0, by.max(-room)),
            Kind::Slot | Kind::Locked => entry.clone(),
        };
        if (next.from, next.to) == (entry.from, entry.to) {
            entry.clone()
        } else {
            next
        }
    }
}

impl<Key: Clone + Eq + 'static, Message, R> Frame<'_, Key, Message, R> {
    /// Chooses what `hit` is on, and returns the event that it is.
    fn take(
        &self,
        state: &mut State<Key>,
        hit: &Hit,
        shell: &mut Shell<'_, Message>,
    ) -> Option<Entry<Key>> {
        let shown = self.shown(state);
        let on = hit.spot.event();
        if let Some(entry) = on.and_then(|at| shown.get(at)).copied().cloned() {
            self.choose(state, Chosen::Events(vec![entry.key.clone()]), shell);
            return Some(entry);
        }
        // A press into what is chosen keeps it: a double click or the menu takes all of it; a drag from
        // there chooses anew.
        if !inside(self.chosen_slot(state), hit)
            && let Some(slot) = slot(hit, hit)
        {
            self.choose(state, Chosen::Slot(slot), shell);
        }
        None
    }

    pub(super) fn pointer(
        &self,
        state: &mut State<Key>,
        told: Told,
        by: iced_core::Vector,
        shell: &mut Shell<'_, Message>,
    ) {
        // Where a place of the picture is in the window.
        let window = |at: Rectangle| at + told.corner - by;
        match told.what {
            Pointer::Press(hit) => {
                if self.is_written_at(state, &hit) {
                    if self.is_led() {
                        self.say(shell, Event::Field { double: false });
                    }
                    return;
                }
                self.finish(state, shell);
                self.press(state, &hit, window, shell);
            }
            Pointer::Double(hit) => {
                state.drag = None;
                if self.is_written_at(state, &hit) {
                    if let Some(Writing::New { slot, text }) = &state.writing {
                        let (slot, title) = (*slot, text.clone());
                        state.writing = None;
                        self.say(shell, Event::New { slot, title });
                        return;
                    }
                    if self.is_led() {
                        self.say(shell, Event::Field { double: true });
                        return;
                    }
                }
                self.finish(state, shell);
                if let Spot::Name(day) | Spot::Rest(day) = hit.spot {
                    self.show(state, state.view, day, shell);
                } else if let Some(entry) = self.take(state, &hit, shell) {
                    self.say(shell, Event::Open(entry.key));
                } else if let Some(slot) = self.chosen_slot(state) {
                    let title = String::new();
                    self.say(shell, Event::New { slot, title });
                }
            }
            Pointer::Menu(hit) => {
                state.drag = None;
                if !self.is_written_at(state, &hit) {
                    self.finish(state, shell);
                }
                let shown = self.shown(state);
                let on = hit.spot.event().and_then(|at| shown.get(at));
                let key = on.map(|entry| entry.key.clone());
                // Over one of several chosen events the menu is of all of them.
                match key.filter(|key| state.chosen.events().contains(key)) {
                    Some(key) => self.lead(state, key, shell),
                    None => {
                        self.take(state, &hit, shell);
                    }
                }
                self.menu(state, told.at - by, shell);
            }
            Pointer::Drag(hit) => self.drag(state, &hit, shell),
            Pointer::Release => self.release(state, window, shell),
            Pointer::Lost => state.drag = None,
            Pointer::Scrolled(to) => {
                if let Some(on_scroll) = &self.on_scroll {
                    shell.publish(on_scroll(to));
                }
            }
            Pointer::Edge(side) => {
                let moves = |drag: &&mut Drag<Key>| drag.kind == Kind::Move;
                if let Some(drag) = state.drag.as_mut().filter(moves) {
                    let turns = crate::clock::now() + HOLD;
                    drag.edge = side.map(|side| (side, turns));
                    if side.is_some() {
                        shell.request_redraw_at(window::RedrawRequest::At(turns));
                    }
                }
            }
        }
    }

    /// The menu of what is chosen.
    pub(super) fn menu(
        &self,
        state: &State<Key>,
        at: iced_core::Point,
        shell: &mut Shell<'_, Message>,
    ) {
        let on = match &state.chosen {
            Chosen::Events(keys) => Target::Events(keys.clone()),
            Chosen::Slot(slot) => Target::Slot(*slot),
            Chosen::Nothing => return,
        };
        self.say(shell, Event::Menu { on, at });
    }

    fn press(
        &self,
        state: &mut State<Key>,
        hit: &Hit,
        window: impl Fn(Rectangle) -> Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        // "3 more" shows all of them; a day's name leads to the day.
        if let Spot::Name(day) = hit.spot {
            self.show(state, View::Days(1), day, shell);
            return;
        }
        if let Spot::Rest(day) = hit.spot {
            if let Some(at) = self.place(hit.spot, hit.calendar) {
                let at = window(at);
                self.say(shell, Event::Rest { day, at });
            }
            return;
        }
        // With Ctrl an event joins those chosen, or leaves them, unless a drag begins with it.
        let ctrl = state.modifiers.command();
        let on = hit.spot.event().and_then(|at| {
            let shown = self.shown(state);
            shown.get(at).copied().cloned()
        });
        let mut before = None;
        let again = match &on {
            Some(entry) if ctrl => {
                before = Some(state.chosen.clone());
                let mut keys = state.chosen.events().to_vec();
                match keys.iter().position(|key| *key == entry.key) {
                    Some(at) => drop(keys.remove(at)),
                    None => keys.insert(0, entry.key.clone()),
                }
                let chosen = if keys.is_empty() {
                    Chosen::Nothing
                } else {
                    Chosen::Events(keys)
                };
                self.choose(state, chosen, shell);
                false
            }
            Some(entry) => {
                let again = matches!(state.chosen.events(), [one] if *one == entry.key);
                self.take(state, hit, shell);
                again
            }
            None => {
                let again = inside(self.chosen_slot(state), hit);
                self.take(state, hit, shell);
                again
            }
        };
        // The list has no places to drag to.
        if state.view == View::List {
            return;
        }
        let kind = match hit.spot {
            _ if on.as_ref().is_some_and(|entry| entry.locked) => Kind::Locked,
            Spot::Start(_) if !ctrl => Kind::Start,
            Spot::End(_) if !ctrl => Kind::End,
            Spot::Event(_) | Spot::Start(_) | Spot::End(_) => Kind::Move,
            _ => Kind::Slot,
        };
        state.drag = Some(Drag {
            kind,
            from: *hit,
            event: on.map(|entry| (entry.clone(), entry)),
            moving: false,
            again,
            copies: false,
            over: hit.calendar,
            before,
            last: *hit,
            edge: None,
            crossed: false,
        });
    }

    fn drag(&self, state: &mut State<Key>, hit: &Hit, shell: &mut Shell<'_, Message>) {
        let Some(mut drag) = state.drag.take() else {
            return;
        };
        if let Some(before) = drag.before.take() {
            self.choose(state, before, shell);
        }
        match &drag.event {
            Some((entry, _)) if drag.kind == Kind::Locked => {
                if !drag.moving {
                    self.say(shell, Event::Locked(entry.key.clone()));
                }
            }
            Some((entry, _)) => {
                let (entry, next) = (entry.clone(), drag.dragged(entry, hit));
                drag.event = Some((entry, next));
                drag.copies = drag.kind == Kind::Move && copies(state.modifiers);
            }
            None => {
                if let Some(slot) = slot(&drag.from, hit) {
                    self.choose(state, Chosen::Slot(slot), shell);
                }
            }
        }
        drag.moving = true;
        drag.over = hit.calendar;
        drag.lands();
        if hit.day.is_some() {
            drag.last = *hit;
        }
        state.drag = Some(drag);
    }

    fn release(
        &self,
        state: &mut State<Key>,
        window: impl Fn(Rectangle) -> Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(drag) = state.drag.take() else {
            return;
        };
        if !drag.moving {
            match (drag.kind, self.chosen_slot(state)) {
                (Kind::Slot, Some(slot)) if drag.again => {
                    let at = self.slot_place(state, &slot).map(window);
                    if let Some(at) = at {
                        self.say(shell, Event::Again { slot, at });
                    }
                }
                (Kind::Move, _) if drag.again => {
                    self.rename(state, shell);
                }
                _ => {}
            }
            return;
        }
        let Some((before, after)) = drag.event.filter(|_| drag.kind != Kind::Locked) else {
            return;
        };
        let other = drag.over.filter(|over| *over != before.calendar);
        let calendar = other.filter(|_| drag.copies);
        if (after.from, after.to) != (before.from, before.to) || calendar.is_some() {
            let event = Event::Move {
                key: before.key,
                from: after.from,
                to: after.to,
                calendar,
                copy: drag.copies,
            };
            self.say(shell, event);
        }
    }

    /// The days turn when an event was held beyond them for long enough.
    pub(super) fn turn(
        &self,
        state: &mut State<Key>,
        now: Instant,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let Some((forward, at)) = state.drag.as_ref().and_then(|drag| drag.edge) else {
            return false;
        };
        if now < at {
            shell.request_redraw_at(window::RedrawRequest::At(at));
            return false;
        }
        let Some(mut drag) = state.drag.take() else {
            return false;
        };
        let (before, _) = self.span(state);
        self.show(
            state,
            state.view,
            state.view.step(state.day, forward),
            shell,
        );
        let (first, last) = self.span(state);
        // On the same day of the week, or as near as the month allows.
        if let Some(day) = drag.last.day {
            let there = between(before, day).clamp(0, between(first, last));
            drag.last.day = Some(first.plus_days(there));
        }
        if let Some((entry, _)) = &drag.event {
            let next = drag.dragged(entry, &drag.last);
            drag.event = Some((entry.clone(), next));
            drag.lands();
        }
        (drag.moving, drag.crossed) = (true, true);
        drag.edge = Some((forward, now + HOLD));
        shell.request_redraw_at(window::RedrawRequest::At(now + HOLD));
        state.drag = Some(drag);
        true
    }

    fn span(&self, state: &State<Key>) -> (Day, Day) {
        let days = self.days(state);
        let ends = days.first().zip(days.last());
        ends.map_or((state.day, state.day), |(first, last)| (*first, *last))
    }
}

/// Whether what is dragged is copied: with Ctrl, on a Mac with Option.
fn copies(modifiers: Modifiers) -> bool {
    if crate::MAC {
        modifiers.alt()
    } else {
        modifiers.control()
    }
}
