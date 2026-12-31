//! A right click that gives the keyboard to a text field takes it from what had it.
//!
//! iced has that only for the left button: each control gives the keyboard up by itself when a click goes
//! elsewhere. With the right one most keep it, and that is right as long as nobody else takes it.

use std::any::Any;

use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation};
use iced_core::{Event, Rectangle, mouse};

use super::walk::Run;

/// Which of all that can have the keyboard had it before the click.
pub(super) struct One(Vec<usize>);

impl One {
    pub fn before(event: &Event, run: Run<'_>) -> Option<Self> {
        let right = mouse::Event::ButtonPressed(mouse::Button::Right);
        (*event == Event::Mouse(right)).then(|| Self(focused(run)))
    }

    /// Only the new one keeps it. Says whether another one has lost it.
    pub fn after(self, run: Run<'_>) -> bool {
        if self.0.is_empty() {
            return false;
        }
        let now = focused(run);
        let more = now.iter().any(|at| !self.0.contains(at));
        let loses = more && now.iter().any(|at| self.0.contains(at));
        if loses {
            let mut every = Every {
                at: 0,
                each: |at, state: &mut dyn Focusable| {
                    if self.0.contains(&at) {
                        state.unfocus();
                    }
                },
            };
            run(&mut every);
        }
        loses
    }
}

/// Asks everything that says when it is left whether it has the keyboard now, because the window is about to
/// give that to something else. It is `true` for whoever hears of it.
#[derive(Default)]
pub(crate) struct Ask(pub bool);

impl Operation for Ask {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        if let Some(Self(asks)) = state.downcast_mut() {
            *asks = true;
        }
    }
}

fn focused(run: Run<'_>) -> Vec<usize> {
    let mut found = Vec::new();
    let mut every = Every {
        at: 0,
        each: |at, state: &mut dyn Focusable| {
            if state.is_focused() {
                found.push(at);
            }
        },
    };
    run(&mut every);
    found
}

struct Every<F> {
    at: usize,
    each: F,
}

impl<F: FnMut(usize, &mut dyn Focusable) + Send> Operation for Every<F> {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        (self.each)(self.at, state);
        self.at += 1;
    }
}
