//! The panels as iced sees them.

use iced_core::keyboard::{self, Key as Pressed, Modifiers, key::Named};
use iced_core::layout::{Limits, Node};
use iced_core::mouse::{self, Button, Interaction};
use iced_core::touch::{self, Finger};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Alignment, Border, Clipboard, Color, Event, Font, Layout, Length, Point, Rectangle, Shell,
    Size, Theme, Vector, Widget, overlay, renderer, text, window,
};
use iced_widget::{Row, container};

use super::{Make, Panel, PanelEvent, Panels, Place, Places, Words};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::clock::Click;
use crate::float::Tooltip;
use crate::float::paint::fill;
use crate::focus::{Edge, Held as HeldThere, has_focus};
use crate::icon::{self, Icon};
use crate::input::{Ends, icon_button};
use crate::layout::{Lay, Placed};
use crate::look::{self, Focus, PanelStatus};
use crate::text::{Size as Text, shortened};
use crate::theme::{self, Colors, Density};

/// How far outside and inside of its edge a panel is taken to change its size.
const OUTSIDE: f32 = 4.0;
const INSIDE: f32 = 3.0;
/// The corner is larger, for it is what people aim at.
const CORNER: f32 = 14.0;
/// A panel without a size of its own is no narrower, for its title.
const LEAST: f32 = 140.0;
/// How far an arrow goes, and how far with Ctrl or Cmd.
const STEP: f32 = 10.0;
const FINE: f32 = 1.0;

/// A panel as the widget needs it.
struct Shown {
    title: String,
    least: Option<Size>,
    folds: bool,
}

pub(super) struct Laid<'a, Key, Message, R> {
    /// The content, and the panels in the order of Tab.
    parts: Vec<Element<'a, Message, R>>,
    shown: Vec<Shown>,
    /// The panels as the program knows them, with how far above the others they lie.
    places: Vec<(Place<Key>, usize)>,
    on_event: Box<dyn Fn(PanelEvent<Key>) -> Message + 'a>,
    grip: String,
    snap: f32,
    look: look::Panels,
}

fn head<'a, Key, Message, R>(
    panel: &mut Panel<'a, Message, R>,
    place: &Place<Key>,
    words: &Words,
    look: &look::Panels,
    on_event: &dyn Fn(PanelEvent<Key>) -> Message,
) -> Element<'a, Message, R>
where
    Key: Clone,
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let title = shortened(panel.title.clone());
    let title = match look.text {
        Some(size) => title.points(size),
        None => title.size(Text::Note),
    };
    let title = match look.font {
        Some(font) => title.font(font),
        None => title,
    };
    let icon = panel.icon.take().map(|sign| icon::icon(sign, look.icon));
    let title = Row::new()
        .push(icon)
        .push(title)
        .spacing(theme::space::SMALL);
    let title = Tooltip::whole(title.align_y(Alignment::Center));
    let small = |icon, name: &str, event| {
        let button = icon_button(icon, name, Some(on_event(event))).density(Density::Compact);
        let button = match &look.button {
            Some(look) => button.look(look.clone()),
            None => button,
        };
        Tooltip::new(button, name.to_owned())
    };
    let (sign, name) = if place.folded {
        (Icon::Expand, &words.unfold)
    } else {
        (Icon::Collapse, &words.fold)
    };
    let event = PanelEvent::Folded(place.key.clone(), !place.folded);
    let fold = panel.folds.then(|| small(sign, name, event));
    let event = PanelEvent::Closed(place.key.clone());
    let close = panel
        .closes
        .then(|| small(Icon::Close, &words.close, event));
    let row = Row::new()
        .push(container(title).width(Length::Fill))
        .push(fold)
        .push(close);
    container(row.align_y(Alignment::Center))
        .padding(look.head)
        .width(Length::Fill)
        .into()
}

/// The head above the content, as wide and high as somebody made it or as the content needs.
fn arrange<Key>(lay: Lay<'_>, room: Size, place: &Place<Key>, least: f32) -> (Size, Vec<Point>) {
    let up_to = |width: f32, height: f32| {
        Limits::new(Size::ZERO, Size::new(width.max(0.0), height.max(0.0)))
    };
    let width = place.width.unwrap_or_else(|| {
        let natural = lay(1, up_to(room.width, room.height)).width;
        // Rounded up, or the last letter may go into a second line.
        natural.ceil().max(least)
    });
    let width = width.min(room.width);
    let head = lay(0, up_to(width, room.height)).height;
    if place.folded {
        // It keeps its state, but nobody sees, hears or reaches it.
        lay(1, Limits::new(Size::ZERO, Size::ZERO));
        return (Size::new(width, head), vec![Point::ORIGIN; 2]);
    }
    let high = place.height.unwrap_or(room.height).min(room.height);
    let body = lay(1, up_to(width, high - head));
    let high = match place.height {
        Some(_) => high.max(head),
        None => head + body.height,
    };
    (
        Size::new(width, high),
        vec![Point::ORIGIN, Point::new(0.0, head)],
    )
}

impl<'a, Key, Message, R> Laid<'a, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    pub fn new(panels: Panels<'a, Key, Message, R>) -> Self {
        let Panels {
            content,
            places,
            words,
            panel,
            on_event,
            snap,
            look,
        } = panels;
        let look = look.unwrap_or_default();
        let (parts, shown, places) = parts(content, &places, &words, &panel, &look, &*on_event);
        Self {
            parts,
            shown,
            places,
            on_event,
            grip: words.grip,
            snap,
            look,
        }
    }
}

type Parts<'a, Key, Message, R> = (
    Vec<Element<'a, Message, R>>,
    Vec<Shown>,
    Vec<(Place<Key>, usize)>,
);

fn parts<'a, Key, Message, R>(
    content: Element<'a, Message, R>,
    places: &Places<Key>,
    words: &Words,
    panel: &Make<'a, Key, Message, R>,
    look: &look::Panels,
    on_event: &dyn Fn(PanelEvent<Key>) -> Message,
) -> Parts<'a, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let (mut parts, mut shown) = (vec![content], Vec::new());
    let places: Vec<_> = places.in_order().cloned().collect();
    for (place, _) in &places {
        let mut panel = panel(&place.key);
        let head = head(&mut panel, place, words, look, on_event);
        let least = panel.least.map_or(LEAST, |least| least.width);
        let body = container(panel.content).padding(look.padding);
        let placed = place.clone();
        parts.push(Element::new(Placed {
            parts: vec![head, body.into()],
            place: Box::new(move |lay, room| arrange(lay, room, &placed, least)),
            keys: Vec::new(),
            row: false,
            width: Length::Shrink,
        }));
        shown.push(Shown {
            title: panel.title,
            least: panel.least,
            folds: panel.folds,
        });
    }
    (parts, shown, places)
}

/// What a hand has of a panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Grab {
    Head,
    /// The right edge, the lower one, or both.
    Size {
        right: bool,
        below: bool,
    },
}

struct Held<Key> {
    grab: Grab,
    from: Point,
    /// How it was seen, and how it was stored.
    seen: Rectangle,
    was: Place<Key>,
    finger: Option<Finger>,
    /// From where the event was to where that is in here, because of what is scrolled.
    moved: Vector,
}

/// What a panel keeps while it is open.
struct Hand<Key> {
    key: Key,
    id: Id,
    /// Its head has the keyboard.
    focused: bool,
    /// Something opened from it has the keyboard. The window says so.
    holds: bool,
}

impl<Key> Focusable for Hand<Key> {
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

struct State<Key> {
    hands: Vec<Hand<Key>>,
    /// The places as the program knows them, or will after the messages that are under way.
    known: Vec<Place<Key>>,
    held: Option<Held<Key>>,
    click: Option<(Key, Click)>,
    ends: Ends,
    /// Whose move has no end yet.
    moving: Option<Key>,
    /// Which panel had the keyboard last.
    active: Option<Key>,
}

fn hand<Key>(key: Key) -> Hand<Key> {
    Hand {
        key,
        id: Id::unique(),
        focused: false,
        holds: false,
    }
}

/// The head of a panel, whose layout this is.
fn head_of(place: Layout<'_>) -> Rectangle {
    let head = place.children().next();
    head.map_or_else(Rectangle::default, |head| head.bounds())
}

/// The room in which a panel may be, and what is free of it.
fn clamp(at: Point, size: Size, room: Size) -> Point {
    let free = |room: f32, size: f32| (room - size).max(0.0);
    Point::new(
        at.x.clamp(0.0, free(room.width, size.width)),
        at.y.clamp(0.0, free(room.height, size.height)),
    )
}

impl<Key, Message, R> Laid<'_, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone,
    R: iced_core::Renderer,
{
    /// The numbers of the panels, the uppermost first.
    fn uppermost_first(&self) -> Vec<usize> {
        let mut all: Vec<_> = (0..self.places.len()).collect();
        all.sort_by_key(|at| std::cmp::Reverse(self.places[*at].1));
        all
    }

    /// What of its size somebody takes there.
    fn grab(&self, panel: usize, bounds: Rectangle, at: Point) -> Option<Grab> {
        self.shown[panel].least?;
        if !bounds.expand(OUTSIDE).contains(at) {
            return None;
        }
        let folded = self.places[panel].0.folded;
        let (right, below) = (bounds.x + bounds.width, bounds.y + bounds.height);
        let corner = at.x > right - CORNER && at.y > below - CORNER && !folded;
        let edge = Grab::Size {
            right: corner || at.x > right - INSIDE,
            below: corner || at.y > below - INSIDE && !folded,
        };
        let none = Grab::Size {
            right: false,
            below: false,
        };
        (edge != none).then_some(edge)
    }

    /// The uppermost panel there.
    fn under(&self, layout: Layout<'_>, at: Point) -> Option<usize> {
        self.uppermost_first().into_iter().find(|panel| {
            let bounds = layout.child(panel + 1).bounds();
            bounds.contains(at) || self.grab(*panel, bounds, at).is_some()
        })
    }

    fn end(&self, state: &mut State<Key>, shell: &mut Shell<'_, Message>) {
        let settled = state.moving.take().map(PanelEvent::Settled);
        let settled = settled.map(|settled| (self.on_event)(settled));
        state.ends.end(settled.as_ref(), shell);
    }

    fn set(&self, state: &mut State<Key>, to: Place<Key>, shell: &mut Shell<'_, Message>) {
        if state.moving.as_ref().is_some_and(|key| *key != to.key) {
            self.end(state, shell);
        }
        let known = state.known.iter_mut().find(|place| place.key == to.key);
        if let Some(known) = known
            && *known != to
        {
            *known = to.clone();
            state.moving = Some(to.key.clone());
            state.ends.change();
            shell.publish((self.on_event)(PanelEvent::Placed(to)));
        }
    }

    /// Where the panel is when it is held and the pointer is at `at`.
    fn dragged(&self, held: &Held<Key>, at: Point, least: Size, room: Size) -> Place<Key> {
        let by = at - held.from;
        if by == Vector::ZERO {
            return held.was.clone();
        }
        match held.grab {
            Grab::Head => {
                let size = held.seen.size();
                let to = clamp(held.seen.position() + by, size, room);
                let snap = |at: f32, free: f32| {
                    if at < self.snap {
                        0.0
                    } else if free - at < self.snap {
                        free.max(0.0)
                    } else {
                        at
                    }
                };
                let at = Point::new(
                    snap(to.x, room.width - size.width),
                    snap(to.y, room.height - size.height),
                );
                Place {
                    at,
                    ..held.was.clone()
                }
            }
            Grab::Size { right, below } => {
                let by = Vector::new(
                    if right { by.x } else { 0.0 },
                    if below { by.y } else { 0.0 },
                );
                sized(&held.was, held.seen, by, least, room)
            }
        }
    }

    /// Where a key on its head leads a panel.
    fn leads(
        &self,
        panel: usize,
        now: &Place<Key>,
        seen: Rectangle,
        key: &Pressed,
        modifiers: Modifiers,
        room: Size,
    ) -> Option<Place<Key>> {
        let step = if modifiers.command() { FINE } else { STEP };
        if !(modifiers - Modifiers::SHIFT - Modifiers::COMMAND).is_empty() {
            return None;
        }
        let by = match key {
            Pressed::Named(Named::ArrowLeft) => Vector::new(-step, 0.0),
            Pressed::Named(Named::ArrowRight) => Vector::new(step, 0.0),
            Pressed::Named(Named::ArrowUp) => Vector::new(0.0, -step),
            Pressed::Named(Named::ArrowDown) => Vector::new(0.0, step),
            _ => return None,
        };
        if modifiers.shift() {
            let least = self.shown[panel].least?;
            if now.folded && by.y != 0.0 {
                return Some(now.clone());
            }
            return Some(sized(now, seen, by, least, room));
        }
        let at = clamp(seen.position() + by, seen.size(), room);
        // What is stored stays when nothing moves, also when it has no room now.
        Some(if at == seen.position() {
            now.clone()
        } else {
            Place { at, ..now.clone() }
        })
    }
}

/// The panel, seen like this, with another size.
fn sized<Key: Clone>(
    now: &Place<Key>,
    seen: Rectangle,
    by: Vector,
    least: Size,
    room: Size,
) -> Place<Key> {
    let side = |by: f32, from: f32, at: f32, least: f32, room: f32| {
        let most = (room - at).max(0.0);
        let to = (from + by).clamp(least.min(most), most);
        (by != 0.0 && to != from).then_some(to)
    };
    let width = side(by.x, seen.width, seen.x, least.width, room.width);
    let height = side(by.y, seen.height, seen.y, least.height, room.height);
    if width.is_none() && height.is_none() {
        return now.clone();
    }
    Place {
        at: seen.position(),
        width: width.or(now.width),
        height: height.or(now.height),
        ..now.clone()
    }
}

impl<Key, Message, R> Widget<Message, Theme, R> for Laid<'_, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone,
    R: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Key>>()
    }

    fn state(&self) -> tree::State {
        let keys = self.places.iter().map(|(place, _)| place.key.clone());
        tree::State::new(State {
            hands: keys.map(hand).collect(),
            known: self.places.iter().map(|(place, _)| place.clone()).collect(),
            held: None,
            click: None,
            ends: Ends::default(),
            moving: None,
            active: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State<Key>>();
        let mut trees = std::mem::take(&mut tree.children).into_iter();
        let content = trees.next();
        let mut content = content.unwrap_or_else(|| Tree::new(&self.parts[0]));
        content.diff(&self.parts[0]);
        tree.children.push(content);
        let mut old: Vec<_> = state.hands.drain(..).zip(trees).collect();
        for ((place, _), part) in self.places.iter().zip(&self.parts[1..]) {
            let found = old.iter().position(|(hand, _)| hand.key == place.key);
            let (mut hand, tree_of) = match found {
                Some(at) => {
                    let (hand, mut tree) = old.swap_remove(at);
                    tree.diff(part);
                    (hand, tree)
                }
                None => (hand(place.key.clone()), Tree::new(part)),
            };
            hand.focused &= !matches!(self.look.focus, Focus::Program);
            state.hands.push(hand);
            tree.children.push(tree_of);
        }
        state.known = self.places.iter().map(|(place, _)| place.clone()).collect();
        let is_open = |key: &Key| state.known.iter().any(|place| place.key == *key);
        if state
            .held
            .as_ref()
            .is_some_and(|held| !is_open(&held.was.key))
        {
            state.held = None;
        }
        if state.moving.as_ref().is_some_and(|key| !is_open(key)) {
            state.moving = None;
            state.ends = Ends::default();
        }
    }

    fn size(&self) -> Size<Length> {
        self.parts[0].as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let mut parts = self.parts.iter_mut().zip(&mut tree.children);
        let Some((content, child)) = parts.next() else {
            return Node::default();
        };
        let content = content.as_widget_mut().layout(child, renderer, limits);
        let size = content.size();
        let mut nodes = vec![content];
        for ((part, child), (place, _)) in parts.zip(&self.places) {
            let limits = Limits::new(Size::ZERO, size);
            let node = part.as_widget_mut().layout(child, renderer, &limits);
            let at = clamp(place.at, node.size(), size);
            nodes.push(node.move_to(at));
        }
        Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State<Key>>();
        let bounds = layout.bounds();
        if state.held.is_some() {
            operation.custom(None, bounds, &mut HeldThere);
        }
        let takes_keys = !matches!(self.look.focus, Focus::Program);
        for (at, (part, child)) in self.parts.iter_mut().zip(&mut tree.children).enumerate() {
            let (part, place) = (part.as_widget_mut(), layout.child(at));
            let Some(panel) = at.checked_sub(1) else {
                operation.custom(None, bounds, &mut Edge::Main(true));
                operation
                    .traverse(&mut |operation| part.operate(child, place, renderer, operation));
                operation.custom(None, bounds, &mut Edge::Main(false));
                continue;
            };
            let (hand, shown) = (&mut state.hands[panel], &self.shown[panel]);
            let bounds = place.bounds();
            let region = Info::new(Role::Region, shown.title.clone());
            access::report(operation, None, bounds, &region, false);
            let mut begin = Edge::Docked { holds: hand.holds };
            let id = hand.id.clone();
            operation.custom(Some(&id), bounds, &mut begin);
            if let Edge::Docked { holds } = begin {
                hand.holds = holds;
            }
            let grip = head_of(place);
            if takes_keys {
                crate::focus::no_text(operation, None, grip, hand);
            }
            let info = Info {
                role: Role::Group,
                label: shown.title.clone(),
                description: Some(self.grip.clone()),
                state: access::State {
                    expanded: shown.folds.then_some(!self.places[panel].0.folded),
                    ..access::State::default()
                },
            };
            access::report(operation, None, grip, &info, hand.focused);
            operation.traverse(&mut |operation| part.operate(child, place, renderer, operation));
            operation.custom(Some(&id), bounds, &mut Edge::Undocked);
        }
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
        let state = tree.state.downcast_mut::<State<Key>>();
        let room = layout.bounds().size();
        let origin = layout.bounds().position();
        let over = cursor.land().position().filter(|at| viewport.contains(*at));
        let under = over.and_then(|at| self.under(layout, at));
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        if pressed && state.held.is_none() {
            // What the keys did before is a thing of its own.
            self.end(state, shell);
            for hand in &mut state.hands {
                if std::mem::take(&mut hand.focused) {
                    shell.request_redraw();
                }
            }
            if let Some(panel) = under
                && self.places[panel].1 + 1 != self.places.len()
            {
                let key = self.places[panel].0.key.clone();
                shell.publish((self.on_event)(PanelEvent::Raised(key)));
            }
        }
        let finger = match event {
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => Some(None),
            Event::Touch(touch::Event::FingerPressed { id, position }) => {
                Some(Some((*id, *position)))
            }
            _ => None,
        };
        let taken = finger.filter(|_| state.held.is_none()).zip(over).zip(under);
        let grab = taken.and_then(|((finger, at), panel)| {
            let bounds = layout.child(panel + 1).bounds();
            Some((finger, at, panel, self.grab(panel, bounds, at)?))
        });
        // The parts hear of everything, but the pointer is that of the uppermost.
        for (at, (part, child)) in self.parts.iter_mut().zip(&mut tree.children).enumerate() {
            let theirs = if grab.is_some() || state.held.is_some() {
                mouse::Cursor::Unavailable
            } else if under.map_or(0, |panel| panel + 1) == at {
                cursor
            } else {
                cursor.levitate()
            };
            let place = layout.child(at);
            let clip = self.look.inset;
            let clip = if at == 0 {
                *viewport
            } else {
                clipped(place.bounds(), clip, viewport)
            };
            let part = part.as_widget_mut();
            part.update(
                child, event, place, theirs, renderer, clipboard, shell, &clip,
            );
        }
        let on_head = taken.filter(|((_, at), panel)| {
            !shell.is_event_captured() && head_of(layout.child(panel + 1)).contains(*at)
        });
        let grab =
            grab.or_else(|| on_head.map(|((finger, at), panel)| (finger, at, panel, Grab::Head)));
        if let Some((finger, at, panel, grab)) = grab {
            shell.capture_event();
            shell.request_redraw();
            let was = state.known[panel].clone();
            let before = state.click.take().filter(|(key, _)| *key == was.key);
            let click = Click::new(at, Button::Left, before.map(|(_, click)| click));
            if grab == Grab::Head && click.is_double && self.shown[panel].folds {
                shell.publish((self.on_event)(PanelEvent::Folded(was.key, !was.folded)));
                return;
            }
            state.click = Some((was.key.clone(), click));
            let seen = layout.child(panel + 1).bounds();
            state.held = Some(Held {
                grab,
                from: at,
                seen: Rectangle::new(Point::ORIGIN + (seen.position() - origin), seen.size()),
                was,
                finger: finger.map(|(id, _)| id),
                moved: finger.map_or(Vector::ZERO, |(_, from)| at - from),
            });
            return;
        }
        let holds = |id: Option<Finger>| state.held.as_ref().is_some_and(|held| held.finger == id);
        let to = match event {
            Event::Mouse(mouse::Event::CursorMoved { .. }) if holds(None) => {
                cursor.land().position()
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) if holds(Some(*id)) => {
                let moved = state.held.as_ref().map(|held| held.moved);
                Some(*position + moved.unwrap_or(Vector::ZERO))
            }
            _ => None,
        };
        if let (Some(at), Some(held)) = (to, &state.held) {
            let least = self.least(&held.was.key);
            let to = self.dragged(held, at, least, room);
            if at != held.from {
                // To take it again at once is no double click.
                state.click = None;
            }
            self.set(state, to, shell);
            shell.capture_event();
            return;
        }
        match event {
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) if holds(None) => {
                self.let_go(state, shell);
                shell.capture_event();
            }
            Event::Touch(
                touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
            ) if holds(Some(*id)) => {
                self.let_go(state, shell);
                shell.capture_event();
            }
            Event::Window(window::Event::Unfocused) if state.held.is_some() => {
                self.let_go(state, shell);
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if !shell.is_event_captured() =>
            {
                if state.held.is_some() {
                    if *key == Pressed::Named(Named::Escape)
                        && let Some(held) = state.held.take()
                    {
                        // As if nothing had happened.
                        self.set(state, held.was, shell);
                        self.end(state, shell);
                        shell.capture_event();
                        shell.request_redraw();
                    }
                    return;
                }
                let Some(panel) = state.hands.iter().position(|hand| hand.focused) else {
                    return;
                };
                let now = state.known[panel].clone();
                let enter = matches!(key, Pressed::Named(Named::Enter | Named::Space));
                if enter && modifiers.is_empty() && self.shown[panel].folds {
                    shell.publish((self.on_event)(PanelEvent::Folded(now.key, !now.folded)));
                    shell.capture_event();
                    return;
                }
                let seen = layout.child(panel + 1).bounds();
                let seen = Rectangle::new(Point::ORIGIN + (seen.position() - origin), seen.size());
                if let Some(to) = self.leads(panel, &now, seen, key, *modifiers, room) {
                    self.set(state, to, shell);
                    state.ends.wait(shell);
                    shell.capture_event();
                }
            }
            Event::Window(event) if state.held.is_none() => {
                if state.ends.is_open()
                    && let Some(key) = state.moving.clone()
                {
                    let settled = (self.on_event)(PanelEvent::Settled(key));
                    state.ends.rest(event, Some(&settled), shell);
                    if !state.ends.is_open() {
                        state.moving = None;
                    }
                }
                if matches!(event, window::Event::RedrawRequested(_)) {
                    self.watch(tree, layout, renderer, shell);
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
    ) -> Interaction {
        let state = tree.state.downcast_ref::<State<Key>>();
        let of = |grab| match grab {
            Grab::Head => Interaction::Grabbing,
            Grab::Size {
                right: true,
                below: true,
            } => Interaction::ResizingDiagonallyDown,
            Grab::Size { right: true, .. } => Interaction::ResizingHorizontally,
            Grab::Size { .. } => Interaction::ResizingVertically,
        };
        if let Some(held) = &state.held {
            return of(held.grab);
        }
        let at = cursor.position().filter(|at| viewport.contains(*at));
        let under = at.and_then(|at| Some((at, self.under(layout, at)?)));
        let part = under.map_or(0, |(_, panel)| panel + 1);
        let place = layout.child(part);
        if let Some((at, panel)) = under
            && let Some(grab) = self.grab(panel, place.bounds(), at)
        {
            return of(grab);
        }
        let widget = self.parts[part].as_widget();
        let shown =
            widget.mouse_interaction(&tree.children[part], place, cursor, viewport, renderer);
        let on_head = under.is_some_and(|(at, _)| head_of(place).contains(at));
        if on_head && shown == Interaction::None {
            Interaction::Grab
        } else {
            shown
        }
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
        let state = tree.state.downcast_ref::<State<Key>>();
        let at = cursor.position().filter(|at| viewport.contains(*at));
        let under = at.and_then(|at| self.under(layout, at));
        let pointer = |part: usize| {
            if state.held.is_some() {
                mouse::Cursor::Unavailable
            } else if under.map_or(0, |panel| panel + 1) == part {
                cursor
            } else {
                cursor.levitate()
            }
        };
        let content = self.parts[0].as_widget();
        content.draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout.child(0),
            pointer(0),
            viewport,
        );
        let Some(room) = layout.bounds().intersection(viewport) else {
            return;
        };
        for panel in self.uppermost_first().into_iter().rev() {
            let (hand, place) = (&state.hands[panel], layout.child(panel + 1));
            let (bounds, key) = (place.bounds(), &self.places[panel].0.key);
            let status = PanelStatus {
                focused: hand.focused || state.active.as_ref() == Some(key),
                held: state.held.as_ref().is_some_and(|held| held.was.key == *key),
            };
            let card = self.look.paint.style(theme, status);
            let style = renderer::Style {
                text_color: card.text_color.unwrap_or(style.text_color),
            };
            renderer.with_layer(room, |renderer| {
                container::draw_background(renderer, &card, bounds);
            });
            let clip = clipped(bounds, self.look.inset, &room);
            if clip.width <= 0.0 || clip.height <= 0.0 {
                continue;
            }
            renderer.with_layer(clip, |renderer| {
                let part = self.parts[panel + 1].as_widget();
                let child = &tree.children[panel + 1];
                part.draw(
                    child,
                    renderer,
                    theme,
                    &style,
                    place,
                    pointer(panel + 1),
                    &clip,
                );
            });
            renderer.with_layer(room, |renderer| {
                if self.shown[panel].least.is_some() && !self.places[panel].0.folded {
                    dots(renderer, bounds, style.text_color);
                }
                if let Focus::Ring(ring) = self.look.focus
                    && hand.focused
                {
                    let color = ring.color.map_or_else(
                        || Colors::of(theme).get(theme::Role::Text).into(),
                        |color| color(theme),
                    );
                    let border = Border {
                        color,
                        width: ring.width,
                        radius: ring.radius.into(),
                    };
                    let quad = renderer::Quad {
                        bounds: head_of(place).shrink(ring.gap + ring.width),
                        border,
                        ..renderer::Quad::default()
                    };
                    renderer.fill_quad(quad, Color::TRANSPARENT);
                }
            });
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
        overlay::from_children(&mut self.parts, tree, layout, renderer, viewport, moved)
    }
}

/// What of a panel may be seen.
fn clipped(bounds: Rectangle, inset: f32, viewport: &Rectangle) -> Rectangle {
    let inside = (bounds.width.min(bounds.height) > 2.0 * inset).then(|| bounds.shrink(inset));
    let seen = inside.and_then(|inside| inside.intersection(viewport));
    seen.unwrap_or_default()
}

/// Three dots in the corner say that it can be pulled.
fn dots<R: iced_core::Renderer>(renderer: &mut R, bounds: Rectangle, color: Color) {
    let corner = Point::new(
        bounds.x + bounds.width - 7.0,
        bounds.y + bounds.height - 7.0,
    );
    for (x, y) in [(0.0, 0.0), (-4.0, 0.0), (0.0, -4.0)] {
        let at = corner + Vector::new(x, y);
        fill(
            renderer,
            Rectangle::new(at, Size::new(2.0, 2.0)),
            0.0,
            color,
        );
    }
}

impl<Key, Message, R> Laid<'_, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone,
    R: iced_core::Renderer,
{
    fn least(&self, key: &Key) -> Size {
        let panel = self.places.iter().position(|(place, _)| place.key == *key);
        let least = panel.and_then(|panel| self.shown[panel].least);
        least.unwrap_or(Size::ZERO)
    }

    fn let_go(&self, state: &mut State<Key>, shell: &mut Shell<'_, Message>) {
        state.held = None;
        self.end(state, shell);
        shell.request_redraw();
    }

    /// The panel that got the keyboard comes up. The window moves the focus after its content saw an
    /// event, and draws then.
    fn watch(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        shell: &mut Shell<'_, Message>,
    ) {
        let state = tree.state.downcast_mut::<State<Key>>();
        let mut active = None;
        for (at, hand) in state.hands.iter().enumerate() {
            let (part, child) = (&mut self.parts[at + 1], &mut tree.children[at + 1]);
            if hand.focused || hand.holds || has_focus(part, child, layout.child(at + 1), renderer)
            {
                active = Some(at);
            }
        }
        let key = active.map(|at| state.hands[at].key.clone());
        if key == state.active {
            return;
        }
        state.active.clone_from(&key);
        shell.request_redraw();
        if let (Some(at), Some(key)) = (active, key)
            && self.places[at].1 + 1 != self.places.len()
        {
            shell.publish((self.on_event)(PanelEvent::Raised(key)));
        }
    }
}
