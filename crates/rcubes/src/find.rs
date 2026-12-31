//! Finding and replacing in a text that somebody writes: what is looked for, and a bar for it.
//!
//! [`Find`] says what, the text looks for it, and [`find_bar`] asks for it. It needs the feature `code`, for
//! a `code::Code`, or `rich`, for a `rich::Rich`.

mod bar;
#[cfg(test)]
mod tests;

use std::ops::Range;

use crate::focus::small;

pub use bar::{Event, FindBar, Words, find_bar};

/// What is looked for, letter by letter and within a line.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Find {
    /// As somebody typed it. Nothing finds nothing.
    pub text: String,
    /// Capital letters count.
    pub case: bool,
    /// Only whole words.
    pub words: bool,
}

pub(crate) fn is_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

impl Find {
    /// This text, whatever its capital letters and also within words.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    /// Where it stands in a line, in order and never one over another.
    pub fn places(&self, line: &str) -> Vec<Range<usize>> {
        let mut found: Vec<Range<usize>> = Vec::new();
        let mut from = 0;
        while let Some(place) = self.first(line, from) {
            from = place.end;
            found.push(place);
        }
        found
    }

    /// The first one that begins at this byte or later.
    pub(crate) fn first(&self, line: &str, mut from: usize) -> Option<Range<usize>> {
        if self.text.is_empty() {
            return None;
        }
        loop {
            let place = self.next(line, from)?;
            let before = line[..place.start].chars().next_back();
            let after = line[place.end..].chars().next();
            if !self.words || !before.into_iter().chain(after).any(is_word) {
                return Some(place);
            }
            from = place.start + line[place.start..].chars().next()?.len_utf8();
        }
    }

    fn next(&self, line: &str, from: usize) -> Option<Range<usize>> {
        let rest = line.get(from..)?;
        if self.case {
            let at = from + rest.find(&self.text)?;
            return Some(at..at + self.text.len());
        }
        if line.is_ascii() && self.text.is_ascii() {
            // Most lines, and many times faster.
            let (letters, wanted) = (rest.as_bytes(), self.text.as_bytes());
            let mut parts = letters.windows(wanted.len());
            let at = from + parts.position(|part| part.eq_ignore_ascii_case(wanted))?;
            return Some(at..at + wanted.len());
        }
        let same = |one, two| one == two || small(one).unwrap_or(one) == small(two).unwrap_or(two);
        rest.char_indices().find_map(|(at, _)| {
            let mut letters = rest[at..].chars();
            let mut long = 0;
            for wanted in self.text.chars() {
                let letter = letters.next().filter(|letter| same(*letter, wanted))?;
                long += letter.len_utf8();
            }
            Some(from + at..from + at + long)
        })
    }
}
