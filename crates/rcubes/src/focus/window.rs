//! Leads the focus of one window.

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::time::Instant;
use iced_core::widget::operation::scope;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Layout, Point, Rectangle, Shell, Size, Theme, Vector, Widget, layout, mouse,
    overlay, touch, window,
};
use iced_runtime::Task;

use super::above::Above;
use super::arrows;
use super::caret::{self, Caret};
use super::guard::{self, Guard};
use super::letters;
use super::walk::{self, Run, Seen, Survey, Who, Zone};
use crate::Element;

/// Goes round everything in a window: Tab and Shift+Tab walk its stops and fields in the order of
/// the view, letters with Alt reach them, and what gets the focus scrolls into sight.
///
/// Each window has its own, so several never disturb each other.
pub struct Window<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    id: Option<Id>,
}

impl<'a, Message, Renderer> Window<'a, Message, Renderer> {
    /// Leads the focus in this content.
    pub fn new(content: impl Into<Element<'a, Message, Renderer>>) -> Self {
        Self {
            content: content.into(),
            id: None,
        }
    }

    /// Which window it is, for [`within`]. A program with one window does not need it.
    #[must_use]
    pub fn id(mut self, id: window::Id) -> Self {
        self.id = Some(name(id));
        self
    }
}

pub(crate) fn name(id: window::Id) -> Id {
    Id::from(format!("rcubes.window.{id}"))
}

/// Runs an operation in one window. iced runs its operations in all windows, so a focus meant for
/// one would leave the others, or go to the same id there. The window needs [`Window::id`].
///
/// ```no_run
/// # use iced_core::{widget::operation::focusable::focus, window};
/// # fn give(window: window::Id) -> iced_runtime::Task<()> {
/// rcubes::focus::within(window, focus("name".into()))
/// # }
/// ```
pub fn within<T: Send + 'static>(
    window: window::Id,
    operation: impl Operation<T> + 'static,
) -> Task<T> {
    iced_runtime::task::widget(scope(name(window), operation))
}

/// Runs an operation over the content and over what lies above it in an overlay of iced, in this
/// order, as iced does with the operations of a program.
fn everywhere<Message, Renderer: iced_core::Renderer>(
    content: &mut Element<'_, Message, Renderer>,
    tree: &mut Tree,
    (layout, window): (Layout<'_>, Size),
    renderer: &Renderer,
    operation: &mut dyn Operation,
) {
    let content = content.as_widget_mut();
    content.operate(tree, layout, renderer, operation);
    let all = Rectangle::with_size(window);
    if let Some(above) = content.overlay(tree, layout, renderer, &all, Vector::ZERO) {
        let mut above = overlay::Nested::new(above);
        let node = above.layout(renderer, window);
        above.operate(Layout::new(&node), renderer, operation);
    }
}

/// Moves the focus into areas and back, and the caret with it.
fn settle<Message, Renderer: iced_core::text::Renderer>(
    state: &mut State,
    content: &mut Element<'_, Message, Renderer>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
) -> bool {
    let caret = caret::of::<Renderer::Paragraph>(tree);
    let place = (layout, state.size);
    let moved = state.settle(crate::clock::now(), caret, &mut |operation| {
        everywhere(content, tree, place, renderer, operation);
    });
    if let Some(caret) = state.caret.take() {
        caret::set::<Renderer::Paragraph>(tree, caret);
    }
    moved
}

/// Something that had the focus when an area opened.
#[derive(Debug, Clone)]
struct Place {
    area: Option<u64>,
    who: Who,
    at: usize,
    /// Where somebody wrote in it.
    caret: Option<Caret>,
}

impl Place {
    fn of(zone: &Zone, seen: &Seen) -> Self {
        Self {
            area: zone.key,
            who: seen.who.clone(),
            at: seen.at,
            caret: None,
        }
    }
}

struct Open {
    key: u64,
    before: Option<Place>,
}

/// What the window keeps while the view is built anew.
struct State {
    /// The view was built anew, so areas may have come or gone.
    stale: bool,
    /// The areas, from the bottom to the top.
    open: Vec<Open>,
    guard: Option<Guard>,
    /// The guard of the area on top, to begin again.
    unasked: Option<std::time::Duration>,
    /// The last click. Tab goes on from there, as in Windows.
    clicked: Option<Point>,
    /// Where the focus was before it went to something beside the work.
    work: Option<Place>,
    /// Where the caret goes in the field that got the focus back.
    caret: Option<Caret>,
    /// The size of the window.
    size: Size,
}

impl State {
    /// Notes where the work is when the focus leaves it for something beside it.
    fn leave(&mut self, survey: &Survey, to: &Seen) {
        if !to.aside {
            self.work = None;
        } else if let Some((zone, seen)) = survey.focused()
            && !seen.aside
        {
            self.work = Some(Place::of(zone, seen));
        }
    }

    /// Looks which areas came and went, and moves the focus into them and back. Says whether it
    /// did. The caret is that of the field with the focus.
    fn settle(&mut self, now: Instant, caret: Option<Caret>, run: Run<'_>) -> bool {
        self.stale = false;
        let survey = Survey::of(run);
        let areas: Vec<_> = survey.areas().iter().filter_map(|area| area.key).collect();
        let was = self.open.last().map(|open| open.key);
        let mut back = None;
        while let Some(open) = self.open.pop_if(|open| !areas.contains(&open.key)) {
            back = open.before;
        }
        self.open.retain(|open| areas.contains(&open.key));
        let focused = survey.focused();
        let mut before = focused.map(|(zone, seen)| Place {
            caret,
            ..Place::of(zone, seen)
        });
        for key in areas {
            if self.open.iter().any(|open| open.key == key) {
                continue;
            }
            // One question after the other: the second gives back what the first one took.
            let other = before.take_if(|place| place.area != Some(key));
            let before = other.or(back.take());
            self.open.push(Open { key, before });
        }

        let active = survey.active();
        if active.key == was {
            // Below an area nothing keeps the focus.
            let stray = survey.focused().is_some_and(|(zone, _)| zone.key != was);
            if stray {
                walk::give(None, false, run);
                return true;
            }
            if let Some((_, seen)) = focused {
                if !seen.aside {
                    self.work = None;
                }
                return false;
            }
            // What had the focus beside the work is gone.
            let work = self.work.take().filter(|place| place.area == active.key);
            let to = work.and_then(|place| again(&active.stops, &place));
            if let Some(to) = to {
                walk::give(Some(to.at), false, run);
            }
            return to.is_some();
        }
        self.work = None;
        self.unasked = active.unasked;
        self.guard = self.unasked.map(|pause| Guard::new(pause, now));
        self.clicked = None;
        let to = match active.focused() {
            Some(at) => Some(&active.stops[at]),
            None => back
                .filter(|place| place.area == active.key)
                .and_then(|place| {
                    let seen = again(&active.stops, &place)?;
                    self.caret = place.caret;
                    Some(seen)
                })
                .or(active.first().filter(|_| active.key.is_some())),
        };
        walk::give(to.map(|to| to.at), false, run);
        true
    }

    /// What the window does with an event before its content sees it. Says whether it was used.
    fn before(&mut self, event: &Event, now: Instant, run: Run<'_>) -> bool {
        if matches!(event, Event::Window(window::Event::Focused)) {
            // Until now the keys went to another window.
            self.guard = self.unasked.map(|pause| Guard::new(pause, now));
        }
        if let Some(guard) = &mut self.guard
            && guard::answers(event)
        {
            if guard.ignores(now) {
                return true;
            }
            self.guard = None;
        }
        if let Some((arrow, held)) = arrows::pressed(event) {
            let survey = Survey::of(run);
            if survey.records {
                return false;
            }
            let to = survey.active().toward(arrow);
            if let Some(to) = to.filter(|_| !held) {
                self.leave(&survey, to);
                walk::give(Some(to.at), false, run);
            }
            return to.is_some();
        }
        let Some(pressed) = letters::pressed(event) else {
            return false;
        };
        let survey = Survey::of(run);
        if survey.records {
            return false;
        }
        let Some((to, press)) = survey.active().reached(pressed) else {
            return false;
        };
        let repeat = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed { repeat: true, .. })
        );
        if !repeat {
            self.leave(&survey, to);
            walk::give(Some(to.at), press, run);
        }
        true
    }

    /// Tab and Shift+Tab, when nothing in the content used them.
    fn walk(&mut self, back: bool, run: Run<'_>) -> bool {
        let survey = Survey::of(run);
        let stops = &survey.active().stops;
        let clicked = self.clicked.take();
        let from = survey
            .active()
            .focused()
            .or_else(|| clicked.and_then(|point| survey.under(point)));
        let to = walk::next(stops.len(), from, back);
        if let Some(to) = to {
            self.leave(&survey, &stops[to]);
            walk::give(Some(stops[to].at), false, run);
        }
        to.is_some()
    }
}

/// Finds something again: at its old number if it is still there, else wherever it is now.
fn again<'a>(stops: &'a [Seen], place: &Place) -> Option<&'a Seen> {
    let old = stops.iter().find(|stop| stop.at == place.at);
    let same = |stop: &&Seen| stop.who == place.who;
    let nameless = place.who == Who::Field(None);
    let new = || stops.iter().find(same).filter(|_| !nameless);
    old.filter(same).or_else(new)
}

/// Tab as `false`, Shift+Tab as `true`.
pub(crate) fn tab(event: &Event) -> Option<bool> {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return None;
    };
    let alone = (*modifiers - Modifiers::SHIFT).is_empty();
    (*key == Key::Named(Named::Tab) && alone).then_some(modifiers.shift())
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Window<'_, Message, Renderer>
where
    Renderer: iced_core::text::Renderer,
{
    pass_on!(children, size, mouse_interaction, draw);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            stale: true,
            open: Vec::new(),
            guard: None,
            unasked: None,
            clicked: None,
            work: None,
            caret: None,
            size: Size::ZERO,
        })
    }

    fn diff(&self, tree: &mut Tree) {
        tree.state.downcast_mut::<State>().stale = true;
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        tree.state.downcast_mut::<State>().size = limits.max();
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let (child, content) = (&mut tree.children[0], &mut self.content);
        if state.stale {
            // A program may give the focus to something in an area that is just opening. What had
            // it before has to be known by then.
            settle(state, content, child, layout, renderer);
        }
        // iced itself goes on with what lies in the overlay.
        operation.container(self.id.as_ref(), layout.bounds());
        operation.traverse(&mut |operation| {
            let content = content.as_widget_mut();
            content.operate(child, layout, renderer, operation);
        });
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
        let state = tree.state.downcast_mut::<State>();
        let child = &mut tree.children[0];
        let content = &mut self.content;
        let now = crate::clock::now();
        let place = (layout, state.size);
        if state.stale && settle(state, content, child, layout, renderer) {
            shell.request_redraw();
        }
        let mut run = |operation: &mut dyn Operation| {
            everywhere(content, child, place, renderer, operation);
        };
        if !shell.is_event_captured() && state.before(event, now, &mut run) {
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        content.as_widget_mut().update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_)) => {
                state.clicked = cursor.position();
                state.guard = None;
                state.work = None;
            }
            Event::Touch(touch::Event::FingerPressed { position, .. }) => {
                state.clicked = Some(*position);
                state.guard = None;
                state.work = None;
            }
            _ => {}
        }
        if let Some(back) = tab(event)
            && !shell.is_event_captured()
        {
            let mut run = |operation: &mut dyn Operation| {
                everywhere(content, child, place, renderer, operation);
            };
            if state.walk(back, &mut run) {
                shell.capture_event();
                shell.request_redraw();
            }
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let content = self.content.as_widget_mut();
        let above = content.overlay(&mut tree.children[0], layout, renderer, viewport, moved)?;
        Some(match &self.id {
            Some(id) => overlay::Element::new(Box::new(Above { above, id })),
            None => above,
        })
    }
}

impl<'a, Message, Renderer> From<Window<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::text::Renderer + 'a,
{
    fn from(window: Window<'a, Message, Renderer>) -> Self {
        Self::new(window)
    }
}
