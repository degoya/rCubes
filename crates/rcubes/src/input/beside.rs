//! A button in a field that needs no message of the program: the cross of a search, and the one that
//! shows a password.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::text::Renderer;
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Point, Rectangle, Shell, Size, Theme, Vector, Widget, layout,
    mouse, overlay, renderer, window,
};
use iced_widget::Space;

use super::{icon_button, quietly};
use crate::Element;
use crate::focus::has_focus;
use crate::icon::Icon;
use crate::theme::Density;

/// What the button does.
pub(super) enum Deed<Message> {
    /// Sends this, and the field has the keyboard.
    Empty(Option<Message>),
    /// Shows the words of the field, or hides them.
    Reveal(Rc<Cell<bool>>),
}

/// The field with its button at the right.
pub(super) struct Beside<'a, Message, R> {
    content: Element<'a, Message, R>,
    /// While the words are hidden, and while they are shown. The message only says that it was pressed.
    buttons: [Element<'a, (), R>; 2],
    deed: Deed<Message>,
    who: u64,
    enabled: bool,
}

struct State {
    /// Which field it is: another one at this place is hidden.
    who: u64,
    shown: bool,
}

impl<'a, Message, R> Beside<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// Without `enabled` there is no button.
    pub fn new(
        content: Element<'a, Message, R>,
        who: u64,
        name: String,
        deed: Deed<Message>,
        enabled: bool,
    ) -> Self {
        let face = |icon, shown| -> Element<'a, (), R> {
            if !enabled {
                return Space::new().into();
            }
            let button = icon_button(icon, name.clone(), Some(()));
            let stop = button.density(Density::Compact).stop();
            match deed {
                Deed::Empty(_) => stop.into(),
                Deed::Reveal(_) => stop.checked(shown).into(),
            }
        };
        let buttons = match deed {
            Deed::Empty(_) => [face(Icon::Close, false), face(Icon::Close, false)],
            Deed::Reveal(_) => [face(Icon::Show, false), face(Icon::Hide, true)],
        };
        Self {
            content,
            buttons,
            deed,
            who,
            enabled,
        }
    }
}

impl<Message, R: iced_core::Renderer> Beside<'_, Message, R> {
    fn show<M>(&self, state: &mut State, shown: bool, shell: &mut Shell<'_, M>) {
        if let Deed::Reveal(cell) = &self.deed {
            state.shown = shown;
            cell.set(shown);
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }
}

/// Gives the keyboard to the field.
struct Take;

impl Operation for Take {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        state.focus();
    }
}

impl<Message, R> Widget<Message, Theme, R> for Beside<'_, Message, R>
where
    Message: Clone,
    R: iced_core::Renderer,
{
    pass_on!(size);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            who: self.who,
            shown: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content), Tree::new(&self.buttons[0])]
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        state.shown &= state.who == self.who && self.enabled;
        state.who = self.who;
        if let Deed::Reveal(shown) = &self.deed {
            shown.set(state.shown);
        }
        let button = &self.buttons[usize::from(state.shown)];
        tree.children[0].diff(&self.content);
        tree.children[1].diff(button);
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let shown = tree.state.downcast_ref::<State>().shown;
        let content = self.content.as_widget_mut();
        let field = content.layout(&mut tree.children[0], renderer, limits);
        let size = field.size();
        let button = self.buttons[usize::from(shown)].as_widget_mut();
        let room = layout::Limits::new(Size::ZERO, size);
        let button = button.layout(&mut tree.children[1], renderer, &room);
        let at = Point::new(
            size.width - button.size().width,
            (size.height - button.size().height) / 2.0,
        );
        layout::Node::with_children(size, vec![field, button.move_to(at)])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let shown = tree.state.downcast_ref::<State>().shown;
        let [field, button] = &mut tree.children[..] else {
            return;
        };
        let content = self.content.as_widget_mut();
        content.operate(field, layout.child(0), renderer, operation);
        let own = self.buttons[usize::from(shown)].as_widget_mut();
        own.operate(button, layout.child(1), renderer, operation);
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
        let state = tree.state.downcast_mut::<State>();
        let [field, button] = &mut tree.children[..] else {
            return;
        };
        let (at, on) = (layout.child(0), layout.child(1));
        let own = &mut self.buttons[usize::from(state.shown)];
        let pressed = quietly(shell, |shell| {
            own.as_widget_mut().update(
                button, event, on, cursor, renderer, clipboard, shell, viewport,
            );
        });
        if pressed {
            // A click does not bring the keyboard along. Whoever came with it stays on the button.
            let takes = match &self.deed {
                Deed::Empty(message) => {
                    if let Some(message) = message {
                        shell.publish(message.clone());
                    }
                    true
                }
                Deed::Reveal(_) => !has_focus(own, button, on, renderer),
            };
            if takes && !has_focus(&mut self.content, field, at, renderer) {
                let content = self.content.as_widget_mut();
                content.operate(field, at, renderer, &mut Take);
            }
            self.show(state, !state.shown, shell);
        }
        if !shell.is_event_captured() {
            // As in a `Stack`: what lies above has the pointer.
            let cursor = if cursor.is_over(on.bounds()) {
                cursor.levitate()
            } else {
                cursor
            };
            self.content.as_widget_mut().update(
                field, event, at, cursor, renderer, clipboard, shell, viewport,
            );
        }
        if state.shown {
            let gone = matches!(event, Event::Window(window::Event::Unfocused));
            let own = &mut self.buttons[1];
            let here = has_focus(&mut self.content, field, at, renderer)
                || has_focus(own, button, on, renderer);
            if gone || !here {
                self.show(state, false, shell);
            }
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
        let on = layout.child(1);
        let shown = tree.state.downcast_ref::<State>().shown;
        if cursor.is_over(on.bounds()) {
            let own = self.buttons[usize::from(shown)].as_widget();
            return own.mouse_interaction(&tree.children[1], on, cursor, viewport, renderer);
        }
        let content = self.content.as_widget();
        content.mouse_interaction(
            &tree.children[0],
            layout.child(0),
            cursor,
            viewport,
            renderer,
        )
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
        let shown = tree.state.downcast_ref::<State>().shown;
        let [field, button] = &tree.children[..] else {
            return;
        };
        let content = self.content.as_widget();
        content.draw(
            field,
            renderer,
            theme,
            style,
            layout.child(0),
            cursor,
            viewport,
        );
        let own = self.buttons[usize::from(shown)].as_widget();
        renderer.with_layer(*viewport, |renderer| {
            let on = layout.child(1);
            own.draw(button, renderer, theme, style, on, cursor, viewport);
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let content = self.content.as_widget_mut();
        content.overlay(
            &mut tree.children[0],
            layout.child(0),
            renderer,
            viewport,
            moved,
        )
    }
}

impl<'a, Message, R> From<Beside<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(beside: Beside<'a, Message, R>) -> Self {
        Self::new(beside)
    }
}
