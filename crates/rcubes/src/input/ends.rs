//! When a change is over, so that a program has one step to undo.

use std::time::{Duration, Instant};

use iced_core::{Shell, window};

/// When wheel and keys rest for so long, they have done one thing to undo.
const REST: Duration = Duration::from_millis(500);

/// One end for all changes that belong together: a drag, a held key, a word.
#[derive(Default)]
pub(crate) struct Ends {
    /// There was a change and no end yet.
    changed: bool,
    /// The last turn of the wheel or the last key, while no end has come after it.
    turned: Option<Instant>,
    /// The time of the last frame. In a test it need not be that of the clock.
    frame: Option<Instant>,
    /// When wheel and keys have come to rest, by the time of the frames.
    until: Option<Instant>,
}

impl Ends {
    pub fn change(&mut self) {
        self.changed = true;
    }

    /// There was a change that still has no end.
    pub fn is_open(&self) -> bool {
        self.changed
    }

    /// Wheel or keys go on, so the rest begins anew.
    pub fn wait<Message>(&mut self, shell: &mut Shell<'_, Message>) {
        self.turned = Some(crate::clock::now()).max(self.frame);
        self.until = None;
        shell.request_redraw();
    }

    /// A hand goes on with what wheel or keys began, so there is no pause to wait for.
    #[cfg(feature = "knob")]
    pub fn go_on(&mut self) {
        self.turned = None;
        self.until = None;
    }

    /// Sends the end, if there was a change.
    pub fn end<Message: Clone>(
        &mut self,
        on_end: Option<&Message>,
        shell: &mut Shell<'_, Message>,
    ) {
        self.until = None;
        self.turned = None;
        if std::mem::take(&mut self.changed)
            && let Some(on_end) = on_end
        {
            shell.publish(on_end.clone());
        }
    }

    /// Sends the end when wheel and keys have come to rest. To be asked with each frame.
    pub fn rest<Message: Clone>(
        &mut self,
        frame: &window::Event,
        on_end: Option<&Message>,
        shell: &mut Shell<'_, Message>,
    ) {
        let window::Event::RedrawRequested(now) = frame else {
            return;
        };
        self.frame = Some(*now);
        if let Some(turned) = self.turned
            && self.changed
        {
            // No frame may have come for a while.
            let until = self.until.unwrap_or(*now + REST).min(turned + REST);
            self.until = Some(until);
            if *now < until {
                shell.request_redraw_at(until);
            } else {
                self.end(on_end, shell);
            }
        }
    }
}
