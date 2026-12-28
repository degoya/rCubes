//! Keeps keys that were meant for something else from answering a question.

use std::time::Duration;

use iced_core::Event;
use iced_core::keyboard::{self, Key, key::Named};
use iced_core::time::Instant;

/// How long the keys have to rest before a question takes one.
pub(crate) const PAUSE: Duration = Duration::from_millis(400);

/// Runs from the opening of a question until the keys have rested once. Each key that comes
/// earlier starts the pause again, so all of a burst is lost, not only its beginning.
#[derive(Debug, Clone, Copy)]
pub(super) struct Guard {
    pub pause: Duration,
    since: Instant,
}

impl Guard {
    pub fn new(pause: Duration, now: Instant) -> Self {
        Self { pause, since: now }
    }

    /// Whether a key that comes `now` was not meant for the question.
    pub fn ignores(&mut self, now: Instant) -> bool {
        let early = now.saturating_duration_since(self.since) < self.pause;
        self.since = now;
        early
    }
}

/// Whether a key could answer a question or lead to an answer. Escape may always leave it.
pub(super) fn answers(event: &Event) -> bool {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return false;
    };
    let answers = match key {
        Key::Character(_) => true,
        Key::Named(named) => matches!(
            named,
            Named::Enter
                | Named::Space
                | Named::Tab
                | Named::ArrowUp
                | Named::ArrowDown
                | Named::ArrowLeft
                | Named::ArrowRight
        ),
        Key::Unidentified => false,
    };
    answers && !modifiers.logo()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burst_is_lost_as_a_whole() {
        let step = Duration::from_millis(150);
        let mut now = Instant::now();
        let mut guard = Guard::new(PAUSE, now);
        assert!(guard.ignores(now), "at once");
        for _ in 0..10 {
            now += step;
            assert!(guard.ignores(now));
        }
        now += PAUSE - Duration::from_millis(1);
        assert!(guard.ignores(now), "nearly");
        now += PAUSE;
        assert!(!guard.ignores(now), "after a pause");
    }
}
