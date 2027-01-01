//! A table that is wider than its room: its first columns stay, the others scroll to the side.

use std::rc::Rc;

use iced_core::keyboard::{self, Modifiers};
use iced_core::layout::{self, Limits, Node};
use iced_core::touch::{self, Finger};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event as Input, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme, Vector,
    Widget, mouse, overlay, renderer, text,
};

use crate::Element;
use crate::list::{Across, NOTCH};
use crate::look;
use crate::side::{Room, Side};

/// So much is left for the columns that scroll. In a narrower table fewer of them stay.
pub(super) const LEAST: f32 = 96.0;

/// The head and the rows, with the bar below them.
pub(super) struct Wide<'a, Key, Of, Message, R> {
    /// Which table it is: another one begins at its left end.
    pub who: u64,
    pub content: Element<'a, Message, R>,
    pub across: Rc<Across>,
    /// From the left edge of the table to where the content of a row begins.
    pub left: f32,
    /// The cell that has to be in sight when it is another one than before, by its row and its column.
    pub shows: Option<(Key, Of, usize)>,
    /// Somebody types in it. It comes into sight when that begins, and when there is less room.
    pub typed: bool,
    pub look: look::List,
    /// The line in the head beside the columns that stay.
    pub head: look::Head,
}

struct State<Key, Of> {
    who: u64,
    side: Side,
    followed: Option<(Key, Of)>,
    /// The room for the columns while somebody types in that cell.
    typed: Option<f32>,
    modifiers: Modifiers,
    over: bool,
    finger: Option<Finger>,
}

impl<Key, Of, Message, R> Wide<'_, Key, Of, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Of: Clone + PartialEq + 'static,
{
    fn fresh(&self) -> State<Key, Of> {
        State {
            who: self.who,
            side: Side::default(),
            followed: None,
            typed: None,
            modifiers: Modifiers::empty(),
            over: false,
            finger: None,
        }
    }

    /// How high the bar is with the room around it.
    fn bar(&self) -> f32 {
        let bar = &self.look.bar;
        if self.across.scrolls() {
            bar.left.max(0.0) + bar.width + bar.right.max(0.0)
        } else {
            0.0
        }
    }

    fn room(&self, bounds: Rectangle) -> Room {
        let (across, high) = (&self.across, self.bar());
        let notch = self.look.notch.unwrap_or(self.look.row * NOTCH as f32);
        Room {
            area: bounds,
            bar: Rectangle {
                x: bounds.x + self.left + across.edge(),
                y: bounds.y + bounds.height - high,
                width: across.page(),
                height: high,
            },
            page: across.page().into(),
            total: across.total().into(),
            down: false,
            notch: notch.into(),
        }
    }

    /// Takes over where somebody wants it. Whether that is another place than the one in sight.
    fn take(&self, state: &mut State<Key, Of>) -> bool {
        // While all has room it stays unknown to the columns where it stood before.
        if !self.across.scrolls() {
            return false;
        }
        state.side.offset = self.across.wanted().into();
        self.across.next() != self.across.now()
    }

    /// The wheel to the side and the bar.
    fn scrolled(
        &self,
        state: &mut State<Key, Of>,
        event: &Input,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let room = self.room(bounds);
        let over = room.scrolls() && cursor.is_over(room.bar);
        if over != state.over {
            state.over = over;
            shell.request_redraw();
        }
        // The cursor is where the finger is, also in a page that is scrolled itself.
        let here = |at: Point| cursor.land().position().unwrap_or(at);
        let own;
        let event = match event {
            Input::Mouse(mouse::Event::WheelScrolled { .. }) if state.modifiers.command() => {
                return false;
            }
            Input::Mouse(_) if state.finger.is_some() => return false,
            Input::Touch(touch) => {
                let (touch::Event::FingerPressed { id, .. }
                | touch::Event::FingerMoved { id, .. }
                | touch::Event::FingerLifted { id, .. }
                | touch::Event::FingerLost { id, .. }) = *touch;
                own = Input::Touch(match *touch {
                    touch::Event::FingerPressed { position, .. } if state.finger.is_none() => {
                        let position = here(position);
                        if !cursor.is_over(room.bar) {
                            return false;
                        }
                        state.finger = Some(id);
                        touch::Event::FingerPressed { id, position }
                    }
                    _ if state.finger != Some(id) => return false,
                    touch::Event::FingerMoved { position, .. } => {
                        let position = here(position);
                        touch::Event::FingerMoved { id, position }
                    }
                    other => {
                        state.finger = None;
                        other
                    }
                });
                &own
            }
            other => other,
        };
        let shift = state.modifiers.shift();
        let used = state
            .side
            .update(event, cursor, shift, &room, &self.look.bar);
        if used {
            self.across.go(state.side.offset as f32);
        }
        used
    }
}

impl<Key, Of, Message, R> Widget<Message, Theme, R> for Wide<'_, Key, Of, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Of: Clone + PartialEq + 'static,
    R: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Key, Of>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(self.fresh())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State<Key, Of>>();
        if state.who != self.who {
            *state = self.fresh();
        }
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let state = tree.state.downcast_mut::<State<Key, Of>>();
        let shows = self.shows.as_ref();
        let shows = shows.map(|(key, of, column)| ((key.clone(), of.clone()), *column));
        let typed = self.typed.then(|| self.across.page());
        let is_other = shows.as_ref().map(|(cell, _)| cell) != state.followed.as_ref();
        let is_new = is_other || typed.is_some() && typed != state.typed;
        state.typed = typed;
        if self.across.scrolls() {
            self.across.go(state.side.offset as f32);
            if let Some((_, column)) = shows.as_ref().filter(|_| is_new) {
                self.across.show(*column);
            }
            state.side.offset = self.across.wanted().into();
            let wanted = self.across.wanted();
            self.across.lay(self.across.next(), wanted);
        }
        if is_new {
            state.followed = shows.map(|(cell, _)| cell);
        }
        let size = limits.max();
        let inside = Size::new(size.width, (size.height - self.bar()).max(0.0));
        let limits = Limits::new(Size::ZERO, inside);
        let content = self.content.as_widget_mut();
        let node = content.layout(&mut tree.children[0], renderer, &limits);
        layout::Node::with_children(size, vec![node])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        if let Some(inside) = layout.children().next() {
            let content = self.content.as_widget_mut();
            content.operate(&mut tree.children[0], inside, renderer, operation);
        }
        // The next event lays it out there.
        self.take(tree.state.downcast_mut());
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Input,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State<Key, Of>>();
        if let Input::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            state.modifiers = *modifiers;
        }
        if self.scrolled(state, event, layout.bounds(), cursor, shell) {
            shell.capture_event();
        } else if let Some(inside) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                inside,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        if self.take(state) {
            shell.invalidate_layout();
            shell.request_redraw();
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
        layout
            .children()
            .next()
            .map_or_else(mouse::Interaction::default, |inside| {
                let content = self.content.as_widget();
                content.mouse_interaction(&tree.children[0], inside, cursor, viewport, renderer)
            })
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
        let Some(inside) = layout.children().next() else {
            return;
        };
        let content = self.content.as_widget();
        content.draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            inside,
            cursor,
            viewport,
        );
        let state = tree.state.downcast_ref::<State<Key, Of>>();
        let (bounds, across) = (layout.bounds(), &self.across);
        let room = self.room(bounds);
        state.side.draw(renderer, theme, &room, &self.look);
        if across.scrolls() && across.now() > 0.0 && across.stays() > 0 {
            // Something is hidden behind the columns that stay. Beside the rows the list draws it.
            let line = Rectangle {
                x: (bounds.x + self.left + across.window().0).round(),
                width: 1.0,
                height: self.head.height + self.head.line,
                ..bounds
            };
            let color = self.head.paint.style(theme, ()).line;
            renderer.with_layer(*viewport, |renderer| {
                let quad = renderer::Quad {
                    bounds: line,
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(quad, color);
            });
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let inside = layout.children().next()?;
        let content = self.content.as_widget_mut();
        content.overlay(
            &mut tree.children[0],
            inside,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Key, Of, Message, R> From<Wide<'a, Key, Of, Message, R>> for Element<'a, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Of: Clone + PartialEq + 'static,
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(wide: Wide<'a, Key, Of, Message, R>) -> Self {
        Self::new(wide)
    }
}

/// The cells of a row, of which some are moved and cut off at the columns that stay.
pub(super) struct Lane<'a, Message, R> {
    pub cells: Vec<Element<'a, Message, R>>,
    pub widths: Rc<[f32]>,
    pub gap: f32,
    pub across: Rc<Across>,
    /// What stands before the first cell, which the places of the columns count in.
    pub before: f32,
}

impl<Message, R> Lane<'_, Message, R> {
    /// Where the columns that scroll are to be seen.
    fn window(&self, bounds: Rectangle) -> Rectangle {
        self.across.window_in(bounds.x - self.before, bounds)
    }

    /// What is to be seen of a cell, if anything.
    fn seen(&self, at: usize, cell: Rectangle, bounds: Rectangle) -> Option<Rectangle> {
        if self.across.is_loose(at) {
            cell.intersection(&self.window(bounds))
        } else {
            Some(cell)
        }
    }

    /// The pointer as a cell sees it, which has none where the cell is hidden.
    fn cursor(&self, at: usize, bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Cursor {
        if self.across.is_loose(at) && !cursor.is_over(self.window(bounds)) {
            cursor.levitate()
        } else {
            cursor
        }
    }
}

impl<Message, R: iced_core::Renderer> Widget<Message, Theme, R> for Lane<'_, Message, R> {
    fn children(&self) -> Vec<Tree> {
        self.cells.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.cells);
    }

    fn size(&self) -> Size<Length> {
        // Where all has room, what stands behind them follows at once.
        let width = if self.across.scrolls() {
            Length::Fill
        } else {
            Length::Shrink
        };
        Size::new(width, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let mut size = limits.max();
        if !self.across.scrolls() {
            let gaps = self.gap * self.widths.len().saturating_sub(1) as f32;
            size.width = size.width.min(self.widths.iter().sum::<f32>() + gaps);
        }
        let mut from = 0.0;
        let cells = self.cells.iter_mut().zip(&mut tree.children);
        let nodes = cells.zip(self.widths.iter()).enumerate();
        let nodes = nodes.map(|(at, ((cell, child), width))| {
            let x = from - self.across.moved(at);
            from += width + self.gap;
            let limits = Limits::new(Size::ZERO, Size::new(*width, size.height));
            let node = cell.as_widget_mut().layout(child, renderer, &limits);
            node.move_to(Point::new(x, 0.0))
        });
        let nodes = nodes.collect();
        Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        let (across, window) = (Rc::clone(&self.across), self.window(bounds));
        let stays = across.stays();
        let cells = self.cells.iter_mut().zip(&mut tree.children);
        let mut cells = cells.zip(layout.children());
        for ((cell, child), place) in cells.by_ref().take(stays) {
            let cell = cell.as_widget_mut();
            cell.operate(child, place, renderer, operation);
        }
        across.report(window, operation, &mut |operation| {
            for ((cell, child), place) in cells.by_ref() {
                let cell = cell.as_widget_mut();
                cell.operate(child, place, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Input,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let across = Rc::clone(&self.across);
        let is_hidden = !cursor.is_over(self.window(bounds));
        let cells = self.cells.iter_mut().zip(&mut tree.children);
        for (at, ((cell, child), place)) in cells.zip(layout.children()).enumerate() {
            let cursor = if is_hidden && across.is_loose(at) {
                cursor.levitate()
            } else {
                cursor
            };
            let cell = cell.as_widget_mut();
            cell.update(
                child, event, place, cursor, renderer, clipboard, shell, viewport,
            );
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
        let cells = self.cells.iter().zip(&tree.children);
        let cells = cells.zip(layout.children()).enumerate();
        let each = cells.map(|(at, ((cell, child), place))| {
            let cursor = self.cursor(at, layout.bounds(), cursor);
            let cell = cell.as_widget();
            cell.mouse_interaction(child, place, cursor, viewport, renderer)
        });
        each.max().unwrap_or_default()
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
        let bounds = layout.bounds();
        let cells = self.cells.iter().zip(&tree.children);
        for (at, ((cell, child), place)) in cells.zip(layout.children()).enumerate() {
            let own = place.bounds();
            let cursor = self.cursor(at, bounds, cursor);
            let seen = self.seen(at, own, bounds);
            let Some(seen) = seen.and_then(|seen| seen.intersection(viewport)) else {
                continue;
            };
            let cell = cell.as_widget();
            if self.across.is_loose(at) && seen.width < own.width - 0.01 {
                renderer.with_layer(seen, |renderer| {
                    cell.draw(child, renderer, theme, style, place, cursor, &seen);
                });
            } else {
                cell.draw(child, renderer, theme, style, place, cursor, viewport);
            }
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        overlay::from_children(
            &mut self.cells,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message, R> From<Lane<'a, Message, R>> for Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    fn from(lane: Lane<'a, Message, R>) -> Self {
        Self::new(lane)
    }
}

/// The name that a table is known by.
pub(super) fn who(id: Option<&Id>, label: &str) -> u64 {
    match id {
        Some(id) => crate::focus::key(id),
        None => crate::focus::key(label),
    }
}

#[cfg(test)]
mod tests;
