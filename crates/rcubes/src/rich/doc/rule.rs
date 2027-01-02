//! The horizontal line: a block of its own without text, `<hr>` in HTML, dashes in
//! the text. It keeps its quote; an alignment it has none. What typing, deleting and
//! the caret do at one is `edit/rule.rs`.

#[cfg(feature = "html")]
use super::html_in::{Around, Reader};
use super::{Block, Kind, Shape};

/// What it is in plain text. Two dashes and a blank would begin a signature in a mail.
pub const DASHES: &str = "----------------------------------------";

impl Block {
    /// A horizontal line in `quote` quotes.
    #[must_use]
    pub fn rule(quote: u8) -> Self {
        Self::new(Shape {
            kind: Kind::Rule,
            quote,
            ..Shape::default()
        })
    }

    /// Whether it is a horizontal line.
    #[must_use]
    pub fn is_rule(&self) -> bool {
        self.shape.kind == Kind::Rule
    }

    /// Whether there is nothing to read or to see in it: no text but blanks, and no line.
    #[must_use]
    pub fn says_nothing(&self) -> bool {
        self.text.trim().is_empty() && !self.is_rule()
    }

    /// An empty paragraph where it is a horizontal line, itself where it is not.
    #[must_use]
    pub fn or_line(self) -> Self {
        if self.is_rule() { self.beside() } else { self }
    }

    /// An empty block to write in beside it: shaped as it, beside a horizontal line a paragraph
    /// in the same quote.
    #[must_use]
    pub fn beside(&self) -> Self {
        if !self.is_rule() {
            return Self::new(self.shape);
        }
        Self::new(Shape {
            quote: self.shape.quote,
            ..Shape::default()
        })
    }
}

#[cfg(feature = "html")]
impl Reader<'_> {
    /// An `hr` where `around` says. In a table's cell, which holds one text, it ends the line.
    pub(super) fn rule(&mut self, around: Around) {
        self.finish();
        if self.whole {
            return;
        }
        let mut rule = Block::rule(around.quote);
        rule.shape.mark = around.mark;
        self.emit(rule);
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "../rule_tests.rs"]
mod tests;
