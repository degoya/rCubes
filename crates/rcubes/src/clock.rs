//! The time that blocks see between two pictures. In the tests of this crate it stands still.

use std::time::Duration;

use iced_core::Point;
use iced_core::mouse::Button;
use iced_core::mouse::click::Kind;
use iced_core::time::Instant;

#[cfg(not(test))]
pub(crate) fn now() -> Instant {
    Instant::now()
}

/// A click, and whether it makes a double or a triple click with those before it: as near and as soon after
/// it as in iced. That one reads the clock of the machine itself.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Click {
    pub is_double: bool,
    kind: Kind,
    button: Button,
    at: Point,
    time: Instant,
}

impl Click {
    pub fn new(at: Point, button: Button, before: Option<Self>) -> Self {
        let time = now();
        let before = before.filter(|before| {
            before.button == button
                && before.at.distance(at) < 6.0
                && time - before.time <= Duration::from_millis(300)
        });
        // A fourth click makes a double one with the third.
        let kind = match before.map(|before| before.kind) {
            None => Kind::Single,
            Some(Kind::Single | Kind::Triple) => Kind::Double,
            Some(Kind::Double) => Kind::Triple,
        };
        Self {
            is_double: kind == Kind::Double,
            kind,
            button,
            at,
            time,
        }
    }

    #[cfg(any(feature = "code", feature = "rich"))]
    pub fn kind(&self) -> Kind {
        self.kind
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
