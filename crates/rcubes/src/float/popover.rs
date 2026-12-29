//! Any content that opens at a control.

use std::cell::RefCell;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::widget::{Operation, Tree};
use iced_core::{
    Clipboard, Event, Layout, Overlay, Rectangle, Shell, Size, Theme, Vector, Widget, layout,
    mouse, overlay, renderer,
};
use iced_widget::Container;

use super::place::{self, Side, room};
use super::{is_press, paint};
use crate::Element;
use crate::focus::{self, Area, Wants};
use crate::look;
use crate::theme::{Colors, Role};

/// Opens any content at a control, above everything else. It is an [`Area`]: the focus goes
/// inside, stays there, and comes back to the control afterwards. Escape and a click beside it
/// send `on_close`, and that click does nothing else.
///
/// The program keeps whether it is open. Content that can be higher than the window goes into a
/// `scrollable`.
pub struct Popover<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    panel: Option<Element<'a, Message, Renderer>>,
    label: String,
    on_close: Message,
    look: look::Popover,
}

impl<'a, Message, Renderer> Popover<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    /// `content` is the control, `panel` what is open there now. The label names the panel for
    /// whoever cannot see it.
    pub fn new(
        content: impl Into<Element<'a, Message, Renderer>>,
        label: impl Into<String>,
        panel: Option<Element<'a, Message, Renderer>>,
        on_close: Message,
    ) -> Self {
        Self {
            content: content.into(),
            panel,
            label: label.into(),
            on_close,
            look: look::Popover::default(),
        }
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Popover) -> Self {
        self.look = look;
        self
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Popover<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    pass_on!(size, layout, operate, update, mouse_interaction, draw);

    fn children(&self) -> Vec<Tree> {
        let parts = std::iter::once(&self.content).chain(&self.panel);
        parts.map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let parts: Vec<_> = std::iter::once(&self.content).chain(&self.panel).collect();
        tree.diff_children(&parts);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let [content, rest @ ..] = &mut tree.children[..] else {
            return None;
        };
        if let (Some(panel), [tree]) = (&mut self.panel, rest) {
            return Some(overlay::Element::new(Box::new(Panel {
                inside: RefCell::new(Inside { panel, tree }),
                face: layout.bounds() + moved,
                on_close: &self.on_close,
                look: &self.look,
            })));
        }
        let widget = self.content.as_widget_mut();
        widget.overlay(content, layout, renderer, viewport, moved)
    }
}

struct Inside<'a, 'b, Message, Renderer> {
    panel: &'b mut Element<'a, Message, Renderer>,
    tree: &'b mut Tree,
}

impl<Message, Renderer: iced_core::Renderer> Inside<'_, '_, Message, Renderer> {
    /// What the content has opened itself, such as a list or a tooltip.
    fn above<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &Renderer,
    ) -> Option<overlay::Nested<'c, Message, Theme, Renderer>> {
        let panel = self.panel.as_widget_mut();
        let bounds = layout.bounds();
        let above = panel.overlay(self.tree, layout, renderer, &bounds, Vector::ZERO)?;
        Some(overlay::Nested::new(above))
    }
}

/// The open panel. It is as large as the window, with the panel as the first part of its layout.
///
/// What the content opens is the second part and stays in here. iced asks only the topmost overlay
/// where the pointer is, and a tooltip says nowhere: then what lies below the panel had the pointer.
struct Panel<'a, 'b, Message, Renderer> {
    /// iced draws an overlay without lending it for a change, but asks that of what it opened.
    inside: RefCell<Inside<'a, 'b, Message, Renderer>>,
    face: Rectangle,
    on_close: &'b Message,
    look: &'b look::Popover,
}

fn parts(layout: Layout<'_>) -> (Layout<'_>, Option<Layout<'_>>) {
    (layout.child(0), layout.children().nth(1))
}

impl<Message, Renderer> Overlay<Message, Theme, Renderer> for Panel<'_, '_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    fn layout(&mut self, renderer: &Renderer, window: Size) -> layout::Node {
        let inside = self.inside.get_mut();
        let mut lay_out = |most| {
            let limits = layout::Limits::new(Size::ZERO, most);
            let panel = inside.panel.as_widget_mut();
            panel.layout(inside.tree, renderer, &limits)
        };
        let node = lay_out(room(window));
        let side = if self.look.above {
            Side::Above
        } else {
            Side::Below
        };
        let (side, centred) = ((side, self.look.gap), self.look.centred);
        let place = place::at(self.face, node.size(), window, side, centred);
        let node = if node.size().height > place.height {
            lay_out(place.size())
        } else {
            node
        };
        let node = node.move_to(place.position());
        let above = inside.above(Layout::new(&node), renderer);
        let above = above.map(|mut above| above.layout(renderer, window));
        layout::Node::with_children(window, std::iter::once(node).chain(above).collect())
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let (panel, above) = parts(layout);
        let inside = self.inside.get_mut();
        let widget = inside.panel.as_widget_mut();
        widget.operate(inside.tree, panel, renderer, operation);
        if let (Some(mut opened), Some(above)) = (inside.above(panel, renderer), above) {
            opened.operate(above, renderer, operation);
        }
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        mut cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let (panel, above) = parts(layout);
        let bounds = panel.bounds();
        let inside = self.inside.get_mut();
        if let (Some(mut opened), Some(above)) = (inside.above(panel, renderer), above) {
            opened.update(event, above, cursor, renderer, clipboard, shell);
            if shell.is_event_captured() {
                return;
            }
            if opened.mouse_interaction(above, cursor, renderer) != mouse::Interaction::None {
                cursor = mouse::Cursor::Unavailable;
            }
        }
        let escape = match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                repeat,
                ..
            }) => Some(*repeat),
            _ => None,
        };
        let alt = focus::pressed(event).is_some_and(|letter| letter.alt);
        let wants = if escape.is_some() || alt {
            Wants::of(inside.panel, inside.tree, panel, renderer)
        } else {
            Wants::default()
        };
        let escape = escape.filter(|_| !wants.escape);
        if escape == Some(true) {
            // Still held from before, when it ended something in here.
            shell.capture_event();
            return;
        }
        let press = is_press(event);
        // Below something that the content opened the pointer is unknown, which is not beside.
        let beside = cursor.position().is_some_and(|at| !bounds.contains(at));
        if escape.is_some() || press && beside {
            shell.publish(self.on_close.clone());
            shell.capture_event();
            return;
        }
        if alt && !wants.keys {
            // The window leads there, before a field takes it for text.
            return;
        }
        inside.panel.as_widget_mut().update(
            inside.tree,
            event,
            panel,
            cursor,
            renderer,
            clipboard,
            shell,
            &bounds,
        );
        let wheel = matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. }));
        if press || wheel {
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let (panel, above) = parts(layout);
        let mut inside = self.inside.borrow_mut();
        if let (Some(mut opened), Some(above)) = (inside.above(panel, renderer), above) {
            let over = opened.mouse_interaction(above, cursor, renderer);
            if over != mouse::Interaction::None {
                return over;
            }
        }
        let bounds = panel.bounds();
        let widget = inside.panel.as_widget();
        // Also beside it, so that nothing below reacts to the pointer.
        widget
            .mouse_interaction(inside.tree, panel, cursor, &bounds, renderer)
            .max(mouse::Interaction::Idle)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let (panel, above) = parts(layout);
        let bounds = panel.bounds();
        let card = self.look.paint.style(theme, ());
        let usual = || Colors::of(theme).get(Role::Text).into();
        let style = renderer::Style {
            text_color: card.text_color.unwrap_or_else(usual),
        };
        let mut inside = self.inside.borrow_mut();
        let covered = match (inside.above(panel, renderer), above) {
            (Some(mut opened), Some(above)) => {
                opened.mouse_interaction(above, cursor, renderer) != mouse::Interaction::None
            }
            _ => false,
        };
        let below = if covered {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        paint::card(renderer, bounds, &card);
        renderer.with_layer(bounds, |renderer| {
            let widget = inside.panel.as_widget();
            widget.draw(inside.tree, renderer, theme, &style, panel, below, &bounds);
        });
        if let (Some(mut opened), Some(above)) = (inside.above(panel, renderer), above) {
            renderer.with_layer(layout.bounds(), |renderer| {
                opened.draw(renderer, theme, &style, above, cursor);
            });
        }
    }
}

impl<'a, Message, Renderer> From<Popover<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(mut popover: Popover<'a, Message, Renderer>) -> Self {
        let label = std::mem::take(&mut popover.label);
        let padding = popover.look.padding;
        popover.panel = popover.panel.map(|panel| {
            let inside = Container::new(panel).padding(padding);
            Area::new(inside, label).into()
        });
        Self::new(popover)
    }
}
