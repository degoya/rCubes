//! Leads the keyboard to a part of a block after something was done there, and hears the keys that a list in
//! it does not use.

use std::any::Any;
use std::sync::atomic::{AtomicU64, Ordering};

use iced_core::keyboard::{self, Key, Modifiers};
use iced_core::widget::operation::{Focusable, Outcome};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{Clipboard, Event, Layout, Rectangle, Shell, Theme, Widget, mouse, window};

use crate::Element;
use crate::focus::{Edge, lead};

/// What a key becomes, from the name of the part whose first control has the keyboard.
type OnKey<'a, Message> = Box<dyn Fn(u64, &Key, Modifiers) -> Option<Message> + 'a>;

/// Goes round a block whose [parts](part) have names.
pub(crate) struct Guide<'a, Message, Renderer> {
    pub content: Element<'a, Message, Renderer>,
    /// Whenever the number is a higher one, see [`next`], the first control in the part of this name gets the
    /// keyboard.
    pub to: (u64, Option<u64>),
    pub on_key: OnKey<'a, Message>,
}

/// The highest number that was followed. Another state of the program in the same place, such as that of another
/// document, has one that was followed long ago, and the keyboard stays where it is.
struct State(u64);

/// The next number for [`Guide::to`], which no other one has.
pub(crate) fn next() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, Ordering::Relaxed) + 1
}

impl<Message, Renderer: iced_core::Renderer> Guide<'_, Message, Renderer> {
    /// Runs an operation in the content alone, with all that follows from it.
    fn run(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: impl Operation + 'static,
    ) {
        let mut next: Option<Box<dyn Operation>> = Some(Box::new(operation));
        while let Some(mut operation) = next.take() {
            let content = self.content.as_widget_mut();
            content.operate(&mut tree.children[0], layout, renderer, operation.as_mut());
            if let Outcome::Chain(more) = operation.finish() {
                next = Some(more);
            }
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Guide<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    pass_on!(
        children,
        size,
        layout,
        operate,
        mouse_interaction,
        draw,
        overlay
    );

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State(self.to.0))
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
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
        let content = self.content.as_widget_mut();
        content.update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        match event {
            Event::Window(window::Event::RedrawRequested(_)) => {
                let state = tree.state.downcast_mut::<State>();
                let (number, part) = self.to;
                let is_new = number > state.0;
                state.0 = state.0.max(number);
                if let Some(part) = part.filter(|_| is_new) {
                    self.run(tree, layout, renderer, lead::<()>(part));
                    shell.request_redraw();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if !shell.is_event_captured() =>
            {
                let mut looks = First::default();
                let content = self.content.as_widget_mut();
                content.operate(&mut tree.children[0], layout, renderer, &mut looks);
                let message = looks
                    .found
                    .and_then(|part| (self.on_key)(part, key, *modifiers));
                if let Some(message) = message {
                    shell.publish(message);
                    shell.capture_event();
                }
            }
            _ => {}
        }
    }
}

impl<'a, Message, Renderer> From<Guide<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(led: Guide<'a, Message, Renderer>) -> Self {
        Self::new(led)
    }
}

/// Looks for the part whose first control has the keyboard.
#[derive(Default)]
struct First {
    part: Option<u64>,
    found: Option<u64>,
}

impl Operation for First {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        let part = self.part.take();
        if state.is_focused() {
            self.found = part;
        }
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        if let Some(Edge::Part(part)) = state.downcast_ref::<Edge>() {
            self.part = *part;
        }
    }
}

/// A part of a block, by a name that no other one in it has.
struct Part<'a, Message, Renderer> {
    name: u64,
    content: Element<'a, Message, Renderer>,
}

/// Gives this content a name, for [`Guide`].
pub(crate) fn part<'a, Message, Renderer>(
    name: u64,
    content: impl Into<Element<'a, Message, Renderer>>,
) -> Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Element::new(Part {
        name,
        content: content.into(),
    })
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Part<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    pass_on!(
        children,
        size,
        layout,
        update,
        mouse_interaction,
        draw,
        overlay
    );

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
        operation.custom(None, bounds, &mut Edge::Part(Some(self.name)));
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
        operation.custom(None, bounds, &mut Edge::Part(None));
    }
}
