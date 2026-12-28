//! An open menu with its submenus, above everything else.

mod draw;

use std::time::Duration;

use iced_core::text::{self, LineHeight};
use iced_core::time::Instant;
use iced_core::widget::Operation;
use iced_core::{
    Clipboard, Event, Font, Layout, Overlay, Pixels, Point, Rectangle, Shell, Size, Theme, layout,
    mouse, renderer, touch, window,
};

use super::item::Does;
use super::keys::{Step, next, step};
use super::place::{self, Side, beside};
use super::state::{State, rows};
use super::{Item, is_press, paint};
use crate::access::{self, Info, Role};
use crate::theme::space;

/// So long the pointer rests on an entry before its submenu opens, or the open one closes. One
/// that only passes over an entry on its way into the submenu changes nothing.
const REST: Duration = Duration::from_millis(250);

const MIN_WIDTH: f32 = 160.0;
/// Round the rows.
const PADDING: f32 = space::TINY;
/// Left and right of the words of a row.
const ROW_PADDING: f32 = space::SMALL;
/// Between the words and the keys.
const KEYS_GAP: f32 = space::LARGE;
const LINE: f32 = 9.0;
/// Opens a submenu. A sign of the text, because the icons have no arrow of this kind.
const ARROW: &str = "\u{203a}";

/// How a menu looks and what it says that it is.
#[derive(Debug, Clone)]
pub(super) struct Shape<'b> {
    pub label: &'b str,
    /// The height of an entry.
    pub row: f32,
    /// At least as wide as its control.
    pub wide: bool,
    /// Room for this many entries, before it scrolls.
    pub most: Option<f32>,
    pub roles: (Role, Role),
}

pub(super) struct Open<'b, Message> {
    /// Where it stands, in the window.
    pub face: Rectangle,
    pub items: &'b [Item<Message>],
    pub state: &'b mut State,
    pub on_close: Option<&'b Message>,
    pub shape: Shape<'b>,
}

/// The room that marks and icons take, so that all words begin at one edge.
fn lead<M>(items: &[Item<M>], size: Pixels) -> f32 {
    let signs = items.iter().map(|item| match item {
        Item::Entry(entry) => u8::from(entry.checked.is_some()) + u8::from(entry.icon.is_some()),
        _ => 0,
    });
    f32::from(signs.max().unwrap_or(0)) * (size.0 + space::SMALL)
}

/// The part of a menu in which its rows show.
fn inner(menu: Rectangle) -> Rectangle {
    menu.shrink(PADDING)
}

impl<Message: Clone> Open<'_, Message> {
    fn rows(&self, at: usize) -> &[Item<Message>] {
        rows(self.items, &self.state.levels, at).unwrap_or(&[])
    }

    fn height(&self, item: &Item<Message>) -> f32 {
        let words = LineHeight::default().to_absolute(self.state.size).0;
        match item {
            Item::Line => LINE,
            _ => self.shape.row.max(words.ceil()),
        }
    }

    /// Where a row begins, from the first one.
    fn top(&self, at: usize, row: usize) -> f32 {
        let above = self.rows(at).iter().take(row);
        above.map(|item| self.height(item)).sum()
    }

    /// The place of a row in the window, also when it is scrolled out of sight.
    fn place(&self, at: usize, menu: Rectangle, row: usize) -> Rectangle {
        let inner = inner(menu);
        let y = inner.y + self.top(at, row) - self.state.levels[at].offset;
        let height = self.rows(at).get(row).map_or(0.0, |item| self.height(item));
        Rectangle::new(Point::new(inner.x, y), Size::new(inner.width, height))
    }

    fn farthest(&self, at: usize, menu: Rectangle) -> f32 {
        (self.top(at, usize::MAX) - inner(menu).height).max(0.0)
    }

    /// The entry under a point that can be used, and its level. The menu on top counts.
    fn under(&self, layout: Layout<'_>, point: Point) -> Option<(usize, Option<usize>)> {
        let menus: Vec<_> = layout.children().map(|menu| menu.bounds()).collect();
        let at = menus.iter().rposition(|menu| menu.contains(point))?;
        let inside = inner(menus[at]).contains(point);
        let hit = |row: &usize| {
            let place = self.place(at, menus[at], *row);
            (place.y..place.y + place.height).contains(&point.y)
        };
        let items = self.rows(at);
        let row = (0..items.len()).filter(|_| inside).find(hit);
        Some((at, row.filter(|row| items[*row].entry().is_some())))
    }

    /// Scrolls until the row of the cursor is in sight.
    fn reveal(&mut self, at: usize, menu: Rectangle) {
        let Some(row) = self.state.levels[at].cursor else {
            return;
        };
        let room = inner(menu).height;
        let top = self.top(at, row);
        let bottom = self.top(at, row + 1);
        // The first entry also shows the heading above it.
        let first = next(self.rows(at), None, false) == Some(row);
        let top = if first { 0.0 } else { top };
        let farthest = self.farthest(at, menu);
        let offset = &mut self.state.levels[at].offset;
        *offset = offset.max(bottom - room).min(top).clamp(0.0, farthest);
    }

    fn close(&mut self, shell: &mut Shell<'_, Message>) {
        self.state.close();
        if let Some(message) = self.on_close {
            shell.publish(message.clone());
        }
        changed(shell);
    }

    /// An entry was chosen.
    fn run(&mut self, at: usize, row: usize, shell: &mut Shell<'_, Message>) {
        let Some(entry) = self.rows(at).get(row).and_then(Item::entry) else {
            return;
        };
        match &entry.does {
            Does::Nothing => {}
            Does::Open(_) => {
                self.open(at, row);
                changed(shell);
            }
            Does::Send(message) => {
                // The value that is chosen already stays, and nobody hears of it.
                let same = self.shape.roles.0 == Role::List && entry.checked == Some(true);
                let message = message.clone();
                self.close(shell);
                if !same {
                    shell.publish(message);
                }
            }
        }
    }

    /// Opens the submenu of an entry that has one and is not open yet.
    fn open(&mut self, at: usize, row: usize) {
        let levels = &self.state.levels;
        let entry = rows(self.items, levels, at).and_then(|items| items.get(row)?.entry());
        if let Some(items) = entry.and_then(super::Entry::opens)
            && levels[at].open != Some(row)
        {
            self.state.enter(at, row, items);
        }
    }

    fn key(&mut self, step: Step, layout: Layout<'_>, shell: &mut Shell<'_, Message>) {
        let at = self.state.levels.len() - 1;
        self.state.rest = None;
        self.state.pointer = false;
        match step {
            Step::Stay(row) => {
                self.state.levels[at].cursor = row;
                self.reveal(at, layout.child(at).bounds());
            }
            Step::Run(row) => self.run(at, row, shell),
            Step::Back if at > 0 => {
                self.state.leave(at - 1);
                changed(shell);
            }
            Step::Back => {}
            Step::Close => self.close(shell),
        }
        shell.request_redraw();
    }

    /// The pointer moved, or the rows below it did.
    fn hover(&mut self, over: (usize, Option<usize>), shell: &mut Shell<'_, Message>) {
        let (at, row) = over;
        let levels = &mut self.state.levels;
        let mut moved = !std::mem::replace(&mut self.state.pointer, true);
        for (level, state) in levels.iter_mut().enumerate() {
            let lit = match level.cmp(&at) {
                std::cmp::Ordering::Less => state.open,
                std::cmp::Ordering::Equal => row.or(state.open),
                std::cmp::Ordering::Greater => None,
            };
            moved |= std::mem::replace(&mut state.cursor, lit) != lit;
        }
        let open = levels[at].open;
        let waits = row.filter(|row| {
            let opens = |entry: &super::Entry<Message>| entry.opens().is_some();
            let entry = self.rows(at)[*row].entry();
            Some(*row) != open && (open.is_some() || entry.is_some_and(opens))
        });
        let rest = self.state.rest.map(|(at, row, _)| (at, row));
        if rest != waits.map(|row| (at, row)) {
            self.state.rest = waits.map(|row| (at, row, None));
            moved |= waits.is_some();
        }
        if moved {
            shell.request_redraw();
        }
    }

    /// Looks with every frame how long the pointer has rested.
    fn look(&mut self, now: Instant, shell: &mut Shell<'_, Message>) {
        let Some((at, row, since)) = self.state.rest else {
            return;
        };
        let since = since.unwrap_or(now);
        self.state.rest = Some((at, row, Some(since)));
        if now < since + REST {
            shell.request_redraw_at(since + REST);
            return;
        }
        self.state.leave(at);
        self.open(at, row);
        // This frame is drawn anew, so there is no need for another one.
        shell.invalidate_layout();
    }
}

fn changed<Message>(shell: &mut Shell<'_, Message>) {
    shell.invalidate_layout();
    shell.request_redraw();
}

impl<Message, Renderer> Overlay<Message, Theme, Renderer> for Open<'_, Message>
where
    Message: Clone,
    Renderer: text::Renderer<Font = Font>,
{
    fn layout(&mut self, renderer: &Renderer, window: Size) -> layout::Node {
        let (size, font) = (renderer.default_size(), renderer.default_font());
        if self.state.size != size {
            self.state.size = size;
            for level in &mut self.state.levels {
                level.widths.clear();
            }
        }
        let mut menus: Vec<Rectangle> = Vec::new();
        for at in 0..self.state.levels.len() {
            let items = rows(self.items, &self.state.levels, at).unwrap_or(&[]);
            if self.state.levels[at].widths.len() != items.len() {
                let widths = items.iter().map(|item| match item {
                    Item::Entry(entry) => {
                        let keys = if entry.opens().is_some() {
                            ARROW
                        } else {
                            &entry.shortcut
                        };
                        let width = |words| paint::width::<Renderer>(words, size, font);
                        (width(&entry.label.text), width(keys))
                    }
                    Item::Heading(words) => (paint::width::<Renderer>(words, size, font), 0.0),
                    Item::Line => (0.0, 0.0),
                });
                self.state.levels[at].widths = widths.collect();
            }
            let columns = self.columns(at);
            let least = if self.shape.wide {
                self.face.width
            } else {
                0.0
            };
            let rows = self.top(at, usize::MAX);
            let most = self.shape.most.map_or(f32::INFINITY, |most| {
                most * self.height(&Item::Heading(String::new()))
            });
            let size = Size::new(
                columns.width().max(MIN_WIDTH).max(least),
                rows.min(most) + 2.0 * PADDING,
            );
            let menu = match at.checked_sub(1) {
                None => place::at(self.face, size, window, Side::Below, false),
                Some(before) => {
                    let menu = menus[before];
                    let entry = self.state.levels[before].open.unwrap_or(0);
                    let entry = self.place(before, menu, entry);
                    // Scrolled out of sight it counts as at the edge of its menu.
                    let last = (menu.y + menu.height - entry.height).max(menu.y);
                    let corner = Point::new(menu.x, entry.y.clamp(menu.y, last));
                    let face = Rectangle::new(corner, Size::new(menu.width, entry.height));
                    beside(face, size, window, PADDING)
                }
            };
            if std::mem::take(&mut self.state.levels[at].fresh) {
                self.reveal(at, menu);
            }
            let farthest = self.farthest(at, menu);
            let offset = &mut self.state.levels[at].offset;
            *offset = offset.min(farthest);
            menus.push(menu);
        }
        let node = |menu: Rectangle| layout::Node::new(menu.size()).move_to(menu.position());
        layout::Node::with_children(window, menus.into_iter().map(node).collect())
    }

    fn operate(&mut self, layout: Layout<'_>, _: &Renderer, operation: &mut dyn Operation) {
        let last = self.state.levels.len() - 1;
        for (at, menu) in layout.children().enumerate() {
            let menu = menu.bounds();
            let info = Info {
                role: self.shape.roles.0,
                label: self.shape.label.to_owned(),
                description: None,
                state: access::State::default(),
            };
            access::report(operation, None, menu, &info, false);
            let level = &self.state.levels[at];
            for (row, item) in self.rows(at).iter().enumerate() {
                let place = self.place(at, menu, row);
                let words = match item {
                    Item::Entry(entry) => {
                        let shortcut = &entry.shortcut;
                        let info = Info {
                            role: self.shape.roles.1,
                            label: entry.label.text.clone(),
                            description: (!shortcut.is_empty()).then(|| shortcut.clone()),
                            state: access::State {
                                checked: entry.checked,
                                expanded: entry.opens().map(|_| level.open == Some(row)),
                                disabled: !entry.is_enabled(),
                                ..access::State::default()
                            },
                        };
                        let here = at == last && level.cursor == Some(row);
                        access::report(operation, None, place, &info, here);
                        &entry.label.text
                    }
                    Item::Heading(words) => words,
                    Item::Line => continue,
                };
                if let Some(seen) = place.intersection(&inner(menu)) {
                    operation.text(None, seen, words);
                }
            }
        }
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let last = self.state.levels.len() - 1;
        let level = &self.state.levels[last];
        if let Some(step) = step(self.rows(last), level.cursor, event) {
            self.key(step, layout, shell);
            shell.capture_event();
            return;
        }
        let under = |at| self.under(layout, at);
        if is_press(event) {
            match cursor.position().and_then(under) {
                Some((level, row)) => self.state.pressed = row.map(|row| (level, row)),
                None => {
                    self.close(shell);
                    let right = mouse::Event::ButtonPressed(mouse::Button::Right);
                    if *event == Event::Mouse(right) {
                        // It goes on to what lies below, which may open its own menu there.
                        return;
                    }
                }
            }
            shell.capture_event();
            return;
        }
        match event {
            Event::Window(window::Event::RedrawRequested(now)) => self.look(*now, shell),
            Event::Mouse(mouse::Event::ButtonReleased(_))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                let over = cursor.position().and_then(under);
                if let Some((level, row)) = self.state.pressed.take()
                    && over == Some((level, Some(row)))
                {
                    self.state.pointer = true;
                    self.run(level, row, shell);
                    shell.capture_event();
                }
            }
            Event::Touch(touch::Event::FingerLost { .. }) => self.state.pressed = None,
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(over) = cursor.position().and_then(under) {
                    self.hover(over, shell);
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                if let Some((level, _)) = cursor.position().and_then(under) {
                    let by = match delta {
                        mouse::ScrollDelta::Lines { y, .. } => y * 2.0 * self.shape.row,
                        mouse::ScrollDelta::Pixels { y, .. } => *y,
                    };
                    let farthest = self.farthest(level, layout.child(level).bounds());
                    let offset = &mut self.state.levels[level].offset;
                    let to = (*offset - by).clamp(0.0, farthest);
                    if (std::mem::replace(offset, to) - to).abs() > f32::EPSILON {
                        // What the button went down on is somewhere else now.
                        self.state.pressed = None;
                        let at = cursor.position().and_then(|at| self.under(layout, at));
                        if let Some(over) = at {
                            self.hover(over, shell);
                        }
                        changed(shell);
                    }
                }
                shell.capture_event();
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
    ) -> mouse::Interaction {
        if !self.state.open {
            return mouse::Interaction::None;
        }
        match cursor.position().and_then(|at| self.under(layout, at)) {
            Some((_, Some(_))) => mouse::Interaction::Pointer,
            // Also beside it, so that nothing below reacts to the pointer.
            _ => mouse::Interaction::Idle,
        }
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
    ) {
        for (at, menu) in layout.children().enumerate() {
            // Each in a layer of its own, because texts lie above all areas of one.
            renderer.with_layer(layout.bounds(), |renderer| {
                self.draw_level(renderer, theme, at, menu.bounds());
            });
        }
    }
}
