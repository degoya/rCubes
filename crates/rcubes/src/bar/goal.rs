//! What is dragged out of a list and put onto a part of the line.

use std::cell::Cell;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::text::Renderer;
use iced_core::widget::{Operation, Tree};
use iced_core::{Event, Font, Layout, Shell, touch, window};

use super::{Kept, Line};
use crate::carry::{Here, Report};
use crate::focus::holds_focus;
use crate::list::Hand;

/// What a part says when something is put onto it.
#[derive(Debug, Clone)]
pub(crate) struct Goal<Message> {
    /// What the part is called.
    pub name: String,
    pub put: Message,
    /// When something comes over the part, and when that leaves it again.
    pub aim: Option<(Message, Message)>,
}

/// What is in the hand, and what to say when it goes nowhere.
#[derive(Debug, Clone)]
pub(crate) struct Held<Message> {
    pub hand: Hand,
    pub let_go: Message,
}

/// What the line keeps while something is on its way.
#[derive(Default)]
pub(super) struct Way {
    /// The part it is over, if that takes it.
    pub aim: Cell<Option<u64>>,
    /// The hand is empty. If the program does not know that by the next picture, it is told.
    ends: Cell<bool>,
    /// Where the finger is that holds it.
    at: Cell<Option<mouse::Cursor>>,
}

impl<'a, Message, R> Line<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn goal(&self, name: u64) -> Option<&Goal<Message>> {
        let one = self.ones.iter().find(|one| one.name == name);
        one.and_then(|one| one.goal.as_ref())
    }

    /// The part at a place that takes something.
    fn over(&self, kept: &Kept, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<u64> {
        let mut shown = kept.shown.iter().filter(|at| **at < self.ones.len());
        let at = shown.find(|at| cursor.is_over(layout.child(**at).bounds()))?;
        let one = &self.ones[*at];
        one.goal.as_ref().map(|_| one.name)
    }

    /// Says what is in the hand, and which part would take it.
    pub(super) fn tell_drag(&self, kept: &Kept, layout: Layout<'_>, operation: &mut dyn Operation) {
        let Some(held) = self.held.as_ref().filter(|held| !held.hand.is_cut()) else {
            return;
        };
        let bounds = layout.bounds();
        Report::holds(&held.hand, operation, bounds);
        if let Some(goal) = kept.way.aim.get().and_then(|name| self.goal(name)) {
            Report::Over(Here::to(&goal.name)).tell(operation, bounds);
        }
    }

    /// What the pointer shows while it holds something.
    pub(super) fn grabbing(
        &self,
        kept: &Kept,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) -> Option<mouse::Interaction> {
        let held = self.held.as_ref().filter(|held| !held.hand.is_cut())?;
        if held.hand.finger().is_some() || !cursor.is_over(layout.bounds()) {
            return None;
        }
        Some(if self.over(kept, layout, cursor).is_some() {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::NotAllowed
        })
    }

    pub(super) fn dragged(
        &self,
        tree: &Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        let kept = tree.state.downcast_ref::<Kept>();
        let way = &kept.way;
        let Some(Held { hand, let_go }) = &self.held else {
            // Whoever put it there knows that it is gone.
            way.at.set(None);
            way.ends.set(false);
            way.aim.set(None);
            return;
        };
        if hand.is_cut() {
            self.put_by_keys(tree, event, let_go, shell);
            return;
        }
        let cursor = match hand.finger() {
            None => cursor,
            Some(finger) => {
                if let Event::Touch(
                    touch::Event::FingerPressed { id, .. }
                    | touch::Event::FingerMoved { id, .. }
                    | touch::Event::FingerLifted { id, .. }
                    | touch::Event::FingerLost { id, .. },
                ) = event
                    && *id == finger
                {
                    way.at.set(Some(cursor));
                }
                way.at.get().unwrap_or_default()
            }
        };
        let lets_go = hand.is_let_go(event);
        if lets_go {
            way.ends.set(true);
            shell.request_redraw();
        }
        match event {
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. })
                if lets_go && !shell.is_event_captured() =>
            {
                let over = self.over(kept, layout, cursor);
                if let Some(goal) = over.and_then(|name| self.goal(name)) {
                    way.aim.set(None);
                    shell.invalidate_layout();
                    shell.publish(goal.put.clone());
                    shell.capture_event();
                    return;
                }
            }
            // Its release was never heard.
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => {
                way.ends.set(true);
                shell.request_redraw();
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. })
                if *key == Key::Named(Named::Escape) =>
            {
                way.ends.set(true);
                shell.request_redraw();
                shell.capture_event();
            }
            Event::Window(window::Event::RedrawRequested(_)) if way.ends.take() => {
                self.aim(way, None, shell);
                shell.publish(let_go.clone());
                return;
            }
            _ => {}
        }
        let over = if way.ends.get() {
            None
        } else {
            self.over(kept, layout, cursor)
        };
        self.aim(way, over, shell);
    }

    fn aim(&self, way: &Way, to: Option<u64>, shell: &mut Shell<'_, Message>) {
        let from = way.aim.replace(to);
        if from == to {
            return;
        }
        let words = |name: Option<u64>| self.goal(name?)?.aim.clone();
        if let Some((_, left)) = words(from) {
            shell.publish(left);
        }
        if let Some((over, _)) = words(to) {
            shell.publish(over);
        }
        shell.invalidate_layout();
        shell.request_redraw();
    }

    /// Ctrl+V puts what was cut in a list onto the part that has the keyboard, Escape puts it back.
    fn put_by_keys(
        &self,
        tree: &Tree,
        event: &Event,
        let_go: &Message,
        shell: &mut Shell<'_, Message>,
    ) {
        let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
            return;
        };
        let mut parts = self.ones.iter().zip(&tree.children);
        let one = parts.find_map(|(one, tree)| holds_focus(tree).then_some(one));
        let Some(one) = one.filter(|_| !shell.is_event_captured()) else {
            return;
        };
        let is_v = matches!(key, Key::Character(key) if key.eq_ignore_ascii_case("v"));
        if is_v
            && *modifiers == Modifiers::COMMAND
            && let Some(goal) = &one.goal
        {
            shell.publish(goal.put.clone());
            shell.capture_event();
        } else if modifiers.is_empty() && *key == Key::Named(Named::Escape) {
            shell.publish(let_go.clone());
            shell.capture_event();
        }
    }
}
