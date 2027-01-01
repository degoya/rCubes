//! A timeline as iced sees it.

use std::cell::Cell;
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::layout::{self, Limits, Node};
use iced_core::mouse::{self, Button, ScrollDelta};
use iced_core::theme::Palette;
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Border, Clipboard, Color, Event, Font, Layout, Length, Rectangle, Shell, Size, Theme, Vector,
    Widget, renderer, text, touch, window,
};
use iced_widget::canvas::{Cache, Frame};
use iced_widget::graphics::geometry;

use super::hand::Hand;
use super::keys::At;
use super::paint::{Brush, Layer, fonts};
use super::ruler::{Mark, marks};
use super::{Plan, Timeline};
use crate::access::{self, Info, Role};
use crate::focus;
use crate::look::{Focus, TimelineStyle};
use crate::theme::{Colors, Role as Tone};

/// What a painted layer depends on, beside its size.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Seen {
    /// Everything that is no colour and no place.
    stamp: u64,
    view: [f64; 3],
    style: TimelineStyle,
    /// For what the program paints itself.
    palette: Palette,
    font: Font,
}

/// A painted layer that stays until something in it changes.
pub(super) struct Kept<R: geometry::Renderer> {
    cache: Cache<R>,
    seen: Cell<Option<Seen>>,
}

impl<R: geometry::Renderer> Default for Kept<R> {
    fn default() -> Self {
        Self {
            cache: Cache::new(),
            seen: Cell::new(None),
        }
    }
}

pub(super) struct Board<'a, T, B, Message, R: geometry::Renderer> {
    pub own: Timeline<'a, T, B, Message, R>,
    /// Stand for all that is seen of the tracks and of the blocks.
    tracks: u64,
    blocks: u64,
}

fn stamp(write: impl FnOnce(&mut DefaultHasher)) -> u64 {
    let mut hasher = DefaultHasher::new();
    write(&mut hasher);
    hasher.finish()
}

fn hue(color: Option<Color>) -> Option<[u32; 4]> {
    color.map(|color| [color.r, color.g, color.b, color.a].map(f32::to_bits))
}

impl<'a, T, B, Message, R> Board<'a, T, B, Message, R>
where
    T: Clone + Eq + Hash + 'static,
    B: Clone + Eq + Hash + 'static,
    R: geometry::Renderer + 'static,
{
    pub fn new(own: Timeline<'a, T, B, Message, R>) -> Self {
        let tracks = stamp(|hasher| {
            for track in &own.tracks {
                (&track.key, &track.name, track.icon, hue(track.color)).hash(hasher);
                (track.share.to_bits(), &track.of, &track.switches).hash(hasher);
                (track.chosen, track.quiet).hash(hasher);
            }
        });
        let blocks = stamp(|hasher| {
            for block in &own.blocks {
                (&block.key, &block.track, &block.name).hash(hasher);
                (block.from.to_bits(), block.to.to_bits()).hash(hasher);
                (hue(block.color), block.tied, block.pictured).hash(hasher);
            }
        });
        Self {
            own,
            tracks,
            blocks,
        }
    }

    fn fresh(&self) -> Hand<T, B, R> {
        let mut hand = Hand::new(&self.own.label, self.own.view);
        self.knows(&mut hand);
        hand
    }

    /// Takes over what the program says.
    fn knows(&self, hand: &mut Hand<T, B, R>) {
        hand.view = self.own.view;
        hand.now = self.own.now;
        if hand.chosen.len() != self.own.chosen.len()
            || !self.own.chosen.iter().all(|key| hand.chosen.contains(key))
        {
            hand.chosen = self.own.chosen.iter().cloned().collect::<HashSet<_>>();
        }
    }

    fn takes_keys(&self) -> bool {
        self.own.on_event.is_some() && matches!(self.own.look.focus, Focus::Ring(_))
    }

    fn marks(&self, plan: &Plan) -> Vec<Mark> {
        let view = plan.view;
        let steps = plan.steps(&self.own.steps, self.own.axis.step);
        marks((view.from, view.from + view.span), steps, &*self.own.names)
    }

    fn seen(&self, layer: Layer, hand: &Hand<T, B, R>, brush: &Brush<'_>, marks: &[Mark]) -> Seen {
        let painted = self.own.paint.as_ref().map(|(stamp, _)| *stamp);
        let stamp = stamp(|hasher| {
            self.tracks.hash(hasher);
            match layer {
                Layer::Rows | Layer::Heads => {}
                Layer::Ground => (painted, self.own.end.map(f64::to_bits)).hash(hasher),
                Layer::Blocks | Layer::Labels => {
                    (painted, self.blocks, hand.tried).hash(hasher);
                    // In any order.
                    let chosen = hand.chosen.iter().map(focus::key);
                    chosen.fold(0, |all: u64, one| all ^ one).hash(hasher);
                }
                Layer::Marks => {
                    for mark in marks {
                        (mark.at.to_bits(), &mark.name).hash(hasher);
                    }
                    self.own.corner.hash(hasher);
                    let foot = self.own.foot.as_ref();
                    foot.map(|foot| (foot.icon, &foot.name)).hash(hasher);
                    hand.holds().hash(hasher);
                }
            }
        });
        let view = brush.plan.view;
        Seen {
            stamp,
            view: [view.from, view.span, view.top.into()],
            style: brush.style,
            palette: brush.theme.palette(),
            font: brush.fonts[0],
        }
    }
}

/// Where the timeline is in the window, for places inside of it.
fn corner(bounds: Rectangle) -> Vector {
    Vector::new(bounds.x, bounds.y)
}

impl<T, B, R: geometry::Renderer> Focusable for Hand<T, B, R> {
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

impl<T, B, Message, R> Widget<Message, Theme, R> for Board<'_, T, B, Message, R>
where
    T: Clone + Eq + Hash + 'static,
    B: Clone + Eq + Hash + 'static,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Hand<T, B, R>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(self.fresh())
    }

    fn diff(&self, tree: &mut Tree) {
        let hand = tree.state.downcast_mut::<Hand<T, B, R>>();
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
        let hand = tree.state.downcast_mut::<Hand<T, B, R>>();
        if hand.holds() {
            operation.custom(None, bounds, &mut focus::Held);
        }
        let takes_keys = self.takes_keys();
        if takes_keys {
            crate::focus::no_text(operation, self.own.id.as_ref(), bounds, hand);
        }
        let mut all = Info::new(Role::Grid, &self.own.label);
        all.state.disabled = self.own.on_event.is_none();
        let here = self.here(hand).filter(|_| hand.focused);
        let id = self.own.id.as_ref();
        access::report(operation, id, bounds, &all, hand.focused && here.is_none());
        let plan = self.plan(hand.view, bounds.size());
        let is_here = |at: &At<T, B>| here.as_ref() == Some(at);
        let mut report = |place: Rectangle, info: &Info, focused: bool| {
            access::report(operation, None, place + corner(bounds), info, focused);
        };
        if let Some((_, name)) = &self.own.corner
            && let Some(place) = self.place_of(&plan, &At::Corner)
        {
            report(place, &Info::new(Role::Button, name), is_here(&At::Corner));
        }
        if let (Some(now), Some(place)) = (hand.now, self.place_of(&plan, &At::Now)) {
            let words = (self.own.words)(now, now);
            let mut info = Info::new(Role::Slider, &self.own.label);
            info.state.value = Some(words);
            report(place, &info, is_here(&At::Now));
        }
        let field = plan.field();
        for (row, track) in self.own.tracks.iter().enumerate() {
            let at = At::Head(track.key.clone());
            let Some(place) = self.place_of(&plan, &at) else {
                continue;
            };
            let is_seen = place.y < field.y + field.height && place.y + place.height > field.y;
            if !is_seen {
                continue;
            }
            let mut info = Info::new(Role::Row, &track.name);
            info.state.checked = Some(track.chosen);
            info.state.position = Some((row + 1, self.own.tracks.len()));
            let free = At::Free(track.key.clone());
            report(place, &info, is_here(&at) || is_here(&free));
            for (which, switch) in track.switches.iter().enumerate() {
                let at = At::Switch(track.key.clone(), which);
                if let Some(place) = self.place_of(&plan, &at) {
                    let mut info = Info::new(Role::Switch, &switch.name);
                    info.description = Some(track.name.clone());
                    info.state.checked = Some(switch.on);
                    report(place, &info, is_here(&at));
                }
            }
            let all = self.in_row(row);
            for (number, block) in all.iter().enumerate() {
                let block = &self.own.blocks[*block];
                let view = plan.view;
                if block.to <= view.from || block.from >= view.from + view.span {
                    continue;
                }
                let place = Rectangle {
                    x: field.x,
                    width: field.width,
                    ..place
                };
                let place = plan.block(place, block.from, block.to);
                let mut info = Info::new(Role::GridCell, &*block.name);
                info.description = Some(track.name.clone());
                info.state.value = Some((self.own.words)(block.from, block.to));
                info.state.checked = Some(hand.chosen.contains(&block.key));
                info.state.position = Some((number + 1, all.len()));
                report(place, &info, is_here(&At::Block(block.key.clone())));
            }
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
        let hand = tree.state.downcast_mut::<Hand<T, B, R>>();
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
                    Button::Left => self.press(hand, size, None, shell),
                    Button::Right => self.other(hand, size, corner(bounds), shell),
                    _ => return,
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if hand.holds_with(None) => {
                if let Some(at) = cursor.land().position() {
                    hand.at = at - corner(bounds);
                    self.drag(hand, size, shell);
                    shell.request_redraw();
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) if hand.holds_with(None) => {
                self.let_go(hand, size, shell);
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
                    shell.request_redraw();
                }
            }
            Event::Touch(touch::Event::FingerLifted { id, .. }) => {
                if self.lifted(hand, size, *id, false, shell) {
                    shell.capture_event();
                }
            }
            Event::Touch(touch::Event::FingerLost { id, .. }) => {
                self.lifted(hand, size, *id, true, shell);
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
                if hand.focused && self.key(hand, (key, *modifiers), (size, corner(bounds)), shell)
                {
                    hand.by_keys = true;
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::Unfocused) => self.cancel(hand, size, shell),
            Event::Window(window::Event::RedrawRequested(_)) => self.goes_on(hand, size, shell),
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
        let hand = tree.state.downcast_ref::<Hand<T, B, R>>();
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
        let hand = tree.state.downcast_ref::<Hand<T, B, R>>();
        let bounds = layout.bounds();
        let plan = self.plan(hand.view, bounds.size());
        let look = &self.own.look;
        let brush = Brush {
            theme,
            plan: &plan,
            style: look.paint.style(theme, ()),
            fonts: look.fonts.unwrap_or_else(|| fonts(renderer.default_font())),
            size: look.text,
        };
        let marks = self.marks(&plan);
        let at = corner(bounds);
        let show = |renderer: &mut R, area: Rectangle, painted: R::Geometry| {
            renderer.with_layer(area, |renderer| {
                renderer.with_translation(at, |renderer| renderer.draw_geometry(painted));
            });
        };
        let seen = |area: Rectangle| {
            let area = (area + at).intersection(viewport);
            area.filter(|area| area.width >= 1.0 && area.height >= 1.0)
        };
        for (layer, kept) in Layer::ALL.into_iter().zip(&hand.layers) {
            let Some(area) = seen(layer.area(&plan)) else {
                continue;
            };
            let now = Some(self.seen(layer, hand, &brush, &marks));
            if kept.seen.replace(now) != now {
                kept.cache.clear();
            }
            let painted = kept.cache.draw(renderer, plan.size, |frame| {
                self.paint(layer, frame, &brush, hand, &marks);
            });
            show(renderer, area, painted);
        }
        if let Some(area) = seen(Rectangle::with_size(plan.size)) {
            let mut frame = Frame::new(renderer, plan.size);
            self.front(&mut frame, &brush, hand);
            show(renderer, area, frame.into_geometry());
        }
        if let Focus::Ring(ring) = look.focus
            && hand.focused
            && hand.by_keys
        {
            let usual = || Colors::of(theme).get(Tone::Text).into();
            let color = ring.color.map_or_else(usual, |color| color(theme));
            let quad = renderer::Quad {
                bounds: bounds.expand(ring.gap + ring.width),
                border: Border {
                    color,
                    width: ring.width,
                    radius: ring.radius.into(),
                },
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, Color::TRANSPARENT);
        }
    }
}
