//! Which hand holds something.

use iced_core::mouse::{self, Button};
use iced_core::touch::{self, Finger};
use iced_core::{Event, window};

use super::held::Held;

/// Whose hand it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hand {
    /// The left button of the mouse.
    Mouse,
    /// One finger on a screen.
    Finger(Finger),
}

impl Hand {
    /// Whether this event ends what the hand holds: it lets go, or the window is no longer the active
    /// one.
    ///
    /// A block that is no longer in the view cannot say that a hand let go of it. A program that may
    /// take one away meanwhile asks this for the events of its window as long as something is held.
    pub fn lets_go(self, event: &Event) -> bool {
        match (event, self) {
            (Event::Window(window::Event::Unfocused), _)
            | (Event::Mouse(mouse::Event::ButtonReleased(Button::Left)), Self::Mouse) => true,
            (
                Event::Touch(
                    touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
                ),
                Self::Finger(finger),
            ) => *id == finger,
            _ => false,
        }
    }
}

/// Who holds what.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Grip {
    /// The hand. Two of them can hold two things at once, and one that lets go says nothing about the
    /// other.
    pub hand: Hand,
    /// The key that the program gave to what is held, else 0.
    pub key: u64,
}

impl Grip {
    pub(crate) fn new(held: Held, key: u64) -> Self {
        Self {
            hand: held.finger().map_or(Hand::Mouse, Hand::Finger),
            key,
        }
    }
}
