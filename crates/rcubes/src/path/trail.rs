//! The steps as iced sees them.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::alignment::Vertical;
use iced_core::keyboard::{self, Key as Pressed, Modifiers, key::Named};
use iced_core::layout::{self, Limits, Node};
use iced_core::mouse::{self, Button};
use iced_core::text::paragraph::Plain;
use iced_core::text::{self, Alignment, LineHeight, Paragraph, Wrapping};
use iced_core::touch::{self, Finger};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Border, Clipboard, Color, Event, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, overlay, renderer, window,
};
use iced_widget::container;

use super::fit::hidden;
use super::{PathBar, Step};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::float::Tooltip;
use crate::focus::Held;
use crate::look::{self, Focus, Ring, StepStatus};
use crate::text::{Cut, SHORTENED, reveal, shortened};
use crate::theme::{self, Colors};

/// What stands for the hidden steps.
const MORE: &str = "\u{2026}";
/// So much the open step has before anything else gets room.
const OPEN: f32 = 24.0;

/// What the pointer and the keyboard can be on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    /// What stands for the hidden steps.
    More,
    Step(usize),
    /// The room behind the last step.
    Free,
}

/// What is held.
struct Press<Key> {
    part: Part,
    /// Where it led when it went down, `None` for the free room.
    goal: Option<Key>,
    /// It has done already what it does.
    done: bool,
    finger: Option<Finger>,
    /// From where the event was to where that is in here, because of what is scrolled.
    moved: Vector,
}

/// Where everything stands, from the corner of the row.
#[derive(Default)]
struct Laid {
    /// How many steps are hidden.
    hidden: usize,
    /// Whether `…` stands for them. Next to no room is that of the open step alone.
    dots: bool,
    /// The open step is shortened, so the other one of its two faces shows.
    short: bool,
    /// Those that do not show have no size.
    steps: Vec<Rectangle>,
    more: Rectangle,
    /// Where the signs between the steps begin.
    signs: Vec<f32>,
    free: Rectangle,
}

struct State<Key, P: Paragraph> {
    /// Where the steps lead, to see that they are others.
    keys: Vec<Key>,
    focused: bool,
    at: Part,
    over: Option<Part>,
    press: Option<Press<Key>>,
    laid: Laid,
    sign: Plain<P>,
}

/// The last step, whichever that is.
const LAST: Part = Part::Step(usize::MAX);

impl<Key, P: Paragraph> Focusable for State<Key, P> {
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

/// What the faces of the steps know of the row.
struct Shared {
    names: Vec<String>,
    hidden: Cell<usize>,
    /// The one that the keyboard is on.
    focus: Cell<Option<Part>>,
    /// The operation comes from the window and not from the hint round the face.
    window: Cell<bool>,
}

/// The face of a step. It tells its hint that the keyboard is on it, and where `…` leads, which is
/// known only when the row is laid out.
struct Face<'a, Message, Renderer> {
    content: Element<'a, Message, Renderer>,
    part: Part,
    shared: Rc<Shared>,
}

/// Has the focus, for the hint.
struct Lit;

impl Focusable for Lit {
    fn is_focused(&self) -> bool {
        true
    }

    fn focus(&mut self) {}

    fn unfocus(&mut self) {}
}

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Face<'_, Message, Renderer>
{
    pass_on!(children, size, layout, draw);

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let (shared, bounds) = (&self.shared, layout.bounds());
        if !shared.window.get() && shared.focus.get() == Some(self.part) {
            operation.focusable(None, bounds, &mut Lit);
        }
        if self.part != Part::More {
            let content = self.content.as_widget_mut();
            content.operate(&mut tree.children[0], layout, renderer, operation);
        } else if let Some(at) = shared.hidden.get().checked_sub(1)
            && let Some(name) = shared.names.get(at)
        {
            operation.text(Some(&SHORTENED), bounds, &reveal(name));
        }
    }
}

pub(super) struct Trail<'a, Key, Message, R> {
    label: String,
    steps: Vec<Step<Key>>,
    on_go: Box<dyn Fn(Key) -> Message + 'a>,
    on_edit: Option<(String, Message)>,
    /// `None` where there are no several sides.
    active: Option<bool>,
    id: Option<Id>,
    look: look::PathBar,
    /// The faces of the steps, then that of `…`, then the last step once more for when it is
    /// shortened: a text remembers only what it measured last, and that is its whole width.
    parts: Vec<Element<'a, Message, R>>,
    shared: Rc<Shared>,
}

impl<'a, Key, Message, R> Trail<'a, Key, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    pub fn new(bar: PathBar<'a, Key, Message, R>, look: look::PathBar) -> Self {
        let shared = Rc::new(Shared {
            names: bar.steps.iter().map(|step| step.name.clone()).collect(),
            hidden: Cell::new(0),
            focus: Cell::new(None),
            window: Cell::new(false),
        });
        let steps = (0..bar.steps.len()).map(Part::Step);
        let last = bar.steps.len().checked_sub(1).map(Part::Step);
        let parts = steps.chain([Part::More]).chain(last).map(|part| {
            let words = match part {
                Part::Step(at) => shared.names[at].clone(),
                _ => MORE.to_owned(),
            };
            face(words, part, &shared, &look)
        });
        Self {
            parts: parts.collect(),
            label: bar.label,
            steps: bar.steps,
            on_go: bar.on_go,
            on_edit: bar.on_edit,
            active: bar.active,
            id: bar.id,
            look,
            shared,
        }
    }
}

fn face<'a, Message: 'a, R: text::Renderer<Font = Font> + 'a>(
    words: String,
    part: Part,
    shared: &Rc<Shared>,
    look: &look::PathBar,
) -> Element<'a, Message, R> {
    let mut name = shortened(words).cut(Cut::Middle).shaping(look.shaping);
    if let Some(size) = look.text {
        name = name.points(size);
    }
    if let Some(font) = look.font {
        name = name.font(font);
    }
    let name = container(name).padding(look.inner);
    let face = Element::new(Face {
        content: match look.height {
            Some(height) => name.center_y(height),
            None => name,
        }
        .into(),
        part,
        shared: Rc::clone(shared),
    });
    match &look.tip {
        Some(tip) => Tooltip::whole(face).look(tip.clone()).into(),
        None => face,
    }
}

impl<Key, Message, R> Trail<'_, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone,
    R: text::Renderer<Font = Font>,
{
    fn takes_keys(&self) -> bool {
        let is_empty = self.steps.is_empty() && self.on_edit.is_none();
        !matches!(self.look.focus, Focus::Program) && !is_empty
    }

    /// The parts that the keyboard goes through.
    fn ways(&self, laid: &Laid) -> Vec<Part> {
        let more = laid.dots.then_some(Part::More);
        let steps = (laid.hidden..self.steps.len()).map(Part::Step);
        let free = self.on_edit.as_ref().map(|_| Part::Free);
        more.into_iter().chain(steps).chain(free).collect()
    }

    /// Where the keyboard is, among what shows now.
    fn current(&self, state: &State<Key, R::Paragraph>) -> Part {
        let Laid { hidden, dots, .. } = state.laid;
        match (state.at, self.steps.len().checked_sub(1)) {
            (_, None) => Part::Free,
            (Part::Step(at), Some(_)) if dots && at < hidden => Part::More,
            (Part::Step(at), Some(last)) => Part::Step(at.clamp(hidden, last)),
            (Part::More, Some(last)) if !dots => Part::Step(last),
            (Part::Free, Some(last)) if self.on_edit.is_none() => Part::Step(last),
            (part, _) => part,
        }
    }

    /// The parts that show now, with their places among all parts.
    fn seen(&self, laid: &Laid) -> impl Iterator<Item = (usize, Part)> + use<Key, Message, R> {
        let count = self.steps.len();
        let more = laid.dots.then_some((count, Part::More));
        let short = laid.short;
        let steps = (laid.hidden..count).map(move |at| {
            let is_short = short && at + 1 == count;
            (if is_short { count + 1 } else { at }, Part::Step(at))
        });
        more.into_iter().chain(steps)
    }

    fn part_at(&self, laid: &Laid, bounds: Rectangle, point: Point) -> Option<Part> {
        let point = point - Vector::new(bounds.x, bounds.y);
        let found = self
            .seen(laid)
            .map(|(_, part)| part)
            .find(|part| laid.place(*part).contains(point));
        let is_free = self.on_edit.is_some() && laid.free.contains(point);
        found.or(is_free.then_some(Part::Free))
    }

    /// Where a part leads.
    fn goal(&self, laid: &Laid, part: Part) -> Option<Key> {
        let at = match part {
            Part::More => laid.hidden.checked_sub(1)?,
            Part::Step(at) => at,
            Part::Free => return None,
        };
        self.steps.get(at).map(|step| step.key.clone())
    }

    fn act(&self, laid: &Laid, part: Part, shell: &mut Shell<'_, Message>) {
        if let Some(key) = self.goal(laid, part) {
            shell.publish((self.on_go)(key));
        } else if let (Part::Free, Some((_, message))) = (part, &self.on_edit) {
            shell.publish(message.clone());
        }
    }

    /// What a key does while the row has the keyboard.
    fn key(
        &self,
        state: &mut State<Key, R::Paragraph>,
        key: Named,
        repeat: bool,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let ways = self.ways(&state.laid);
        let current = self.current(state);
        let Some(last) = ways.len().checked_sub(1) else {
            return false;
        };
        let at = ways.iter().position(|part| *part == current).unwrap_or(0);
        let to = match key {
            Named::ArrowLeft => at.saturating_sub(1),
            Named::ArrowRight => (at + 1).min(last),
            Named::Home => 0,
            Named::End => last,
            Named::Enter | Named::Space => {
                if !repeat {
                    self.act(&state.laid, current, shell);
                }
                return true;
            }
            _ => return false,
        };
        state.at = ways[to];
        true
    }

    /// The left button or a finger goes down.
    fn pressed(
        &self,
        state: &mut State<Key, R::Paragraph>,
        part: Part,
        finger: Option<Finger>,
        moved: Vector,
        shell: &mut Shell<'_, Message>,
    ) {
        if self.look.on_press {
            self.act(&state.laid, part, shell);
        }
        state.press = Some(Press {
            part,
            goal: self.goal(&state.laid, part),
            done: self.look.on_press,
            finger,
            moved,
        });
        shell.capture_event();
        shell.request_redraw();
    }

    fn let_go(
        &self,
        state: &mut State<Key, R::Paragraph>,
        over: Option<Part>,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(press) = state.press.take() else {
            return;
        };
        shell.capture_event();
        shell.request_redraw();
        // The steps may have become others in between.
        let is_same = over == Some(press.part) && self.goal(&state.laid, press.part) == press.goal;
        if is_same && !press.done {
            self.act(&state.laid, press.part, shell);
        }
    }

    /// Lays a face out, and gives it the least width where there is so much room.
    fn measure(&mut self, at: usize, tree: &mut Tree, renderer: &R, room: f32) -> (Node, Size) {
        let limits = Limits::new(Size::ZERO, Size::new(room, f32::INFINITY));
        let face = self.parts[at].as_widget_mut();
        let node = face.layout(&mut tree.children[at], renderer, &limits);
        let size = node.size();
        let width = size.width.max(self.look.least.min(room));
        (node, Size::new(width, size.height))
    }
}

impl Laid {
    fn place(&self, part: Part) -> Rectangle {
        match part {
            Part::More => self.more,
            Part::Step(at) => self.steps[at],
            Part::Free => self.free,
        }
    }
}

impl<Key, Message, R> Widget<Message, Theme, R> for Trail<'_, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone,
    R: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Key, R::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Key, R::Paragraph> {
            keys: self.steps.iter().map(|step| step.key.clone()).collect(),
            focused: false,
            at: LAST,
            over: None,
            press: None,
            laid: Laid::default(),
            sign: Plain::default(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State<Key, R::Paragraph>>();
        if !(state.keys.iter()).eq(self.steps.iter().map(|step| &step.key)) {
            state.keys = self.steps.iter().map(|step| step.key.clone()).collect();
            // On `…` it stays, so one can walk up with it. Else it is on what is open.
            if state.at != Part::More {
                state.at = LAST;
            }
        }
        state.focused &= self.takes_keys();
        tree.diff_children(&self.parts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let width = limits.max().width;
        let count = self.steps.len();
        let free = if self.on_edit.is_some() {
            self.look.free
        } else {
            0.0
        };
        let room = (width - free).max(OPEN.min(width));
        let (sign, sides) = &self.look.sign;
        let sides = *sides;
        let paragraph = &mut tree.state.downcast_mut::<State<Key, R::Paragraph>>().sign;
        paragraph.update(text::Text {
            content: sign,
            bounds: Size::INFINITE,
            size: self.look.text.unwrap_or_else(|| renderer.default_size()),
            line_height: LineHeight::default(),
            font: self.look.font.unwrap_or_else(|| renderer.default_font()),
            align_x: Alignment::Default,
            align_y: Vertical::Top,
            shaping: self.look.shaping,
            wrapping: Wrapping::None,
        });
        let sign = paragraph.min_bounds();
        let step = sign.width + 2.0 * sides;
        let root_ends = self.look.root_ends;
        let before = |at: usize| if root_ends && at == 1 { 0.0 } else { step };
        // The row is as high without a path.
        let inner = self.look.inner;
        let height = (self.look.height).unwrap_or(sign.height + inner.top + inner.bottom);

        let (mut nodes, sizes): (Vec<_>, Vec<_>) = (0..=count)
            .map(|at| self.measure(at, tree, renderer, f32::INFINITY))
            .unzip();
        nodes.resize(self.parts.len(), Node::new(Size::ZERO));
        let widths: Vec<_> = sizes[..count].iter().map(|size| size.width).collect();
        let height = sizes.iter().map(|size| size.height).fold(height, f32::max);
        let first = hidden(&widths, before, sizes[count].width + step, room);

        let dots = first > 0 && {
            let left = room - sizes[count].width - step;
            left >= widths[first].min(OPEN)
        };
        let mut laid = Laid {
            hidden: first,
            dots,
            steps: vec![Rectangle::default(); count],
            ..Laid::default()
        };
        let mut x = 0.0;
        let put = |x: f32, node: Node, size: Size| {
            let place = Rectangle::new(Point::new(x, 0.0), Size::new(size.width, height));
            let inside = Point::new(
                x + (size.width - node.size().width) / 2.0,
                (height - node.size().height) / 2.0,
            );
            (node.move_to(inside), place)
        };
        if dots {
            let node = std::mem::take(&mut nodes[count]);
            (nodes[count], laid.more) = put(x, node, sizes[count]);
            x += sizes[count].width;
            laid.signs.push(x + sides);
            x += step;
        }
        for at in first..count {
            if at > first && before(at) > 0.0 {
                laid.signs.push(x + sides);
                x += step;
            }
            // Only the last one can be wider than what is left.
            laid.short = at + 1 == count && x + sizes[at].width > room + 0.01;
            let (face, node, size) = if laid.short {
                let room = (room - x).max(0.0);
                let (node, size) = self.measure(count + 1, tree, renderer, room);
                (count + 1, node, size)
            } else {
                (at, std::mem::take(&mut nodes[at]), sizes[at])
            };
            (nodes[face], laid.steps[at]) = put(x, node, size);
            x += size.width;
        }
        laid.free = Rectangle::new(Point::new(x, 0.0), Size::new((width - x).max(0.0), height));
        self.shared.hidden.set(first);
        tree.state.downcast_mut::<State<Key, R::Paragraph>>().laid = laid;
        layout::Node::with_children(Size::new(width, height), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        let moved = Vector::new(bounds.x, bounds.y);
        let state = tree.state.downcast_mut::<State<Key, R::Paragraph>>();
        if state.press.as_ref().is_some_and(|press| !press.done) {
            operation.custom(None, bounds, &mut Held);
        }
        if self.takes_keys() {
            crate::focus::no_text(operation, self.id.as_ref(), bounds, state);
        }
        let mut tell = |role, label: &str, place, focused, state| {
            let info = Info {
                role,
                label: label.to_owned(),
                description: None,
                state,
            };
            let id = self.id.as_ref().filter(|_| role == Role::Path);
            access::report(operation, id, place, &info, focused);
        };
        let all = access::State {
            checked: self.active,
            ..access::State::default()
        };
        tell(Role::Path, &self.label, bounds, false, all);
        let current = state.focused.then(|| self.current(state));
        let count = self.steps.len();
        for (_, part) in self.seen(&state.laid) {
            let at = match part {
                Part::Step(at) => at,
                _ => state.laid.hidden - 1,
            };
            let told = access::State {
                checked: Some(at + 1 == count),
                position: Some((at + 1, count)),
                ..access::State::default()
            };
            let place = state.laid.place(part) + moved;
            let name = &self.steps[at].name;
            tell(Role::Button, name, place, current == Some(part), told);
        }
        if let Some((words, _)) = &self.on_edit {
            let place = state.laid.free + moved;
            let (focused, told) = (current == Some(Part::Free), access::State::default());
            tell(Role::Button, words, place, focused, told);
        }
        self.shared.window.set(true);
        operation.traverse(&mut |operation| {
            for (at, _) in self.seen(&state.laid) {
                let (part, child) = (self.parts[at].as_widget_mut(), &mut tree.children[at]);
                part.operate(child, layout.child(at), renderer, operation);
            }
        });
        self.shared.window.set(false);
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
        let state = tree.state.downcast_mut::<State<Key, R::Paragraph>>();
        // For the hints: a step itself takes nothing.
        let current = state.focused.then(|| self.current(state));
        self.shared.focus.set(current);
        for (at, _) in self.seen(&state.laid) {
            let (part, place) = (self.parts[at].as_widget_mut(), layout.child(at));
            let child = &mut tree.children[at];
            part.update(
                child, event, place, cursor, renderer, clipboard, shell, viewport,
            );
        }
        // Also when something else took the press.
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) && std::mem::take(&mut state.focused)
        {
            shell.request_redraw();
        }
        let bounds = layout.bounds();
        let within = cursor.position_over(bounds);
        let within = within.filter(|at| viewport.contains(*at));
        let over = within.and_then(|at| self.part_at(&state.laid, bounds, at));
        if over != state.over {
            state.over = over;
            shell.request_redraw();
        }
        if shell.is_event_captured() {
            return;
        }
        let holds = |id: Option<Finger>| {
            let press = state.press.as_ref();
            press.is_some_and(|press| press.finger == id)
        };
        match event {
            Event::Window(window::Event::Unfocused) => {
                if state.press.take().is_some() {
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left))
                if state.press.is_none() || holds(None) =>
            {
                if let Some(part) = over {
                    self.pressed(state, part, None, Vector::ZERO, shell);
                }
            }
            Event::Touch(touch::Event::FingerPressed { id, position }) if state.press.is_none() => {
                if let (Some(part), Some(at)) = (over, within) {
                    self.pressed(state, part, Some(*id), at - *position, shell);
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) if holds(None) => {
                self.let_go(state, over, shell);
            }
            Event::Touch(touch::Event::FingerLifted { id, position }) if holds(Some(*id)) => {
                // The pointer may be at another finger.
                let moved = state.press.as_ref().map(|press| press.moved);
                let at = *position + moved.unwrap_or(Vector::ZERO);
                let at = Some(at).filter(|at| viewport.contains(*at));
                let over = at.and_then(|at| self.part_at(&state.laid, bounds, at));
                self.let_go(state, over, shell);
            }
            Event::Touch(touch::Event::FingerLost { id, .. }) if holds(Some(*id)) => {
                state.press = None;
                shell.request_redraw();
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Pressed::Named(key),
                modifiers,
                repeat,
                ..
            }) => {
                let holds = state.press.as_ref().is_some_and(|press| !press.done);
                let escapes = *key == Named::Escape && holds;
                if escapes {
                    // As if nothing had happened.
                    state.press = None;
                }
                let is_own = state.focused && (*modifiers - Modifiers::SHIFT).is_empty();
                if escapes || is_own && self.key(state, *key, *repeat, shell) {
                    shell.capture_event();
                    shell.request_redraw();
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
        _: &R,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State<Key, R::Paragraph>>();
        let at = cursor.position().filter(|at| viewport.contains(*at));
        match at.and_then(|at| self.part_at(&state.laid, layout.bounds(), at)) {
            Some(Part::More | Part::Step(_)) => mouse::Interaction::Pointer,
            _ => mouse::Interaction::default(),
        }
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
        let state = tree.state.downcast_ref::<State<Key, R::Paragraph>>();
        let bounds = layout.bounds();
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };
        let moved = Vector::new(bounds.x, bounds.y);
        for (at, part) in self.seen(&state.laid) {
            let press = state.press.as_ref();
            let status = StepStatus {
                active: self.active != Some(false),
                hovered: state.over == Some(part),
                pressed: press.is_some_and(|press| press.part == part),
            };
            let style = self.look.step.style(theme, status);
            if style.ground.is_some() || style.border.width > 0.0 {
                let quad = renderer::Quad {
                    bounds: state.laid.place(part) + moved,
                    border: style.border,
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(quad, style.ground.unwrap_or(Color::TRANSPARENT.into()));
            }
            let ink = renderer::Style {
                text_color: style.text,
            };
            let (face, child) = (self.parts[at].as_widget(), &tree.children[at]);
            let inner = layout.child(at);
            face.draw(child, renderer, theme, &ink, inner, cursor, &clip);
        }
        let color = self.look.bar.style(theme, self.active).sign;
        let y = bounds.center_y() - state.sign.min_height() / 2.0;
        for x in &state.laid.signs {
            let at = Point::new(bounds.x + x, y);
            renderer.fill_paragraph(state.sign.raw(), at, color, clip);
        }
        if let Focus::Ring(ring) = self.look.focus
            && state.focused
        {
            let Ring {
                gap,
                width,
                radius,
                color,
            } = ring;
            let color = color.map_or_else(
                || Colors::of(theme).get(theme::Role::Text).into(),
                |color| color(theme),
            );
            let place = state.laid.place(self.current(state)) + moved;
            let quad = renderer::Quad {
                bounds: place.expand(gap + width),
                border: Border {
                    color,
                    width,
                    radius: radius.into(),
                },
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, Color::TRANSPARENT);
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
        // The other parts have no place.
        let laid = &tree.state.downcast_ref::<State<Key, R::Paragraph>>().laid;
        let seen: Vec<_> = self.seen(laid).map(|(at, _)| at).collect();
        let parts = self.parts.iter_mut().zip(&mut tree.children);
        let parts = parts.zip(layout.children()).enumerate();
        let above: Vec<_> = parts
            .filter(|(at, _)| seen.contains(at))
            .filter_map(|(_, ((part, child), place))| {
                let part = part.as_widget_mut();
                part.overlay(child, place, renderer, viewport, moved)
            })
            .collect();
        (!above.is_empty()).then(|| overlay::Group::with_children(above).overlay())
    }
}
