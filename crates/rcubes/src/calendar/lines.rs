//! Words over several lines: they break between words and behind a hyphen, never
//! in the middle of one. A word wider than its place, and what the last line has no room for,
//! end in an ellipsis.

use crate::text::{Cut, shorten};

/// `words` in at most `rows` lines of `width`, by `measure`; a line break in them stays one.
pub fn broken(words: &str, width: f32, rows: usize, measure: impl Fn(&str) -> f32) -> String {
    let mut lines: Vec<String> = Vec::new();
    for part in words.split('\n') {
        let mut line = String::new();
        let mut rest = part.trim();
        while !rest.is_empty() {
            if lines.len() + 1 >= rows {
                // The last line takes all that is left, as far as it goes.
                line.push_str(rest);
                break;
            }
            let piece = first_piece(rest);
            let longer = format!("{line}{piece}");
            if line.is_empty() || measure(longer.trim_end()) <= width {
                line = longer;
                rest = &rest[piece.len()..];
            } else {
                lines.push(std::mem::take(&mut line));
            }
        }
        if lines.len() < rows && !line.is_empty() {
            lines.push(line);
        }
    }
    let cut = |line: &String| {
        let line = line.trim_end();
        let short = shorten(line, Cut::End, |words| measure(words) <= width);
        short.unwrap_or_else(|| line.to_owned())
    };
    lines.iter().map(cut).collect::<Vec<_>>().join(
        "
",
    )
}

/// The start of `words` up to where a line may end: with the spaces behind a word, or with its
/// hyphen when letters stand on both sides of it.
fn first_piece(words: &str) -> &str {
    let mut before = ' ';
    let mut all = words.char_indices().peekable();
    while let Some((at, one)) = all.next() {
        let next = all.peek().map(|(_, next)| *next);
        let ends = match (one, next) {
            (_, None) => true,
            (' ', Some(next)) => next != ' ',
            ('-' | '/', Some(next)) => before.is_alphabetic() && next.is_alphabetic(),
            _ => false,
        };
        if ends {
            return &words[..at + one.len_utf8()];
        }
        before = one;
    }
    words
}
