//! A menu at a button or at the pointer.

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::widget::operation::{Outcome, black_box};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Rectangle, Shell, Size, Theme, Vector, Widget, mouse, overlay,
    text,
};

use super::item::finish;
use super::open::{Open, Shape};
use super::state::State;
use super::{Item, is_press};
use crate::Element;
use crate::access::{self, Role};
use crate::theme::Density;

/// A menu above everything else, with the keys of Windows: the arrows, Home and End, Enter and
/// Space, right and left for submenus, Escape, and a letter for each entry.
///
/// The program keeps whether it is open and gives in the entries only then. `on_close` comes with
/// Escape, with a click beside it, and before the message of an entry.
pub struct Menu<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    label: String,
    items: Option<Vec<Item<Message>>>,
    on_open: Option<Message>,
    on_close: Message,
    density: Density,
}

impl<'a, Message, Renderer> Menu<'a, Message, Renderer> {
    /// Stands at a button, `content`, that opens it. The label names the menu for whoever cannot
    /// see it.
    pub fn new(
        content: impl Into<Element<'a, Message, Renderer>>,
        label: impl Into<String>,
        items: Option<Vec<Item<Message>>>,
        on_close: Message,
    ) -> Self {
        Self {
            content: content.into(),
            label: label.into(),
            items: items.map(finish),
            on_open: None,
            on_close,
            density: Density::default(),
        }
    }

    /// Belongs to a thing, `content`, and stands at the pointer. A right click sends `on_open`,
    /// and so do the menu key and Shift+F10 while the focus is inside; then it stands at the
    /// focus.
    pub fn context(
        content: impl Into<Element<'a, Message, Renderer>>,
        label: impl Into<String>,
        items: Option<Vec<Item<Message>>>,
        on_open: Message,
        on_close: Message,
    ) -> Self {
        Self {
            on_open: Some(on_open),
            ..Self::new(content, label, items, on_close)
        }
    }

    /// How high the entries are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }
}

fn is_menu_key(event: &Event) -> bool {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return false;
    };
    match key {
        Key::Named(Named::ContextMenu) => true,
        Key::Named(Named::F10) => modifiers.shift(),
        _ => false,
    }
}

/// The control that has the focus.
fn focused(run: impl FnOnce(&mut dyn Operation)) -> Option<Rectangle> {
    let mut tree = access::tree();
    run(&mut black_box(&mut tree));
    let Outcome::Some(nodes) = tree.finish() else {
        return None;
    };
    let node = nodes.into_iter().find(|node| node.focused);
    node.map(|node| node.bounds)
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Menu<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: text::Renderer<Font = Font>,
{
    pass_on!(children, size, layout, operate, mouse_interaction, draw);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        let mut state = State::default();
        if let Some(items) = &self.items {
            state.begin(items, None);
        }
        tree::State::new(state)
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        match &self.items {
            Some(items) if state.open => state.follow(items),
            Some(items) => state.begin(items, None),
            None => state.close(),
        }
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
        let state = tree.state.downcast_mut::<State>();
        let (child, content) = (&mut tree.children[0], self.content.as_widget_mut());
        let key = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
        let press = is_press(event);
        if key || press {
            state.pointer = press;
        }
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        let Some(on_open) = self.on_open.as_ref().filter(|_| !shell.is_event_captured()) else {
            return;
        };
        let bounds = layout.bounds();
        let right = mouse::Event::ButtonPressed(mouse::Button::Right);
        let place = if *event == Event::Mouse(right) {
            let at = cursor
                .position_over(bounds)
                .filter(|at| viewport.contains(*at));
            at.map(|at| Rectangle::new(at, Size::ZERO))
        } else if is_menu_key(event) {
            focused(|operation| content.operate(child, layout, renderer, operation))
        } else {
            None
        };
        if let Some(place) = place {
            state.anchor = Some(place - Vector::new(bounds.x, bounds.y));
            shell.publish(on_open.clone());
            shell.capture_event();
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
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds() + moved;
        match &self.items {
            Some(items) if state.open => Some(overlay::Element::new(Box::new(Open {
                face: match state.anchor {
                    Some(anchor) => anchor + Vector::new(bounds.x, bounds.y),
                    None => bounds,
                },
                items,
                state,
                on_close: Some(&self.on_close),
                shape: Shape {
                    label: &self.label,
                    row: self.density.row(),
                    wide: false,
                    most: None,
                    roles: (Role::Menu, Role::MenuItem),
                },
            }))),
            _ => {
                let content = self.content.as_widget_mut();
                content.overlay(&mut tree.children[0], layout, renderer, viewport, moved)
            }
        }
    }
}

impl<'a, Message, Renderer> From<Menu<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    fn from(menu: Menu<'a, Message, Renderer>) -> Self {
        Self::new(menu)
    }
}
