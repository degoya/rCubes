//! The month as iced sees it.

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::layout::{self, Limits, Node};
use iced_core::mouse::{self, Button};
use iced_core::text::{Alignment, LineHeight, Renderer, Shaping, Text, Wrapping};
use iced_core::touch::{self, Finger};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Background, Border, Clipboard, Color, Event, Font, Layout, Length, Padding, Point, Rectangle,
    Shell, Size, Theme, Vector, Widget, alignment::Vertical, overlay, renderer, window,
};

use super::{Day, Month, WeekRule, Weekday};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::float::Tooltip;
use crate::focus::{Held, Spot, key};
use crate::input::{icon_button, quietly};
use crate::look::{self, DayStatus, Focus};
use crate::text::{Size as Step, shortened};

/// The weeks that show. No month needs more.
const WEEKS: usize = 6;
/// A finger that goes so far scrolls, and takes no day.
const FAR: f32 = 10.0;
/// Behind the title.
const GAP: f32 = 4.0;
/// The bar below today, and how far it is above the end of the ground.
const MARK: (Size, f32) = (Size::new(12.0, 2.0), 2.0);

/// When the month takes keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Keys {
    /// While it has the focus.
    Focus,
    /// Always, as an open menu does.
    All,
}

struct Press {
    day: Day,
    finger: Option<Finger>,
    /// Where it went down, in the window.
    from: Point,
}

struct State {
    /// Which month it is, so that another one at this place does not go on with it.
    who: u64,
    /// Where the keys are. Its month shows.
    day: Day,
    /// What the program said last: where to go, and what is chosen.
    said: [Option<Day>; 3],
    /// One end of a span that has no other one yet.
    begun: Option<Day>,
    /// Where the pointer or the keys were last, so where the span would end.
    tip: Day,
    focused: bool,
    /// A click gave the focus, so it does not show.
    quiet: bool,
    over: Option<Day>,
    press: Option<Press>,
}

impl State {
    /// Ends the press of this finger, or of the pointer.
    fn end(&mut self, finger: Option<Finger>) -> Option<Press> {
        self.press.take_if(|press| press.finger == finger)
    }
}

impl Focusable for State {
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

pub(super) struct Grid<'a, Message, R> {
    month: Month<'a, Message>,
    look: look::Month,
    keys: Keys,
    who: u64,
    /// Made when it is laid out: only then it is known which month shows.
    head: Option<Head<'a, R>>,
}

/// The line above the days.
struct Head<'a, R> {
    /// The first day of the month that it is for.
    month: Day,
    /// Whether the arrows lead anywhere.
    turns: [bool; 2],
    /// The title, and the arrows back and on. Their message only says that one was pressed.
    parts: [Element<'a, (), R>; 3],
}

/// Where the days lie.
struct Places {
    corner: Point,
    cell: Size,
}

impl Places {
    fn cell(&self, at: usize) -> Rectangle {
        let (column, row) = ((at % 7) as f32, (at / 7) as f32);
        let corner = Vector::new(column * self.cell.width, row * self.cell.height);
        Rectangle::new(self.corner + corner, self.cell)
    }
}

impl<'a, Message, R> Grid<'a, Message, R> {
    pub fn new(month: Month<'a, Message>, keys: Keys) -> Self {
        let look = month.look.clone();
        let who = month.id.as_ref().map_or_else(|| key(&month.label), key);
        Self {
            look: look.unwrap_or_else(|| look::Month::usual(month.density)),
            month,
            keys,
            who,
            head: None,
        }
    }

    fn takes_focus(&self) -> bool {
        self.keys == Keys::Focus
            && self.month.is_enabled()
            && !matches!(self.look.focus, Focus::Program)
    }

    fn said(&self) -> [Option<Day>; 3] {
        let last = self.month.span.as_ref().and_then(|span| span.chosen[1]);
        [self.month.at, self.month.chosen, last]
    }

    fn weeks(&self) -> f32 {
        self.month.weeks.map_or(0.0, |_| self.look.weeks.0)
    }

    /// The days below the names of the weekdays.
    fn places(&self, bounds: Rectangle) -> Places {
        let (height, gap, _) = self.look.head;
        let left = self.weeks();
        Places {
            corner: Point::new(bounds.x + left, bounds.y + height + gap + self.look.row),
            cell: Size::new((bounds.width - left).max(0.0) / 7.0, self.look.row),
        }
    }

    /// The number of the first day that shows with the month of `day`.
    fn start(&self, day: Day) -> i32 {
        let first = day.first_of_month();
        first.number() - first.days_into(self.month.first)
    }

    /// All days that show, with their places.
    fn days(
        &self,
        day: Day,
        bounds: Rectangle,
    ) -> impl Iterator<Item = (Day, Rectangle)> + use<Message, R> {
        let (start, places) = (self.start(day), self.places(bounds));
        (0..7 * WEEKS).filter_map(move |at| {
            let day = Day::of_number(start + at as i32)?;
            Some((day, places.cell(at)))
        })
    }

    /// Whether the pointer is a hand over this day.
    fn is_hand(&self, day: Day) -> bool {
        self.month.is_open(day) && !self.look.arrow_pointer
    }

    /// The rows that have a day, each with the number of its week.
    fn numbers(
        &self,
        day: Day,
        rule: WeekRule,
    ) -> impl Iterator<Item = (usize, u32)> + use<Message, R> {
        let start = self.start(day);
        (0..WEEKS).filter_map(move |row| {
            let first = start + 7 * row as i32;
            let mut days = first..first + 7;
            days.any(|day| Day::of_number(day).is_some())
                .then(|| (row, Day::week_from(first, rule)))
        })
    }

    fn day_at(&self, state: &State, bounds: Rectangle, point: Point) -> Option<Day> {
        let mut days = self.days(state.day, bounds);
        days.find(|(_, place)| place.contains(point))
            .map(|(day, _)| day)
    }

    /// The keys are on this day now.
    fn go(&self, state: &mut State, to: Day, shell: &mut Shell<'_, Message>) {
        let to = self.month.within(to);
        state.tip = to;
        if to == state.day {
            return;
        }
        state.day = to;
        if let Some(on_show) = &self.month.on_show {
            shell.publish(on_show(to));
        }
        // Another month has another title.
        shell.invalidate_layout();
        shell.request_redraw();
    }

    fn choose(&self, state: &mut State, day: Day, shell: &mut Shell<'_, Message>) {
        if let Some(span) = self.month.span.as_ref().filter(|_| self.month.is_open(day)) {
            self.go(state, day, shell);
            match state.begun.take() {
                Some(other) => shell.publish((span.send)([other.min(day), other.max(day)])),
                None => state.begun = Some(day),
            }
            shell.request_redraw();
            return;
        }
        if let Some(on_choose) = &self.month.on_choose
            && self.month.is_open(day)
        {
            self.go(state, day, shell);
            shell.publish(on_choose(day));
        }
    }

    /// Whether the key is one of the month.
    fn key(
        &self,
        state: &mut State,
        (key, modifiers, repeat): (&Key, Modifiers, bool),
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let Key::Named(key) = key else {
            return false;
        };
        let day = state.day;
        let months = if modifiers == Modifiers::SHIFT { 12 } else { 1 };
        let to = match key {
            Named::PageUp if (modifiers - Modifiers::SHIFT).is_empty() => day.plus_months(-months),
            Named::PageDown if (modifiers - Modifiers::SHIFT).is_empty() => day.plus_months(months),
            _ if !modifiers.is_empty() => return false,
            Named::ArrowLeft => day.plus_days(-1),
            Named::ArrowRight => day.plus_days(1),
            Named::ArrowUp => day.plus_days(-7),
            Named::ArrowDown => day.plus_days(7),
            Named::Home => day.first_of_month(),
            Named::End => day.last_of_month(),
            // Alone the month lets go of the day. Below a field it closes, and with it all of that.
            Named::Escape if self.keys == Keys::Focus => return state.begun.take().is_some(),
            Named::Enter | Named::Space => {
                // The key that opened it may still be down.
                if !repeat {
                    self.choose(state, day, shell);
                }
                return true;
            }
            _ => return false,
        };
        self.go(state, to, shell);
        true
    }

    /// The first and the last day of the span that shows. An open end is as far away as can be.
    fn span(&self, state: &State) -> Option<[Day; 2]> {
        let span = self.month.span.as_ref()?;
        let held = state.press.as_ref().filter(|press| press.finger.is_none());
        let held = held.map(|press| press.day).filter(|day| *day != state.tip);
        if let Some(begun) = state.begun.or(held) {
            return Some([begun.min(state.tip), begun.max(state.tip)]);
        }
        match span.chosen {
            [None, None] => None,
            [first, last] => {
                let (first, last) = (first.unwrap_or(Day::MIN), last.unwrap_or(Day::MAX));
                (first <= last).then_some([first, last])
            }
        }
    }

    /// Whether it is an end that was taken already.
    fn is_end(&self, state: &State, day: Day) -> bool {
        match (&self.month.span, state.begun) {
            (Some(_), Some(begun)) => begun == day,
            (Some(span), None) => span.chosen.contains(&Some(day)),
            (None, _) => self.month.chosen == Some(day),
        }
    }

    /// The corners of a day: straight where the days between both ends join it.
    fn corners(&self, state: &State, day: Day, radius: f32) -> Border {
        let [mut left, mut right] = [radius; 2];
        if let Some([first, last]) = self.span(state).filter(|[first, last]| first < last) {
            if day == first {
                right = 0.0;
            }
            if day == last {
                left = 0.0;
            }
        }
        let corners = iced_core::border::Radius::default().left(left).right(right);
        Border::default().rounded(corners)
    }

    /// The span in words, for whoever cannot see it.
    fn span_words(&self, state: &State) -> Option<String> {
        let span = self.month.span.as_ref()?;
        let [first, last] = match state.begun {
            Some(begun) => [Some(begun), None],
            None => span.chosen,
        };
        let words = |day: Option<Day>| day.map(|day| self.month.words.day(day));
        let words = [words(first), words(last)].map(Option::unwrap_or_default);
        let words = words.join(" – ");
        (first.or(last).is_some()).then(|| words.trim().to_owned())
    }

    fn status(&self, state: &State, day: Day) -> DayStatus {
        let chosen = self.is_end(state, day);
        let span = self.span(state);
        DayStatus {
            chosen,
            within: !chosen && span.is_some_and(|[first, last]| first <= day && day <= last),
            today: self.month.today == day,
            outside: (day.year(), day.month()) != (state.day.year(), state.day.month()),
            disabled: !self.month.is_open(day),
            hovered: state.over == Some(day),
            pressed: state.press.as_ref().is_some_and(|press| press.day == day),
            cursor: state.day == day,
            focused: self.keys == Keys::All || state.focused && !state.quiet,
        }
    }
}

impl<'a, Message, R> Grid<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn head(&self, day: Day) -> Head<'a, R> {
        let hints = |look: &Option<look::Tooltip>| look.clone().unwrap_or_default();
        let turns = [false, true].map(|on| self.month.turns(day, on));
        let mut title = shortened(self.month.words.month(day)).shaping(self.look.shaping);
        let (size, font) = self.look.title;
        if let Some(size) = size {
            title = title.points(size);
        }
        if let Some(font) = font {
            title = title.font(font);
        }
        let title = Tooltip::whole(title).look(hints(&self.look.hints));
        let words = [self.month.words.previous(), self.month.words.next()];
        let [previous, next] = [0, 1].map(|at| {
            let mut button = icon_button(self.look.signs[at], "", turns[at].then_some(()));
            button = match &self.look.arrows {
                Some(look) => button.look(look.clone()),
                None => button.density(self.month.density),
            };
            match &self.look.hints {
                Some(look) => Tooltip::new(button.face(), words[at].clone())
                    .look(look.clone())
                    .into(),
                None => button.face(),
            }
        });
        Head {
            month: day.first_of_month(),
            turns,
            parts: [title.into(), previous, next],
        }
    }
}

fn info(role: Role, label: String) -> Info {
    Info::new(role, label)
}

fn less(place: Rectangle, inset: Padding) -> Rectangle {
    place.shrink(inset)
}

impl<'a, Message, R> Widget<Message, Theme, R> for Grid<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            who: self.who,
            day: self.month.start(),
            said: self.said(),
            begun: self.month.span.as_ref().and_then(|span| span.begun),
            tip: self.month.start(),
            focused: false,
            quiet: false,
            over: None,
            press: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::empty(), Tree::empty(), Tree::empty()]
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        if state.who != self.who {
            *tree = Tree {
                tag: self.tag(),
                state: self.state(),
                children: self.children(),
            };
            return;
        }
        let said = self.said();
        // Whoever has just taken a day stays there, whichever end it is.
        let is_end = self.month.span.is_some() && self.is_end(state, state.day);
        let counts = if is_end { 1 } else { said.len() };
        for (now, before) in said.iter().zip(state.said).take(counts) {
            if let Some(day) = now.filter(|_| *now != before) {
                (state.day, state.tip) = (day, day);
                break;
            }
        }
        state.said = said;
        state.day = self.month.within(state.day);
        if self.month.span.is_none() {
            state.begun = None;
        }
        state.focused &= self.takes_focus();
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let day = tree.state.downcast_ref::<State>().day;
        // A button that is already painted knows its status, and a new one would look disabled.
        let is_same = self.head.as_ref().is_some_and(|head| {
            head.month == day.first_of_month()
                && head.turns == [false, true].map(|on| self.month.turns(day, on))
        });
        if !is_same {
            let head = self.head(day);
            for (tree, part) in tree.children.iter_mut().zip(&head.parts) {
                tree.diff(part);
            }
            self.head = Some(head);
        }
        let (height, gap, inset) = self.look.head;
        let width = self.look.width.min(limits.max().width);
        let rows = (WEEKS + 1) as f32 * self.look.row;
        let mut nodes = Vec::with_capacity(3);
        if let Some(head) = &mut self.head {
            let [title, previous, next] = &mut head.parts;
            let mut right = width;
            let mut lay = |part: &mut Element<'a, (), R>, at: usize, room: f32| {
                let limits = Limits::new(Size::ZERO, Size::new(room.max(0.0), height));
                let tree = &mut tree.children[at];
                part.as_widget_mut().layout(tree, renderer, &limits)
            };
            let middle = |size: Size| (height - size.height) / 2.0;
            for (part, at) in [(next, 2), (previous, 1)] {
                let node = lay(part, at, width);
                right -= node.size().width;
                let y = middle(node.size());
                nodes.push(node.move_to(Point::new(right, y)));
            }
            let node = lay(title, 0, right - inset - GAP);
            let y = middle(node.size());
            nodes.push(node.move_to(Point::new(inset, y)));
        }
        nodes.reverse();
        layout::Node::with_children(Size::new(width, height + gap + rows), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let (bounds, id) = (layout.bounds(), self.month.id.as_ref());
        let state = tree.state.downcast_mut::<State>();
        if self.takes_focus() {
            crate::focus::no_text(operation, id, bounds, state);
        }
        if state.focused && state.begun.is_some() {
            operation.custom(None, bounds, &mut Held);
        }
        let has_keys = state.focused || self.keys == Keys::All;
        let is_seen = self.keys == Keys::All || state.focused && !state.quiet;
        let mut grid = info(Role::Grid, self.month.label.clone());
        grid.state.value = Some(self.month.words.month(state.day));
        grid.state.disabled = !self.month.is_enabled();
        grid.description = self.span_words(state);
        access::report(operation, id, bounds, &grid, false);
        for (day, place) in self.days(state.day, bounds) {
            let status = self.status(state, day);
            let mut cell = info(Role::GridCell, self.month.words.day(day));
            cell.description = status.today.then(|| self.month.words.today());
            cell.state.checked = Some(status.chosen || status.within);
            cell.state.disabled = status.disabled;
            let focused = has_keys && status.cursor;
            if is_seen && status.cursor {
                operation.custom(None, place, &mut Spot::Part);
            }
            access::report(operation, None, place, &cell, focused);
        }
        let Some(Head { turns, parts, .. }) = &mut self.head else {
            return;
        };
        let names = [self.month.words.previous(), self.month.words.next()];
        for (at, name) in names.into_iter().enumerate() {
            let mut arrow = info(Role::Button, name);
            arrow.state.disabled = !turns[at];
            access::report(
                operation,
                None,
                layout.child(at + 1).bounds(),
                &arrow,
                false,
            );
        }
        operation.traverse(&mut |operation| {
            let children = tree.children.iter_mut().zip(layout.children());
            for (part, (tree, layout)) in parts.iter_mut().zip(children) {
                let part = part.as_widget_mut();
                part.operate(tree, layout, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        let within = cursor.position_over(bounds);
        let within = within.filter(|at| viewport.contains(*at));
        let is_press = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        if is_press {
            // A click gives it the focus, and one elsewhere takes it, also where something else
            // used the click.
            let has = within.is_some() && self.takes_focus() && !shell.is_event_captured();
            if state.focused || has {
                shell.request_redraw();
            }
            (state.focused, state.quiet) = (has, true);
        }
        // Also when something else uses the event, or a press would never end.
        let ended = match event {
            // The end of a press may never arrive. The next one of the same takes its place.
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => {
                state.end(None);
                None
            }
            Event::Touch(touch::Event::FingerPressed { id, .. }) => {
                state.end(Some(*id));
                None
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) => state.end(None),
            Event::Touch(
                touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
            ) => state.end(Some(*id)),
            Event::Touch(touch::Event::FingerMoved { id, position })
                if (state.press.as_ref())
                    .is_some_and(|press| press.from.distance(*position) > FAR) =>
            {
                state.end(Some(*id));
                None
            }
            Event::Window(window::Event::Unfocused) => {
                state.press = None;
                None
            }
            _ => None,
        };
        if ended.is_some() || matches!(event, Event::Window(window::Event::Unfocused)) {
            shell.request_redraw();
        }
        let mut turned = None;
        // While a day is held, a second finger turns no page.
        let is_second = is_press && state.press.is_some();
        if let Some(head) = self.head.as_mut().filter(|_| !is_second) {
            let children = tree.children.iter_mut().zip(layout.children());
            for (at, (part, (tree, layout))) in head.parts.iter_mut().zip(children).enumerate() {
                let pressed = quietly(shell, |shell| {
                    part.as_widget_mut().update(
                        tree, event, layout, cursor, renderer, clipboard, shell, viewport,
                    );
                });
                if pressed {
                    turned = Some(if at == 1 { -1 } else { 1 });
                }
            }
        }
        if let Some(by) = turned {
            self.go(state, state.day.plus_months(by), shell);
        }
        let over = within.and_then(|at| self.day_at(state, bounds, at));
        let over = over.filter(|day| self.month.is_open(*day));
        // The last finger is where the pointer is, but it rests on nothing.
        let seen = over.filter(|_| !matches!(event, Event::Touch(_)));
        if seen != state.over && !matches!(event, Event::Keyboard(_)) {
            state.over = seen;
            if let Some(day) = seen {
                state.tip = day;
            }
            shell.request_redraw();
        }
        if shell.is_event_captured() {
            return;
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                // A second finger changes nothing.
                let (Some(day), Some(at), None) = (over, within, &state.press) else {
                    return;
                };
                let (finger, from) = match event {
                    Event::Touch(touch::Event::FingerPressed { id, position }) => {
                        (Some(*id), *position)
                    }
                    _ => (None, at),
                };
                if self.look.on_press && finger.is_none() {
                    self.choose(state, day, shell);
                } else {
                    state.press = Some(Press { day, finger, from });
                }
                shell.request_redraw();
                // A finger may scroll what lies around the month.
                if finger.is_none() {
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(_))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                let Some(press) = ended else {
                    return;
                };
                let takes = match event {
                    // What it went down on may have moved along with it, up to where it scrolls.
                    Event::Touch(touch::Event::FingerLifted { position, .. }) => {
                        let mut days = self.days(state.day, bounds);
                        let place = days.find(|(day, _)| *day == press.day);
                        press.from.distance(*position) <= FAR
                            && place.is_some_and(|(_, place)| place.intersects(viewport))
                    }
                    _ => over == Some(press.day),
                };
                // A drag from one day to another is a span.
                let other = over.filter(|day| {
                    self.month.span.is_some()
                        && state.begun.is_none()
                        && press.finger.is_none()
                        && *day != press.day
                });
                if let Some(day) = other {
                    self.choose(state, press.day, shell);
                    self.choose(state, day, shell);
                } else if takes {
                    self.choose(state, press.day, shell);
                }
                shell.capture_event();
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                modifiers,
                repeat,
                ..
            }) if self.keys == Keys::All || state.focused && self.takes_focus() => {
                let used = self.key(state, (key, *modifiers, *repeat), shell);
                if used {
                    state.quiet = false;
                    shell.request_redraw();
                }
                if used || self.keys == Keys::All {
                    shell.capture_event();
                }
            }
            _ => {}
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
        let state = tree.state.downcast_ref::<State>();
        let at = cursor.position().filter(|at| viewport.contains(*at));
        let day = at.and_then(|at| self.day_at(state, layout.bounds(), at));
        if day.is_some_and(|day| self.is_hand(day)) {
            return mouse::Interaction::Pointer;
        }
        let parts = self.head.iter().flat_map(|head| &head.parts);
        parts
            .zip(tree.children.iter().zip(layout.children()))
            .map(|(part, (tree, layout))| {
                let part = part.as_widget();
                part.mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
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
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        for (part, (tree, layout)) in self
            .head
            .iter()
            .flat_map(|head| &head.parts)
            .zip(tree.children.iter().zip(layout.children()))
        {
            let part = part.as_widget();
            part.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
        let body = renderer.default_size();
        let usual = self.look.font.unwrap_or_else(|| renderer.default_font());
        let numbers = self.look.text.unwrap_or(body);
        let small = self.look.text.unwrap_or_else(|| Step::Note.of(body));
        let write = |renderer: &mut R, words: String, size, font, place: Rectangle, color| {
            if let Some(clip) = place.intersection(viewport) {
                let text = Text {
                    content: words,
                    bounds: place.size(),
                    size,
                    line_height: LineHeight::default(),
                    font,
                    align_x: Alignment::Center,
                    align_y: Vertical::Center,
                    shaping: Shaping::Advanced,
                    wrapping: Wrapping::None,
                };
                renderer.fill_text(text, place.center(), color, clip);
            }
        };
        let fill = |renderer: &mut R, bounds: Rectangle, border: Border, ground: Background| {
            let quad = renderer::Quad {
                bounds,
                border,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, ground);
        };
        let names = self.look.names.style(theme, ());
        let places = self.places(bounds);
        for (at, weekday) in Weekday::ALL.iter().enumerate() {
            let column = (at + 7 - self.month.first as usize) % 7;
            let place = places.cell(column) - Vector::new(0.0, self.look.row);
            let words = self.month.words.weekday(*weekday);
            write(renderer, words, small, usual, place, names);
        }
        if let Some(rule) = self.month.weeks {
            for (row, week) in self.numbers(state.day, rule) {
                let place = Rectangle {
                    x: bounds.x,
                    width: (self.look.weeks.0 - self.look.weeks.1).max(0.0),
                    ..places.cell(7 * row)
                };
                write(renderer, week.to_string(), small, usual, place, names);
            }
        }
        let mut frame = None;
        if let Some([first, last]) = self.span(state) {
            let (ground, edge) = self.look.between.style(theme, ());
            let days = self.days(state.day, bounds);
            for (day, place) in days.filter(|(day, _)| first <= *day && *day <= last) {
                let room = less(place, self.look.inset.0);
                // Whole dots, or a line shows where two of them meet.
                // It ends where the ground of an end begins, or both are darker than one of them.
                let end = self.look.day.style(theme, self.status(state, day)).ground;
                let half = if end.is_some() { room.width / 2.0 } else { 0.0 };
                let from = if day == first {
                    place.center_x() + half
                } else {
                    place.x.round()
                };
                let to = if day == last {
                    place.center_x() - half
                } else {
                    (place.x + place.width).round()
                };
                let part = |y, height| Rectangle {
                    x: from,
                    y,
                    width: to - from,
                    height,
                };
                if to > from {
                    let none = Border::default();
                    fill(renderer, part(room.y, room.height), none, ground.into());
                    let below = room.y + room.height - 1.0;
                    for y in [room.y, below] {
                        fill(renderer, part(y, 1.0), none, edge.into());
                    }
                }
            }
        }
        for (day, place) in self.days(state.day, bounds) {
            let status = self.status(state, day);
            let style = self.look.day.style(theme, status);
            let ground = less(place, self.look.inset.0);
            if let Some(color) = style.ground {
                fill(
                    renderer,
                    ground,
                    self.corners(state, day, style.radius),
                    color,
                );
            }
            if let Some(color) = style.disc {
                let side = ground.height;
                let disc = Rectangle {
                    x: ground.center_x() - side / 2.0,
                    width: side,
                    ..ground
                };
                let round = Border::default().rounded(side / 2.0);
                fill(renderer, disc, round, color.into());
            }
            let bar = |y: f32| Rectangle {
                x: place.center_x() - MARK.0.width / 2.0,
                y,
                ..Rectangle::with_size(MARK.0)
            };
            if let Some(color) = style.mark {
                let y = ground.y + ground.height - MARK.0.height - MARK.1;
                fill(renderer, bar(y), Border::default(), color.into());
            }
            if let Some(color) = style.line {
                let line = Rectangle {
                    height: 1.0,
                    x: place.center_x() - MARK.0.width,
                    width: 2.0 * MARK.0.width,
                    ..bar(place.center_y())
                };
                fill(renderer, line, Border::default(), color.into());
            }
            if style.frame.width > 0.0 {
                frame = Some((less(place, self.look.inset.1), style.frame));
            }
            let own = self.look.today.filter(|_| status.today);
            let font = own.unwrap_or(usual);
            let words = day.day().to_string();
            write(renderer, words, numbers, font, place, style.text);
        }
        if let Some((place, border)) = frame {
            fill(renderer, place, border, Color::TRANSPARENT.into());
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let parts = &mut self.head.as_mut()?.parts;
        let children = tree.children.iter_mut().zip(layout.children());
        let hints: Vec<_> = parts
            .iter_mut()
            .zip(children)
            .filter_map(|(part, (tree, layout))| {
                let part = part.as_widget_mut();
                let hint = part.overlay(tree, layout, renderer, viewport, moved)?;
                Some(hint.map(&|()| unreachable!("a hint sends nothing")))
            })
            .collect();
        (!hints.is_empty()).then(|| overlay::Group::with_children(hints).overlay())
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::Plain;
    use super::*;

    #[test]
    fn a_row_without_days_has_no_number() {
        let numbers = |day| {
            let month: Month<'_, ()> = super::super::month("Start", None, day, Plain);
            let grid: Grid<'_, (), iced_widget::Renderer> = Grid::new(month, Keys::Focus);
            let numbers = grid.numbers(day, WeekRule::FourDays);
            numbers.map(|(_, week)| week).collect::<Vec<_>>()
        };
        assert_eq!(numbers(Day::MAX), [48, 49, 50, 51, 52]);
        assert_eq!(numbers(Day::MIN), [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn the_pointer_over_a_day_is_that_of_the_program() {
        let day = Day::MIN;
        let usual = look::Month::usual(crate::theme::Density::Normal);
        for (look, hand) in [(usual.clone(), true), (usual.arrow_pointer(), false)] {
            let month = super::super::month("Start", None, day, Plain);
            let month = month.on_choose(|_| ()).look(look);
            let grid: Grid<'_, (), iced_widget::Renderer> = Grid::new(month, Keys::Focus);
            assert_eq!(grid.is_hand(day), hand);
        }
    }
}
