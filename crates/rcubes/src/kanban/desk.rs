//! What is about all columns together: they go to the side while a card is dragged at an edge and under a finger
//! that swipes, and what was done is told.

use std::time::Instant;

use iced_core::mouse::{self, Cursor};
use iced_core::touch::{self, Finger};
use iced_core::widget::operation::Scrollable;
use iced_core::widget::operation::scrollable::AbsoluteOffset;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{Clipboard, Event, Layout, Point, Rectangle, Shell, Theme, Vector, Widget, window};

use crate::Element;
use crate::access::{self, Info, Role};
use crate::list::{Hand, SLIP};

/// How near to a side the columns go on, and how many dots in a second at the very edge.
const EDGE: f32 = 40.0;
const SPEED: f32 = 900.0;
/// How far a finger goes before it is a swipe, as in a list.
const FAR: f32 = 10.0;

pub(super) struct Desk<'a, Message, Renderer> {
    /// Something of iced that scrolls to the side.
    pub content: Element<'a, Message, Renderer>,
    pub label: String,
    pub told: &'a str,
    pub hand: Option<&'a Hand>,
}

#[derive(Default)]
struct State {
    /// Where the hand was when the drag began, until it goes to a side from there.
    from: Option<Point>,
    goes: bool,
    /// Where the finger is that drags.
    at: Option<Cursor>,
    scrolled: Option<Instant>,
    swipe: Option<Swipe>,
}

struct Swipe {
    finger: Finger,
    from: Point,
    last: f32,
    /// How far the columns were scrolled then.
    began: f32,
    /// Whether it moves the columns, once that is clear.
    sideways: Option<bool>,
}

/// How fast the columns go on by themselves, in dots in a second.
fn pull(at: Point, view: Rectangle) -> f32 {
    let edge = EDGE.min(view.width / 4.0).max(1.0);
    let left = (view.x + edge - at.x) / edge;
    let right = (at.x - (view.x + view.width - edge)) / edge;
    SPEED * (right.clamp(0.0, 1.0) - left.clamp(0.0, 1.0))
}

/// Scrolls the outermost content to the side, and notes whether there was any way to go.
struct Slide {
    by: f32,
    moved: bool,
}

impl Operation for Slide {
    // Only the outermost one, so what is in it is not visited.
    fn traverse(&mut self, _: &mut dyn FnMut(&mut dyn Operation)) {}

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        moved: Vector,
        state: &mut dyn Scrollable,
    ) {
        let most = (content.width - bounds.width).max(0.0);
        let by = (moved.x + self.by).clamp(0.0, most) - moved.x;
        if by != 0.0 {
            state.scroll_by(AbsoluteOffset { x: by, y: 0.0 }, bounds, content);
            self.moved = true;
        }
    }
}

/// Notes how far the outermost content is scrolled to the side.
struct Stands(f32);

impl Operation for Stands {
    fn traverse(&mut self, _: &mut dyn FnMut(&mut dyn Operation)) {}

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        _: Rectangle,
        _: Rectangle,
        moved: Vector,
        _: &mut dyn Scrollable,
    ) {
        self.0 = moved.x;
    }
}

/// The columns, each of which keeps what it knows when others come and go before it.
pub(super) struct ByName<'a, Message, Renderer> {
    /// A row of iced with one part for each name.
    pub content: Element<'a, Message, Renderer>,
    pub names: Vec<u64>,
}

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for ByName<'_, Message, Renderer>
{
    pass_on!(
        children,
        size,
        layout,
        operate,
        update,
        mouse_interaction,
        draw,
        overlay
    );

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Vec<u64>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(self.names.clone())
    }

    fn diff(&self, tree: &mut Tree) {
        let before = tree.state.downcast_mut::<Vec<u64>>();
        if *before != self.names {
            let names = std::mem::replace(before, self.names.clone());
            let parts = std::mem::take(&mut tree.children[0].children);
            let mut parts: Vec<_> = names.into_iter().zip(parts).collect();
            let own = |name: &u64| {
                let at = parts.iter().position(|(before, _)| before == name);
                at.map_or_else(Tree::empty, |at| parts.swap_remove(at).1)
            };
            tree.children[0].children = self.names.iter().map(own).collect();
        }
        tree.diff_children(std::slice::from_ref(&self.content));
    }
}

impl<Message, Renderer: iced_core::Renderer> Desk<'_, Message, Renderer> {
    fn slide(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, by: f32) -> bool {
        let mut slide = Slide { by, moved: false };
        let content = self.content.as_widget_mut();
        content.operate(tree, layout, renderer, &mut slide);
        slide.moved
    }

    /// How far the columns are scrolled.
    fn scrolled(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer) -> f32 {
        let mut stands = Stands(0.0);
        let content = self.content.as_widget_mut();
        content.operate(tree, layout, renderer, &mut stands);
        stands.0
    }

    /// A card is dragged, not cut.
    fn drags(&self) -> bool {
        self.hand.is_some_and(|hand| !hand.is_cut())
    }

    /// The columns go on while the hand is at a side.
    fn tick(
        &mut self,
        (state, child): (&mut State, &mut Tree),
        now: Instant,
        (layout, cursor): (Layout<'_>, Cursor),
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        if !self.drags() {
            (state.from, state.goes, state.at, state.scrolled) = (None, false, None, None);
            return;
        }
        let Some(at) = state.at.unwrap_or(cursor).land().position() else {
            return;
        };
        let from = *state.from.get_or_insert(at);
        // Whoever picks up a card near a side does not mean the next column.
        state.goes |= (at.x - from.x).abs() > 2.0 * SLIP;
        let speed = if state.goes {
            pull(at, layout.bounds())
        } else {
            0.0
        };
        if speed == 0.0 {
            state.scrolled = None;
            return;
        }
        let last = state.scrolled.replace(now);
        let passed = last.map_or(0.0, |last| now.duration_since(last).as_secs_f32().min(0.05));
        let moved = passed > 0.0 && self.slide(child, layout, renderer, speed * passed);
        if moved || passed == 0.0 {
            shell.request_redraw();
        } else {
            // At the end nothing moves until the hand does.
            state.scrolled = None;
            state.from = Some(at);
            state.goes = false;
        }
    }

    /// Follows a finger over the cards. A list keeps it for itself, so it is taken away from there when it goes to
    /// the side. Whether the event is used up.
    fn swipes(
        &mut self,
        (state, child): (&mut State, &mut Tree),
        event: touch::Event,
        (layout, cursor): (Layout<'_>, Cursor),
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) -> Taken {
        let at = cursor.land().position();
        match event {
            touch::Event::FingerPressed { id, .. } => {
                let is_first = state.swipe.is_none() && !self.drags();
                let began = self.scrolled(child, layout, renderer);
                state.swipe = cursor
                    .position_over(layout.bounds())
                    .filter(|_| is_first)
                    .map(|from| Swipe {
                        finger: id,
                        from,
                        last: from.x,
                        began,
                        sideways: None,
                    });
                Taken::No
            }
            touch::Event::FingerMoved { id, .. } => {
                let drags = self.drags();
                let swipe = state.swipe.as_mut().filter(|swipe| swipe.finger == id);
                let Some((swipe, at)) = swipe.zip(at) else {
                    return Taken::No;
                };
                let way = at - swipe.from;
                let is_clear = swipe.sideways.is_none() && way.x.hypot(way.y) >= FAR;
                if is_clear {
                    swipe.sideways = Some(!drags && way.x.abs() > way.y.abs());
                }
                if swipe.sideways != Some(true) {
                    return Taken::No;
                }
                let mut by = std::mem::replace(&mut swipe.last, at.x) - at.x;
                let (from, began) = (swipe.from.x, swipe.began);
                if is_clear {
                    // Where nothing else takes the finger, iced has gone along with it up to here.
                    by = began + from - at.x - self.scrolled(child, layout, renderer);
                }
                if self.slide(child, layout, renderer, by) {
                    shell.request_redraw();
                }
                if is_clear { Taken::Now } else { Taken::Before }
            }
            touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. } => {
                let ours = state.swipe.take_if(|swipe| swipe.finger == id);
                if ours.is_some_and(|swipe| swipe.sideways == Some(true)) {
                    Taken::Before
                } else {
                    Taken::No
                }
            }
        }
    }
}

/// Whether a finger moves the columns.
#[derive(PartialEq, Eq)]
enum Taken {
    No,
    /// From this event on, so what had it has to let go.
    Now,
    Before,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Desk<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    pass_on!(children, size, layout, mouse_interaction, draw, overlay);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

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
        let bounds = layout.bounds();
        let info = Info::new(Role::Group, self.label.clone());
        access::report(operation, None, bounds, &info, false);
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
        if !self.told.is_empty() {
            let info = Info::new(Role::Status, self.told);
            access::report(operation, None, bounds, &info, false);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let child = &mut tree.children[0];
        let mut lost = None;
        if let Event::Touch(touch) = event
            && !shell.is_event_captured()
        {
            let place = (layout, cursor);
            match self.swipes((&mut *state, &mut *child), *touch, place, renderer, shell) {
                Taken::No => {}
                Taken::Before => {
                    shell.capture_event();
                    return;
                }
                Taken::Now => {
                    if let touch::Event::FingerMoved { id, position } = *touch {
                        lost = Some(Event::Touch(touch::Event::FingerLost { id, position }));
                    }
                }
            }
        }
        let content = self.content.as_widget_mut();
        content.update(
            child,
            lost.as_ref().unwrap_or(event),
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        match event {
            Event::Touch(
                touch::Event::FingerMoved { id, .. } | touch::Event::FingerPressed { id, .. },
            ) if self.hand.and_then(Hand::finger) == Some(*id) => {
                state.at = Some(cursor);
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if self.drags() => {
                shell.request_redraw();
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                self.tick((state, child), *now, (layout, cursor), renderer, shell);
            }
            _ => {}
        }
    }
}
