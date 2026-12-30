//! What the keys do on a timeline.

use std::collections::HashSet;
use std::hash::Hash;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::{Point, Rectangle, Shell, Size, Vector};
use iced_widget::graphics::geometry;

use super::change::Wish;
use super::hand::Hand;
use super::widget::Board;
use super::{End, Event, Plan, Spot, View};

/// Where the keys are.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum At<T, B> {
    /// The ruler with the mark for now.
    Now,
    Corner,
    /// The name of a track.
    Head(T),
    Switch(T, usize),
    /// A track without a block there.
    Free(T),
    Block(B),
}

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Left,
    Right,
    Up,
    Down,
}

impl<T, B, Message, R> Board<'_, T, B, Message, R>
where
    T: Clone + Eq + Hash + 'static,
    B: Clone + Eq + Hash + 'static,
    R: geometry::Renderer + 'static,
{
    fn is_there(&self, at: &At<T, B>) -> bool {
        match at {
            At::Now => self.own.now.is_some(),
            At::Corner => self.own.corner.is_some(),
            At::Head(track) | At::Free(track) => self.own.rows.contains_key(track),
            At::Switch(track, which) => (self.own.rows.get(track))
                .is_some_and(|row| *which < self.own.tracks[*row].switches.len()),
            At::Block(key) => self.number(key).is_some(),
        }
    }

    /// The number of a block that is on a track.
    pub(super) fn number(&self, key: &B) -> Option<usize> {
        let at = self.own.blocks.iter().position(|one| one.key == *key)?;
        self.own.rows.get(&self.own.blocks[at].track).map(|_| at)
    }

    /// Where the keys are, or begin: with what is chosen, else with the first thing there is.
    pub(super) fn here(&self, hand: &Hand<T, B, R>) -> Option<At<T, B>> {
        let cursor = hand.cursor.as_ref().filter(|at| self.is_there(at));
        let chosen = || {
            let mut blocks = self.own.blocks.iter();
            let is_chosen = |key: &B| hand.chosen.contains(key) && self.number(key).is_some();
            let block = blocks.find(|block| is_chosen(&block.key));
            block.map(|block| At::Block(block.key.clone()))
        };
        let first = || {
            let rows = 0..self.own.tracks.len();
            let mut firsts = rows.filter_map(|row| self.in_row(row).first().copied());
            let block = firsts.next()?;
            Some(At::Block(self.own.blocks[block].key.clone()))
        };
        let track = || {
            self.own
                .tracks
                .first()
                .map(|track| At::Head(track.key.clone()))
        };
        let now = || self.own.now.map(|_| At::Now);
        cursor
            .cloned()
            .or_else(chosen)
            .or_else(first)
            .or_else(track)
            .or_else(now)
    }

    /// The blocks of a track in their order on the axis.
    pub(super) fn in_row(&self, row: usize) -> Vec<usize> {
        let blocks = self.own.blocks.iter().enumerate();
        let is_here = |track: &T| self.own.rows.get(track) == Some(&row);
        let mut all: Vec<_> = blocks
            .filter(|(_, block)| is_here(&block.track))
            .map(|(at, _)| at)
            .collect();
        all.sort_by(|a, b| {
            let [a, b] = [a, b].map(|at| &self.own.blocks[*at]);
            a.from.total_cmp(&b.from)
        });
        all
    }

    fn block_at(&self, number: usize) -> At<T, B> {
        At::Block(self.own.blocks[number].key.clone())
    }

    /// The part of a track before its blocks, or the last switch of it.
    fn last_of_head(&self, row: usize, plan: &Plan) -> At<T, B> {
        let track = &self.own.tracks[row];
        match track.switches.len() {
            count if count > 0 && plan.is_wide() => At::Switch(track.key.clone(), count - 1),
            _ => At::Head(track.key.clone()),
        }
    }

    fn leads(&self, from: &At<T, B>, way: Way, plan: &Plan) -> Option<At<T, B>> {
        let key = |row: usize| self.own.tracks[row].key.clone();
        let row = match from {
            At::Now | At::Corner => None,
            At::Head(track) | At::Free(track) | At::Switch(track, _) => {
                self.own.rows.get(track).copied()
            }
            At::Block(block) => {
                let block = &self.own.blocks[self.number(block)?];
                self.own.rows.get(&block.track).copied()
            }
        };
        let Some(row) = row else {
            return match (from, way) {
                (At::Corner, Way::Right) => self.own.now.map(|_| At::Now),
                (At::Corner, Way::Down) => (!self.own.tracks.is_empty()).then(|| At::Head(key(0))),
                (At::Now, Way::Down) if !self.own.tracks.is_empty() => {
                    let at = self.own.now.unwrap_or(plan.view.from);
                    Some(self.nearest(0, at))
                }
                _ => None,
            };
        };
        let all = self.in_row(row);
        let first = || all.first().map(|at| self.block_at(*at));
        if matches!(way, Way::Left | Way::Right) {
            let forward = way == Way::Right;
            return match from {
                At::Block(block) => {
                    let block = self.number(block)?;
                    let at = all.iter().position(|one| *one == block)?;
                    match all.get(at.wrapping_add_signed(if forward { 1 } else { -1 })) {
                        Some(next) => Some(self.block_at(*next)),
                        None if forward => None,
                        None => Some(self.last_of_head(row, plan)),
                    }
                }
                At::Free(_) if forward => first(),
                At::Free(_) => Some(self.last_of_head(row, plan)),
                At::Switch(track, 0) if !forward => Some(At::Head(track.clone())),
                At::Switch(track, which) if !forward => Some(At::Switch(track.clone(), which - 1)),
                At::Head(_) if !forward => None,
                At::Head(track) if plan.is_wide() && !self.own.tracks[row].switches.is_empty() => {
                    Some(At::Switch(track.clone(), 0))
                }
                At::Switch(track, which) if which + 1 < self.own.tracks[row].switches.len() => {
                    Some(At::Switch(track.clone(), which + 1))
                }
                _ => first().or_else(|| Some(At::Free(key(row)))),
            };
        }
        let next = if way == Way::Up {
            row.checked_sub(1)
        } else {
            Some(row + 1).filter(|row| *row < self.own.tracks.len())
        };
        let Some(next) = next else {
            let up = way == Way::Up;
            let is_head = matches!(from, At::Head(_) | At::Switch(..));
            let corner = up && is_head && self.own.corner.is_some();
            return if corner {
                Some(At::Corner)
            } else {
                self.own.now.filter(|_| up).map(|_| At::Now)
            };
        };
        Some(match from {
            At::Head(_) => At::Head(key(next)),
            At::Switch(_, which) => {
                let count = self.own.tracks[next].switches.len();
                match count.checked_sub(1) {
                    Some(last) => At::Switch(key(next), last.min(*which)),
                    None => At::Head(key(next)),
                }
            }
            At::Block(block) => {
                let block = &self.own.blocks[self.number(block)?];
                self.nearest(next, block.from.midpoint(block.to))
            }
            _ => self.nearest(next, plan.view.from + plan.view.span / 2.0),
        })
    }

    /// The block of a track that is nearest to a place.
    fn nearest(&self, row: usize, at: f64) -> At<T, B> {
        let far = |number: &usize| {
            let block = &self.own.blocks[*number];
            (block.from - at).max(at - block.to).max(0.0)
        };
        let all = self.in_row(row);
        let near = all.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
        match near {
            Some(near) => self.block_at(*near),
            None => At::Free(self.own.tracks[row].key.clone()),
        }
    }

    /// Goes there and shows it.
    fn go(
        &self,
        hand: &mut Hand<T, B, R>,
        to: At<T, B>,
        (more, size): (bool, Size),
        shell: &mut Shell<'_, Message>,
    ) {
        let mut view = hand.view;
        let row = match &to {
            At::Head(track) | At::Free(track) | At::Switch(track, _) => self.own.rows.get(track),
            At::Block(key) => {
                let number = self.number(key);
                let block = number.map(|at| &self.own.blocks[at]);
                block.and_then(|block| {
                    // The beginning counts when not all of it has room.
                    view = view.showing(block.to, &self.own.axis);
                    view = view.showing(block.from, &self.own.axis);
                    self.own.rows.get(&block.track)
                })
            }
            At::Now | At::Corner => None,
        };
        if let Some(row) = row {
            view.top = self.plan(view, size).showing(*row);
        }
        self.show(hand, view, shell);
        if let At::Block(key) = &to {
            let mut chosen = HashSet::from([key.clone()]);
            if more {
                chosen.extend(hand.chosen.iter().cloned());
            }
            self.choose(hand, chosen, shell);
        }
        hand.cursor = Some(to);
        shell.request_redraw();
    }

    /// Moves what is chosen, or an end of the block with the keys.
    fn nudge(
        &self,
        hand: &mut Hand<T, B, R>,
        key: &B,
        wish: Wish<T>,
        size: Size,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(trial) = self.tries(hand, key, wish, 0.0, true) else {
            return;
        };
        // One that is moved with the keys stays in sight.
        let mut placed = trial.change.blocks.iter();
        if let Some(mine) = placed.find(|one| one.block == *key) {
            let end = match wish_end(&trial.change.deed) {
                Some(End::End) => mine.to,
                _ => mine.from,
            };
            let mut view = hand.view.showing(end, &self.own.axis);
            if let Some(row) = self.own.rows.get(&mine.track) {
                view.top = self.plan(view, size).showing(*row);
            }
            self.show(hand, view, shell);
        }
        self.tell(Event::Change(trial.change), shell);
    }

    /// Where a menu opens that a key asks for, in the timeline.
    pub(super) fn place_of(&self, plan: &Plan, at: &At<T, B>) -> Option<Rectangle> {
        let row = |track: &T| plan.rows().nth(*self.own.rows.get(track)?);
        let head = |row: Rectangle| Rectangle {
            x: 0.0,
            width: plan.names - 2.0,
            ..row
        };
        match at {
            At::Corner => Some(Rectangle::with_size(Size::new(plan.names, plan.ruler))),
            At::Now => Some(Rectangle::new(
                Point::new(plan.names, 0.0),
                Size::new(plan.width(), plan.ruler),
            )),
            At::Head(track) => row(track).map(head),
            At::Free(track) => row(track),
            At::Switch(track, which) => {
                let count = self.own.tracks[*self.own.rows.get(track)?].switches.len();
                plan.switches(row(track)?, count).get(*which).copied()
            }
            At::Block(key) => {
                let block = &self.own.blocks[self.number(key)?];
                let place = plan.block(row(&block.track)?, block.from, block.to);
                Some(place)
            }
        }
    }

    /// Whether the key meant something here.
    pub(super) fn key(
        &self,
        hand: &mut Hand<T, B, R>,
        (key, modifiers): (&Key, Modifiers),
        (size, corner): (Size, Vector),
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let plan = self.plan(hand.view, size);
        let axis = self.own.axis;
        let Some(here) = self.here(hand) else {
            return false;
        };
        let (far, parts) = plan.steps(&self.own.steps, axis.step);
        let small = axis.near(far / f64::from(parts)).max(axis.step);
        let bare = modifiers.is_empty();
        let named = match key {
            Key::Named(named) => *named,
            Key::Character(letter) => {
                let middle = match self.place_of(&plan, &here) {
                    Some(place) if matches!(here, At::Block(_)) => place.center_x(),
                    _ => plan.x(hand.now.unwrap_or(0.0)),
                };
                // What is out of sight is no place to look at.
                let field = plan.field();
                let is_seen = (field.x..field.x + field.width).contains(&middle);
                let at = plan.at(if is_seen { middle } else { field.center_x() });
                let zoomed = |by| plan.view.zoomed(by, at, &axis);
                let view = match letter.as_str() {
                    "a" if modifiers == Modifiers::COMMAND => {
                        let all = self.own.blocks.iter().map(|block| block.key.clone());
                        self.choose(hand, all.collect(), shell);
                        return true;
                    }
                    "+" | "=" if !modifiers.command() && !modifiers.alt() => zoomed(0.8),
                    "-" if bare => zoomed(1.25),
                    "0" if bare => View {
                        top: plan.view.top,
                        ..View::whole(&axis)
                    },
                    _ => return false,
                };
                self.show(hand, view, shell);
                return true;
            }
            Key::Unidentified => return false,
        };
        let way = match named {
            Named::ArrowLeft => Some(Way::Left),
            Named::ArrowRight => Some(Way::Right),
            Named::ArrowUp => Some(Way::Up),
            Named::ArrowDown => Some(Way::Down),
            _ => None,
        };
        if let Some(way) = way {
            return self.arrow(hand, (&here, way, modifiers), small, size, shell);
        }
        let opens_menu = named == Named::ContextMenu && bare
            || named == Named::F10 && modifiers == Modifiers::SHIFT;
        if opens_menu {
            let place = self.place_of(&plan, &here);
            let area = Rectangle::with_size(size);
            let place = place
                .and_then(|place| place.intersection(&area))
                .unwrap_or(area);
            let event = Event::Menu {
                spot: self.spot_of(&here),
                at: self.axis_at(&here, &plan),
                place: Point::new(place.x, place.y + place.height) + corner,
            };
            self.tell(event, shell);
            return true;
        }
        if !bare {
            return false;
        }
        match named {
            Named::PageUp | Named::PageDown => {
                let by = if named == Named::PageUp { -0.9 } else { 0.9 };
                let view = plan.view.shifted(plan.view.span * by, &axis);
                self.show(hand, view, shell);
            }
            Named::Home | Named::End => {
                let ends = named == Named::End;
                let row = match &here {
                    At::Now => {
                        let to = if ends { f64::INFINITY } else { 0.0 };
                        self.seek_by_key(hand, to, shell);
                        return true;
                    }
                    At::Block(block) => self
                        .number(block)
                        .and_then(|at| self.own.rows.get(&self.own.blocks[at].track)),
                    At::Head(track) | At::Free(track) | At::Switch(track, _) => {
                        self.own.rows.get(track)
                    }
                    At::Corner => None,
                };
                let all = row.map(|row| self.in_row(*row)).unwrap_or_default();
                let to = if ends { all.last() } else { all.first() };
                if let Some(to) = to {
                    self.go(hand, self.block_at(*to), (false, size), shell);
                }
            }
            Named::Enter | Named::Space => match here {
                At::Corner => self.tell(Event::Corner, shell),
                At::Switch(track, which) => {
                    let row = self.own.rows.get(&track);
                    let track_now = row.map(|row| &self.own.tracks[*row]);
                    let on = track_now.is_some_and(|track| !track.switches[which].on);
                    self.tell(Event::Switch { track, which, on }, shell);
                }
                At::Now => return false,
                At::Head(track) if named == Named::Space => self.tell(Event::Track(track), shell),
                At::Block(key) if named == Named::Space => {
                    let mut chosen = hand.chosen.clone();
                    if !chosen.remove(&key) {
                        chosen.insert(key);
                    }
                    self.choose(hand, chosen, shell);
                }
                here => {
                    let event = Event::Open {
                        at: self.axis_at(&here, &plan),
                        spot: self.spot_of(&here),
                    };
                    self.tell(event, shell);
                }
            },
            _ => return false,
        }
        true
    }

    fn arrow(
        &self,
        hand: &mut Hand<T, B, R>,
        (here, way, modifiers): (&At<T, B>, Way, Modifiers),
        small: f64,
        size: Size,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let by = match way {
            Way::Left => -small,
            Way::Right => small,
            Way::Up | Way::Down => 0.0,
        };
        let is_aside = by != 0.0;
        if modifiers.is_empty() || modifiers == Modifiers::SHIFT {
            if *here == At::Now && is_aside {
                let at = hand.now.unwrap_or(0.0);
                let to = if modifiers.shift() {
                    at + self.own.axis.step.copysign(by)
                } else {
                    // From one mark of the ruler to the next.
                    let marks = at / small;
                    let hair = 1e-6;
                    small
                        * if by > 0.0 {
                            (marks + hair).floor() + 1.0
                        } else {
                            (marks - hair).ceil() - 1.0
                        }
                };
                self.seek_by_key(hand, to, shell);
                return true;
            }
            let plan = self.plan(hand.view, size);
            if let Some(to) = self.leads(here, way, &plan) {
                self.go(hand, to, (modifiers.shift(), size), shell);
            }
            // At the end nothing else moves, or the page would.
            return true;
        }
        let At::Block(key) = here else {
            return false;
        };
        let Some(number) = self.number(key) else {
            return false;
        };
        let block = &self.own.blocks[number];
        let start = Modifiers::COMMAND | Modifiers::SHIFT;
        let wish = if modifiers == Modifiers::ALT && is_aside {
            Wish::Move(by, None, false)
        } else if modifiers == Modifiers::ALT {
            let row = self.own.rows.get(&block.track).copied().unwrap_or(0);
            let row = if way == Way::Up {
                row.checked_sub(1)
            } else {
                Some(row + 1)
            };
            let Some(track) = row.and_then(|row| self.own.tracks.get(row)) else {
                return true;
            };
            Wish::Move(0.0, Some(track.key.clone()), false)
        } else if modifiers == Modifiers::ALT | Modifiers::SHIFT && is_aside {
            Wish::Trim(End::End, block.to + by)
        } else if modifiers == start && is_aside {
            Wish::Trim(End::Start, block.from + by)
        } else {
            return false;
        };
        self.nudge(hand, key, wish, size, shell);
        true
    }

    fn seek_by_key(&self, hand: &mut Hand<T, B, R>, to: f64, shell: &mut Shell<'_, Message>) {
        self.seek(hand, to, true, shell);
        let at = hand.now.unwrap_or(0.0);
        self.show(hand, hand.view.showing(at, &self.own.axis), shell);
    }

    fn spot_of(&self, at: &At<T, B>) -> Spot<T, B> {
        match at {
            At::Now => Spot::Ruler,
            At::Corner => Spot::Nothing,
            At::Head(track) | At::Switch(track, _) => Spot::Track(track.clone()),
            At::Free(track) => Spot::Free(track.clone()),
            At::Block(block) => Spot::Block(block.clone()),
        }
    }

    /// The place on the axis that belongs to where the keys are.
    fn axis_at(&self, at: &At<T, B>, plan: &Plan) -> f64 {
        let own = match at {
            At::Block(key) => self.number(key).map(|at| self.own.blocks[at].from),
            _ => self.own.now,
        };
        own.unwrap_or_else(|| self.own.axis.near(plan.view.from + plan.view.span / 2.0))
    }
}

fn wish_end(deed: &super::Deed) -> Option<End> {
    match deed {
        super::Deed::Trim(end) => Some(*end),
        super::Deed::Move => None,
    }
}
