//! The time that blocks see between two pictures. In the tests of this crate it stands still.

use std::time::Duration;

use iced_core::Point;
use iced_core::mouse::Button;
use iced_core::time::Instant;

#[cfg(not(test))]
pub(crate) fn now() -> Instant {
    Instant::now()
}

/// A click, and whether it makes a double click with the one before it: as near and as soon after
/// it as in iced. That one reads the clock of the machine itself.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Click {
    pub is_double: bool,
    button: Button,
    at: Point,
    time: Instant,
}

impl Click {
    pub fn new(at: Point, button: Button, before: Option<Self>) -> Self {
        let time = now();
        // A third click makes none with the second, but a fourth does with the third.
        let is_double = before.is_some_and(|before| {
            !before.is_double
                && before.button == button
                && before.at.distance(at) < 6.0
                && time - before.time <= Duration::from_millis(300)
        });
        Self {
            is_double,
            button,
            at,
            time,
        }
    }
}

#[cfg(test)]
pub(crate) use posed::{now, pass};

/// Each test has its own thread, and so its own clock.
#[cfg(test)]
mod posed {
    use std::cell::Cell;
    use std::time::Duration;

    use iced_core::time::Instant;

    thread_local! {
        static NOW: Cell<Instant> = Cell::new(Instant::now());
    }

    pub(crate) fn now() -> Instant {
        NOW.get()
    }

    /// Moves the clock on.
    pub(crate) fn pass(time: Duration) {
        NOW.set(NOW.get() + time);
    }
}
