//! Chips on their way from one field to another.

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::text::Renderer;
use iced_core::touch::{self, Finger};
use iced_core::widget::{Operation, Tree};
use iced_core::{Event as Input, Font, Layout, Rectangle, Shell, window};

use super::Event;
use super::flow::{Flow, State};
use crate::carry::{Effect, Here, Report};
use crate::list::{Hand, REST, SLIP};

/// What a field keeps while something is on its way.
#[derive(Default)]
pub(super) struct Way {
    /// The chip that was taken here last.
    from: Option<usize>,
    /// Something is over the field that it takes.
    pub aimed: bool,
    /// Something of the field itself is over it.
    at_home: bool,
    /// The hand is empty. If the program does not know that by the next picture, it is told.
    ends: bool,
    /// Where the finger is that holds it.
    at: Option<mouse::Cursor>,
    /// The pointer is on the number of those without room.
    pub over_rest: bool,
}

impl<Message, R> Flow<'_, Message, R>
where
    Message: Clone,
    R: Renderer<Font = Font>,
{
    fn hand(&self) -> Option<&Hand> {
        self.moves.as_ref()?.as_ref()
    }

    /// Whether the chip can go elsewhere.
    pub(super) fn can_go(&self, at: usize) -> bool {
        let is_loose = self.chips.get(at).is_some_and(|chip| !chip.fixed);
        self.enabled && self.moves.is_some() && is_loose
    }

    /// Whether this chip is the one in the hand.
    pub(super) fn is_held(&self, state: &State, at: usize) -> bool {
        let is_ours = self.hand().is_some_and(|hand| hand.from() == state.who);
        is_ours && state.way.from == Some(at)
    }

    /// Whether what is in the hand can be put here.
    fn takes(&self, state: &State) -> bool {
        self.enabled && self.hand().is_some_and(|hand| hand.from() != state.who)
    }

    pub(super) fn take(
        &self,
        tree: &mut Tree,
        at: usize,
        (by_keys, finger): (bool, Option<Finger>),
        shell: &mut Shell<'_, Message>,
    ) {
        let state = tree.state.downcast_mut::<State>();
        (state.press, state.click) = (None, None);
        state.way = Way {
            from: Some(at),
            ..Way::default()
        };
        let name = self.chips[at].words.to_string();
        let hand = Hand::out_of(state.who, name, by_keys, finger);
        self.tell(Event::Take { at, hand }, shell);
        shell.capture_event();
    }

    /// Whether the pointer has moved so far from where it is held down, or the finger has rested so long,
    /// that the chip comes along.
    pub(super) fn pick(
        &self,
        tree: &mut Tree,
        event: &Input,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let Some(press) = &mut state.press else {
            return;
        };
        let Some((at, false)) = press.on.filter(|_| !press.scrolls) else {
            return;
        };
        if !self.can_go(at) {
            return;
        }
        let comes = match (event, press.finger) {
            (Input::Window(window::Event::RedrawRequested(now)), Some(_)) => {
                let until = *press.since.get_or_insert(*now) + REST;
                if *now < until {
                    shell.request_redraw_at(until);
                }
                *now >= until
            }
            (Input::Mouse(_), None) => cursor
                .land()
                .position()
                .is_some_and(|now| now.distance(press.from) > SLIP),
            _ => false,
        };
        if comes {
            let finger = press.finger;
            self.take(tree, at, (false, finger), shell);
        }
    }

    /// Says what is in the hand, and whether it can go here.
    pub(super) fn tell_drag(
        &self,
        state: &State,
        bounds: Rectangle,
        operation: &mut dyn Operation,
    ) {
        let Some(hand) = self.hand().filter(|hand| !hand.is_cut()) else {
            return;
        };
        Report::holds(hand, operation, bounds);
        if state.way.aimed {
            let here = Here {
                // From field to field it moves, if the program says nothing else.
                does: hand.may().is_empty().then_some(Effect::Move),
                ..Here::to(&self.label)
            };
            Report::Over(here).tell(operation, bounds);
        } else if state.way.at_home {
            // It is where it was.
            let here = Here {
                rests: true,
                ..Here::default()
            };
            Report::Over(here).tell(operation, bounds);
        }
    }

    /// What the pointer shows while it holds something.
    pub(super) fn grabbing(
        &self,
        state: &State,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) -> Option<mouse::Interaction> {
        let hand = self.hand().filter(|hand| !hand.is_cut())?;
        if hand.finger().is_some() || !cursor.is_over(layout.bounds()) {
            return None;
        }
        let is_ours = hand.from() == state.who;
        Some(if is_ours || self.takes(state) {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::NotAllowed
        })
    }

    /// Hears where it goes.
    pub(super) fn carried(
        &self,
        tree: &mut Tree,
        event: &Input,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        let is_here = self.has_keys(tree);
        let state = tree.state.downcast_mut::<State>();
        let takes = self.takes(state);
        let Some(hand) = self.hand() else {
            // Whoever put it there knows that it is gone.
            (state.way.aimed, state.way.ends, state.way.at) = (false, false, None);
            return;
        };
        let key = match event {
            Input::Keyboard(keyboard::Event::KeyPressed {
                key,
                physical_key,
                modifiers,
                ..
            }) if !shell.is_event_captured() => Some((key, physical_key, modifiers)),
            _ => None,
        };
        let is_escape = key.is_some_and(|(key, _, modifiers)| {
            *key == Key::Named(Named::Escape) && modifiers.is_empty()
        });
        if hand.is_cut() {
            let Some((key, physical, modifiers)) = key.filter(|_| is_here) else {
                return;
            };
            let is_v = key.to_latin(*physical) == Some('v');
            if is_v && modifiers.command() && !modifiers.alt() && !modifiers.shift() && takes {
                self.tell(Event::Put, shell);
                shell.capture_event();
            } else if is_escape {
                self.tell(Event::LetGo, shell);
                shell.capture_event();
            }
            return;
        }
        let way = &mut state.way;
        let cursor = match hand.finger() {
            None => cursor,
            Some(finger) => {
                if let Input::Touch(
                    touch::Event::FingerPressed { id, .. }
                    | touch::Event::FingerMoved { id, .. }
                    | touch::Event::FingerLifted { id, .. }
                    | touch::Event::FingerLost { id, .. },
                ) = event
                    && *id == finger
                {
                    way.at = Some(cursor);
                }
                way.at.unwrap_or_default()
            }
        };
        let is_ours = hand.from() == state.who;
        if is_ours && matches!(event, Input::Touch(touch::Event::FingerMoved { .. })) {
            // The page does not scroll below it.
            shell.capture_event();
        }
        way.at_home = is_ours && cursor.is_over(layout.bounds());
        let is_over = takes && cursor.is_over(layout.bounds());
        let lets_go = hand.is_let_go(event);
        let released = matches!(
            event,
            Input::Mouse(mouse::Event::ButtonReleased(Button::Left))
                | Input::Touch(touch::Event::FingerLifted { .. })
        );
        // Its release was never heard.
        let again = *event == Input::Mouse(mouse::Event::ButtonPressed(Button::Left));
        if lets_go && released && is_over && !shell.is_event_captured() {
            way.aimed = false;
            self.tell(Event::Put, shell);
            shell.capture_event();
            return;
        }
        if lets_go || again || is_escape {
            way.ends = true;
            shell.request_redraw();
            if is_escape {
                shell.capture_event();
            }
        } else if way.ends && matches!(event, Input::Window(window::Event::RedrawRequested(_))) {
            (way.ends, way.aimed) = (false, false);
            self.tell(Event::LetGo, shell);
            return;
        }
        let aimed = is_over && !way.ends;
        if aimed != way.aimed {
            way.aimed = aimed;
            self.tell(Event::Over(aimed), shell);
        }
    }
}

#[cfg(test)]
mod tests;
