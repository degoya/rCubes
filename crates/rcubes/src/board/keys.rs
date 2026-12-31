//! What the keyboard does with a board.

use std::collections::HashSet;
use std::hash::Hash;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::{Font, Point, Rectangle, Shell, Size, Vector, text};
use iced_widget::graphics::geometry;

use super::hand::Hand;
use super::pen::Drawn;
use super::view::around;
use super::widget::Surface;
use super::{Deed, Event, Grip, View};

/// How far an arrow moves an item where no grid is.
const STEP: f32 = 10.0;
/// How much of what is in sight an arrow moves the board.
const PART: f32 = 0.15;

/// The direction of an arrow.
fn way(key: Named) -> Option<Vector> {
    Some(match key {
        Named::ArrowLeft => Vector::new(-1.0, 0.0),
        Named::ArrowRight => Vector::new(1.0, 0.0),
        Named::ArrowUp => Vector::new(0.0, -1.0),
        Named::ArrowDown => Vector::new(0.0, 1.0),
        _ => return None,
    })
}

impl<K, Message, R> Surface<'_, K, Message, R>
where
    K: Clone + Eq + Hash + 'static,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    /// The item where the keys are.
    pub(super) fn here(&self, hand: &Hand<K>) -> Option<usize> {
        let cursor = hand.cursor.as_ref().and_then(|key| self.number(key));
        let mut items = self.own.items.iter();
        let chosen = || items.position(|item| hand.chosen.contains(&item.key));
        cursor
            .or_else(chosen)
            .or_else(|| (!self.own.items.is_empty()).then_some(0))
    }

    /// The next item in a direction: near, and not far aside.
    fn next(&self, here: usize, way: Vector) -> Option<usize> {
        let from = self.own.items[here].place.center();
        let far = |place: Rectangle| {
            let by = place.center() - from;
            let ahead = by.x * way.x + by.y * way.y;
            let aside = (by.x * way.y).abs() + (by.y * way.x).abs();
            // Within a quarter of a turn, so that each item is reached by one of the arrows.
            (ahead > 0.0 && aside <= ahead).then_some(ahead + 2.0 * aside)
        };
        let items = self.own.items.iter().enumerate();
        let items = items.filter_map(|(number, item)| Some((number, far(item.place)?)));
        let best = items.min_by(|one, two| one.1.total_cmp(&two.1));
        best.map(|(number, _)| number)
    }

    /// The keys go to an item. It is chosen, or added to what is chosen.
    fn go(
        &self,
        hand: &mut Hand<K>,
        size: Size,
        (to, adds): (usize, bool),
        shell: &mut Shell<'_, Message>,
    ) {
        let item = &self.own.items[to];
        hand.cursor = Some(item.key.clone());
        let mut chosen = HashSet::from([item.key.clone()]);
        if adds {
            chosen.extend(hand.chosen.iter().cloned());
        }
        self.choose(hand, chosen, shell);
        let view = self.plan(hand.view, size).showing(item.place);
        self.show(hand, size, view, shell);
    }

    /// Whether the key meant something here.
    pub(super) fn key(
        &self,
        hand: &mut Hand<K>,
        (key, modifiers): (&Key, Modifiers),
        (size, corner): (Size, Vector),
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if self.own.sheets.is_some()
            && let Some(done) = self.sheet_key(hand, (key, modifiers), size, shell)
        {
            return done;
        }
        let named = match key {
            Key::Named(named) => *named,
            Key::Character(letter) => return self.letter(hand, (letter, modifiers), size, shell),
            Key::Unidentified => return false,
        };
        if let Some(way) = way(named) {
            return self.arrow(hand, (way, modifiers), size, shell);
        }
        let plan = self.plan(hand.view, size);
        let here = self.here(hand);
        let bare = modifiers.is_empty();
        let opens_menu = named == Named::ContextMenu && bare
            || named == Named::F10 && modifiers == Modifiers::SHIFT;
        if opens_menu {
            let area = Rectangle::with_size(size);
            let seen = here.map(|number| plan.place(self.own.items[number].place));
            let seen = seen.and_then(|place| place.intersection(&area));
            let place = seen.unwrap_or(Rectangle::new(area.center(), Size::ZERO));
            let item = here.filter(|_| seen.is_some());
            let item = item.map(|number| self.own.items[number].key.clone());
            if let Some(key) = item.clone().filter(|key| !hand.chosen.contains(key)) {
                self.choose(hand, HashSet::from([key]), shell);
            }
            let event = Event::Menu {
                item,
                at: plan.at(place.center()),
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
                let view = plan.shifted(Vector::new(0.0, by * size.height));
                self.show(hand, size, view, shell);
            }
            Named::Home if here.is_some() => self.go(hand, size, (0, false), shell),
            Named::End if here.is_some() => {
                self.go(hand, size, (self.own.items.len() - 1, false), shell);
            }
            Named::Space => {
                let Some(here) = here else {
                    return false;
                };
                let key = self.own.items[here].key.clone();
                hand.cursor = Some(key.clone());
                let mut chosen = hand.chosen.clone();
                if !chosen.remove(&key) {
                    chosen.insert(key);
                }
                self.choose(hand, chosen, shell);
            }
            Named::Delete | Named::Backspace if !hand.chosen.is_empty() => {
                self.tell(Event::Remove, shell);
            }
            Named::Enter if self.own.pen.is_some() => {
                // As large on the screen at each zoom.
                let by = Vector::new(60.0, 40.0) * (1.0 / plan.zoom);
                let drawn = Drawn {
                    points: vec![plan.middle - by, plan.middle + by],
                    by_key: true,
                    ..Drawn::new(plan.middle, false)
                };
                if self.sketch(&drawn).is_some() {
                    self.tell(Event::Draw(drawn), shell);
                }
            }
            Named::Enter => {
                let item = here.map(|number| &self.own.items[number]);
                let event = Event::Open {
                    at: item.map_or(plan.middle, |item| item.place.center()),
                    item: item.map(|item| item.key.clone()),
                };
                self.tell(event, shell);
            }
            _ => return false,
        }
        true
    }

    fn letter(
        &self,
        hand: &mut Hand<K>,
        (letter, modifiers): (&str, Modifiers),
        size: Size,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let plan = self.plan(hand.view, size);
        // What the keys are at stays where it is seen, when it is.
        let here = self.here(hand).filter(|_| hand.focused);
        let here = here.map(|number| plan.place(self.own.items[number].place).center());
        let area = Rectangle::with_size(size);
        let at = here
            .filter(|at| area.contains(*at))
            .unwrap_or(area.center());
        let zoomed = |by| plan.zoomed(by, at, self.own.zooms);
        let bare = modifiers.is_empty();
        let items = self.own.items.iter();
        let view = match letter {
            "a" if modifiers == Modifiers::COMMAND => {
                self.choose(hand, items.map(|item| item.key.clone()).collect(), shell);
                return true;
            }
            "+" | "=" if !modifiers.command() && !modifiers.alt() => zoomed(1.25),
            "-" if bare => zoomed(0.8),
            "0" if bare => zoomed(1.0 / plan.zoom),
            "1" if bare => View::Fit(self.whole),
            "2" if bare => {
                let chosen = items.filter(|item| hand.chosen.contains(&item.key));
                match around(chosen.map(|item| item.place)) {
                    Some(area) => View::Fit(area),
                    None => return true,
                }
            }
            _ => return false,
        };
        self.show(hand, size, view, shell);
        true
    }

    fn arrow(
        &self,
        hand: &mut Hand<K>,
        (way, modifiers): (Vector, Modifiers),
        size: Size,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let here = self.here(hand);
        let moves_board = modifiers == Modifiers::COMMAND || modifiers.is_empty() && here.is_none();
        if moves_board {
            let by = Vector::new(way.x * size.width, way.y * size.height) * PART;
            let view = self.plan(hand.view, size).shifted(by);
            self.show(hand, size, view, shell);
            return true;
        }
        let Some(here) = here else {
            return false;
        };
        if modifiers.is_empty() || modifiers == Modifiers::SHIFT {
            // The first one leads to where the keys are, when that was not to be seen before.
            let is_new = hand.cursor.is_none() && hand.chosen.is_empty();
            let to = if is_new {
                Some(here)
            } else {
                self.next(here, way)
            };
            if let Some(to) = to {
                self.go(hand, size, (to, modifiers.shift()), shell);
            }
            // At the end nothing else moves, or the page would.
            return true;
        }
        let step = if self.own.grid > 0.0 {
            self.own.grid
        } else {
            STEP
        };
        let deed = if modifiers == Modifiers::ALT {
            Deed::Move
        } else if modifiers == Modifiers::ALT | Modifiers::SHIFT {
            Deed::Size(Grip::LowerRight)
        } else {
            return false;
        };
        let item = &self.own.items[here];
        hand.cursor = Some(item.key.clone());
        self.nudge(&item.key, &hand.chosen, (deed, way * step), shell);
        let view = self.plan(hand.view, size).showing(item.place + way * step);
        self.show(hand, size, view, shell);
        true
    }
}
