//! The marks within a line of Markdown: emphasis, code, links, pictures, addresses.

use std::sync::Arc;

use super::super::{Block, Face, Format};

/// The longest words of a link, and its longest address, looked for.
const MAX_LABEL: usize = 300;
const MAX_ADDRESS: usize = 2_048;

/// The marks of an emphasis, the longer first.
const MARKS: [&str; 5] = ["**", "__", "~~", "*", "_"];

/// The format of code.
pub(super) fn mono() -> Format {
    Format {
        face: Face::named("Consolas"),
        ..Format::default()
    }
}

/// Adds `text` to `block`, its marks as formats over `base`; `formats`: else all in `base`. How
/// many runs that made.
pub(super) fn words(block: &mut Block, text: &str, base: &Format, formats: bool) -> usize {
    if !formats {
        block.push(text, base);
        return 1;
    }
    let mut on = [false; MARKS.len()];
    // From here on no mark of its kind closes: not looked for again.
    let mut never = [false; MARKS.len()];
    let mut no_code = false;
    let (mut at, mut plain, mut runs) = (0, 0, 1);
    let mut before = ' ';
    while let Some(c) = text[at..].chars().next() {
        let format = styled(base, on);
        let rest = &text[at..];
        // What stands in the text's place, with how much of it that takes.
        let found: Option<(String, Format, usize)> = match c {
            '\\' => rest[1..]
                .chars()
                .next()
                .filter(char::is_ascii_punctuation)
                .map(|next| (next.to_string(), format.clone(), 2)),
            '`' if !no_code => {
                let marks = rest.len() - rest.trim_start_matches('`').len();
                let inside = &rest[marks..];
                let end = inside.find(&rest[..marks]);
                no_code = end.is_none() && marks == 1;
                // Marks without their like are text, all of them at once.
                if end.is_none_or(|end| end == 0) {
                    before = c;
                    at += marks;
                    continue;
                }
                end.map(|end| {
                    let code = Format {
                        face: mono().face,
                        ..format.clone()
                    };
                    let inside = &inside[..end];
                    let inner = inside
                        .strip_prefix(' ')
                        .and_then(|text| text.strip_suffix(' '));
                    (inner.unwrap_or(inside).to_owned(), code, end + 2 * marks)
                })
            }
            '!' | '[' => linked(rest).map(|(label, target, len)| {
                let link = Format {
                    link: Some(target),
                    ..format.clone()
                };
                (label, link, len)
            }),
            '<' => address(rest).map(|(label, target, len)| {
                let link = Format {
                    link: Some(target),
                    ..format.clone()
                };
                (label, link, len)
            }),
            _ => None,
        };
        if let Some((words, format, len)) = found {
            block.push(&text[plain..at], &styled(base, on));
            block.push(&words, &format);
            runs += 2;
            before = text[..at + len].chars().next_back().unwrap_or(' ');
            at += len;
            plain = at;
            continue;
        }
        let mark = MARKS.iter().position(|mark| rest.starts_with(mark));
        if let Some(mark) = mark {
            let len = MARKS[mark].len();
            let next = rest[len..].chars().next().unwrap_or(' ');
            let word = MARKS[mark].starts_with('_');
            let turns = if on[mark] {
                !before.is_whitespace() && !(word && next.is_alphanumeric())
            } else {
                !never[mark] && !next.is_whitespace() && !(word && before.is_alphanumeric()) && {
                    never[mark] = !closes(&rest[len..], MARKS[mark]);
                    !never[mark]
                }
            };
            if turns {
                block.push(&text[plain..at], &styled(base, on));
                on[mark] = !on[mark];
                runs += 1;
                at += len;
                plain = at;
                continue;
            }
            before = c;
            at += len;
            continue;
        }
        before = c;
        at += c.len_utf8();
    }
    block.push(&text[plain..], &styled(base, on));
    runs
}

fn styled(base: &Format, on: [bool; MARKS.len()]) -> Format {
    Format {
        bold: base.bold || on[0] || on[1],
        strike: base.strike || on[2],
        italic: base.italic || on[3] || on[4],
        ..base.clone()
    }
}

/// Whether `mark` closes somewhere in `text`: behind a letter, not in front of one where it is
/// an underscore, and a single star not as half of two.
fn closes(text: &str, mark: &str) -> bool {
    let word = mark.starts_with('_');
    let single = mark.len() == 1;
    let mut from = 0;
    while let Some(at) = text[from..].find(mark).map(|at| at + from) {
        let after = &text[at + mark.len()..];
        if single && after.starts_with(mark) {
            from = at + 2;
            continue;
        }
        let before = text[..at].chars().next_back().unwrap_or(' ');
        let next = after.chars().next().unwrap_or(' ');
        if !before.is_whitespace() && before != '\\' && !(word && next.is_alphanumeric()) {
            return true;
        }
        from = at + mark.len();
    }
    false
}

/// The words, the address and the length of `[words](address)`, also behind a picture's `!`.
fn linked(text: &str) -> Option<(String, Arc<str>, usize)> {
    let inside = text.strip_prefix('!').unwrap_or(text).strip_prefix('[')?;
    let mut meant = false;
    let label = inside.char_indices().take(MAX_LABEL).find(|(_, c)| {
        let ends = *c == ']' && !meant;
        meant = *c == '\\' && !meant;
        ends
    });
    let label = &inside[..label?.0];
    let address = inside[label.len() + 1..].strip_prefix('(')?;
    // One pair of brackets inside an address belongs to it.
    let mut deep = 0;
    let end = address.char_indices().take(MAX_ADDRESS).find(|(_, c)| {
        deep += match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        };
        deep < 0
    });
    let address = &address[..end?.0];
    let len = text.len() - inside.len() + label.len() + 2 + address.len() + 1;
    // A title behind the address is left out.
    let target = address.trim().split(' ').next().unwrap_or_default();
    let target = target.trim_start_matches('<').trim_end_matches('>');
    let target = crate::rich::url::link(target)?;
    let mut words = String::with_capacity(label.len());
    let mut letters = label.chars().peekable();
    while let Some(c) = letters.next() {
        match c {
            '\\' if letters.peek().is_some_and(char::is_ascii_punctuation) => {
                words.extend(letters.next());
            }
            '*' | '`' => {}
            c => words.push(c),
        }
    }
    let words = if words.trim().is_empty() {
        target.clone()
    } else {
        words
    };
    Some((words, target.into(), len))
}

/// `<https://...>`.
fn address(text: &str) -> Option<(String, Arc<str>, usize)> {
    if !["https://", "http://", "mailto:"]
        .iter()
        .any(|start| text[1..].starts_with(start))
    {
        return None;
    }
    let end = text
        .char_indices()
        .take(MAX_ADDRESS)
        .find(|(_, c)| *c == '>')?;
    let inside = &text[1..end.0];
    let target = crate::rich::url::link(inside)?;
    Some((inside.to_owned(), target.into(), inside.len() + 2))
}
