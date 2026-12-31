//! What the font dialog changes in one step: the nine formats of a letter at once,
//! each only where it was chosen. What the chosen words have is read the same way.

use super::{Editor, Switch};
use crate::rich::doc::{Color, Face, Format, Script};

/// The formats of letters; `None`: left as it is, or read: the words have several. A value of
/// `Some(None)` is the text's own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Letters {
    /// The font.
    pub face: Option<Option<Face>>,
    /// The size.
    pub size: Option<Option<u16>>,
    /// Bold or not.
    pub bold: Option<bool>,
    /// Slanted or not.
    pub italic: Option<bool>,
    /// Underlined or not.
    pub underline: Option<bool>,
    /// Struck through or not.
    pub strike: Option<bool>,
    /// Above or below the line.
    pub script: Option<Option<Script>>,
    /// The colour of the letters.
    pub color: Option<Option<Color>>,
    /// The colour behind them.
    pub highlight: Option<Option<Color>>,
}

impl Letters {
    /// Whether `switch` is on; `None`: here so and there so.
    #[must_use]
    pub fn switch(&self, switch: Switch) -> Option<bool> {
        match switch {
            Switch::Bold => self.bold,
            Switch::Italic => self.italic,
            Switch::Underline => self.underline,
            Switch::Strike => self.strike,
            Switch::Super => self.script.map(|script| script == Some(Script::Super)),
            Switch::Sub => self.script.map(|script| script == Some(Script::Sub)),
        }
    }

    /// Turns `switch` on or off.
    pub fn turn(&mut self, switch: Switch, on: bool) {
        *match switch {
            Switch::Bold => &mut self.bold,
            Switch::Italic => &mut self.italic,
            Switch::Underline => &mut self.underline,
            Switch::Strike => &mut self.strike,
            Switch::Super => return self.raise(Script::Super, on),
            Switch::Sub => return self.raise(Script::Sub, on),
        } = Some(on);
    }

    /// Above the line or below it, one of the two; off is on the line.
    fn raise(&mut self, script: Script, on: bool) {
        self.script = Some(on.then_some(script));
    }

    /// These, and those of `under` where there is none here.
    #[must_use]
    pub fn over(self, under: Self) -> Self {
        Self {
            face: self.face.or(under.face),
            size: self.size.or(under.size),
            bold: self.bold.or(under.bold),
            italic: self.italic.or(under.italic),
            underline: self.underline.or(under.underline),
            strike: self.strike.or(under.strike),
            script: self.script.or(under.script),
            color: self.color.or(under.color),
            highlight: self.highlight.or(under.highlight),
        }
    }

    pub(super) fn set(self, format: &mut Format) {
        format.face = self.face.unwrap_or(format.face);
        format.size = self.size.unwrap_or(format.size);
        format.bold = self.bold.unwrap_or(format.bold);
        format.italic = self.italic.unwrap_or(format.italic);
        format.underline = self.underline.unwrap_or(format.underline);
        format.strike = self.strike.unwrap_or(format.strike);
        format.script = self.script.unwrap_or(format.script);
        format.color = self.color.unwrap_or(format.color);
        format.highlight = self.highlight.unwrap_or(format.highlight);
    }
}

impl Editor {
    /// What all of the chosen words have, or what is typed next.
    #[must_use]
    pub fn letters(&self) -> Letters {
        Letters {
            face: self.shared(|format| format.face),
            size: self.shared(|format| format.size),
            bold: self.shared(|format| format.bold),
            italic: self.shared(|format| format.italic),
            underline: self.shared(|format| format.underline),
            strike: self.shared(|format| format.strike),
            script: self.shared(|format| format.script),
            color: self.shared(|format| format.color),
            highlight: self.shared(|format| format.highlight),
        }
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "../font_tests.rs"]
mod tests;
