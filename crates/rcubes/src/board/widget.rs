//! A board as iced sees it.

use std::collections::HashSet;
use std::hash::Hash;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::layout::{self, Limits, Node};
use iced_core::mouse::{self, Button, ScrollDelta};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Border, Clipboard, Color, Event, Font, Layout, Length, Rectangle, Shell, Size, Theme, Vector,
    Widget, renderer, text, touch, window,
};
use iced_widget::graphics::geometry;

use super::hand::Hand;
use super::paint::Brush;
use super::view::whole;
use super::{Board, Event as Sent, Part, View};
use crate::access::{self, Info, Role};
use crate::focus;
use crate::look::Focus;
use crate::text::Size as TextSize;
use crate::theme::{self, Colors};

pub(super) struct Surface<'a, K, Message, R>
where
    R: geometry::Renderer,
{
    pub own: Board<'a, K, Message, R>,
    /// The area of all items.
    pub whole: Rectangle,
}

impl<'a, K, Message, R> Surface<'a, K, Message, R>
where
    K: Clone + Eq + Hash,
    R: geometry::Renderer,
{
    pub fn new(own: Board<'a, K, Message, R>) -> Self {
        let whole = whole(&own.items, own.area);
        Self { own, whole }
    }

    fn fresh(&self) -> Hand<K> {
        let mut hand = Hand::new(&self.own.label, self.own.view);
        self.knows(&mut hand);
        hand
    }

    /// Takes over what the program says.
    fn knows(&self, hand: &mut Hand<K>) {
        hand.view = self.own.view;
        if hand.chosen.len() != self.own.chosen.len()
            || !self.own.chosen.iter().all(|key| hand.chosen.contains(key))
        {
            hand.chosen = self.own.chosen.iter().cloned().collect::<HashSet<_>>();
            // The program chose something itself, such as what the pen has drawn. The keys go there.
            let is_there = hand
                .cursor
                .as_ref()
                .is_some_and(|key| hand.chosen.contains(key));
            if !is_there && !self.own.chosen.is_empty() {
                hand.cursor = self.own.chosen.first().cloned();
            }
        }
    }

    fn takes_keys(&self) -> bool {
        self.own.on_event.is_some() && matches!(self.own.look.focus, Focus::Ring(_))
    }
}

/// Where the board is in the window, for places inside of it.
fn corner(bounds: Rectangle) -> Vector {
    Vector::new(bounds.x, bounds.y)
}

impl<K> Focusable for Hand<K> {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
        self.by_keys = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

impl<K, Message, R> Widget<Message, Theme, R> for Surface<'_, K, Message, R>
where
    K: Clone + Eq + Hash + 'static,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Hand<K>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(self.fresh())
    }

    fn diff(&self, tree: &mut Tree) {
        let hand = tree.state.downcast_mut::<Hand<K>>();
        if hand.who != self.own.label {
            *hand = self.fresh();
        }
        self.knows(hand);
        hand.focused &= self.takes_keys();
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.own.width, self.own.height)
    }

    fn layout(&mut self, _: &mut Tree, _: &R, limits: &Limits) -> Node {
        layout::atomic(limits, self.own.width, self.own.height)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &R,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        let hand = tree.state.downcast_mut::<Hand<K>>();
        if hand.holds() {
            operation.custom(None, bounds, &mut focus::Held);
        }
        let id = self.own.id.as_ref();
        if self.takes_keys() {
            crate::focus::no_text(operation, id, bounds, hand);
        }
        let plan = self.plan(hand.view, bounds.size());
        let area = Rectangle::with_size(bounds.size());
        let here = self.here(hand).filter(|_| hand.focused);
        let mut all = Info::new(Role::Grid, &self.own.label);
        all.state.disabled = self.own.on_event.is_none();
        all.state.value = Some(format!("{:.0} %", plan.zoom * 100.0));
        access::report(operation, id, bounds, &all, hand.focused && here.is_none());
        let count = self.own.items.len();
        for (number, item) in self.own.items.iter().enumerate() {
            let place = plan.place(item.place);
            // The one with the keys is told also when it is out of sight.
            if !place.intersects(&area) && here != Some(number) {
                continue;
            }
            let mut info = Info::new(Role::GridCell, item.told.as_deref().unwrap_or(&item.name));
            info.state.value = Some((self.own.words)(item.place));
            info.state.checked = Some(hand.chosen.contains(&item.key));
            info.state.position = Some(match &self.own.sheets {
                Some(sheets) => (sheets.first + number, sheets.count),
                None => (number + 1, count),
            });
            let place = place + corner(bounds);
            access::report(operation, None, place, &info, here == Some(number));
        }
        if let (Some(label), Some(map)) = (&self.own.overview, self.map(&plan)) {
            let info = Info::new(Role::Image, label);
            access::report(operation, None, map.place + corner(bounds), &info, false);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &R,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        if self.own.on_event.is_none() {
            return;
        }
        let hand = tree.state.downcast_mut::<Hand<K>>();
        let (bounds, size) = (layout.bounds(), layout.bounds().size());
        let over = cursor.position_over(bounds);
        let over = over.filter(|at| viewport.contains(*at));
        let over = over.map(|at| at - corner(bounds));
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) {
            let is_ours = over.is_some() && !shell.is_event_captured() && self.takes_keys();
            if hand.focused != is_ours || hand.by_keys {
                shell.request_redraw();
            }
            hand.focused = is_ours;
            hand.by_keys = false;
        }
        if self.own.rulers
            && let Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) = event
        {
            let there = over.filter(|_| !matches!(event, Event::Mouse(mouse::Event::CursorLeft)));
            if hand.over != there {
                hand.over = there;
                shell.request_redraw();
            }
        }
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                hand.modifiers = *modifiers;
                if hand.holds() {
                    self.drag(hand, size, shell);
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(button)) => {
                let Some(at) = over.filter(|_| !shell.is_event_captured()) else {
                    return;
                };
                if hand.holds() || hand.two.is_some() {
                    // Nothing else begins, here and below.
                    shell.capture_event();
                    return;
                }
                hand.at = at;
                match button {
                    Button::Left | Button::Middle => {
                        self.press(hand, size, (None, *button), shell);
                    }
                    Button::Right => self.other(hand, size, corner(bounds), shell),
                    _ => return,
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if hand.holds_with(None) => {
                if let Some(at) = cursor.land().position() {
                    hand.at = at - corner(bounds);
                    self.drag(hand, size, shell);
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(button)) if hand.holds_by(*button) => {
                self.let_go(hand, shell);
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let Some(at) = over.filter(|_| !shell.is_event_captured()) else {
                    return;
                };
                hand.at = at;
                let by = match *delta {
                    ScrollDelta::Lines { x, y } => (x, y),
                    ScrollDelta::Pixels { x, y } => (x / 60.0, y / 60.0),
                };
                self.wheel(hand, size, by, shell);
                shell.capture_event();
            }
            Event::Touch(touch::Event::FingerPressed { id, position }) => {
                let Some(at) = over.filter(|_| !shell.is_event_captured()) else {
                    return;
                };
                if !hand.holds_with(None) {
                    hand.at = at;
                    self.touches(hand, size, (*id, *position), shell);
                }
                shell.capture_event();
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) => {
                if self.finger(hand, size, (*id, *position), shell) {
                    shell.capture_event();
                }
            }
            Event::Touch(touch::Event::FingerLifted { id, .. }) => {
                if self.lifted(hand, size, (*id, false), shell) {
                    shell.capture_event();
                }
            }
            Event::Touch(touch::Event::FingerLost { id, .. }) => {
                self.lifted(hand, size, (*id, true), shell);
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                if shell.is_event_captured() {
                    return;
                }
                if hand.holds() {
                    if *key == Key::Named(Named::Escape) {
                        self.cancel(hand, size, shell);
                        shell.capture_event();
                    }
                    return;
                }
                let at = (size, corner(bounds));
                if hand.focused && self.key(hand, (key, *modifiers), at, shell) {
                    hand.by_keys = true;
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::Unfocused) => self.cancel(hand, size, shell),
            Event::Window(window::Event::RedrawRequested(_)) => {
                self.answers(hand, size, shell);
                self.goes_on(hand, size, shell);
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &R,
    ) -> mouse::Interaction {
        let hand = tree.state.downcast_ref::<Hand<K>>();
        let bounds = layout.bounds();
        self.looks(hand, bounds.size(), cursor.position_in(bounds))
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let hand = tree.state.downcast_ref::<Hand<K>>();
        let bounds = layout.bounds();
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };
        let plan = self.plan(hand.view, bounds.size());
        let look = &self.own.look;
        let usual = || TextSize::Body.of(renderer.default_size());
        let brush = Brush {
            theme,
            plan: &plan,
            style: look.paint.style(theme, ()),
            font: look.font.unwrap_or_else(|| renderer.default_font()),
            size: look.text.unwrap_or_else(usual).0,
            corner: corner(bounds),
        };
        renderer.with_layer(clip, |renderer| {
            self.grid(&brush, renderer);
            if let Some(under) = &self.own.under {
                under(renderer, bounds, &plan);
            }
            self.own(Part::Ground, &brush, renderer);
        });
        self.items(hand, &brush, clip, renderer);
        renderer.with_layer(clip, |renderer| {
            self.own(Part::Over, &brush, renderer);
        });
        renderer.with_layer(clip, |renderer| self.front(hand, &brush, renderer));
        if hand.drag.is_some() {
            renderer.with_layer(clip, |renderer| self.sketched(hand, &brush, renderer));
        }
        if self.own.rulers {
            renderer.with_layer(clip, |renderer| self.rulers(hand, &brush, renderer));
        }
        if let Some(map) = self.map_seen(hand, &plan) {
            renderer.with_layer(clip, |renderer| {
                self.overview(&map, hand, &brush, renderer);
            });
        }
        if let Focus::Ring(ring) = look.focus
            && hand.focused
            && hand.by_keys
        {
            let usual = || Colors::of(theme).get(theme::Role::Text).into();
            let quad = renderer::Quad {
                bounds: bounds.expand(ring.gap + ring.width),
                border: Border {
                    color: ring.color.map_or_else(usual, |color| color(theme)),
                    width: ring.width,
                    radius: ring.radius.into(),
                },
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, Color::TRANSPARENT);
        }
    }
}

impl<K, Message, R> Surface<'_, K, Message, R>
where
    K: Clone + Eq + Hash + 'static,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    /// Says once what came of a view that was only a wish.
    fn answers(&self, hand: &mut Hand<K>, size: Size, shell: &mut Shell<'_, Message>) {
        let asked = (hand.view, size);
        if let Some(sheets) = &self.own.sheets {
            if hand.knew && !sheets.knows {
                // Another document that looks the same.
                hand.answered = None;
            }
            hand.knew = sheets.knows;
        }
        if size.width < 1.0 || size.height < 1.0 || hand.answered == Some(asked) {
            return;
        }
        if let Some(sheets) = &self.own.sheets {
            // A wish stays one, so it goes along with the size.
            if !matches!(hand.view, View::At { .. }) {
                shell.publish((sheets.came)(self.plan(hand.view, size).zoom));
            } else if let Some((_, before)) = hand.answered.filter(|(_, before)| *before != size) {
                shell.publish((sheets.resized)(self.plan(hand.view, before).top()));
            }
            hand.answered = Some(asked);
            return;
        }
        let has_grown = hand.answered.is_some_and(|(_, before)| before != size);
        let wish = match (hand.view, hand.fits) {
            (wish @ (View::Fit(_) | View::Top { .. }), _) => Some(wish),
            (view, Some((wish, came))) if has_grown && view == came => Some(wish),
            _ => None,
        };
        let view = self.plan(wish.unwrap_or(hand.view), size).view();
        if let Some(wish) = wish {
            hand.fits = Some((wish, view));
        }
        hand.answered = Some((view, size));
        if view != hand.view {
            hand.view = view;
            self.tell(Sent::View(view), shell);
        }
    }
}
