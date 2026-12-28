//! When a change is over, so that a program has one step to undo.

use std::time::{Duration, Instant};

use iced_core::{Shell, window};

/// When wheel and keys rest for so long, they have done one thing to undo.
const REST: Duration = Duration::from_millis(500);

/// One end for all changes that belong together: a drag, a held key, a word.
#[derive(Default)]
pub(super) struct Ends {
    /// There was a change and no end yet.
    changed: bool,
    /// When wheel and keys have come to rest. The next frame decides it, because it has the time.
    until: Option<Instant>,
}

impl Ends {
    pub fn change(&mut self) {
        self.changed = true;
    }

    /// Wheel or keys go on, so the rest begins anew.
    pub fn wait<Message>(&mut self, shell: &mut Shell<'_, Message>) {
        self.until = None;
        shell.request_redraw();
    }

    /// Sends the end, if there was a change.
    pub fn end<Message: Clone>(
        &mut self,
        on_end: Option<&Message>,
        shell: &mut Shell<'_, Message>,
    ) {
        self.until = None;
        if std::mem::take(&mut self.changed)
            && let Some(on_end) = on_end
        {
            shell.publish(on_end.clone());
        }
    }

    /// Sends the end when wheel and keys have come to rest. To be asked with each frame while
    /// nothing is held.
    pub fn rest<Message: Clone>(
        &mut self,
        frame: &window::Event,
        on_end: Option<&Message>,
        shell: &mut Shell<'_, Message>,
    ) {
        if let window::Event::RedrawRequested(now) = frame
            && self.changed
        {
            let until = *self.until.get_or_insert(*now + REST);
            if *now < until {
                shell.request_redraw_at(until);
            } else {
                self.end(on_end, shell);
            }
        }
    }
}
