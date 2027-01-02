//! The keys of a calendar: the arrows walk the hours and the days, Tab the events, Page Up and Page
//! Down turn to other days.

use iced_core::Shell;
use iced_core::keyboard::{Key as Pressed, Modifiers, key::Named};

use super::agenda::{Row, rows};
use super::drag::{SLOT, STEP};
use super::entry::{DAY, Slot};
use super::widget::{Frame, State};
use super::{Chosen, Event, View};

impl<Key: Clone + Eq + 'static, Message, R> Frame<'_, Key, Message, R> {
    /// Whether the key is one of the calendar.
    pub(super) fn key(
        &self,
        state: &mut State<Key>,
        (key, text, modifiers, repeat): (&Pressed, Option<&str>, Modifiers, bool),
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if state.writing.is_some() {
            self.write(state, key, text, modifiers, shell);
            return true;
        }
        let (ctrl, shift, alt) = (modifiers.command(), modifiers.shift(), modifiers.alt());
        if matches!(key, Pressed::Character(one) if one.eq_ignore_ascii_case("a"))
            && modifiers == Modifiers::COMMAND
        {
            let keys: Vec<Key> = self.order(state);
            if !keys.is_empty() {
                self.choose(state, Chosen::Events(keys), shell);
            }
            return true;
        }
        let Pressed::Named(named) = key else {
            return self.begin(state, key, text, modifiers, shell);
        };
        let other = modifiers - Modifiers::COMMAND - Modifiers::SHIFT - Modifiers::ALT;
        if !other.is_empty() {
            return false;
        }
        match (named, ctrl, shift, alt) {
            (Named::Escape, false, false, false) => state.drag.take().is_some(),
            (Named::ContextMenu, false, false, false) | (Named::F10, false, true, false) => {
                self.menu(state, state.stands, shell);
                true
            }
            (Named::Home, false, false, true) => {
                self.show(state, state.view, self.now.day, shell);
                true
            }
            (Named::ArrowLeft, true, false, false) | (Named::PageUp, false, false, _) => {
                self.turn_page(state, false, shell)
            }
            (Named::ArrowRight, true, false, false) | (Named::PageDown, false, false, _) => {
                self.turn_page(state, true, shell)
            }
            (
                Named::ArrowUp | Named::ArrowDown | Named::ArrowLeft | Named::ArrowRight,
                false,
                longer,
                true,
            ) => self.carry(state, *named, longer, shell),
            (Named::ArrowUp | Named::ArrowDown, true, true, false) if state.view == View::Plan => {
                // A key that is held makes one copy, not many.
                repeat || self.copy_over(state, *named == Named::ArrowDown, shell)
            }
            // What is chosen stays so while Tab goes on. Cmd+Space is macOS' own.
            (Named::Space, true, shift, false) if shift == crate::MAC => {
                state.keeps = !state.keeps && !state.chosen.events().is_empty();
                true
            }
            (Named::Tab, false, back, false) => self.next(state, !back, false, shell),
            (Named::Enter, false, false, false) => {
                if repeat {
                    return true;
                }
                if let Some(key) = state.chosen.events().first().cloned() {
                    self.say(shell, Event::Open(key));
                } else {
                    let slot = self.stand(state);
                    let title = String::new();
                    self.say(shell, Event::New { slot, title });
                }
                true
            }
            (Named::F2, false, false, false) => self.rename(state, shell),
            (Named::Delete | Named::Backspace, false, false, false) => self.delete(state, shell),
            (
                Named::ArrowUp
                | Named::ArrowDown
                | Named::ArrowLeft
                | Named::ArrowRight
                | Named::Home
                | Named::End,
                false,
                extend,
                false,
            ) => {
                self.walk(state, *named, extend, shell);
                true
            }
            _ => false,
        }
    }

    /// Does with the chosen event what the pointer does when it drags it, or its end.
    fn carry(
        &self,
        state: &mut State<Key>,
        named: Named,
        longer: bool,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let [key] = state.chosen.events() else {
            return false;
        };
        let Some(entry) = self.entry(key) else {
            return false;
        };
        let back = matches!(named, Named::ArrowUp | Named::ArrowLeft);
        let by = if back { -1 } else { 1 };
        let across = matches!(named, Named::ArrowLeft | Named::ArrowRight);
        let (days, minutes) = match state.view {
            View::List => return false,
            View::Plan if across && !entry.whole => (0, STEP * by),
            View::Plan => return false,
            _ if across => (by, 0),
            View::Month => (7 * by, 0),
            _ if entry.is_bar() => return false,
            _ => (0, STEP * by),
        };
        if entry.locked {
            self.say(shell, Event::Locked(key.clone()));
            return true;
        }
        let next = if longer {
            let more = days * DAY + minutes;
            let least = if entry.whole { DAY } else { STEP };
            if entry.to.since(entry.from) + more < least {
                return true;
            }
            entry.moved(0, 0, more)
        } else {
            entry.moved(days, minutes, 0)
        };
        let (from, to) = (next.from, next.to);
        let event = Event::Move {
            key: key.clone(),
            from,
            to,
            calendar: None,
            copy: false,
        };
        self.say(shell, event);
        // It stays in sight.
        if !self.days(state).contains(&from.day) {
            self.show(state, state.view, from.day, shell);
        }
        true
    }

    /// Does in a plan what the pointer does when it drags a copy into the row of another calendar.
    fn copy_over(&self, state: &State<Key>, down: bool, shell: &mut Shell<'_, Message>) -> bool {
        let [key] = state.chosen.events() else {
            return false;
        };
        let Some(entry) = self.entry(key) else {
            return false;
        };
        let to = if down {
            entry.calendar.checked_add(1)
        } else {
            entry.calendar.checked_sub(1)
        };
        let Some(to) = to.filter(|to| *to < self.calendars.len()) else {
            return true;
        };
        let key = key.clone();
        let event = if entry.locked {
            Event::Locked(key)
        } else {
            Event::Move {
                key,
                from: entry.from,
                to: entry.to,
                calendar: Some(to),
                copy: true,
            }
        };
        self.say(shell, event);
        true
    }

    fn turn_page(
        &self,
        state: &mut State<Key>,
        forward: bool,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        self.show(
            state,
            state.view,
            state.view.step(state.day, forward),
            shell,
        );
        true
    }

    fn delete(&self, state: &State<Key>, shell: &mut Shell<'_, Message>) -> bool {
        let keys = state.chosen.events();
        if keys.is_empty() {
            return false;
        }
        let is_locked = |key: &&Key| self.entry(key).is_some_and(|entry| entry.locked);
        let event = match keys.iter().find(is_locked) {
            Some(key) => Event::Locked(key.clone()),
            None => Event::Delete(keys.to_vec()),
        };
        self.say(shell, event);
        true
    }

    /// The events in the order they are read: that of the list.
    fn order(&self, state: &State<Key>) -> Vec<Key> {
        let shown = self.shown(state);
        let mut known = vec![false; shown.len()];
        let mut order = Vec::new();
        for row in rows(&shown, &self.days(state)) {
            if let Row::Event(at, _) = row
                && !std::mem::replace(&mut known[at], true)
            {
                order.push(shown[at].key.clone());
            }
        }
        order
    }

    /// Chooses the event after the chosen one, or before it. After the last one Tab goes on to the next
    /// control.
    fn next(
        &self,
        state: &mut State<Key>,
        forward: bool,
        stays: bool,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let order = self.order(state);
        let lead = state.chosen.events().first();
        let here = lead.and_then(|key| order.iter().position(|one| one == key));
        let to = match (here, forward) {
            (None, true) => Some(0),
            (None, false) => stays.then_some(order.len().saturating_sub(1)),
            (Some(at), true) => Some(at + 1),
            (Some(at), false) => at.checked_sub(1),
        };
        let Some(key) = to.and_then(|at| order.get(at)).cloned() else {
            return stays;
        };
        let mut keys = state.chosen.events().to_vec();
        if !state.keeps && !keys.is_empty() {
            keys.remove(0);
        }
        let known = keys.iter().position(|one| *one == key);
        let keeps = known.is_some();
        if let Some(at) = known {
            keys.remove(at);
        }
        keys.insert(0, key);
        self.choose(state, Chosen::Events(keys), shell);
        state.keeps = keeps;
        state.reveals = true;
        true
    }

    /// Where the keys stand: the chosen place, that of the chosen event, else where the work begins.
    pub(super) fn stand(&self, state: &State<Key>) -> Slot {
        if let Some(slot) = self.chosen_slot(state) {
            return slot;
        }
        let hour = |minute: i32| {
            let from = minute / SLOT * SLOT;
            Some((from, from + SLOT))
        };
        let lead = state.chosen.events().first();
        let lead = lead.and_then(|key| self.entry(key));
        let is_plan = state.view == View::Plan;
        let (day, minutes) = match lead {
            Some(entry) if entry.is_bar() && !is_plan => (entry.from.day, None),
            // In a plan each row has hours, also below what takes the whole day.
            Some(entry) if is_plan && (entry.is_bar() || entry.from.day != state.day) => {
                let work = (self.work)(state.day).minutes();
                (state.day, hour(work.map_or(8 * 60, |(from, _)| from)))
            }
            Some(entry) => (entry.from.day, hour(entry.from.minute())),
            None => {
                let work = (self.work)(state.day).minutes();
                (state.day, hour(work.map_or(8 * 60, |(from, _)| from)))
            }
        };
        let mut slot = match minutes.filter(|_| state.view.has_times()) {
            Some(minutes) => Slot::with(day, minutes),
            None => Slot::day(day),
        };
        if is_plan && !self.calendars.is_empty() {
            slot.calendar = Some(lead.map_or(0, |entry| entry.calendar));
        }
        slot
    }

    /// An arrow: a day, a week, half an hour on; with Shift what is chosen grows.
    fn walk(
        &self,
        state: &mut State<Key>,
        named: Named,
        extend: bool,
        shell: &mut Shell<'_, Message>,
    ) {
        let view = state.view;
        if view == View::List {
            match named {
                Named::ArrowUp | Named::ArrowLeft => self.next(state, false, true, shell),
                Named::ArrowDown | Named::ArrowRight => self.next(state, true, true, shell),
                _ => {
                    state.chosen = Chosen::Nothing;
                    self.next(state, named == Named::Home, true, shell)
                }
            };
            return;
        }
        if view == View::Plan {
            self.walk_plan(state, named, extend, shell);
            return;
        }
        let first = state.chosen == Chosen::Nothing;
        let stand = self.stand(state);
        let end = if extend { stand.last } else { stand.first };
        let hours = stand.span();
        let shown = self.days(state);
        // The week of work leaves days out: on to the next one it shows.
        let by_day = |by: i32| {
            let mut days = (1..=7).map(|times| end.plus_days(by * times));
            let day = days.find(|day| {
                view != View::WorkWeek || shown.contains(day) || (self.work)(*day).hours.is_some()
            });
            Some(day.unwrap_or(end.plus_days(by)))
        };
        let week = end.plus_days(-end.days_into(self.first));
        let day = match named {
            // The first key only shows where the keys stand.
            _ if first => None,
            Named::ArrowLeft => by_day(-1),
            Named::ArrowRight => by_day(1),
            Named::ArrowUp if hours.is_none() && view == View::Month => Some(end.plus_days(-7)),
            Named::ArrowDown if hours.is_none() && view == View::Month => Some(end.plus_days(7)),
            Named::Home if hours.is_none() => Some(week),
            Named::End if hours.is_none() => Some(week.plus_days(6)),
            _ => None,
        };
        let (begins, ends) = (self.work)(stand.first)
            .minutes()
            .unwrap_or((8 * 60, 17 * 60));
        let mut slot = stand;
        if let Some((from, to)) = hours.filter(|_| !first && day.is_none()) {
            let minutes = match (named, extend) {
                (Named::ArrowUp, true) => Some((from, (to - SLOT).max(from + SLOT))),
                (Named::ArrowDown, true) => Some((from, (to + SLOT).min(DAY))),
                (Named::Home, _) => Some(half_hour(begins)),
                (Named::End, _) => Some(half_hour(ends)),
                // Up from the first hour: the whole day over it.
                (Named::ArrowUp, _) if from == 0 => None,
                (Named::ArrowUp, _) => Some((from - SLOT, from)),
                _ => Some(half_hour(from + SLOT)),
            };
            slot = match minutes {
                Some(minutes) => Slot::with(stand.first, minutes),
                None => Slot::day(stand.first),
            };
        } else if hours.is_none() && view.has_hours() && named == Named::ArrowDown && !first {
            slot = Slot::with(stand.first, (0, SLOT));
        }
        if let Some(day) = day {
            if extend && hours.is_none() {
                slot.last = day.max(stand.first);
            } else if !extend {
                (slot.first, slot.last) = (day, day);
            }
        }
        slot.calendar = stand.calendar;
        let to = slot.last;
        let turns = view == View::Month && (to.year(), to.month()) != month_of(state);
        if turns || !shown.contains(&to) {
            self.show(state, view, to, shell);
        }
        self.choose(state, Chosen::Slot(slot), shell);
        state.reveals = true;
    }

    /// An arrow in a plan: half an hour on or back, a calendar up or down.
    fn walk_plan(
        &self,
        state: &mut State<Key>,
        named: Named,
        extend: bool,
        shell: &mut Shell<'_, Message>,
    ) {
        let first = state.chosen == Chosen::Nothing;
        let mut slot = self.stand(state);
        let work = (self.work)(state.day).minutes();
        let (begins, ends) = work.unwrap_or((8 * 60, 17 * 60));
        let (from, to) = slot.span().unwrap_or(half_hour(begins));
        let last = self.calendars.len().saturating_sub(1);
        let minutes = match named {
            // The first key only shows where the keys stand.
            _ if first => (from, to),
            Named::ArrowLeft if extend => (from, (to - SLOT).max(from + SLOT)),
            Named::ArrowRight if extend => (from, (to + SLOT).min(DAY)),
            Named::ArrowLeft => half_hour(from - SLOT),
            Named::ArrowRight => half_hour(from + SLOT),
            Named::Home => half_hour(begins),
            Named::End => half_hour(ends),
            _ => {
                let down = named == Named::ArrowDown;
                let row = |at: usize| if down { at + 1 } else { at.saturating_sub(1) };
                slot.calendar = slot.calendar.map(|at| row(at).min(last));
                (from, to)
            }
        };
        let calendar = slot.calendar;
        let slot = Slot {
            calendar,
            ..Slot::with(state.day, minutes)
        };
        self.choose(state, Chosen::Slot(slot), shell);
        state.reveals = true;
    }
}

/// The half hour that begins at a minute or before it.
fn half_hour(minute: i32) -> (i32, i32) {
    let from = (minute / SLOT * SLOT).clamp(0, DAY - SLOT);
    (from, from + SLOT)
}

fn month_of<Key>(state: &State<Key>) -> (i32, u32) {
    (state.day.year(), state.day.month())
}
