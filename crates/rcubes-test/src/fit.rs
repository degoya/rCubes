//! Finds text that nobody can read: squeezed, cut off, outside the window or below other text.
//!
//! It asks two witnesses. The widgets say where their texts are ([`layout`]), also for what lies
//! outside the window and is never drawn. The renderer says what it was told to draw ([`drawn`]),
//! with the real letters, size, lines and clipping, so nothing about the font has to be guessed.

mod drawn;
mod layout;
#[cfg(test)]
mod tests;

use iced_core::{Rectangle, Size, Theme};

use crate::Rig;
use layout::{Layout, Pane, Scroll};

/// The scales of screens that every window is checked at: 100, 150 and 200 percent.
pub const SCALES: [f32; 3] = [1.0, 1.5, 2.0];

/// Rounding between a layout and the letters.
const SLACK: f32 = 1.5;
/// A window is looked at in so many steps while it is scrolled, and at its end.
const STEPS: u16 = 20;

impl<App, Message: Send + 'static> Rig<App, Message> {
    /// The texts of the window that cannot be read, one line for each. Everything that scrolls is
    /// scrolled through and stands at its start afterwards.
    ///
    /// Not seen are: the words of a longer value or placeholder in a field, a text editor, text in
    /// pictures, text that a picture or a drawing covers, letters that no font has, and text that
    /// lies below an opaque area, because a menu does that on purpose.
    pub fn misfits(&mut self, theme: &Theme) -> Vec<String> {
        let mut found = Vec::new();
        for step in 0..=STEPS {
            let mut scroll = Scroll::to(step, STEPS);
            self.operate(&mut scroll);
            self.frame();
            for fault in self.look(theme) {
                if !found.contains(&fault) {
                    found.push(fault);
                }
            }
            if !scroll.goes_on {
                break;
            }
        }
        self.operate(&mut Scroll::to(0, STEPS));
        self.frame();
        found
    }

    /// [`Rig::misfits`] for windows of these sizes in dots, each at all [`SCALES`]. At 200 percent
    /// a window of 1280 dots has only 640 points to lay out its texts. The window has its old size
    /// afterwards.
    pub fn misfits_in(&mut self, theme: &Theme, windows: &[(f32, f32)]) -> Vec<String> {
        let old = self.size();
        let mut found = Vec::new();
        for (width, height) in windows {
            for scale in SCALES {
                self.resize((width / scale, height / scale));
                let faults = self.misfits(theme).into_iter();
                let percent = scale * 100.0;
                found.extend(
                    faults.map(|fault| format!("{width} x {height} at {percent} %: {fault}")),
                );
            }
        }
        self.resize(old);
        found
    }

    /// How bold a text is drawn: 400 for the usual, 700 for bold, `None` when it is not drawn. It is what
    /// the program asks for, also when no font has such letters.
    pub fn weight(&mut self, theme: &Theme, wanted: &str) -> Option<u16> {
        let (texts, _) = self.draw(theme, |renderer, _| drawn::read(renderer));
        let found = texts.iter().find(|one| one.text == wanted);
        found.map(|one| one.weight)
    }

    fn look(&mut self, theme: &Theme) -> Vec<String> {
        let mut layout = Layout::new(self.size());
        self.operate(&mut layout);
        let (texts, covers) = self.draw(theme, |renderer, _| drawn::read(renderer));

        let mut faults = Vec::new();
        for (at, one) in texts.iter().enumerate() {
            let in_field = layout
                .fields
                .iter()
                .any(|(place, value)| value == &one.text && place.intersects(&one.place));
            if !in_field && let Some(what) = one.fault(&layout.panes) {
                faults.push((one.text.clone(), what));
            }
            for other in &texts[at + 1..] {
                if one.is_below(other, &covers) {
                    let what = format!("lies on another text, {:?}", other.text);
                    faults.push((one.text.clone(), what));
                }
            }
        }
        // What is partly outside was drawn, and named above.
        for (text, what) in layout.outside {
            if !faults.iter().any(|(other, _)| *other == text) {
                faults.push((text, what));
            }
        }
        let lines = faults
            .into_iter()
            .map(|(text, what)| format!("{text:?} {what}"));
        lines.collect()
    }
}

/// `124 x 20 at 8, 16`, for messages.
fn place(area: Rectangle) -> String {
    let Rectangle {
        x,
        y,
        width,
        height,
    } = area;
    format!("{width:.0} x {height:.0} at {x:.0}, {y:.0}")
}

fn is_empty(size: Size) -> bool {
    size.width < 1.0 || size.height < 1.0
}
