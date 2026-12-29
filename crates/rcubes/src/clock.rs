//! The time that blocks see between two pictures. In the tests of this crate it stands still.

#[cfg(not(test))]
pub(crate) fn now() -> iced_core::time::Instant {
    iced_core::time::Instant::now()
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
