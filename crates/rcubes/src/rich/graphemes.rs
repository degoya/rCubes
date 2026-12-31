//! Where a grapheme and a word end: what the caret steps over and one Backspace
//! deletes. The rules are Unicode's (UAX 29), taken from the segmentation iced itself edits its
//! fields with ([`Value`]); only a short piece around the place is segmented, so a step costs
//! the same in a long paragraph. The one file of the document's side that names iced.

use iced_widget::text_input::Value;

use super::doc::starts;

/// The end of the grapheme that starts at `at`.
#[must_use]
pub fn next(text: &str, at: usize) -> usize {
    let mut rest = text[at..].char_indices();
    if rest.next().is_none() {
        return text.len();
    }
    let end = rest
        .find(|(_, c)| starts(*c))
        .map_or(text.len(), |(len, _)| at + len);
    let piece = &text[at..end];
    if piece.chars().nth(1).is_none() {
        return end;
    }
    at + Value::new(piece).until(1).to_string().len()
}

/// The start of the grapheme that ends at `at`.
#[must_use]
pub fn previous(text: &str, at: usize) -> usize {
    let start = text[..at]
        .char_indices()
        .rev()
        .find(|(_, c)| starts(*c))
        .map_or(0, |(start, _)| start);
    let piece = &text[start..at];
    if piece.chars().nth(1).is_none() {
        return start;
    }
    let graphemes = Value::new(piece);
    let last = graphemes.len().saturating_sub(1);
    start + graphemes.until(last).to_string().len()
}

/// `at` when it stands between two graphemes, else the end of the one it stands in.
#[must_use]
pub fn snap(text: &str, at: usize) -> usize {
    let mut at = at.min(text.len());
    while !text.is_char_boundary(at) {
        at += 1;
    }
    if at == 0 || at == text.len() || text[at..].starts_with(starts) {
        return at;
    }
    let mut step = text[..at]
        .char_indices()
        .rev()
        .find(|(_, c)| starts(*c))
        .map_or(0, |(start, _)| start);
    while step < at {
        step = next(text, step);
    }
    step
}

/// What a word motion stops between.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Blank,
    Word,
    Mark,
}

/// The class of the character at `at`; an apostrophe between two letters belongs to the word.
fn class(text: &str, at: usize) -> Class {
    let Some(c) = text[at..].chars().next() else {
        return Class::Blank;
    };
    let letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    if c.is_whitespace() {
        Class::Blank
    } else if c.is_alphanumeric()
        || c == '_'
        || (!c.is_ascii() && !starts(c) && c > '\u{2ff}' && c < '\u{370}')
        || (matches!(c, '\'' | '\u{2019}')
            && letter(text[..at].chars().next_back())
            && letter(text[at + c.len_utf8()..].chars().next()))
    {
        Class::Word
    } else {
        Class::Mark
    }
}

/// The start of the next word, as Ctrl+Right goes on Windows: past this one and the blanks.
#[must_use]
pub fn next_word(text: &str, at: usize) -> usize {
    let mut at = at;
    let here = class(text, at);
    while at < text.len() && here != Class::Blank && class(text, at) == here {
        at = next(text, at);
    }
    while at < text.len() && class(text, at) == Class::Blank {
        at = next(text, at);
    }
    at
}

/// The start of this word, or of the one before, as Ctrl+Left goes.
#[must_use]
pub fn previous_word(text: &str, at: usize) -> usize {
    let mut at = at;
    while at > 0 && class(text, previous(text, at)) == Class::Blank {
        at = previous(text, at);
    }
    if at == 0 {
        return 0;
    }
    let here = class(text, previous(text, at));
    while at > 0 && class(text, previous(text, at)) == here {
        at = previous(text, at);
    }
    at
}

/// The word around `at`, what a double click chooses; the one before it at a word's end.
#[must_use]
pub fn word_at(text: &str, at: usize) -> std::ops::Range<usize> {
    let mut at = at;
    if at > 0 && class(text, at) != Class::Word {
        let before = previous(text, at);
        if at == text.len() || class(text, before) == Class::Word {
            at = before;
        }
    }
    let here = class(text, at);
    let (mut start, mut end) = (at, at);
    while start > 0 && class(text, previous(text, start)) == here {
        start = previous(text, start);
    }
    while end < text.len() && class(text, end) == here {
        end = next(text, end);
    }
    start..end
}

#[cfg(all(test, feature = "html"))]
#[path = "graphemes_tests.rs"]
mod tests;
