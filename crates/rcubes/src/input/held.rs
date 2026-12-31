//! A hand that holds something and moves it: the mouse, or one finger.

use iced_core::mouse::{self, Button, Cursor};
use iced_core::touch::{self, Finger};
use iced_core::{Event, Point, Vector, window};

use super::drag::of_finger;

/// Who holds it, from the press on.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Held {
    /// The finger, and the way from where its events are to where that is in here. None is the
    /// mouse.
    finger: Option<(Finger, Vector)>,
}

/// What an event means for what is held.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Next {
    Moved(Point),
    /// It was let go, or the window is no longer the active one.
    Gone,
    /// It has nothing to do with it.
    Other,
}

impl Held {
    /// The one that begins with this press at `at`, if it is one.
    pub fn from(event: &Event, at: Point) -> Option<Self> {
        let finger = match event {
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => None,
            Event::Touch(event @ touch::Event::FingerPressed { .. }) => {
                let (id, there) = of_finger(event);
                Some((id, at - there))
            }
            _ => return None,
        };
        Some(Self { finger })
    }

    /// The finger, or none for the mouse.
    pub fn finger(self) -> Option<Finger> {
        self.finger.map(|(finger, _)| finger)
    }

    pub fn next(self, event: &Event, cursor: Cursor) -> Next {
        match (event, self.finger) {
            (Event::Window(window::Event::Unfocused), _)
            | (Event::Mouse(mouse::Event::ButtonReleased(Button::Left)), None) => Next::Gone,
            (Event::Mouse(mouse::Event::CursorMoved { .. }), None) => {
                cursor.land().position().map_or(Next::Other, Next::Moved)
            }
            (Event::Touch(event), Some((finger, way))) => match of_finger(event) {
                (id, _) if id != finger => Next::Other,
                (_, at) if matches!(event, touch::Event::FingerMoved { .. }) => {
                    Next::Moved(at + way)
                }
                _ => Next::Gone,
            },
            _ => Next::Other,
        }
    }
}
