//! A disc as iced sees it.

use std::f32::consts::TAU;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::layout::{Limits, Node};
use iced_core::mouse::{self, ScrollDelta};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Event, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme, Vector,
    Widget, border, overlay, renderer, text,
};
use iced_widget::Space;
use iced_widget::canvas::{Frame, LineCap, Path, Stroke};
use iced_widget::graphics::geometry;

use super::{Disc, Turn, Zone};
use crate::Element;
use crate::access;
use crate::clock::now;
use crate::focus::{Stop, has_focus};
use crate::input::{Held, Next, dots, quietly};
use crate::look::{Focus, Ring};
use crate::theme::{Colors, EDGE, Role};

/// Where parts are, from the middle at 0 to the edge at 1.
const FACE: f32 = 0.82;
const POINTER: [f32; 2] = [0.5, 0.76];
const NOTCH: [f32; 2] = [0.87, 0.94];
/// What stands in the middle is inside of this circle.
const MIDDLE: f32 = 0.45;
/// Nearer to the middle than this an angle says nothing.
const BLIND: f32 = 0.08;
const NOTCHES: u8 = 48;
/// A touch pad gives points where a wheel gives steps.
const POINTS: f32 = 20.0;

pub(super) struct Plate<'a, Message, R> {
    disc: Disc<'a, Message, R>,
    /// It has the focus and draws the ring.
    stop: Element<'a, (), R>,
    middle: Element<'a, Message, R>,
}

struct Hold {
    by: Held,
    zone: Zone,
    /// Where the hand was last, none while it is too near to the middle.
    angle: Option<f64>,
}

#[derive(Default)]
struct State {
    held: Option<Hold>,
}

/// In degrees from the top, to the right, or none too near to the middle.
fn angle(bounds: Rectangle, at: Point) -> Option<f64> {
    let way = at - bounds.center();
    let far = way.x.hypot(way.y);
    let known = far >= bounds.width / 2.0 * BLIND;
    known.then(|| f64::from(way.x).atan2(f64::from(-way.y)).to_degrees())
}

fn zone(bounds: Rectangle, at: Point) -> Option<Zone> {
    let far = bounds.center().distance(at) / (bounds.width / 2.0);
    match far {
        far if far <= FACE => Some(Zone::Face),
        far if far <= 1.0 => Some(Zone::Rim),
        _ => None,
    }
}

/// The shorter way round from one angle to another.
fn between(from: f64, to: f64) -> f64 {
    let way = (to - from).rem_euclid(360.0);
    if way > 180.0 { way - 360.0 } else { way }
}

impl<'a, Message, R> Plate<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'a,
{
    pub fn new(mut disc: Disc<'a, Message, R>) -> Self {
        let usual = Ring::default();
        let ring = Ring {
            radius: disc.size / 2.0 + usual.gap + usual.width,
            ..usual
        };
        let room = Space::new().width(disc.size).height(disc.size);
        let stop = Stop::choice(room, &disc.label, None, None)
            .role(access::Role::Slider)
            .value(&disc.words)
            .enabled(disc.on_turn.is_some())
            .look(Focus::Ring(ring));
        let middle = disc.middle.take();
        Self {
            disc,
            stop: stop.into(),
            middle: middle.unwrap_or_else(|| Space::new().into()),
        }
    }
}

impl<Message, R> Plate<'_, Message, R> {
    fn send(&self, turn: Turn, shell: &mut Shell<'_, Message>) {
        if let Some(on_turn) = &self.disc.on_turn {
            shell.publish(on_turn(turn));
        }
    }
}

impl<Message, R> Widget<Message, Theme, R> for Plate<'_, Message, R>
where
    R: text::Renderer<Font = Font> + geometry::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.stop), Tree::new(&self.middle)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.children[0].diff(&self.stop);
        tree.children[1].diff(&self.middle);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.disc.size), Length::Fixed(self.disc.size))
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, _: &Limits) -> Node {
        let size = Size::new(self.disc.size, self.disc.size);
        let [first, second] = &mut tree.children[..] else {
            unreachable!("there are two");
        };
        let all = Limits::new(Size::ZERO, size);
        let stop = self.stop.as_widget_mut().layout(first, renderer, &all);
        let side = self.disc.size * MIDDLE / 2.0_f32.sqrt();
        let inner = Limits::new(Size::ZERO, Size::new(side, side));
        let middle = self.middle.as_widget_mut().layout(second, renderer, &inner);
        let own = middle.size();
        let corner = Point::new(
            (size.width - own.width) / 2.0,
            (size.height - own.height) / 2.0,
        );
        Node::with_children(size, vec![stop, middle.move_to(corner)])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let mut parts = layout.children();
        let (stop, middle) = (parts.next().expect("two"), parts.next().expect("two"));
        let [first, second] = &mut tree.children[..] else {
            unreachable!("there are two");
        };
        let own = self.stop.as_widget_mut();
        own.operate(first, stop, renderer, operation);
        let own = self.middle.as_widget_mut();
        own.operate(second, middle, renderer, operation);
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
        let bounds = layout.bounds();
        let mut parts = layout.children();
        let (stop, middle) = (parts.next().expect("two"), parts.next().expect("two"));
        let [first, second] = &mut tree.children[..] else {
            unreachable!("there are two");
        };
        let state = tree.state.downcast_mut::<State>();
        self.middle.as_widget_mut().update(
            second, event, middle, cursor, renderer, clipboard, shell, viewport,
        );
        if let Some(held) = &mut state.held {
            let next = held.by.next(event, cursor);
            if self.disc.on_turn.is_none() {
                state.held = None;
                shell.request_redraw();
            } else if let Next::Moved(at) = next {
                let to = angle(bounds, at);
                let way = held.angle.zip(to).map(|(from, to)| between(from, to));
                held.angle = to;
                if let Some(degrees) = way.filter(|way| *way != 0.0) {
                    self.send(
                        Turn::By {
                            degrees,
                            time: now(),
                        },
                        shell,
                    );
                }
                shell.capture_event();
            } else if next == Next::Gone {
                state.held = None;
                self.send(Turn::End { time: now() }, shell);
                shell.request_redraw();
            }
            return;
        }
        if shell.is_event_captured() {
            return;
        }
        // The corners of the square are not the disc.
        let over = cursor.position_over(bounds);
        let over = over.and_then(|at| zone(bounds, at).map(|zone| (zone, at)));
        let place = over.map_or(mouse::Cursor::Unavailable, |_| cursor);
        quietly(shell, |shell| {
            self.stop.as_widget_mut().update(
                first, event, stop, place, renderer, clipboard, shell, viewport,
            );
        });
        if self.disc.on_turn.is_none() || shell.is_event_captured() {
            return;
        }
        match event {
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let turns = match *delta {
                    ScrollDelta::Lines { y, .. } => y,
                    ScrollDelta::Pixels { y, .. } => y / POINTS,
                };
                if turns != 0.0 && over.is_some_and(|(zone, _)| zone == Zone::Rim) {
                    self.send(Turn::Step(f64::from(turns) * self.disc.step), shell);
                    shell.capture_event();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(key),
                modifiers,
                ..
            }) if modifiers.is_empty() => {
                let step = match key {
                    Named::ArrowRight | Named::ArrowUp => self.disc.step,
                    Named::ArrowLeft | Named::ArrowDown => -self.disc.step,
                    _ => return,
                };
                if has_focus(&mut self.stop, first, stop, renderer) {
                    self.send(Turn::Step(step), shell);
                    shell.capture_event();
                }
            }
            _ => {
                if let Some((zone, at)) = over
                    && let Some(by) = Held::from(event, at)
                {
                    state.held = Some(Hold {
                        by,
                        zone,
                        angle: angle(bounds, at),
                    });
                    self.send(Turn::Start { zone, time: now() }, shell);
                    shell.request_redraw();
                    shell.capture_event();
                }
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
        if tree.state.downcast_ref::<State>().held.is_some() {
            return mouse::Interaction::Grabbing;
        }
        let middle = layout.children().nth(1).expect("two");
        let own = self.middle.as_widget().mouse_interaction(
            &tree.children[1],
            middle,
            cursor,
            viewport,
            renderer,
        );
        if own != mouse::Interaction::None {
            return own;
        }
        let at = cursor.position_over(layout.bounds());
        match at.and_then(|at| zone(layout.bounds(), at)) {
            Some(_) if self.disc.on_turn.is_some() => mouse::Interaction::Grab,
            _ => mouse::Interaction::None,
        }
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
        if bounds.intersection(viewport).is_none() {
            return;
        }
        let colors = Colors::of(theme);
        let state = tree.state.downcast_ref::<State>();
        let held = state.held.as_ref().map(|held| held.zone);
        let enabled = self.disc.on_turn.is_some();
        let all = self.disc.size / 2.0;
        let edge = Color::from(colors.field_border());
        for (zone, far) in [(Zone::Rim, 1.0), (Zone::Face, FACE)] {
            let ground = if held == Some(zone) {
                Role::Selection
            } else if zone == Zone::Rim {
                Role::Surface
            } else {
                Role::Background
            };
            let circle = renderer::Quad {
                bounds: bounds.shrink(all * (1.0 - far)),
                border: border::rounded(all * far)
                    .width(if enabled || zone == Zone::Face {
                        1.0
                    } else {
                        0.0
                    })
                    .color(edge),
                snap: false,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(circle, Color::from(colors.get(ground)));
        }
        let mut frame = Frame::new(renderer, bounds.size());
        let on = |degrees: f64, far: f32| {
            // The whole turns are taken off before it loses digits.
            let round = (degrees.rem_euclid(360.0) / 360.0) as f32 * TAU;
            Point::new(all, all) + Vector::new(round.sin(), -round.cos()) * (far * all)
        };
        let line = |color: Color, width: f32| {
            let stroke = Stroke::default().with_color(color).with_width(width);
            stroke.with_line_cap(LineCap::Round)
        };
        if enabled {
            let notches = Path::new(|path| {
                for notch in 0..NOTCHES {
                    let at = self.disc.angle + 360.0 * f64::from(notch) / f64::from(NOTCHES);
                    path.move_to(on(at, NOTCH[0]));
                    path.line_to(on(at, NOTCH[1]));
                }
            });
            frame.stroke(&notches, line(edge, 1.5));
        }
        let grounds = [Role::Background, Role::Selection].map(|role| colors.get(role));
        let pointer = match self.disc.tint {
            _ if !enabled => colors.get(Role::TextMuted),
            tint => {
                let color = tint.unwrap_or(colors.get(Role::Accent));
                color.readable(&grounds, EDGE)
            }
        };
        let to = POINTER.map(|far| on(self.disc.angle, far));
        let width = (self.disc.size * 0.025).max(3.0);
        let path = Path::line(to[0], to[1]);
        frame.stroke(&path, line(Color::from(pointer), width));
        if let Some(mark) = self.disc.mark {
            let path = Path::line(on(mark, FACE + 0.03), on(mark, 0.97));
            frame.stroke(&path, line(colors.get(Role::Text).into(), width + 1.0));
        }
        let painted = frame.into_geometry();
        let to = bounds.position() - Point::ORIGIN;
        renderer.with_layer(bounds, |renderer| {
            renderer.with_translation(to, |renderer| renderer.draw_geometry(painted));
        });
        if !enabled {
            dots::draw(renderer, &colors, bounds, all);
        }
        renderer.with_layer(bounds, |renderer| {
            let middle = layout.children().nth(1).expect("two");
            let own = self.middle.as_widget();
            let tree = &tree.children[1];
            own.draw(tree, renderer, theme, style, middle, cursor, viewport);
        });
        let stop = layout.children().next().expect("two");
        let own = self.stop.as_widget();
        let tree = &tree.children[0];
        own.draw(tree, renderer, theme, style, stop, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let middle = layout.children().nth(1).expect("two");
        self.middle.as_widget_mut().overlay(
            &mut tree.children[1],
            middle,
            renderer,
            viewport,
            translation,
        )
    }
}
