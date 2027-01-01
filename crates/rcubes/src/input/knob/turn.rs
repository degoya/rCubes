//! What the hand does with a knob.

use std::rc::Rc;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button, ScrollDelta};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Layout, Point, Rectangle, Shell, Theme, Widget, renderer, touch,
};
use iced_widget::graphics::geometry;

use super::super::ends::Ends;
use super::super::steps::{FINE, Steps, Wheel};
use super::face;
use crate::Element;
use crate::clock::Click;
use crate::focus::has_focus;
use crate::look::{self, Focus, KnobStatus};

/// Points of the pointer for the whole way.
const WAY: f64 = 200.0;

/// The knob. The stop in it has the focus and draws the ring, nothing else.
pub(super) struct Turn<'a, Message, R> {
    pub content: Element<'a, Message, R>,
    pub who: u64,
    pub value: f64,
    pub steps: Steps,
    pub fine: Option<Steps>,
    /// Where a double click puts it.
    pub usual: Option<f64>,
    /// Where the arc begins.
    pub zero: f64,
    pub on_change: Option<Rc<dyn Fn(f64) -> Message + 'a>>,
    pub on_end: Option<Message>,
    pub look: look::Knob,
}

struct Held {
    /// None is the mouse.
    finger: Option<touch::Finger>,
    last: Point,
    /// The value without steps, from the first move on, because a typed number counts only after
    /// the press. Where the program has the keyboard, from the press on.
    value: Option<f64>,
}

#[derive(Default)]
struct Hand {
    /// Which knob it is, so that another one at this place does not go on with it.
    who: u64,
    /// The value as the program knows it, or will after the messages that are under way.
    now: f64,
    held: Option<Held>,
    click: Option<Click>,
    shift: bool,
    over: bool,
    wheel: Wheel,
    ends: Ends,
}

impl<Message: Clone, R> Turn<'_, Message, R> {
    fn set(&self, hand: &mut Hand, value: f64, shell: &mut Shell<'_, Message>) {
        #[expect(clippy::float_cmp, reason = "any other value is a change")]
        if let Some(on_change) = &self.on_change
            && value != hand.now
        {
            hand.now = value;
            hand.ends.change();
            shell.publish(on_change(value));
        }
    }

    /// A step of the wheel or a key.
    fn turn(&self, hand: &mut Hand, value: f64, shell: &mut Shell<'_, Message>) {
        if self.look.always_ends {
            hand.ends.change();
        }
        self.set(hand, value, shell);
        hand.ends.wait(shell);
        shell.capture_event();
    }

    fn end(&self, hand: &mut Hand, shell: &mut Shell<'_, Message>) {
        hand.ends.end(self.on_end.as_ref(), shell);
    }

    fn takes_focus(&self) -> bool {
        !matches!(self.look.focus, Focus::Program)
    }

    fn step(&self, fine: bool) -> &Steps {
        self.fine.as_ref().filter(|_| fine).unwrap_or(&self.steps)
    }

    /// Where a key leads.
    fn leads(&self, now: f64, key: &Key, modifiers: Modifiers) -> Option<f64> {
        let Key::Named(key) = key else {
            return None;
        };
        if !self.takes_focus() {
            return match key {
                Named::ArrowUp => Some(self.steps.moved(now, 1.0)),
                Named::ArrowDown => Some(self.steps.moved(now, -1.0)),
                _ => None,
            };
        }
        if !(modifiers - Modifiers::SHIFT).is_empty() {
            return None;
        }
        let (steps, page) = (self.step(modifiers.shift()), self.steps.page());
        Some(match key {
            Named::ArrowUp | Named::ArrowRight => steps.moved(now, 1.0),
            Named::ArrowDown | Named::ArrowLeft => steps.moved(now, -1.0),
            Named::PageUp => self.steps.moved(now, page),
            Named::PageDown => self.steps.moved(now, -page),
            Named::Home => self.steps.low,
            Named::End => self.steps.high,
            Named::Delete => self.steps.within(self.usual?),
            _ => return None,
        })
    }

    fn press(
        &self,
        hand: &mut Hand,
        at: Point,
        finger: Option<(touch::Finger, Point)>,
        shell: &mut Shell<'_, Message>,
    ) {
        let click = Click::new(at, Button::Left, hand.click);
        let usual = self.usual.filter(|_| click.is_double);
        hand.click = Some(click);
        if let Some(usual) = usual {
            hand.ends.go_on();
            self.set(hand, self.steps.within(usual), shell);
        } else {
            // What the wheel did before is a thing of its own.
            self.end(hand, shell);
        }
        hand.held = Some(Held {
            finger: finger.map(|(finger, _)| finger),
            last: finger.map_or(at, |(_, at)| at),
            value: (!self.takes_focus()).then(|| self.steps.within(hand.now)),
        });
    }

    /// Only up and down count, so a hand that drifts aside does no harm.
    fn drag(&self, hand: &mut Hand, at: Point, shell: &mut Shell<'_, Message>) {
        let Some(held) = &mut hand.held else {
            return;
        };
        let way = f64::from(held.last.y - at.y);
        held.last = at;
        if way == 0.0 {
            return;
        }
        // To take it again at once is no double click.
        hand.click = None;
        let speed = if hand.shift { FINE } else { 1.0 };
        let Steps { low, high, .. } = self.steps;
        let from = self.steps.within(held.value.unwrap_or(hand.now));
        let to = self.steps.within(from + way * speed / WAY * (high - low));
        held.value = Some(to);
        let value = self.step(hand.shift).near(to);
        self.set(hand, value, shell);
    }

    fn let_go(
        &self,
        hand: &mut Hand,
        finger: Option<touch::Finger>,
        shell: &mut Shell<'_, Message>,
    ) {
        if hand.held.take_if(|held| held.finger == finger).is_some() {
            if self.look.always_ends {
                hand.ends.change();
            }
            self.end(hand, shell);
            shell.request_redraw();
        }
    }

    fn part(&self, value: f64) -> f32 {
        self.steps.part(value) as f32
    }
}

impl<Message, R> Widget<Message, Theme, R> for Turn<'_, Message, R>
where
    Message: Clone,
    R: geometry::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Hand>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Hand {
            who: self.who,
            now: self.value,
            ..Hand::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        let hand = tree.state.downcast_mut::<Hand>();
        if hand.who != self.who {
            *hand = Hand {
                who: self.who,
                ..Hand::default()
            };
        }
        hand.now = self.value;
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> iced_core::Size<iced_core::Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &R,
        limits: &iced_core::layout::Limits,
    ) -> iced_core::layout::Node {
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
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
        let child = &mut tree.children[0];
        self.content.as_widget_mut().update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        let hand = tree.state.downcast_mut::<Hand>();
        if self.on_change.is_none() {
            // It was disabled in the middle of a change.
            hand.held = None;
            self.end(hand, shell);
            return;
        }
        let bounds = layout.bounds();
        let over = cursor.position_over(bounds);
        if hand.over != over.is_some() {
            hand.over = over.is_some();
            shell.request_redraw();
        }
        // A program that has the keyboard wants all that comes over it.
        let used = shell.is_event_captured() && self.takes_focus();
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                hand.shift = modifiers.shift();
            }
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if self.takes_focus() && hand.held.is_none() {
                    // What the wheel did before is over, wherever the press is.
                    self.end(hand, shell);
                }
                let Some(at) = over.filter(|_| !used) else {
                    return;
                };
                // A second finger changes nothing.
                if hand.held.is_none() {
                    let finger = match event {
                        Event::Touch(touch::Event::FingerPressed { id, position }) => {
                            Some((*id, *position))
                        }
                        _ => None,
                    };
                    self.press(hand, at, finger, shell);
                    shell.request_redraw();
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) => {
                self.let_go(hand, None, shell);
            }
            Event::Touch(
                touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
            ) => self.let_go(hand, Some(*id), shell),
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if hand.held.as_ref().is_some_and(|held| held.finger.is_none())
                    && let Some(at) = cursor.land().position()
                {
                    self.drag(hand, at, shell);
                    shell.capture_event();
                }
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) => {
                let held = hand.held.as_ref();
                if held.is_some_and(|held| held.finger == Some(*id)) {
                    self.drag(hand, *position, shell);
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let (ScrollDelta::Lines { x, y } | ScrollDelta::Pixels { x, y }) = *delta;
                // Some systems turn the wheel to the side while Shift is held.
                let fine = hand.shift && self.fine.is_some();
                let still = y == 0.0 && !(fine && x != 0.0);
                if still || used {
                    return;
                }
                if hand.held.is_some() {
                    // The page stays where it is.
                    shell.capture_event();
                } else if over.is_some() {
                    let steps = hand.wheel.turn(*delta, fine);
                    let value = if steps == 0.0 {
                        hand.now
                    } else {
                        self.step(fine).moved(hand.now, steps)
                    };
                    self.turn(hand, value, shell);
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                let leads = self.leads(hand.now, key, *modifiers);
                if hand.held.is_some() && self.takes_focus() {
                    // The hand has it, and the key does nothing elsewhere.
                    if leads.is_some() {
                        shell.capture_event();
                    }
                } else if let Some(value) = leads
                    && !used
                    && if self.takes_focus() {
                        has_focus(&mut self.content, child, layout, renderer)
                    } else {
                        over.is_some()
                    }
                {
                    self.turn(hand, value, shell);
                } else if self.takes_focus() && *key != Key::Named(Named::Shift) {
                    // Another key begins another thing.
                    self.end(hand, shell);
                }
            }
            Event::Window(event) => {
                hand.ends.rest(event, self.on_end.as_ref(), shell);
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
        if tree.state.downcast_ref::<Hand>().held.is_some() {
            mouse::Interaction::Grabbing
        } else if self.on_change.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::default()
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
        let hand = tree.state.downcast_ref::<Hand>();
        let bounds = layout.bounds();
        let status = if self.on_change.is_none() {
            KnobStatus::Disabled
        } else if hand.held.is_some() {
            KnobStatus::Held
        } else if cursor.is_over(bounds) {
            KnobStatus::Hovered
        } else {
            KnobStatus::Resting
        };
        let place = face::Place {
            now: self.part(hand.now),
            zero: self.part(self.zero),
            dots: self.look.dots && status == KnobStatus::Disabled,
        };
        let paint = self.look.paint.style(theme, status);
        face::draw(renderer, theme, bounds, &place, &paint);
        let (child, content) = (&tree.children[0], self.content.as_widget());
        content.draw(child, renderer, theme, style, layout, cursor, viewport);
    }
}
