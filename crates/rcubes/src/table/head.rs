//! The head of a table: one stop for the keyboard, however many columns there are.

use std::rc::Rc;

use iced_core::alignment::Horizontal;
use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::layout::{self, Limits, Node};
use iced_core::mouse::{self, Button};
use iced_core::time::Instant;
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Border, Clipboard, Color, Event as Input, Font, Layout, Length, Point, Rectangle, Shell, Size,
    Theme, Vector, Widget, overlay, renderer, text,
    touch::{self, Finger},
    window,
};
use iced_widget::{Row, button::Status, container};

use super::fit::Width;
use super::{Column, Event};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::carry::{Effect, Here, Report};
use crate::clock::Click;
use crate::float::Tooltip;
use crate::focus::Held;
use crate::icon::{Icon, icon};
use crate::list::{Across, Hand};
use crate::look;
use crate::text::shortened;
use crate::theme::{self, Colors};

/// How far a title is dragged before it moves the column.
const FAR: f32 = 6.0;
/// What a key adds to a width.
const STEP: f32 = 8.0;
/// So near to an end a dragged title moves the others along, and so far in a second.
const EDGE: f32 = 24.0;
const SPEED: f32 = 360.0;

/// A column that is in sight.
pub(super) struct Title<Of> {
    pub column: Column<Of>,
    pub width: f32,
    /// The rows are sorted by it, from small to large or the other way.
    pub sorted: Option<bool>,
}

type Tell<'a, Of, Message> = Rc<dyn Fn(Event<Of>) -> Message + 'a>;

pub(super) struct Head<'a, Of, Message, R> {
    titles: Vec<Title<Of>>,
    faces: Vec<Element<'a, Message, R>>,
    left: f32,
    look: look::Head,
    on_columns: Option<Tell<'a, Of, Message>>,
    /// Where the places of [`Across`] begin, from the left.
    pub across_left: f32,
    pub tells_more: bool,
    pub fixed_order: bool,
    /// Where the titles are while some of them are scrolled to the side.
    pub across: Option<Rc<Across>>,
}

/// A width that is being dragged.
struct Grip<Of> {
    id: Of,
    /// It is the border at the right of its column, which grows to the right then.
    right: bool,
    was: f32,
    from: f32,
    moved: bool,
}

/// A title that is held.
struct Press<Of> {
    id: Of,
    from: Point,
    moves: bool,
}

struct State<Of> {
    focused: bool,
    /// It had the keyboard before.
    led: bool,
    /// The title that the keyboard is on.
    at: Option<Of>,
    over: Option<usize>,
    grip: Option<Grip<Of>>,
    press: Option<Press<Of>>,
    /// The last picture in which the dragged title moved the others along.
    scrolled: Option<Instant>,
    click: Option<(Click, Of)>,
    pointer: Point,
    /// What holds the border or the title, when it is no mouse.
    finger: Option<Finger>,
    /// From where its events are to where that is in here, because of what is scrolled.
    moved: Vector,
}

impl<Of> State<Of> {
    /// Whether a border or a title is dragged, or may be yet.
    fn is_held(&self) -> bool {
        self.grip.is_some() || self.press.is_some()
    }
}

impl<Of> Focusable for State<Of> {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

impl<'a, Of, Message, R> Head<'a, Of, Message, R>
where
    Of: Clone + PartialEq + 'static,
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    pub fn new(
        titles: Vec<Title<Of>>,
        left: f32,
        look: look::Head,
        on_columns: Option<Tell<'a, Of, Message>>,
    ) -> Self {
        let faces = titles.iter().map(|title| face(title, &look)).collect();
        Self {
            titles,
            faces,
            left,
            look,
            on_columns,
            across_left: 0.0,
            tells_more: false,
            fixed_order: false,
            across: None,
        }
    }

    fn tell(&self, event: Event<Of>, shell: &mut Shell<'_, Message>) {
        if let Some(on_columns) = &self.on_columns {
            shell.publish(on_columns(event));
        }
    }

    fn takes_keys(&self) -> bool {
        self.on_columns.is_some() && !self.titles.is_empty() && !self.look.keyless
    }

    fn find(&self, id: &Of) -> Option<usize> {
        self.titles.iter().position(|title| title.column.id == *id)
    }

    /// The title that the keyboard is on, the first one at the start.
    fn at(&self, state: &State<Of>) -> usize {
        state.at.as_ref().and_then(|id| self.find(id)).unwrap_or(0)
    }

    /// Where a title begins and ends in the window.
    fn place(&self, at: usize, bounds: Rectangle) -> Rectangle {
        let before = self.titles[..at].iter();
        let before: f32 = before.map(|title| title.width + self.look.gap).sum();
        let moved = self.across.as_ref().map_or(0.0, |across| across.moved(at));
        Rectangle {
            x: bounds.x + self.left + before - moved,
            y: bounds.y,
            width: self.titles[at].width,
            height: self.look.height,
        }
    }

    fn title_at(&self, point: Point, bounds: Rectangle) -> Option<usize> {
        (0..self.titles.len()).find(|at| {
            let seen = self.seen(*at, self.place(*at, bounds), bounds);
            seen.is_some_and(|seen| seen.contains(point))
        })
    }

    /// The columns, while some of them scroll.
    fn loose(&self) -> Option<&Rc<Across>> {
        self.across.as_ref().filter(|across| across.scrolls())
    }

    /// Where the titles that scroll are to be seen, with the border behind the last one.
    fn window(&self, bounds: Rectangle) -> Option<Rectangle> {
        let across = self.loose()?;
        // The rows begin where the first title does, less what stands before the cells.
        let before = self.across_left;
        let window = across.window_in(bounds.x + before, bounds);
        let end = (bounds.x + bounds.width).min(window.x + window.width + self.look.gap);
        Some(Rectangle {
            width: end - window.x,
            ..window
        })
    }

    /// What is to be seen of something in the column at `at`, which may be behind those that stay.
    fn seen(&self, at: usize, place: Rectangle, bounds: Rectangle) -> Option<Rectangle> {
        match self.window(bounds) {
            Some(window) if at >= self.stays() => place.intersection(&window),
            _ => Some(place),
        }
    }

    fn stays(&self) -> usize {
        self.across.as_ref().map_or(0, |across| across.stays())
    }

    fn show(&self, at: usize) {
        if let Some(across) = self.loose() {
            across.show(at);
        }
    }

    /// While a title is dragged to one end of those that scroll, they go on. Whether it is there.
    fn goes_on(&self, state: &mut State<Of>, now: Instant, bounds: Rectangle) -> bool {
        let is_dragged = state.press.as_ref().is_some_and(|press| press.moves);
        let Some((across, window)) = self.loose().zip(self.window(bounds)) else {
            state.scrolled = None;
            return false;
        };
        let (from_left, from_right) = (
            state.pointer.x - window.x,
            window.x + window.width - state.pointer.x,
        );
        let speed = if !is_dragged || from_left < 0.0 && self.stays() > 0 {
            0.0
        } else if from_left < EDGE && across.wanted() > 0.0 {
            -SPEED
        } else if from_right < EDGE && across.wanted() < across.farthest() {
            SPEED
        } else {
            0.0
        };
        if speed == 0.0 {
            state.scrolled = None;
            return false;
        }
        if let Some(last) = state.scrolled.replace(now) {
            // After a long pause between two pictures it does not leap.
            let passed = now.duration_since(last).as_secs_f32().min(0.05);
            across.by(speed * passed);
        }
        true
    }

    /// The column whose width the border before the title at `at` sets, and whether it stands at that
    /// one's right. Before the column that takes the rest the one at its left grows to the right,
    /// after it the one at its right to the left. So the border stays under the pointer.
    fn held_by(&self, at: usize) -> Option<(usize, bool)> {
        let is_rest = |title: &Title<Of>| matches!(title.column.width, Width::Rest { .. });
        let rest = self.titles.iter().position(is_rest);
        // Where the columns scroll, none of them takes what others leave.
        let rest = rest.filter(|_| self.loose().is_none());
        let (one, right) = match rest {
            Some(rest) if at > rest => (at, false),
            _ => (at.checked_sub(1)?, true),
        };
        let title = self.titles.get(one)?;
        (!is_rest(title) && title.column.drags).then_some((one, right))
    }

    /// The borders that can be dragged: the place, and what they set.
    fn grips(&self, bounds: Rectangle) -> impl Iterator<Item = (Rectangle, usize, bool)> + '_ {
        let until = self.titles.len() + usize::from(self.held_by(self.titles.len()).is_some());
        (1..until).filter_map(move |at| {
            let (one, right) = self.held_by(at)?;
            let before = self.place(at - 1, bounds);
            let place = Rectangle {
                x: before.x + before.width,
                width: self.look.gap,
                ..before
            };
            let place = self.seen(at - 1, place, bounds)?;
            Some((place, one, right))
        })
    }

    /// Where a dragged title would go: before the title of this number.
    fn goal(&self, x: f32, bounds: Rectangle) -> usize {
        let stays = self.stays();
        let is_loose = |window: Rectangle| stays == 0 || x >= window.x;
        let columns = match self.window(bounds) {
            Some(window) if is_loose(window) => stays..self.titles.len(),
            Some(_) => 0..stays,
            None => 0..self.titles.len(),
        };
        let from = columns.start;
        let middles = columns.map(|at| self.place(at, bounds).center_x());
        from + middles.take_while(|middle| *middle < x).count()
    }

    fn move_to(&self, id: &Of, goal: usize, shell: &mut Shell<'_, Message>) {
        if self.fixed_order {
            return;
        }
        let Some(at) = self.find(id) else {
            return;
        };
        // Before itself and before the next one is where it is.
        if goal == at || goal == at + 1 {
            return;
        }
        let before = self.titles.get(goal).map(|title| title.column.id.clone());
        let id = id.clone();
        self.tell(Event::Move { id, before }, shell);
    }

    fn key(
        &self,
        state: &mut State<Of>,
        key: &Key,
        modifiers: Modifiers,
        bounds: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let at = self.at(state);
        let Some(title) = self.titles.get(at) else {
            return false;
        };
        let (Key::Named(key), id) = (key, title.column.id.clone()) else {
            return false;
        };
        let last = self.titles.len() - 1;
        let mut go = |to: usize| {
            state.at = Some(self.titles[to].column.id.clone());
            self.show(to);
        };
        let way = match key {
            Named::ArrowLeft => -1.0,
            Named::ArrowRight => 1.0,
            _ => 0.0,
        };
        if modifiers.is_empty() {
            match key {
                Named::ArrowLeft => go(at.saturating_sub(1)),
                Named::ArrowRight => go((at + 1).min(last)),
                Named::Home => go(0),
                Named::End => go(last),
                Named::Enter | Named::Space if title.column.sorts => {
                    self.tell(Event::Sort(id), shell);
                }
                Named::Delete if title.column.drags && title.column.width.held(0.0).is_some() => {
                    self.tell(Event::Width(id, None), shell);
                }
                Named::ContextMenu => self.menu(at, bounds, shell),
                _ => return false,
            }
        } else if modifiers == Modifiers::SHIFT && *key == Named::F10 {
            self.menu(at, bounds, shell);
        } else if modifiers == Modifiers::SHIFT && way != 0.0 {
            // From what the program holds: in a narrow table it is shown narrower than that.
            let now = title.column.width.now().unwrap_or(title.width);
            let width = title.column.width.held(now + way * STEP);
            if let Some(width) = width.filter(|_| title.column.drags) {
                self.tell(Event::Width(id, Some(width)), shell);
            }
        } else if modifiers == Modifiers::COMMAND && way != 0.0 {
            go(at);
            if self.fixed_order {
                // It stays, and so does what is in sight.
            } else if way > 0.0 {
                self.show((at + 1).min(last));
                self.move_to(&id, (at + 2).min(last + 1), shell);
            } else {
                self.show(at.saturating_sub(1));
                self.move_to(&id, at.saturating_sub(1), shell);
            }
        } else {
            return false;
        }
        shell.request_redraw();
        true
    }

    fn menu(&self, at: usize, bounds: Rectangle, shell: &mut Shell<'_, Message>) {
        let place = self.place(at, bounds);
        // It may be cut off, or behind the columns that stay.
        let place = match self.window(bounds) {
            Some(window) if at >= self.stays() => Rectangle {
                x: place.x.min(window.x + window.width).max(window.x),
                ..place
            },
            _ => place,
        };
        let id = self.titles[at].column.id.clone();
        let at = Point::new(place.x, place.y + place.height);
        self.tell(Event::Menu { id, at }, shell);
    }

    fn pressed(
        &self,
        state: &mut State<Of>,
        at: Point,
        bounds: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        let grip = self.grips(bounds).find(|(place, ..)| place.contains(at));
        if let Some((_, one, right)) = grip {
            let title = &self.titles[one];
            let id = title.column.id.clone();
            let before = state.click.take().filter(|(_, other)| *other == id);
            let click = Click::new(at, Button::Left, before.map(|(click, _)| click));
            state.click = Some((click, id.clone()));
            if click.is_double {
                self.tell(Event::Width(id, None), shell);
            } else {
                state.grip = Some(Grip {
                    id,
                    right,
                    was: title.column.width.now().unwrap_or(title.width),
                    from: at.x,
                    moved: false,
                });
            }
        } else if let Some(one) = self.title_at(at, bounds) {
            state.click = None;
            state.press = Some(Press {
                id: self.titles[one].column.id.clone(),
                from: at,
                moves: false,
            });
        }
        shell.capture_event();
        shell.request_redraw();
    }

    fn moved(&self, state: &mut State<Of>, to: Point, shell: &mut Shell<'_, Message>) -> bool {
        if let Some(grip) = &mut state.grip {
            let by = to.x - grip.from;
            let wanted = grip.was + if grip.right { by } else { -by };
            let one = self.find(&grip.id).map(|at| &self.titles[at]);
            let width = one.and_then(|title| {
                let width = title.column.width.held(wanted)?;
                (Some(width) != title.column.width.now()).then_some(width)
            });
            if by != 0.0 {
                // To take it again at once is no double click.
                state.click = None;
            }
            if let Some(width) = width {
                grip.moved = true;
                self.tell(Event::Width(grip.id.clone(), Some(width)), shell);
            }
            return true;
        }
        if let Some(press) = &mut state.press {
            press.moves |= !self.fixed_order && (to.x - press.from.x).abs() >= FAR;
            if press.moves {
                shell.request_redraw();
            }
            return true;
        }
        false
    }

    fn let_go(
        &self,
        state: &mut State<Of>,
        at: Option<Point>,
        bounds: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Some(grip) = state.grip.take() {
            if grip.moved && self.tells_more {
                self.tell(Event::Held(grip.id), shell);
            }
            shell.capture_event();
        }
        if let Some(press) = state.press.take() {
            shell.capture_event();
            shell.request_redraw();
            let Some(at) = at else {
                return;
            };
            if press.moves {
                self.move_to(&press.id, self.goal(at.x, bounds), shell);
            } else if let Some(one) = self.title_at(at, bounds)
                && let column = &self.titles[one].column
                && column.id == press.id
                && column.sorts
            {
                self.tell(Event::Sort(press.id), shell);
            }
        }
    }

    fn status(&self, state: &State<Of>, at: usize) -> Status {
        let title = &self.titles[at];
        let is_held = |press: &Press<Of>| press.id == title.column.id;
        if self.on_columns.is_none() || !title.column.sorts {
            Status::Active
        } else if state.press.as_ref().is_some_and(is_held) {
            Status::Pressed
        } else if state.over == Some(at) {
            Status::Hovered
        } else {
            Status::Active
        }
    }
}

/// The words of a title, with the arrow of the direction.
fn face<'a, Of, Message, R>(title: &Title<Of>, look: &look::Head) -> Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let mut words = shortened(title.column.title.clone()).shaping(look.shaping);
    if let Some(font) = look.font {
        words = words.font(font);
    }
    if let Some(size) = look.text {
        words = words.points(size);
    }
    let (size, gap) = look.arrow.unwrap_or_default();
    let arrow = title.sorted.filter(|_| look.arrow.is_some());
    let arrow = arrow.map(|ascending| {
        let sign = if ascending {
            Icon::Collapse
        } else {
            Icon::Expand
        };
        icon(sign, size)
    });
    if let Some((sign, size)) = title.column.sign {
        // There is room for one of the two.
        let sign = container(arrow.unwrap_or_else(|| icon(sign, size))).center(Length::Fill);
        let words = title.column.tip.as_ref().unwrap_or(&title.column.title);
        let mut tip = Tooltip::new(sign, words.clone());
        if let Some(look) = &look.tip {
            tip = tip.look(look.clone());
        }
        return tip.into();
    }
    // The arrow has its room first.
    let room = match &arrow {
        Some(_) => (title.width - size - gap).max(0.0),
        None => title.width,
    };
    let right = title.column.align == Horizontal::Right;
    let mut words = container(words).max_width(room);
    if look.arrow_at_edge && !right {
        words = words.width(room);
    }
    let row = Row::new()
        .spacing(gap)
        .align_y(iced_core::Alignment::Center);
    // At the right the words stay above the numbers.
    let row = if right {
        row.push(arrow).push(words)
    } else {
        row.push(words).push(arrow)
    };
    let Some(words) = &title.column.tip else {
        return row.into();
    };
    let mut tip = Tooltip::new(row, words.clone());
    if let Some(look) = &look.tip {
        tip = tip.look(look.clone());
    }
    tip.into()
}

impl<Of, Message, R> Widget<Message, Theme, R> for Head<'_, Of, Message, R>
where
    Of: Clone + PartialEq + 'static,
    R: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Of>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Of> {
            focused: false,
            led: false,
            at: None,
            over: None,
            grip: None,
            press: None,
            scrolled: None,
            click: None,
            pointer: Point::ORIGIN,
            finger: None,
            moved: Vector::ZERO,
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.faces.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State<Of>>();
        state.focused &= self.takes_keys();
        if self.on_columns.is_none() {
            // Nobody hears of the release then.
            state.grip = None;
            state.press = None;
        }
        tree.diff_children(&self.faces);
    }

    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fill,
            Length::Fixed(self.look.height + self.look.line),
        )
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let size = Size::new(limits.max().width, self.look.height + self.look.line);
        let places: Vec<_> = (0..self.titles.len())
            .map(|at| self.place(at, Rectangle::with_size(size)))
            .collect();
        let faces = self.faces.iter_mut().zip(&mut tree.children);
        let parts = faces.zip(&self.titles).zip(places);
        let nodes = parts.map(|(((face, child), title), place)| {
            let limits = Limits::new(Size::ZERO, place.size());
            let node = face.as_widget_mut().layout(child, renderer, &limits);
            let left = match title.column.align {
                Horizontal::Left => 0.0,
                Horizontal::Center => (place.width - node.size().width) / 2.0,
                Horizontal::Right => place.width - node.size().width,
            };
            let above = (place.height - node.size().height) / 2.0;
            node.move_to(Point::new(
                place.x + left.max(0.0),
                place.y + above.max(0.0),
            ))
        });
        layout::Node::with_children(size, nodes.collect())
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<State<Of>>();
        if self.takes_keys() {
            crate::focus::no_text(operation, None, bounds, state);
        }
        if state.is_held() {
            operation.custom(None, bounds, &mut Held);
        }
        let held = state.press.as_ref().filter(|press| press.moves);
        if let Some(at) = held.and_then(|press| self.find(&press.id)) {
            let title = self.titles[at].column.title.clone();
            let hand = Hand::out_of(0, title, false, state.finger);
            Report::holds(&hand, operation, bounds);
            // It goes to the nearest place, wherever the pointer is.
            Report::Over(Here::does(Effect::Order)).tell(operation, bounds);
        }
        let at = self.at(state);
        let count = self.titles.len();
        for (one, title) in self.titles.iter().enumerate() {
            let info = Info {
                role: Role::Column,
                label: title.column.title.clone(),
                description: title.column.tip.clone(),
                state: access::State {
                    ascending: title.sorted,
                    position: Some((one + 1, count)),
                    ..access::State::default()
                },
            };
            let focused = state.focused && one == at;
            access::report(operation, None, self.place(one, bounds), &info, focused);
        }
        let window = self.window(bounds);
        let stays = window.map_or(count, |_| self.stays());
        let faces = self.faces.iter_mut().zip(&mut tree.children);
        let mut faces = faces.zip(layout.children());
        for ((face, child), place) in faces.by_ref().take(stays) {
            let face = face.as_widget_mut();
            face.operate(child, place, renderer, operation);
        }
        if let Some((window, across)) = window.zip(self.across.as_ref()) {
            across.report(window, operation, &mut |operation| {
                for ((face, child), place) in faces.by_ref() {
                    let face = face.as_widget_mut();
                    face.operate(child, place, renderer, operation);
                }
            });
        }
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
        let event = &*crate::focus::keypad::meant(event);
        // For the hints: a title itself takes nothing.
        let bounds = layout.bounds();
        let window = self.window(bounds);
        let stays = self.stays();
        let hides = |at: usize| at >= stays && window.is_some_and(|window| !cursor.is_over(window));
        let faces = self.faces.iter_mut().zip(&mut tree.children);
        for (at, ((face, child), place)) in faces.zip(layout.children()).enumerate() {
            let face = face.as_widget_mut();
            let cursor = if hides(at) { cursor.levitate() } else { cursor };
            face.update(
                child, event, place, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let state = tree.state.downcast_mut::<State<Of>>();
        if state.led != state.focused {
            state.led = state.focused;
            if state.focused {
                self.show(self.at(state));
            }
        }
        if let Input::Window(window::Event::RedrawRequested(now)) = event
            && self.goes_on(state, *now, bounds)
        {
            shell.request_redraw();
        }
        // Also when something else took the press.
        if matches!(
            event,
            Input::Mouse(mouse::Event::ButtonPressed(_))
                | Input::Touch(touch::Event::FingerPressed { .. })
        ) && std::mem::take(&mut state.focused)
        {
            shell.request_redraw();
        }
        if self.on_columns.is_none() || shell.is_event_captured() {
            return;
        }
        let within = cursor.position_over(bounds);
        let over = within.and_then(|at| self.title_at(at, bounds));
        if over != state.over {
            state.over = over;
            shell.request_redraw();
        }
        // The pointer may be at another finger.
        let here = |state: &State<Of>| match event {
            Input::Touch(
                touch::Event::FingerMoved { position, .. }
                | touch::Event::FingerLifted { position, .. },
            ) => Some(*position + state.moved),
            _ => cursor.land().position(),
        };
        match event {
            Input::Mouse(mouse::Event::ButtonPressed(button)) => match (button, within) {
                (Button::Left, Some(at)) => {
                    state.finger = None;
                    self.pressed(state, at, bounds, shell);
                }
                (Button::Right, Some(at)) => {
                    if let Some(one) = over {
                        let id = self.titles[one].column.id.clone();
                        self.tell(Event::Menu { id, at }, shell);
                    } else if self.tells_more {
                        self.tell(Event::Beside { at }, shell);
                    }
                    shell.capture_event();
                }
                _ => {}
            },
            Input::Touch(touch::Event::FingerPressed { id, position }) => {
                if let Some(at) = within
                    && state.grip.is_none()
                    && state.press.is_none()
                {
                    state.finger = Some(*id);
                    state.moved = at - *position;
                    self.pressed(state, at, bounds, shell);
                }
            }
            Input::Touch(
                touch::Event::FingerMoved { id, .. }
                | touch::Event::FingerLifted { id, .. }
                | touch::Event::FingerLost { id, .. },
            ) if state.finger != Some(*id) => {}
            // Some systems move the pointer along with the first finger.
            Input::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::ButtonReleased(_))
                if state.finger.is_some() && state.is_held() => {}
            Input::Mouse(mouse::Event::CursorMoved { .. })
            | Input::Touch(touch::Event::FingerMoved { .. }) => {
                if let Some(at) = here(state) {
                    state.pointer = at;
                    if self.moved(state, at, shell) {
                        shell.capture_event();
                    }
                }
            }
            Input::Mouse(mouse::Event::ButtonReleased(Button::Left))
            | Input::Touch(touch::Event::FingerLifted { .. }) => {
                self.let_go(state, here(state), bounds, shell);
            }
            Input::Touch(touch::Event::FingerLost { .. }) => {
                self.let_go(state, None, bounds, shell);
            }
            Input::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                if state.is_held() && *key == Key::Named(Named::Escape) {
                    // As if nothing had happened.
                    if let Some(grip) = state.grip.take().filter(|grip| grip.moved) {
                        self.tell(Event::Width(grip.id, Some(grip.was)), shell);
                    }
                    state.press = None;
                    shell.capture_event();
                    shell.request_redraw();
                } else if state.focused && self.key(state, key, *modifiers, bounds, shell) {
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
        _: &Rectangle,
        _: &R,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State<Of>>();
        let on_grip = |at| {
            let mut grips = self.grips(layout.bounds());
            grips.any(|(place, ..)| place.contains(at))
        };
        if self.on_columns.is_none() {
            mouse::Interaction::default()
        } else if state.grip.is_some() || cursor.position().is_some_and(on_grip) {
            mouse::Interaction::ResizingHorizontally
        } else if state.press.as_ref().is_some_and(|press| press.moves) {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::default()
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        overlay::from_children(
            &mut self.faces,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State<Of>>();
        let bounds = layout.bounds();
        let look = self.look.paint.style(theme, ());
        let fill = |renderer: &mut R, bounds, color: Color| {
            let quad = renderer::Quad {
                bounds,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, color);
        };
        if let Some(ground) = look.ground {
            let quad = renderer::Quad {
                bounds,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, ground);
        }
        let line = Rectangle {
            y: bounds.y + self.look.height,
            height: self.look.line,
            ..bounds
        };
        fill(renderer, line, look.line);
        if self.on_columns.is_some() {
            for (place, ..) in self.grips(bounds) {
                let mark = Rectangle {
                    x: place.center_x() - 0.5,
                    y: place.center_y() - self.look.grip / 2.0,
                    width: 1.0,
                    height: self.look.grip,
                };
                fill(renderer, mark, look.grip);
            }
        }
        let faces = self.faces.iter().zip(&tree.children);
        for (at, ((face, child), inner)) in faces.zip(layout.children()).enumerate() {
            let place = self.place(at, bounds);
            let Some(shown) = self.seen(at, place, bounds) else {
                continue;
            };
            let title = self.look.title.style(theme, self.status(state, at));
            let ground = |renderer: &mut R| {
                if title.background.is_some() || title.border.width > 0.0 {
                    let quad = renderer::Quad {
                        bounds: Rectangle {
                            y: place.y + self.look.inset,
                            height: (place.height - 2.0 * self.look.inset).max(0.0),
                            ..place
                        },
                        border: title.border,
                        ..renderer::Quad::default()
                    };
                    let none = Color::TRANSPARENT.into();
                    renderer.fill_quad(quad, title.background.unwrap_or(none));
                }
            };
            let style = renderer::Style {
                text_color: title.text_color,
            };
            let is_whole = shown.width >= place.width;
            if is_whole {
                ground(renderer);
            } else {
                renderer.with_layer(shown, ground);
            }
            let face = face.as_widget();
            let seen = shown.intersection(viewport).unwrap_or_default();
            renderer.with_layer(seen, |renderer| {
                face.draw(child, renderer, theme, &style, inner, cursor, &seen);
            });
            if state.focused && at == self.at(state) {
                let ring = self.look.ring;
                let color = ring.color.map_or_else(
                    || Colors::of(theme).get(theme::Role::Text).into(),
                    |color| color(theme),
                );
                let wide = [0.0, ring.gap + ring.width];
                let quad = renderer::Quad {
                    bounds: place.expand(wide),
                    border: Border {
                        color,
                        width: ring.width,
                        radius: ring.radius.into(),
                    },
                    ..renderer::Quad::default()
                };
                let ring = |renderer: &mut R| renderer.fill_quad(quad, Color::TRANSPARENT);
                if is_whole {
                    ring(renderer);
                } else {
                    renderer.with_layer(shown.expand(wide), ring);
                }
            }
        }
        let moves = |press: &&Press<Of>| press.moves && !self.titles.is_empty();
        if let Some(press) = state.press.as_ref().filter(moves) {
            let goal = self.goal(state.pointer.x, bounds);
            let is_new = self
                .find(&press.id)
                .is_some_and(|at| goal != at && goal != at + 1);
            // Between those that stay and those that scroll it is where the pointer is.
            let window = self.window(bounds);
            let is_before = |window: Rectangle| state.pointer.x < window.x;
            let stays = self.stays();
            let ends = goal == stays && stays > 0 && window.is_some_and(is_before);
            let edge = if goal < self.titles.len() && !ends {
                self.place(goal, bounds).x - self.look.gap / 2.0
            } else {
                let last = self.place(goal - 1, bounds);
                last.x + last.width + self.look.gap / 2.0
            };
            let edge = match window {
                Some(window) if goal > stays || !ends && goal == stays => {
                    edge.min(window.x + window.width).max(window.x)
                }
                _ => edge,
            };
            if is_new {
                let mark = Rectangle::new(
                    Point::new(edge - 1.0, bounds.y),
                    Size::new(2.0, self.look.height),
                );
                fill(renderer, mark, look.place);
            }
        }
    }
}

impl<'a, Of, Message, R> From<Head<'a, Of, Message, R>> for Element<'a, Message, R>
where
    Of: Clone + PartialEq + 'static,
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(head: Head<'a, Of, Message, R>) -> Self {
        Self::new(head)
    }
}
