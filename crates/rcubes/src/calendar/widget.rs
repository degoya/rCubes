//! The calendar as iced sees it: the names and the strip of the days, and what scrolls below them.
//! Only here it is known how large everything is, so the pictures are made when it is laid out.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Deref;
use std::rc::Rc;

use iced_core::keyboard::{self, Modifiers};
use iced_core::layout::{self, Limits, Node};
use iced_core::mouse;
use iced_core::overlay;
use iced_core::renderer::{self, Quad};
use iced_core::text::Renderer;
use iced_core::widget::operation::{Focusable, Scrollable, scrollable::AbsoluteOffset};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Border, Clipboard, Color, Event as Input, Font, Layout, Length, Point, Rectangle, Shell, Size,
    Theme, Vector, Widget, touch, window,
};
use iced_widget::scrollable;

use super::agenda::{self, rows};
use super::drag::Drag;
use super::entry::{Entry, Slot};
use super::led::Over;
use super::page::{Page, Sizes};
use super::picture::{Picture, Pointer, Report, Told};
use super::scene::{Scene, Spot, rect};
use super::writing::Writing;
use super::{Calendar, Chosen, Event, View, grid, month, plan};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::date::Day;
use crate::focus::{Held as Holds, Spot as Seen, key};
use crate::list::Scrolled;
use crate::look::{self, Focus};
use crate::text::Size as Step;
use crate::theme::{Colors, Role as Paint};

/// So many events are told to whoever cannot see them, round the one with the keys.
const TOLD: usize = 400;

pub(super) struct State<Key> {
    /// Which calendar it is, so that another one at this place does not go on with it.
    who: u64,
    pub view: View,
    pub day: Day,
    pub chosen: Chosen<Key>,
    /// The first chosen event stays chosen when Tab goes on.
    pub keeps: bool,
    pub drag: Option<Drag<Key>>,
    pub writing: Option<Writing<Key>>,
    /// What is chosen is to come into sight.
    pub reveals: bool,
    /// The hours have not been scrolled to the begin of the work yet.
    fresh: bool,
    /// The day of a plan and the hours that it has shown.
    hours: Option<(Day, (i32, i32))>,
    pub modifiers: Modifiers,
    /// Where the keys are in the window, for a menu.
    pub stands: Point,
    focused: bool,
    /// A click gave the focus, so it does not show.
    quiet: bool,
    /// Where something is that is dragged from elsewhere.
    pub over: Option<Over>,
    /// How far the days were scrolled when what hangs there was laid out.
    pub moved: Vector,
    /// So many of the children are parts, and the others hang over them.
    parts: usize,
}

impl<Key> Focusable for State<Key> {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        (self.focused, self.quiet) = (true, false);
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

/// One of the two parts, as it was laid out.
pub(super) struct Part<'a, R> {
    pub scene: Rc<Scene>,
    reports: Rc<RefCell<Vec<Report>>>,
    content: Element<'a, Told, R>,
}

pub(super) struct Frame<'a, Key, Message, R> {
    pub(super) calendar: Calendar<'a, Key, Message, R>,
    pub(super) look: look::Calendar,
    who: u64,
    /// The names with the strip, where there are hours, and what scrolls.
    pub(super) parts: Vec<Part<'a, R>>,
}

impl<'a, Key, Message, R> Deref for Frame<'a, Key, Message, R> {
    type Target = Calendar<'a, Key, Message, R>;

    fn deref(&self) -> &Self::Target {
        &self.calendar
    }
}

impl<'a, Key: Clone + Eq + 'static, Message, R> Frame<'a, Key, Message, R> {
    fn new(calendar: Calendar<'a, Key, Message, R>) -> Self {
        let look = calendar.look.clone();
        let who = calendar.id.as_ref();
        Self {
            look: look.unwrap_or_else(look::Calendar::usual),
            who: who.map_or_else(|| key(&calendar.label), key),
            calendar,
            parts: Vec::new(),
        }
    }

    fn takes_focus(&self) -> bool {
        self.on_event.is_some() && !self.is_led()
    }

    pub(super) fn say(&self, shell: &mut Shell<'_, Message>, event: Event<Key>) {
        if let Some(on_event) = &self.on_event {
            shell.publish(on_event(event));
        }
    }

    /// The choice is another one. The program hears of it only when it is.
    pub(super) fn choose(
        &self,
        state: &mut State<Key>,
        chosen: Chosen<Key>,
        shell: &mut Shell<'_, Message>,
    ) {
        state.keeps = false;
        if state.chosen != chosen {
            state.chosen = chosen.clone();
            self.say(shell, Event::Choose(chosen));
        }
    }

    /// One of the chosen events is the first of them.
    pub(super) fn lead(&self, state: &mut State<Key>, key: Key, shell: &mut Shell<'_, Message>) {
        let mut keys = state.chosen.events().to_vec();
        keys.retain(|one| *one != key);
        keys.insert(0, key);
        self.choose(state, Chosen::Events(keys), shell);
    }

    pub(super) fn show(
        &self,
        state: &mut State<Key>,
        view: View,
        day: Day,
        shell: &mut Shell<'_, Message>,
    ) {
        if (state.view, state.day) != (view, day) {
            (state.view, state.day) = (view, day);
            self.say(shell, Event::Show { view, day });
        }
    }

    pub(super) fn entry(&self, key: &Key) -> Option<&'a Entry<Key>> {
        self.entries.iter().find(|entry| entry.key == *key)
    }

    pub(super) fn days(&self, state: &State<Key>) -> Vec<Day> {
        if let (View::List, Some((first, last))) = (state.view, self.listed) {
            let days = first.number()..=last.number();
            return days.filter_map(Day::of_number).collect();
        }
        let works = |day| (self.work)(day).hours.is_some();
        state.view.days(state.day, self.first, works)
    }

    /// The events as they show: the one that is dragged where the pointer has it.
    pub(super) fn shown<'s>(&'s self, state: &'s State<Key>) -> Vec<&'s Entry<Key>> {
        let mut shown: Vec<&Entry<Key>> = self.entries.iter().collect();
        let drag = state.drag.as_ref().filter(|drag| drag.moving);
        let Some((drag, (_, next))) = drag.and_then(|drag| Some((drag, drag.event.as_ref()?)))
        else {
            return shown;
        };
        let at = shown.iter().position(|entry| entry.key == next.key);
        match at {
            _ if drag.copies => shown.push(next),
            Some(at) if !drag.crossed => shown[at] = next,
            at => {
                // Over days that turned below it, it stands among the others.
                if let Some(at) = at {
                    shown.remove(at);
                }
                shown.push(next);
            }
        }
        shown
    }

    /// Whether what somebody writes still has its place.
    fn is_live(&self, state: &State<Key>) -> bool {
        match &state.writing {
            Some(Writing::New { slot, .. }) => {
                let chosen = self.is_led() || state.chosen.slot() == Some(*slot);
                state.view.has_hours() && chosen
            }
            Some(Writing::Name { key, .. }) => self.entry(key).is_some(),
            None => true,
        }
    }

    /// Runs `with` on what the pictures are made from.
    fn page<T>(
        &self,
        state: &State<Key>,
        sizes: Sizes,
        with: impl FnOnce(&Page<'_, Key>) -> T,
    ) -> T {
        let (shown, days) = (self.shown(state), self.days(state));
        let apart = self.beside && state.view.has_hours() || state.view == View::Plan;
        let beside = apart && !self.calendars.is_empty();
        let parts: Vec<Option<usize>> = if beside {
            (0..self.calendars.len()).map(Some).collect()
        } else {
            vec![None]
        };
        // The one with the keys first.
        let places = state.chosen.events().iter();
        let chosen: Vec<usize> = if state.chosen.events().len() > 8 {
            let all = shown.iter().enumerate();
            let all = all.filter(|(_, entry)| state.chosen.events().contains(&entry.key));
            all.map(|(at, _)| at).collect()
        } else {
            places
                .filter_map(|key| shown.iter().position(|entry| entry.key == *key))
                .collect()
        };
        let (typing, naming) = match &state.writing {
            Some(Writing::New { text, .. }) => (Some(text.as_str()), None),
            Some(Writing::Name { key, text, .. }) => {
                let at = shown.iter().position(|entry| entry.key == *key);
                (None, at.map(|at| (at, text.as_str())))
            }
            None => (None, None),
        };
        let slot = match &state.writing {
            Some(Writing::New { slot, .. }) => Some(*slot),
            _ => self.chosen_slot(state),
        };
        let hours = state.hours.filter(|(day, _)| *day == state.day);
        with(&Page {
            sizes,
            texts: &*self.words,
            days: &days,
            parts: &parts,
            grid: self.grid.clamp(5, 60) as i32,
            weeks: self.weeks.map(|rule| (self.first, rule)),
            work: &*self.work,
            zones: &self.zones,
            zone: &self.zone,
            now: self.now,
            day: state.day,
            entries: &shown,
            settled: self.entries,
            people: self.people,
            calendars: self.calendars,
            chosen: &chosen,
            slot,
            hours: hours.map(|(_, hours)| hours),
            typing,
            naming,
        })
    }

    /// The chosen place. In a plan it is in the row of a calendar, in the first one if nothing says which.
    pub(super) fn chosen_slot(&self, state: &State<Key>) -> Option<Slot> {
        let mut slot = state.chosen.slot()?;
        if state.view == View::Plan && !self.calendars.is_empty() {
            slot.calendar.get_or_insert(0);
        }
        Some(slot)
    }

    /// Where a place is in its picture.
    pub(super) fn place(&self, spot: Spot, calendar: Option<usize>) -> Option<Rectangle> {
        let mut scenes = self.parts.iter().map(|part| &part.scene);
        scenes.find_map(|scene| scene.place_in(spot, calendar))
    }

    /// Where chosen hours or days are in their picture.
    pub(super) fn slot_place(&self, state: &State<Key>, slot: &Slot) -> Option<Rectangle> {
        match slot.span() {
            Some((from, to)) if state.view.has_hours() => {
                let at = self.place(Spot::Hours(slot.first), slot.calendar)?;
                let part = |minute: i32| at.height * minute as f32 / 1440.0;
                Some(rect(at.x, at.y + part(from), at.width, part(to - from)))
            }
            span if state.view == View::Plan => {
                let scene = &self.parts.last()?.scene;
                let day = slot.first;
                let along = scene.spots.iter().find_map(|(_, spot)| match spot {
                    Spot::Along { day: one, from, to } if *one == day => Some((*from, *to)),
                    _ => None,
                });
                let (from, to) = along?;
                let at = scene.place_in(Spot::Along { day, from, to }, slot.calendar)?;
                let x = |minute: i32| {
                    at.width * (minute.clamp(from, to) - from) as f32 / (to - from) as f32
                };
                let (begin, end) = span.unwrap_or((from, to));
                Some(rect(at.x + x(begin), at.y, x(end) - x(begin), at.height))
            }
            _ => self.place(Spot::Day(slot.first), slot.calendar),
        }
    }
}

/// Scrolls until a part is in sight, or to it, and hears how far it is scrolled.
#[derive(Default)]
pub(super) struct Scroll {
    /// From where to where, and how much round it.
    to: Option<(f32, f32, f32)>,
    /// To there and nowhere else.
    jump: Option<f32>,
    moved: Vector,
}

impl Scroll {
    /// To `at`, where there is such a place.
    pub(super) fn to(at: Option<f32>) -> Self {
        Self {
            jump: at,
            ..Self::default()
        }
    }
}

impl Operation for Scroll {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        moved: Vector,
        state: &mut dyn Scrollable,
    ) {
        self.moved = moved;
        let sight = bounds.height;
        let to = match (self.to, self.jump) {
            (_, Some(to)) => to,
            (Some((top, bottom, room)), _) if top < moved.y || bottom - top > sight => top - room,
            (Some((_, bottom, room)), _) if bottom > moved.y + sight => bottom - sight + room,
            _ => return,
        };
        let y = to.min(content.height - sight).max(0.0);
        self.moved.y = y;
        state.scroll_to(AbsoluteOffset {
            x: None,
            y: Some(y),
        });
    }
}

impl<'a, Key, Message, R> Frame<'a, Key, Message, R>
where
    Key: Clone + Eq + 'static,
    R: Renderer<Font = Font> + 'a,
{
    fn sizes(&self, renderer: &R) -> Sizes {
        let body = renderer.default_size();
        let [small, text, title] = self.look.sizes.unwrap_or_else(|| {
            // The numbers over the days stand out, but the names beside them need their room.
            [Step::Note.of(body), body, Step::Heading.of(body)]
        });
        let [slot, row] = self.look.heights(self.density, small.0);
        Sizes {
            small: small.0,
            text: text.0,
            title: title.0,
            slot,
            row,
        }
    }

    fn part(&self, scene: Scene, size: Size, sizes: Sizes, scrolls: bool) -> Part<'a, R> {
        let scene = Rc::new(scene);
        let reports = Rc::new(RefCell::new(Vec::new()));
        let picture = Element::new(Picture {
            size,
            scene: Rc::clone(&scene),
            look: self.look.clone(),
            sizes,
            enabled: self.on_event.is_some(),
            reports: Rc::clone(&reports),
        });
        let content = if scrolls {
            let mut scrolls = scrollable(picture).height(Length::Fill);
            if let Some(id) = &self.scroll_id {
                scrolls = scrolls.id(id.clone());
            }
            if self.on_scroll.is_some() {
                scrolls = scrolls.on_scroll(told);
            }
            scrolls.into()
        } else {
            picture
        };
        Part {
            scene,
            reports,
            content,
        }
    }

    /// Both parts for this room, and how high the first is.
    fn parts(&self, state: &State<Key>, room: Size, sizes: Sizes) -> (Vec<Part<'a, R>>, f32) {
        self.page(state, sizes, |page| match state.view {
            View::Month => {
                let part = self.part(month::month(page, room), room, sizes, false);
                (vec![part], 0.0)
            }
            View::List => {
                let rows = rows(page.entries, page.days);
                let size = Size::new(room.width, agenda::height(page, &rows));
                let part = self.part(agenda::list(page, &rows, size), size, sizes, true);
                (vec![part], 0.0)
            }
            View::Plan => {
                let rows = plan::Rows::new(page, room.width);
                let high = plan::head_height(page);
                let head = Size::new(room.width, high);
                let size = Size::new(room.width, rows.height);
                let parts = vec![
                    self.part(plan::head(page, &rows, head), head, sizes, false),
                    self.part(plan::plan(page, &rows, size), size, sizes, true),
                ];
                (parts, high)
            }
            _ => {
                let high = grid::head_height(page);
                let head = Size::new(room.width, high);
                let hours = Size::new(room.width, grid::hours_height(page));
                let parts = vec![
                    self.part(grid::head(page, head), head, sizes, false),
                    self.part(grid::hours(page, hours), hours, sizes, true),
                ];
                (parts, high)
            }
        })
    }

    /// Where what is chosen is in the part that scrolls.
    fn standing(&self, state: &State<Key>) -> Option<(usize, Rectangle)> {
        let lead = state.chosen.events().first();
        if let Some(found) = lead.and_then(|lead| self.event_place(state, lead)) {
            return Some(found);
        }
        self.slot_part(state, &self.chosen_slot(state)?)
    }

    /// Scrolls what `scroll` says, and returns how far the part is scrolled then.
    pub(super) fn scroll(
        &mut self,
        trees: &mut [Tree],
        layout: Layout<'_>,
        renderer: &R,
        mut scroll: Scroll,
    ) -> Vector {
        let last = self.parts.iter_mut().zip(trees).zip(layout.children());
        if let Some(((part, tree), layout)) = last.last() {
            let content = part.content.as_widget_mut();
            content.operate(tree, layout, renderer, &mut scroll);
        }
        scroll.moved
    }
}

impl<'a, Key, Message, R> Widget<Message, Theme, R> for Frame<'a, Key, Message, R>
where
    Key: Clone + Eq + 'static,
    R: Renderer<Font = Font> + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Key>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            who: self.who,
            view: self.view,
            day: self.day,
            chosen: self.chosen.clone(),
            keeps: false,
            drag: None,
            writing: self.drafted(),
            reveals: false,
            fresh: true,
            hours: None,
            modifiers: Modifiers::default(),
            stands: Point::ORIGIN,
            focused: false,
            quiet: false,
            over: None,
            moved: Vector::ZERO,
            parts: 0,
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State<Key>>();
        if state.who != self.who {
            *tree = Tree {
                tag: self.tag(),
                state: self.state(),
                children: Vec::new(),
            };
            return;
        }
        // The program has the last word on what shows and what is chosen.
        state.fresh |= !state.view.has_hours() && self.view.has_hours();
        state.fresh |= state.view != View::Plan && self.view == View::Plan;
        (state.view, state.day) = (self.view, self.day);
        if state.chosen != self.chosen {
            state.chosen = self.chosen.clone();
            state.keeps = false;
            // With the keys at the program the calendar goes where it leads.
            state.reveals |= self.is_led() && state.drag.is_none();
        }
        if self.is_led() {
            state.writing = self.drafted();
        }
        if !self.is_live(state) {
            state.writing = None;
        }
        state.focused &= self.takes_focus();
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let room = limits.resolve(Length::Fill, Length::Fill, Size::ZERO);
        let sizes = self.sizes(renderer);
        let state = tree.state.downcast_mut::<State<Key>>();
        let is_plan = state.view == View::Plan;
        state.hours = is_plan.then(|| (state.day, self.page(state, sizes, plan::span)));
        let (parts, high) = self.parts(state, room, sizes);
        // Another kind of parts begins anew.
        let old = std::mem::replace(&mut state.parts, parts.len());
        if old != parts.len() {
            let new = parts.iter().map(|part| Tree::new(&part.content));
            tree.children.splice(..old, new);
        }
        for (tree, part) in tree.children.iter_mut().zip(&parts) {
            tree.diff(&part.content);
        }
        self.parts = parts;
        let last = self.parts.len() - 1;
        let mut nodes = Vec::with_capacity(2);
        for (at, (part, tree)) in self.parts.iter_mut().zip(&mut tree.children).enumerate() {
            let height = if at == last {
                (room.height - high).max(0.0)
            } else {
                high
            };
            let limits = Limits::new(Size::ZERO, Size::new(room.width, height));
            let node = part.content.as_widget_mut().layout(tree, renderer, &limits);
            nodes.push(node.move_to(Point::new(0.0, if at == last { high } else { 0.0 })));
        }
        let node = layout::Node::with_children(room, nodes);
        let state = tree.state.downcast_mut::<State<Key>>();
        let hours = state.view.has_hours();
        let mut scroll = Scroll::default();
        if std::mem::take(&mut state.reveals) {
            let found = self.standing(state).filter(|(at, _)| *at == last);
            scroll.to = found.map(|(_, at)| (at.y, at.y + at.height, sizes.slot));
        } else if hours && state.fresh {
            // Half an hour before the work begins.
            let work = (self.work)(state.day).minutes();
            let from = work.map_or(8 * 60, |(from, _)| from) - 30;
            let minute = sizes.slot / self.grid.clamp(5, 60) as f32;
            scroll.jump = Some(from.max(0) as f32 * minute);
        } else if is_plan && state.fresh {
            // Another view may have been scrolled.
            scroll.jump = Some(0.0);
        }
        if hours || is_plan {
            state.fresh = false;
        }
        if scroll.to.is_some() || scroll.jump.is_some() {
            self.scroll(&mut tree.children, Layout::new(&node), renderer, scroll);
        }
        self.hang(tree, node, renderer)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        self.goes(tree, layout, renderer, operation);
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<State<Key>>();
        if self.takes_focus() {
            crate::focus::no_text(operation, self.id.as_ref(), bounds, state);
        }
        if state.focused && (state.writing.is_some() || state.drag.is_some()) {
            operation.custom(None, bounds, &mut Holds);
        }
        if let Some(drag) = &state.drag {
            drag.tell(bounds, operation);
        }
        let sizes = self.sizes(renderer);
        let shows = state.focused && !state.quiet;
        let stands = self.standing(state);
        let mut grid = Info::new(Role::Grid, self.label.clone());
        grid.state.disabled = self.on_event.is_none();
        let days = self.days(state);
        if let (Some(first), Some(last)) = (days.first(), days.last()) {
            let mut words = self.words.day(*first);
            if first != last {
                words = format!("{words} – {}", self.words.day(*last));
            }
            grid.state.value = Some(words);
        }
        let focused = state.focused && stands.is_none();
        access::report(operation, self.id.as_ref(), bounds, &grid, focused);
        self.page(state, sizes, |page| {
            if state.view == View::Plan {
                self.plan_reports(state, page, stands, bounds.width);
            } else {
                self.reports(state, page, stands);
            }
        });
        if shows && let Some((at, place)) = stands {
            let corner = layout.child(at).position() - Point::ORIGIN;
            if at + 1 < self.parts.len() || state.view == View::Month {
                operation.custom(None, place + corner, &mut Seen::Part);
            }
        }
        operation.traverse(&mut |operation| {
            let children = tree.children.iter_mut().zip(layout.children());
            for (part, (tree, layout)) in self.parts.iter_mut().zip(children) {
                let content = part.content.as_widget_mut();
                content.operate(tree, layout, renderer, operation);
            }
            let parts = self.parts.len();
            let children = tree.children.iter_mut().zip(layout.children()).skip(parts);
            for ((_, element), (tree, layout)) in self.calendar.hung.iter_mut().zip(children) {
                let element = element.as_widget_mut();
                element.operate(tree, layout, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Input,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let parts = self.parts.len();
        let children = tree.children.iter_mut().zip(layout.children()).skip(parts);
        for ((_, element), (tree, layout)) in self.calendar.hung.iter_mut().zip(children) {
            element.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let event = &*crate::focus::keypad::meant(event);
        let bounds = layout.bounds();
        let captured = shell.is_event_captured();
        let mut said: Vec<Vec<Told>> = Vec::new();
        for ((part, tree), layout) in (self.parts.iter_mut())
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            let mut told = Vec::new();
            let mut inside = Shell::new(&mut told);
            if captured {
                inside.capture_event();
            }
            part.content.as_widget_mut().update(
                tree,
                event,
                layout,
                cursor,
                renderer,
                clipboard,
                &mut inside,
                viewport,
            );
            if inside.is_event_captured() {
                shell.capture_event();
            }
            if inside.is_layout_invalid() {
                shell.invalidate_layout();
            }
            shell.request_redraw_at(inside.redraw_request());
            said.push(told);
        }
        self.watches(tree, event, layout, cursor, renderer, shell);
        if self.slips(tree, layout, renderer) {
            shell.invalidate_layout();
        }
        let state = tree.state.downcast_mut::<State<Key>>();
        let mut changed = false;
        let is_press = matches!(
            event,
            Input::Mouse(mouse::Event::ButtonPressed(_))
                | Input::Touch(touch::Event::FingerPressed { .. })
        );
        if is_press {
            let within = cursor.position_over(bounds);
            let within = within.is_some_and(|at| viewport.contains(at));
            let has = within && self.takes_focus();
            // With the keys at the program a press here says itself whether it is beside the title.
            if !has && !(within && self.is_led()) && state.writing.is_some() {
                self.finish(state, shell);
                changed = true;
            }
            if state.focused || has {
                shell.request_redraw();
            }
            (state.focused, state.quiet) = (has, true);
        }
        // What scrolls comes last, and its content knows what is in sight.
        let last = self.parts.len().saturating_sub(1);
        for (at, told) in said.into_iter().enumerate() {
            for told in told {
                let place = layout.child(at).bounds();
                let by = if at == last && self.view != View::Month {
                    told.sight.position() - place.position()
                } else {
                    Vector::ZERO
                };
                self.pointer(state, told, by, shell);
                changed |= !matches!(told.what, Pointer::Scrolled(_));
            }
        }
        match event {
            Input::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
                let drag = state.drag.as_mut();
                changed |= drag.is_some_and(|drag| drag.holds_keys(*modifiers));
            }
            Input::Keyboard(keyboard::Event::KeyPressed {
                key,
                modifiers,
                text,
                repeat,
                ..
            }) if !captured => {
                let is_escape = *key == keyboard::Key::Named(keyboard::key::Named::Escape);
                if state.focused || is_escape && state.drag.is_some() {
                    if let Some((part, place)) = self.standing(state) {
                        let corner = layout.child(part).position() - Point::ORIGIN;
                        let moved = if part == last {
                            let scroll = Scroll::default();
                            self.scroll(&mut tree.children, layout, renderer, scroll)
                        } else {
                            Vector::ZERO
                        };
                        let place = place + corner - moved;
                        let at = Point::new(place.x + 12.0, place.y + place.height.min(24.0));
                        let far = Point::new(bounds.x + bounds.width, bounds.y + bounds.height);
                        let state = tree.state.downcast_mut::<State<Key>>();
                        state.stands =
                            Point::new(at.x.clamp(bounds.x, far.x), at.y.clamp(bounds.y, far.y));
                    }
                    let state = tree.state.downcast_mut::<State<Key>>();
                    let text = text.as_deref();
                    if self.key(state, (key, text, *modifiers, *repeat), shell) {
                        state.quiet = false;
                        shell.capture_event();
                        changed = true;
                    }
                }
            }
            Input::Window(window::Event::RedrawRequested(now)) => {
                changed |= self.turn(state, *now, shell);
            }
            _ => {}
        }
        let state = tree.state.downcast_mut::<State<Key>>();
        if !state.focused && !self.is_led() && state.writing.is_some() {
            // The keys went elsewhere, as with Tab.
            self.finish(state, shell);
            changed = true;
        }
        if changed {
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &R,
    ) -> mouse::Interaction {
        let children = self.parts.iter().zip(&tree.children).zip(layout.children());
        let interactions = children.map(|((part, tree), layout)| {
            let content = part.content.as_widget();
            content.mouse_interaction(tree, layout, cursor, viewport, renderer)
        });
        let hung = self
            .hung
            .iter()
            .zip((tree.children.iter().zip(layout.children())).skip(self.parts.len()));
        let hung = hung.map(|((_, element), (tree, layout))| {
            let element = element.as_widget();
            element.mouse_interaction(tree, layout, cursor, viewport, renderer)
        });
        interactions.chain(hung).max().unwrap_or_default()
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let parts = self.parts.len();
        let children = tree.children.iter_mut().zip(layout.children()).skip(parts);
        let hung = self.calendar.hung.iter_mut().zip(children);
        let open: Vec<_> = hung
            .filter_map(|((_, element), (tree, layout))| {
                let element = element.as_widget_mut();
                element.overlay(tree, layout, renderer, viewport, translation)
            })
            .collect();
        (!open.is_empty()).then(|| overlay::Group::with_children(open).overlay())
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let children = self.parts.iter().zip(&tree.children).zip(layout.children());
        for ((part, tree), layout) in children {
            let content = part.content.as_widget();
            content.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
        let children = tree.children.iter().zip(layout.children());
        let children = children.skip(self.parts.len());
        for ((_, element), (tree, layout)) in self.hung.iter().zip(children) {
            renderer.with_layer(*viewport, |renderer| {
                let element = element.as_widget();
                element.draw(tree, renderer, theme, style, layout, cursor, viewport);
            });
        }
        let state = tree.state.downcast_ref::<State<Key>>();
        let Focus::Ring(ring) = self.look.focus else {
            return;
        };
        if state.focused && !state.quiet && ring.width > 0.0 {
            let color = ring.color.map_or_else(
                || Colors::of(theme).get(Paint::Text).into(),
                |color| color(theme),
            );
            // Inside, because a calendar mostly fills what clips it.
            renderer.with_layer(*viewport, |renderer| {
                let quad = Quad {
                    bounds: layout.bounds(),
                    border: Border::default().color(color).width(ring.width),
                    ..Quad::default()
                };
                renderer.fill_quad(quad, Color::TRANSPARENT);
            });
        }
    }
}

impl<Key: Clone + Eq + 'static, Message, R> Frame<'_, Key, Message, R> {
    /// Gives each picture what is to be said of it: the days with their events in the order of the
    /// list, and what is chosen for something new.
    fn reports(
        &self,
        state: &State<Key>,
        page: &Page<'_, Key>,
        stands: Option<(usize, Rectangle)>,
    ) {
        let taken = stands.filter(|_| state.chosen.slot().is_some());
        let order = rows(page.entries, page.days);
        // Those round the one with the keys, or the first ones.
        let lead = page.chosen.first();
        let here = lead.and_then(|lead| {
            let is = |row: &agenda::Row| matches!(row, agenda::Row::Event(at, _) if at == lead);
            order.iter().position(is)
        });
        let from = here.map_or(0, |at| at.saturating_sub(TOLD / 2));
        let from = from.min(order.len().saturating_sub(TOLD));
        let mut told = vec![false; page.entries.len()];
        for (number, part) in self.parts.iter().enumerate() {
            let mut reports = Vec::new();
            let mut events: HashMap<usize, Vec<Rectangle>> = HashMap::new();
            let mut columns: HashMap<Day, Rectangle> = HashMap::new();
            let mut rests: HashMap<Day, Rectangle> = HashMap::new();
            for (at, spot) in &part.scene.spots {
                match spot {
                    Spot::Event(event) => events.entry(*event).or_default().push(*at),
                    Spot::Day(day) | Spot::Hours(day) => {
                        columns.entry(*day).or_insert(*at);
                    }
                    Spot::Rest(day) => {
                        rests.insert(*day, *at);
                    }
                    _ => {}
                }
            }
            let hours = self.parts.len() > 1 && number == 1;
            let strip = self.parts.len() > 1 && number == 0;
            let say_day = |reports: &mut Vec<Report>, day: Day, empty: bool| {
                let Some(column) = columns.get(&day) else {
                    return;
                };
                let mut info = Info::new(Role::List, self.words.day(day));
                let today = (day == page.now.day).then(|| self.words.today());
                let nothing = empty.then(|| self.words.nothing());
                let more: Vec<String> = today.into_iter().chain(nothing).collect();
                info.description = (!more.is_empty()).then(|| more.join(", "));
                reports.push((info, *column, false));
            };
            if let Some((at, place)) = taken.filter(|(at, _)| *at == number) {
                let _ = at;
                if let Some(slot) = state.chosen.slot() {
                    let mut info = Info::new(Role::ListItem, self.slot_words(&slot));
                    info.state.checked = Some(true);
                    reports.push((info, place, state.focused));
                }
            }
            for day in page.days {
                let mut any = false;
                let mut left = Vec::new();
                let begin = order.partition_point(|row| row.day() < *day);
                let own = order[begin..].iter().take_while(|row| row.day() == *day);
                for (at, row) in own.enumerate() {
                    let at = begin + at;
                    let agenda::Row::Event(event, _) = *row else {
                        continue;
                    };
                    any = true;
                    let entry = page.entries[event];
                    if hours && entry.is_bar() || strip && !entry.is_bar() {
                        continue;
                    }
                    if !(from..from + TOLD).contains(&at) {
                        continue;
                    }
                    let column = columns.get(day);
                    let own = events.get(&event).and_then(|places| {
                        let is = |place: &&Rectangle| {
                            column.is_none_or(|column| column.intersects(place))
                        };
                        places.iter().find(is).or(places.first())
                    });
                    let Some(place) = own.or(rests.get(day)).or(column) else {
                        continue;
                    };
                    left.push((event, *place));
                }
                // The strip names every day, and the other part those with something in them.
                if !hours || !left.is_empty() {
                    say_day(&mut reports, *day, !any);
                }
                for (event, place) in left {
                    let first = !std::mem::replace(&mut told[event], true);
                    let entry = page.entries[event];
                    let mut info = Info::new(Role::ListItem, self.entry_words(page, entry));
                    info.description.clone_from(&entry.description);
                    info.state.checked = Some(page.chosen.contains(&event));
                    let focused = first && state.focused && lead == Some(&event);
                    reports.push((info, place, focused));
                }
            }
            part.reports.replace(reports);
        }
    }

    /// The same for a plan: the day, and each row with what stands in it.
    fn plan_reports(
        &self,
        state: &State<Key>,
        page: &Page<'_, Key>,
        stands: Option<(usize, Rectangle)>,
        width: f32,
    ) {
        let [head, body] = self.parts.as_slice() else {
            return;
        };
        let mut day = Info::new(Role::List, self.words.day(page.day));
        day.description = (page.now.day == page.day).then(|| self.words.today());
        let size = Size::new(width, plan::head_height(page));
        let at = Rectangle::with_size(size);
        head.reports.replace(vec![(day, at, false)]);
        let mut reports = Vec::new();
        if let (Some(slot), Some((_, place))) = (self.chosen_slot(state), stands) {
            let group = slot.calendar.and_then(|at| page.calendars.get(at));
            let words = self.slot_words(&slot);
            let words = match group {
                Some(group) => format!("{}, {words}", group.name),
                None => words,
            };
            let mut info = Info::new(Role::ListItem, words);
            info.state.checked = Some(true);
            reports.push((info, place, state.focused));
        }
        let rows = plan::Rows::new(page, width);
        let lead = page.chosen.first();
        // Those round the one with the keys, or the first ones.
        let order = rows.told().flat_map(|(.., events)| events);
        let order: Vec<usize> = order.collect();
        let here = lead.and_then(|lead| order.iter().position(|one| one == lead));
        let from = here.map_or(0, |at| at.saturating_sub(TOLD / 2));
        let from = from.min(order.len().saturating_sub(TOLD));
        let places: HashMap<usize, Rectangle> = body
            .scene
            .spots
            .iter()
            .filter_map(|(at, spot)| match spot {
                Spot::Event(event) => Some((*event, *at)),
                _ => None,
            })
            .collect();
        let list = |name: String, empty: bool| {
            let mut info = Info::new(Role::List, name);
            info.description = empty.then(|| self.words.nothing());
            info
        };
        let mut number = 0;
        for (part, at, events) in rows.told() {
            let group = part.and_then(|part| page.calendars.get(part));
            let name = group.map_or_else(|| self.words.day(page.day), |group| group.name.clone());
            reports.push((list(name, events.is_empty()), at, false));
            for event in events {
                number += 1;
                let Some(place) = places.get(&event) else {
                    continue;
                };
                if !(from..from + TOLD).contains(&(number - 1)) {
                    continue;
                }
                let entry = page.entries[event];
                let mut info = Info::new(Role::ListItem, self.entry_words(page, entry));
                info.description.clone_from(&entry.description);
                info.state.checked = Some(page.chosen.contains(&event));
                let focused = state.focused && lead == Some(&event);
                reports.push((info, *place, focused));
            }
        }
        let mut room = TOLD;
        for (one, at) in page.people.iter().zip(rows.told_people()) {
            let today = one.taken.iter().filter(|one| one.is_on(page.day));
            let today: Vec<_> = today.collect();
            let mut info = list(one.name.clone(), today.is_empty() && one.note.is_none());
            if one.note.is_some() {
                info.description.clone_from(&one.note);
            }
            reports.push((info, at, false));
            for entry in today.into_iter().take(room) {
                room -= 1;
                let words = [agenda::when(page, entry), plan::says(page, entry)];
                let words = words.into_iter().filter(|words| !words.is_empty());
                let words: Vec<_> = words.collect();
                let place = entry.minutes_on(page.day);
                let place = place.map_or(at, |taken| rows.taken(taken, at.y, at.height));
                reports.push((Info::new(Role::ListItem, words.join(", ")), place, false));
            }
        }
        body.reports.replace(reports);
    }

    /// When, what, how it counts and where: a long place cuts off nothing that matters.
    fn entry_words(&self, page: &Page<'_, Key>, entry: &Entry<Key>) -> String {
        let words = &self.words;
        let asked = (entry.asked && !entry.cancelled).then(|| words.asked());
        let all = [
            agenda::when(page, entry),
            page.title(entry),
            words.held(entry.held),
            asked.unwrap_or_default(),
            if entry.cancelled {
                words.cancelled()
            } else {
                String::new()
            },
            entry.place.clone(),
        ];
        let all: Vec<String> = all.into_iter().filter(|words| !words.is_empty()).collect();
        all.join(", ")
    }

    fn slot_words(&self, slot: &Slot) -> String {
        let words = &self.words;
        let day = words.day(slot.first);
        if slot.minutes.is_some() {
            let (from, to) = (words.time(slot.from().time), words.time(slot.to().time));
            return format!("{day}, {from} – {to}");
        }
        if slot.first == slot.last {
            day
        } else {
            format!("{day} – {}", words.day(slot.last))
        }
    }
}

/// How far the part is scrolled, for the program.
fn told(to: scrollable::Viewport) -> Told {
    let what = Pointer::Scrolled(Scrolled {
        offset: to.absolute_offset().y,
        height: to.bounds().height,
        total: to.content_bounds().height,
    });
    Told {
        what,
        at: Point::ORIGIN,
        corner: Vector::ZERO,
        sight: Rectangle::default(),
    }
}

impl<'a, Key, Message, R> From<Calendar<'a, Key, Message, R>> for Element<'a, Message, R>
where
    Key: Clone + Eq + 'static,
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(calendar: Calendar<'a, Key, Message, R>) -> Self {
        Self::new(Frame::new(calendar))
    }
}
