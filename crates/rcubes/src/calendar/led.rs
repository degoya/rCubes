//! What a program does that has the keys itself: it writes the titles, leads to a day, hangs its own
//! cards and menus at a place, and hears where something goes that it drags over the days.

use iced_core::layout::{Layout, Limits, Node};
use iced_core::mouse;
use iced_core::text::Renderer;
use iced_core::widget::{Id, Operation, Tree};
use iced_core::{Event as Input, Font, Point, Rectangle, Shell, Size, Vector, touch};
use iced_runtime::Task;

use super::entry::Slot;
use super::scene::{Spot, rect};
use super::widget::{Frame, Scroll, State};
use super::writing::Writing;
use super::{Event, Moment, Target, View};
use crate::date::Day;
use crate::look::Focus;

/// A title that the program writes itself, see [`Calendar::writing`](super::Calendar::writing).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Draft<Key> {
    /// Of a new event, in a view with hours.
    New {
        /// When.
        slot: Slot,
        /// What is written of it.
        text: String,
    },
    /// Another one for this event.
    Name {
        /// The event.
        key: Key,
        /// What is written of it.
        text: String,
    },
}

/// What is dragged over: a day, the minute in its hours, and the number of a calendar.
pub(super) type Over = (Day, Option<u32>, Option<usize>);

/// Scrolls the calendar with this [`id`](super::Calendar::id) until `to` is at its upper edge, as far as it
/// scrolls: the minute in a view with hours, the heading of the day in a list, or that of the next day
/// there. In a month and for a day that does not show nothing happens.
pub fn reveal<T: Send + 'static>(id: impl Into<Id>, to: Moment) -> Task<T> {
    let id = id.into();
    iced_runtime::task::widget(Leads { id, to })
}

struct Leads {
    id: Id,
    to: Moment,
}

impl<T> Operation<T> for Leads {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation<T>)) {
        visit(self);
    }

    fn custom(&mut self, id: Option<&Id>, _: Rectangle, state: &mut dyn std::any::Any) {
        if id == Some(&self.id)
            && let Some(asked) = state.downcast_mut::<Asked>()
        {
            asked.0 = Some(self.to);
        }
    }
}

/// Lets an operation say where the calendar is to go.
struct Asked(Option<Moment>);

impl<Key: Clone + Eq + 'static, Message, R> Frame<'_, Key, Message, R> {
    /// The program has the keys, and with them the titles that are written.
    pub(super) fn is_led(&self) -> bool {
        matches!(self.look.focus, Focus::Program)
    }

    /// The title that the program writes now.
    pub(super) fn drafted(&self) -> Option<Writing<Key>> {
        match self.draft.clone().filter(|_| self.is_led())? {
            Draft::New { slot, text } => Some(Writing::New { slot, text }),
            Draft::Name { key, text } => Some(Writing::Name {
                key,
                was: text.clone(),
                text,
            }),
        }
    }

    /// Where an event is, and in which part. One without room has the place of its day.
    pub(super) fn event_place(&self, state: &State<Key>, key: &Key) -> Option<(usize, Rectangle)> {
        let at = self.shown(state).iter().position(|one| one.key == *key)?;
        self.find(|spot| spot == Spot::Event(at))
    }

    fn find(&self, is: impl Fn(Spot) -> bool) -> Option<(usize, Rectangle)> {
        let mut parts = self.parts.iter().enumerate();
        parts.find_map(|(at, part)| Some((at, part.scene.place(&is)?)))
    }

    /// Where hours or days are, and in which part.
    pub(super) fn slot_part(&self, state: &State<Key>, slot: &Slot) -> Option<(usize, Rectangle)> {
        let last = self.parts.len().checked_sub(1)?;
        let part = if slot.minutes.is_some() || state.view == View::Plan {
            last
        } else {
            0
        };
        Some((part, self.slot_place(state, slot)?))
    }

    /// Where something of the program hangs.
    fn hangs_at(&self, state: &State<Key>, target: &Target<Key>) -> Option<(usize, Rectangle)> {
        match target {
            Target::Events(keys) => {
                let key = keys.first()?;
                self.event_place(state, key).or_else(|| {
                    // It is one of "3 more".
                    let entry = self.entry(key)?;
                    let days = self.days(state);
                    let is = |day: &&Day| (entry.from.day..=entry.last_day()).contains(*day);
                    let day = *days.iter().find(is)?;
                    let rest = self.find(|spot| spot == Spot::Rest(day));
                    rest.or_else(|| self.slot_part(state, &Slot::day(day)))
                })
            }
            Target::Slot(slot) => self.slot_part(state, slot).or_else(|| {
                let days = self.days(state);
                let day = *days.iter().find(|day| slot.has(**day))?;
                let (first, last) = (day, day);
                let slot = Slot {
                    first,
                    last,
                    ..*slot
                };
                self.slot_part(state, &slot)
            }),
        }
    }

    /// Something is dragged from elsewhere: says where over the days it is, when that is another place.
    fn goes_over(&self, state: &mut State<Key>, now: Option<Over>, shell: &mut Shell<'_, Message>) {
        if state.over == now {
            return;
        }
        state.over = now;
        self.say(
            shell,
            match now {
                Some((day, minute, calendar)) => Event::Over {
                    day,
                    minute,
                    calendar,
                },
                None => Event::Away,
            },
        );
    }
}

impl<'a, Key, Message, R> Frame<'a, Key, Message, R>
where
    Key: Clone + Eq + 'static,
    R: Renderer<Font = Font> + 'a,
{
    /// Lays out what the program hangs here, each over its place, as far as that is in sight.
    pub(super) fn hang(&mut self, tree: &mut Tree, node: Node, renderer: &R) -> Node {
        let parts = self.parts.len();
        tree.children.truncate(parts + self.hung.len());
        if self.hung.is_empty() {
            return node;
        }
        let layout = Layout::new(&node);
        let moved = self.scroll(&mut tree.children, layout, renderer, Scroll::default());
        let state = tree.state.downcast_mut::<State<Key>>();
        state.moved = moved;
        let mut nodes = node.children().to_vec();
        let places: Vec<Rectangle> = self
            .hung
            .iter()
            .map(|(target, _)| {
                let Some((part, at)) = self.hangs_at(state, target) else {
                    return Rectangle::with_size(Size::ZERO);
                };
                let sight = nodes[part].bounds();
                let by = if part + 1 == parts {
                    moved
                } else {
                    Vector::ZERO
                };
                within(at + (sight.position() - Point::ORIGIN) - by, sight)
            })
            .collect();
        let hung = self.calendar.hung.iter_mut().zip(places);
        for (at, ((_, element), place)) in hung.enumerate() {
            match tree.children.get_mut(parts + at) {
                Some(tree) => tree.diff(&*element),
                None => tree.children.push(Tree::new(&*element)),
            }
            let limits = Limits::new(Size::ZERO, place.size());
            let tree = &mut tree.children[parts + at];
            let node = element.as_widget_mut().layout(tree, renderer, &limits);
            nodes.push(node.move_to(place.position()));
        }
        Node::with_children(node.size(), nodes)
    }

    /// Whether the days were scrolled since what hangs there was laid out.
    pub(super) fn slips(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &R) -> bool {
        if self.hung.is_empty() {
            return false;
        }
        let moved = self.scroll(&mut tree.children, layout, renderer, Scroll::default());
        moved != tree.state.downcast_ref::<State<Key>>().moved
    }

    /// Goes where an operation wants it.
    pub(super) fn goes(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let mut asked = Asked(None);
        operation.custom(self.id.as_ref(), layout.bounds(), &mut asked);
        let Some(to) = asked.0 else {
            return;
        };
        let state = tree.state.downcast_ref::<State<Key>>();
        let last = self.parts.last().map(|part| &part.scene);
        let at = last.and_then(|scene| {
            if state.view.has_hours() {
                let at = scene.place(|spot| spot == Spot::Hours(to.day))?;
                return Some(at.y + at.height * to.minute() as f32 / 1440.0);
            }
            // The days of a list stand in their order.
            let at = scene.place(|spot| matches!(spot, Spot::Day(day) if day >= to.day))?;
            Some(at.y)
        });
        let scroll = Scroll::to(at);
        self.scroll(&mut tree.children, layout, renderer, scroll);
    }

    /// Hears where the pointer or a finger is while something is dragged from elsewhere.
    pub(super) fn watches(
        &mut self,
        tree: &mut Tree,
        event: &Input,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(step) = self.carried else {
            tree.state.downcast_mut::<State<Key>>().over = None;
            return;
        };
        let at = match event {
            Input::Mouse(mouse::Event::CursorMoved { .. }) => cursor.land().position(),
            Input::Touch(touch::Event::FingerMoved { position, .. }) => Some(*position),
            Input::Mouse(mouse::Event::CursorLeft) => None,
            _ => return,
        };
        let moved = self.scroll(&mut tree.children, layout, renderer, Scroll::default());
        let state = tree.state.downcast_mut::<State<Key>>();
        let parts = self.parts.iter().zip(layout.children()).enumerate();
        let last = self.parts.len() - 1;
        let over = at.and_then(|at| {
            let mut parts = parts.filter(|(_, (_, layout))| layout.bounds().contains(at));
            parts.find_map(|(number, (part, layout))| {
                let by = if number == last { moved } else { Vector::ZERO };
                let at = Point::ORIGIN + (at - layout.position()) + by;
                let hit = part.scene.hit(at)?;
                let hours = number == last && state.view.has_times();
                let minute = hours.then(|| hit.minute(step.clamp(1, 1440) as i32) as u32);
                Some((hit.day?, minute, hit.calendar))
            })
        });
        self.goes_over(state, over, shell);
    }
}

/// `at` as far as it lies in `sight`, else the edge nearest to it.
fn within(at: Rectangle, sight: Rectangle) -> Rectangle {
    let (right, bottom) = (sight.x + sight.width, sight.y + sight.height);
    let (x, y) = (at.x.clamp(sight.x, right), at.y.clamp(sight.y, bottom));
    let width = (at.x + at.width).clamp(sight.x, right) - x;
    rect(x, y, width, (at.y + at.height).clamp(sight.y, bottom) - y)
}
