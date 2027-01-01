//! Enlarging and moving what a picture shows.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::image::{self, Handle};
use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::layout::{Limits, Node};
use iced_core::mouse::{self, Button, ScrollDelta};
use iced_core::touch::{self, Finger};
use iced_core::widget::operation::scrollable::{AbsoluteOffset, Scrollable};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Layout, Point, Rectangle, Shell, Size, Theme, Vector, Widget, window,
};

use super::View;
use super::sheet::{size_of, sizes};
use crate::Element;
use crate::focus::has_focus;

/// How far an arrow moves it, in dots.
const ARROW: f32 = 40.0;
/// As many dots of a touchpad are one notch of a wheel.
const NOTCH: f32 = 60.0;

pub(super) struct Frame<'a, Message, Renderer> {
    pub content: Element<'a, Message, Renderer>,
    pub picture: Handle,
    pub view: View,
    pub on_change: Box<dyn Fn(View) -> Message + 'a>,
    pub room: Rc<Cell<Size>>,
    pub inset: f32,
    pub corner: bool,
}

/// A place of the picture, in parts of its sides, and where in the frame it has to be.
type Anchor = (Vector, Point);

#[derive(Default)]
struct State {
    /// What was told since the view was built.
    now: Option<View>,
    /// The last scale of a picture that fits.
    told: Option<f32>,
    /// The scale and the turns that were laid out last, with the drawn size.
    laid: Option<(View, Size)>,
    offset: Vector,
    anchor: Option<Anchor>,
    /// Where the mouse took hold of it, and how far it was moved then.
    held: Option<(Point, Vector)>,
    modifiers: Modifiers,
    fingers: Vec<(Finger, Point)>,
    pinch: Option<Pinch>,
}

struct Pinch {
    apart: f32,
    scale: f32,
    /// The place of the picture that was between the fingers.
    at: Vector,
}

/// Asks the scrolled part where it is, and moves it.
#[derive(Default)]
struct Reach {
    to: Option<Vector>,
    offset: Vector,
}

impl Operation for Reach {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        offset: Vector,
        state: &mut dyn Scrollable,
    ) {
        self.offset = offset;
        if let Some(to) = self.to {
            let within = |to: f32, all: f32, seen: f32| to.min(all - seen).max(0.0);
            let to = Vector::new(
                within(to.x, content.width, bounds.width),
                within(to.y, content.height, bounds.height),
            );
            state.scroll_to(AbsoluteOffset {
                x: Some(to.x),
                y: Some(to.y),
            });
            self.offset = to;
        }
    }
}

/// The part of the frame that shows the picture, from the frame's corner.
fn middle_of(room: Size) -> Point {
    Point::new(room.width / 2.0, room.height / 2.0)
}

impl<Message, Renderer> Frame<'_, Message, Renderer>
where
    Renderer: image::Renderer<Handle = Handle>,
{
    /// Moves it, and says where it is then.
    fn reach(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        to: Option<Vector>,
    ) {
        let mut reach = Reach {
            to,
            ..Reach::default()
        };
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, &mut reach);
        tree.state.downcast_mut::<State>().offset = reach.offset;
    }

    /// The place of the picture that is at this point of the frame, in parts of its sides.
    fn place(&self, view: View, drawn: Size, offset: Vector, at: Point) -> Vector {
        let start = self.start(view, drawn);
        let part = |at: f32, offset: f32, start: f32, long: f32| {
            if long > 0.0 {
                (at + offset - start) / long
            } else {
                0.0
            }
        };
        Vector::new(
            part(at.x, offset.x, start.x, drawn.width),
            part(at.y, offset.y, start.y, drawn.height),
        )
    }

    /// Where the picture begins on its sheet.
    fn start(&self, view: View, drawn: Size) -> Vector {
        let room = self.room.get();
        if self.corner && !view.fit {
            return Vector::ZERO;
        }
        Vector::new(
            ((room.width - drawn.width) / 2.0).max(0.0),
            ((room.height - drawn.height) / 2.0).max(0.0),
        )
    }

    fn now(&self, state: &State, renderer: &Renderer) -> View {
        let view = state.now.unwrap_or(self.view);
        let size = view.lying(size_of(renderer, &self.picture));
        View {
            scale: view.shown(size, self.room.get()),
            ..view
        }
    }

    /// Tells the program. What is at this point of the frame stays there.
    fn tell(
        &self,
        state: &mut State,
        view: View,
        anchor: Option<Anchor>,
        shell: &mut Shell<'_, Message>,
    ) {
        if state.now.unwrap_or(self.view) != view {
            state.anchor = anchor;
            state.now = Some(view);
            shell.publish((self.on_change)(view));
        }
    }

    /// What is below this point of the window stays there.
    fn anchored(&self, state: &State, at: Point) -> Option<Anchor> {
        let (view, drawn) = state.laid?;
        // Beside the picture its nearest edge is meant.
        let place = self.place(view, drawn, state.offset, at);
        let place = Vector::new(place.x.clamp(0.0, 1.0), place.y.clamp(0.0, 1.0));
        Some((place, at))
    }

    /// Whether some of it is out of sight.
    fn is_larger(&self, state: &State) -> bool {
        let room = self.room.get();
        state.laid.is_some_and(|(_, drawn)| {
            drawn.width > room.width + 0.5 || drawn.height > room.height + 0.5
        })
    }

    /// Two fingers. Whether the event is theirs, so the scrolled part does not hear it.
    fn pinch(
        &self,
        state: &mut State,
        event: &touch::Event,
        inside: Rectangle,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let (id, at) = match *event {
            touch::Event::FingerPressed { id, position }
            | touch::Event::FingerMoved { id, position }
            | touch::Event::FingerLifted { id, position }
            | touch::Event::FingerLost { id, position } => (id, position),
        };
        let was_two = state.pinch.is_some();
        match event {
            touch::Event::FingerPressed { .. } => {
                if !inside.contains(at) || shell.is_event_captured() {
                    return false;
                }
                state.fingers.retain(|(finger, _)| *finger != id);
                state.fingers.push((id, at));
            }
            touch::Event::FingerMoved { .. } => {
                let mut fingers = state.fingers.iter_mut();
                let Some(finger) = fingers.find(|(finger, _)| *finger == id) else {
                    return false;
                };
                finger.1 = at;
            }
            touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. } => {
                let count = state.fingers.len();
                state.fingers.retain(|(finger, _)| *finger != id);
                if state.fingers.is_empty() {
                    state.pinch = None;
                }
                return was_two && state.fingers.len() < count;
            }
        }
        let [(_, one), (_, two), ..] = state.fingers[..] else {
            // The one that is left of two does nothing.
            return was_two;
        };
        let apart = one.distance(two).max(1.0);
        let middle = Point::new(
            f32::midpoint(one.x, two.x) - inside.x,
            f32::midpoint(one.y, two.y) - inside.y,
        );
        let now = self.now(state, renderer);
        // A third finger, or another one than before, begins anew.
        if matches!(event, touch::Event::FingerPressed { .. }) || !was_two {
            let at = self.anchored(state, middle);
            state.pinch = at.map(|(at, _)| Pinch {
                apart,
                scale: now.scale,
                at,
            });
        } else if let Some(pinch) = &state.pinch {
            let (scale, place) = (pinch.scale * apart / pinch.apart, pinch.at);
            // One that fits may be smaller than anybody can choose. It stays so until it grows.
            if scale >= View::LEAST || !now.fit {
                let next = now.at(scale);
                if next == now {
                    // The fingers move together: only the place changes.
                    state.anchor = Some((place, middle));
                    shell.invalidate_layout();
                }
                self.tell(state, next, Some((place, middle)), shell);
            }
        }
        shell.capture_event();
        true
    }

    fn key(
        &mut self,
        tree: &mut Tree,
        (key, modifiers): (&Key, Modifiers),
        layout: Layout<'_>,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        if !(modifiers - Modifiers::SHIFT).is_empty() {
            return;
        }
        let room = self.room.get();
        let state = tree.state.downcast_mut::<State>();
        let now = self.now(state, renderer);
        if let Key::Character(letter) = key {
            let next = match letter.as_str() {
                "+" | "=" => now.nearer(),
                "-" | "_" | "\u{2212}" => now.farther(),
                "f" | "F" => now.fitted(),
                _ => return,
            };
            let middle = self.anchored(state, middle_of(room));
            self.tell(state, next, middle, shell);
            shell.capture_event();
            return;
        }
        let page = (room.height - ARROW).max(ARROW);
        let by = match key {
            Key::Named(Named::ArrowLeft) => Vector::new(-ARROW, 0.0),
            Key::Named(Named::ArrowRight) => Vector::new(ARROW, 0.0),
            Key::Named(Named::ArrowUp) => Vector::new(0.0, -ARROW),
            Key::Named(Named::ArrowDown) => Vector::new(0.0, ARROW),
            Key::Named(Named::PageUp) => Vector::new(0.0, -page),
            Key::Named(Named::PageDown) => Vector::new(0.0, page),
            _ => return,
        };
        // One that shows all of itself leaves the keys to the program, such as for the next picture.
        if self.is_larger(state) {
            let to = state.offset + by;
            self.reach(tree, layout, renderer, Some(to));
            shell.capture_event();
            shell.request_redraw();
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Frame<'_, Message, Renderer>
where
    Renderer: image::Renderer<Handle = Handle>,
{
    pass_on!(children, size, overlay, operate);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn diff(&self, tree: &mut Tree) {
        tree.state.downcast_mut::<State>().now = None;
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &Limits) -> Node {
        let all = limits.max();
        let room = Size::new(
            (all.width - 2.0 * self.inset).max(0.0),
            (all.height - 2.0 * self.inset).max(0.0),
        );
        let before = self.room.replace(room);
        let content = self.content.as_widget_mut();
        let node = content.layout(&mut tree.children[0], renderer, limits);
        let size = size_of(renderer, &self.picture);
        let (drawn, _) = sizes(self.view, size, room, self.corner);
        let state = tree.state.downcast_mut::<State>();
        let anchor = state.anchor.take();
        let is_other = state.laid.is_some_and(|(view, was)| {
            view.turns == self.view.turns && (was != drawn || view.fit != self.view.fit)
        });
        let anchor = anchor.or_else(|| {
            // The program changed it. What is in the middle stays there.
            let (view, was) = state.laid.filter(|_| is_other && !self.corner)?;
            let middle = middle_of(room);
            self.room
                .set(if before == Size::ZERO { room } else { before });
            let place = self.place(view, was, state.offset, middle_of(self.room.get()));
            self.room.set(room);
            Some((place, middle))
        });
        state.laid = Some((self.view, drawn));
        let to = anchor.map(|(place, at)| {
            let start = self.start(self.view, drawn);
            Vector::new(
                place.x * drawn.width + start.x - at.x,
                place.y * drawn.height + start.y - at.y,
            )
        });
        self.reach(tree, Layout::new(&node), renderer, to);
        node
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        let inside = layout.bounds().shrink(self.inset);
        let seen = inside.intersection(viewport).unwrap_or_default();
        let state = tree.state.downcast_mut::<State>();
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
            }
            Event::Window(window::Event::Unfocused) => {
                state.held = None;
                state.modifiers = Modifiers::empty();
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta })
                if state.modifiers.command() && !shell.is_event_captured() =>
            {
                if let Some(at) = cursor.position_over(seen) {
                    let steps = match *delta {
                        ScrollDelta::Lines { y, .. } => y,
                        ScrollDelta::Pixels { y, .. } => y / NOTCH,
                    };
                    let anchor = self.anchored(state, at - Vector::new(inside.x, inside.y));
                    if steps.is_finite() && steps != 0.0 {
                        let next = self.now(state, renderer).by(steps);
                        self.tell(state, next, anchor, shell);
                    }
                    shell.capture_event();
                    return;
                }
            }
            Event::Touch(touch) => {
                let first = state.fingers.first().copied();
                let was_two = state.pinch.is_some();
                if self.pinch(state, touch, inside, renderer, shell) {
                    if let Some((id, position)) = first.filter(|_| !was_two) {
                        // The scrolled part went along with the first one until now.
                        let lost = Event::Touch(touch::Event::FingerLost { id, position });
                        let mut nothing = Vec::new();
                        let shell = &mut Shell::new(&mut nothing);
                        self.content.as_widget_mut().update(
                            &mut tree.children[0],
                            &lost,
                            layout,
                            cursor,
                            renderer,
                            clipboard,
                            shell,
                            viewport,
                        );
                    }
                    return;
                }
            }
            _ => {}
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        self.reach(tree, layout, renderer, None);
        let state = tree.state.downcast_mut::<State>();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => {
                state.held = cursor
                    .position_over(seen)
                    .filter(|_| !shell.is_event_captured() && self.is_larger(state))
                    .map(|at| (at, state.offset));
                if state.held.is_some() {
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) => state.held = None,
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some((from, offset)) = state.held
                    && let Some(at) = cursor.land().position()
                {
                    self.reach(tree, layout, renderer, Some(offset + (from - at)));
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if !shell.is_event_captured()
                    && has_focus(&mut self.content, &mut tree.children[0], layout, renderer) =>
            {
                self.key(tree, (key, *modifiers), layout, renderer, shell);
            }
            Event::Window(window::Event::RedrawRequested(_)) => {
                let now = self.now(state, renderer);
                let is_new = (now.scale - self.view.scale).abs() > 0.0005;
                if now.fit && is_new && state.told != Some(now.scale) {
                    state.told = Some(now.scale);
                    shell.publish((self.on_change)(now));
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
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        if state.held.is_some() {
            return mouse::Interaction::Grabbing;
        }
        let content = self.content.as_widget();
        let inside =
            content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer);
        let is_over = cursor.is_over(layout.bounds().shrink(self.inset));
        if inside == mouse::Interaction::default() && is_over && self.is_larger(state) {
            mouse::Interaction::Grab
        } else {
            inside
        }
    }

    pass_on!(draw);
}
