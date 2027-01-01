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
use crate::input::{Grip, Held, Next, dots, quietly};
use crate::look::{self, DiscStatus, Focus, Ring};
use crate::theme::{Colors, EDGE, Role, rgb};

/// Where parts are, from the middle at 0 to the edge at 1.
const FACE: f32 = 0.82;
const POINTER: [f32; 2] = [0.5, 0.76];
const NOTCH: [f32; 2] = [0.87, 0.94];
/// What stands in the middle is inside of this circle.
const MIDDLE: f32 = 0.45;
/// Nearer to the middle than this an angle says nothing.
const BLIND: f32 = 0.08;
const NOTCHES: u8 = 48;
/// From which circle on the grooves are.
const GROOVES: f32 = 0.3;
/// The middles of the two beams of light, and how far each layer of them goes to its sides.
const BEAMS: [f64; 2] = [-45.0, 135.0];
const SHINE: [f64; 10] = [28.0, 25.0, 22.0, 19.0, 16.0, 13.0, 10.0, 7.5, 5.0, 2.5];
/// A touch pad gives points where a wheel gives steps.
const POINTS: f32 = 20.0;

pub(super) struct Plate<'a, Message, R> {
    disc: Disc<'a, Message, R>,
    look: look::Disc,
    /// It has the focus and draws the ring.
    stop: Element<'a, (), R>,
    middle: Element<'a, Message, R>,
}

struct Hold {
    by: Held,
    key: u64,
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

fn zone(bounds: Rectangle, at: Point, rim: bool) -> Option<Zone> {
    let far = bounds.center().distance(at) / (bounds.width / 2.0);
    match far {
        far if far <= FACE || !rim && far <= 1.0 => Some(Zone::Face),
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
        let look = disc.look.clone().unwrap_or_else(look::Disc::usual);
        let usual = Ring::default();
        let ring = Ring {
            radius: disc.size / 2.0 + usual.gap + usual.width,
            ..usual
        };
        let room = Space::new().width(disc.size).height(disc.size);
        let stop = Stop::choice(room, &disc.label, None, None)
            .role(access::Role::Slider)
            .value(&disc.words)
            .enabled(disc.on_turn.is_some() || disc.on_hand.is_some())
            .look(look.focus.unwrap_or(Focus::Ring(ring)));
        let middle = disc.middle.take();
        Self {
            disc,
            look,
            stop: stop.into(),
            middle: middle.unwrap_or_else(|| Space::new().into()),
        }
    }
}

impl<Message, R> Plate<'_, Message, R> {
    fn enabled(&self) -> bool {
        self.disc.on_turn.is_some() || self.disc.on_hand.is_some()
    }

    /// What a hand does.
    fn hand(&self, by: Held, key: u64, turn: Turn, shell: &mut Shell<'_, Message>) {
        match &self.disc.on_hand {
            Some(on_hand) => shell.publish(on_hand(Grip::new(by, key), turn)),
            None => self.send(turn, shell),
        }
    }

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
        let event = &*crate::focus::keypad::meant(event);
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
            let (by, key) = (held.by, held.key);
            let other = key != self.disc.key;
            if !self.enabled() {
                state.held = None;
                shell.request_redraw();
            } else if other {
                state.held = None;
                self.hand(by, key, Turn::End { time: now() }, shell);
                shell.request_redraw();
            } else if let Next::Moved(at) = next {
                let to = angle(bounds, at);
                let way = held.angle.zip(to).map(|(from, to)| between(from, to));
                held.angle = to;
                if let Some(degrees) = way.filter(|way| *way != 0.0) {
                    self.hand(
                        by,
                        key,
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
                self.hand(by, key, Turn::End { time: now() }, shell);
                shell.request_redraw();
            }
            // Another hand may take the new one with this very event.
            if !other {
                return;
            }
        }
        if shell.is_event_captured() {
            return;
        }
        // The corners of the square are not the disc.
        let over = cursor.position_over(bounds);
        let over = over.and_then(|at| zone(bounds, at, self.disc.rim).map(|zone| (zone, at)));
        let place = over.map_or(mouse::Cursor::Unavailable, |_| cursor);
        quietly(shell, |shell| {
            self.stop.as_widget_mut().update(
                first, event, stop, place, renderer, clipboard, shell, viewport,
            );
        });
        if !self.enabled() || shell.is_event_captured() {
            return;
        }
        match event {
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let turns = match *delta {
                    ScrollDelta::Lines { y, .. } => y,
                    ScrollDelta::Pixels { y, .. } => y / POINTS,
                };
                if turns != 0.0 && over.is_some_and(|(zone, _)| zone == Zone::Rim || !self.disc.rim)
                {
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
                // Without a message the keys stay those of the program.
                if self.disc.on_turn.is_some() && has_focus(&mut self.stop, first, stop, renderer) {
                    self.send(Turn::Step(step), shell);
                    shell.capture_event();
                }
            }
            _ => {
                if let Some((zone, at)) = over
                    && let Some(by) = Held::from(event, at)
                {
                    let key = self.disc.key;
                    state.held = Some(Hold {
                        by,
                        key,
                        zone,
                        angle: angle(bounds, at),
                    });
                    self.hand(by, key, Turn::Start { zone, time: now() }, shell);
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
        match at.and_then(|at| zone(layout.bounds(), at, self.disc.rim)) {
            Some(_) if self.enabled() => mouse::Interaction::Grab,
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
        let enabled = self.enabled();
        let usual = self.disc.look.is_none();
        let status = DiscStatus {
            held: state.held.as_ref().map(|held| held.zone),
            disabled: !enabled,
        };
        let look = self.look.paint.style(theme, status);
        let all = self.disc.size / 2.0;
        let mut circle = |far: f32, ground: Color, edge: Option<(Color, f32)>| {
            let border = border::rounded(all * far);
            let circle = renderer::Quad {
                bounds: bounds.shrink(all * (1.0 - far)),
                border: match edge {
                    Some((edge, width)) => border.width(width).color(edge),
                    None => border,
                },
                snap: false,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(circle, ground);
        };
        let rim = self.disc.rim;
        let own = self.look.outline.as_ref();
        let outline = own.map(|line| line.style(theme, status));
        let outline = outline.or(enabled.then_some((look.edge, 1.0)));
        circle(1.0, if rim { look.rim } else { look.face }, outline);
        if rim {
            circle(FACE, look.face, Some((look.edge, 1.0)));
        }
        // How far what lies on the face goes.
        let end = if rim { FACE } else { 0.98 };
        if let Some(groove) = look.grooves {
            let count = f32::from(self.look.grooves);
            for nth in 0..self.look.grooves {
                let part = (f32::from(nth) + 1.0) / (count + 1.0);
                let far = GROOVES + (end - GROOVES) * part;
                circle(far, Color::TRANSPARENT, Some((groove, 1.0)));
            }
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
        if let Some(shine) = look.shine {
            // One over the other, so that the middle, where all of them are, has the colour itself.
            let through = (1.0 - shine.a).max(0.0).powf(1.0 / SHINE.len() as f32);
            let color = Color {
                a: 1.0 - through,
                ..shine
            };
            for half in SHINE {
                for middle in BEAMS {
                    let beam = Path::new(|path| {
                        path.move_to(Point::new(all, all));
                        for step in 0..=8 {
                            let turned = f64::from(step) / 4.0 - 1.0;
                            path.line_to(on(middle + half * turned, end - 0.01));
                        }
                        path.close();
                    });
                    frame.fill(&beam, color);
                }
            }
        }
        if enabled && rim {
            let notches = Path::new(|path| {
                for notch in 0..NOTCHES {
                    let at = self.disc.angle + 360.0 * f64::from(notch) / f64::from(NOTCHES);
                    path.move_to(on(at, NOTCH[0]));
                    path.line_to(on(at, NOTCH[1]));
                }
            });
            frame.stroke(&notches, line(look.notches, 1.5));
        }
        let pointer = match self.disc.tint {
            Some(tint) if enabled => {
                let grounds = if usual {
                    [Role::Background, Role::Selection].map(|role| colors.get(role))
                } else {
                    [rgb(look.face); 2]
                };
                tint.readable(&grounds, EDGE).into()
            }
            _ => look.pointer,
        };
        let to = POINTER.map(|far| on(self.disc.angle, far));
        let width = (self.disc.size * 0.025).max(3.0);
        let path = Path::line(to[0], to[1]);
        frame.stroke(&path, line(pointer, width));
        if let Some(mark) = self.disc.mark {
            let path = Path::line(on(mark, FACE + 0.03), on(mark, 0.97));
            frame.stroke(&path, line(look.mark, width + 1.0));
        }
        let painted = frame.into_geometry();
        let to = bounds.position() - Point::ORIGIN;
        // In the layer of the page: each one with shapes costs a graphics card a turn over the whole window.
        renderer.with_translation(to, |renderer| renderer.draw_geometry(painted));
        if !enabled && self.look.dots {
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
