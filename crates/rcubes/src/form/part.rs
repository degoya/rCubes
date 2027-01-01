//! What goes round the control of a field.

use std::any::Any;

use iced_core::text;
use iced_core::widget::operation::{Focusable, Scrollable, TextInput};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Rectangle, Shell, Theme, Vector, Widget, keyboard, mouse,
    touch, window,
};
use iced_widget::Column;

use crate::Element;
use crate::access::Node;
use crate::focus::{Edge, HasKeys};
use crate::input::problem;
use crate::theme::space;

/// The control of a field in a [`Form`](super::Form), made by [`Form::part`](super::Form::part).
pub struct Part<'a, Message, Renderer = iced_widget::Renderer> {
    name: u64,
    content: Element<'a, Message, Renderer>,
    on_left: Message,
    error: Option<String>,
    says: bool,
}

impl<'a, Message, R> Part<'a, Message, R> {
    pub(crate) fn new(
        name: u64,
        content: Element<'a, Message, R>,
        on_left: Message,
        error: Option<String>,
    ) -> Self {
        Self {
            name,
            content,
            on_left,
            error,
            says: false,
        }
    }

    /// Says below the control what is wrong, and tells it with the control, for one that has no words
    /// for it itself, such as a checkbox or a [`Select`](crate::float::Select).
    #[must_use]
    pub fn says_error(mut self) -> Self {
        self.says = true;
        self
    }
}

impl<'a, Message, R> From<Part<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(part: Part<'a, Message, R>) -> Self {
        let error = part.error.filter(|_| part.says);
        let content = if part.says {
            let below = error.clone().map(problem);
            let all = Column::new().push(part.content).push(below);
            all.spacing(space::TINY).into()
        } else {
            part.content
        };
        Self::new(Round {
            name: part.name,
            content,
            on_left: Some(part.on_left),
            error,
        })
    }
}

/// Tells what is wrong with a control, for a block that shows the words itself.
pub(crate) fn tells_error<'a, Message, R>(
    content: impl Into<Element<'a, Message, R>>,
    error: Option<String>,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: iced_core::Renderer + 'a,
{
    Element::new(Round {
        name: 0,
        content: content.into(),
        on_left: None,
        error,
    })
}

struct Round<'a, Message, Renderer> {
    name: u64,
    content: Element<'a, Message, Renderer>,
    /// Without this nobody asks when it is left.
    on_left: Option<Message>,
    /// What the control does not tell itself.
    error: Option<String>,
}

#[derive(Default)]
struct State {
    name: u64,
    /// The control had the keyboard when somebody looked last.
    had: bool,
    /// It was left, and nobody has said so yet.
    left: bool,
    /// A button or a finger is down.
    down: bool,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Round<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    pass_on!(children, size, layout, mouse_interaction, draw, overlay);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            name: self.name,
            ..State::default()
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        if state.name != self.name {
            // Another field stands here now, and nobody has left that.
            *state = State {
                name: self.name,
                down: state.down,
                ..State::default()
            };
        }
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
        let child = &mut tree.children[0];
        let content = self.content.as_widget_mut();
        if self.error.is_some() {
            let mut words = self.error.clone();
            let mut wrong = Wrong {
                operation,
                words: &mut words,
            };
            content.operate(child, layout, renderer, &mut wrong);
        } else {
            content.operate(child, layout, renderer, operation);
        }
        operation.custom(None, bounds, &mut Edge::Part(None));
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
        let child = &mut tree.children[0];
        let content = self.content.as_widget_mut();
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        let Some(on_left) = &self.on_left else {
            return;
        };
        let state = tree.state.downcast_mut::<State>();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => state.down = true,
            Event::Mouse(mouse::Event::ButtonReleased(_))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
            // Whoever types holds nothing, and what came up may have gone to something above.
            | Event::Keyboard(keyboard::Event::KeyPressed { .. }) => state.down = false,
            // Tab leads on only after all others have seen the key. The next picture knows.
            Event::Window(window::Event::RedrawRequested(_)) => {}
            _ => return,
        }
        let mut now = Now(false);
        content.operate(child, layout, renderer, &mut now);
        let state = tree.state.downcast_mut::<State>();
        state.left = !now.0 && (state.left || state.had);
        state.had = now.0;
        // Words that come now would move the button away on which the pointer has just gone down.
        if state.left && !state.down {
            state.left = false;
            shell.publish(on_left.clone());
        }
    }
}

/// Whether something has the keyboard, or something that it has opened.
struct Now(bool);

impl Operation for Now {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        self.0 |= state.is_focused();
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        self.0 |= state.is::<HasKeys>();
    }
}

/// Lets the first control tell what is wrong with it.
struct Wrong<'a> {
    operation: &'a mut dyn Operation,
    words: &'a mut Option<String>,
}

impl Operation for Wrong<'_> {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        let words = &mut *self.words;
        self.operation.traverse(&mut |operation| {
            visit(&mut Wrong {
                operation,
                words: &mut *words,
            });
        });
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        self.operation.container(id, bounds);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        moved: Vector,
        state: &mut dyn Scrollable,
    ) {
        self.operation.scrollable(id, bounds, content, moved, state);
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        self.operation.focusable(id, bounds, state);
    }

    fn text_input(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn TextInput) {
        self.operation.text_input(id, bounds, state);
    }

    fn text(&mut self, id: Option<&Id>, bounds: Rectangle, text: &str) {
        self.operation.text(id, bounds, text);
    }

    fn custom(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        if let Some(node) = state.downcast_mut::<Node>()
            // The parts of a text come before the field, which is what is wrong.
            && !node.is_inside()
            && let Some(words) = self.words.take()
        {
            node.info.state.invalid = true;
            let description = &mut node.info.description;
            *description = Some(match description.take() {
                Some(before) => format!("{words}\n{before}"),
                None => words,
            });
        }
        self.operation.custom(id, bounds, state);
    }
}
