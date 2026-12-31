//! Addresses in plain text: what the editor makes a link of while somebody types or
//! pastes - `https://...`, `http://...`, `www....`, `mailto:...` and a mail address. Each is
//! checked by [`url::link`](crate::rich::url::link) as every link, so no other scheme ever is one.
//!
//! An address begins where a word does, ends at a blank, a quote or an angle bracket, and leaves
//! the punctuation and the closing brackets behind it to the sentence.

use std::ops::Range;

use crate::rich::url::{self, looks_like_domain};

/// The longest address looked for, in bytes.
const MAX_ADDRESS: usize = 2 * 1024;

/// How many bytes are looked at for the addresses of one text: a word is read once for each
/// address in it, and its rest once for each beginning of one. Running text takes one to three
/// times its bytes, a word of [`MAX_ADDRESS`] that is a list of some 100 mail addresses 50 times;
/// this has room for 300 of those beside eight times the text.
const ROOM: usize = 32 * 1024 * 1024;
const ROOM_PER_BYTE: usize = 8;

/// What is left of the work on one text; once it is used up, no more addresses are found.
pub(crate) struct Room(usize);

impl Room {
    /// The room for `text`, all its lines together.
    pub(crate) fn of(text: &str) -> Self {
        Self(ROOM.saturating_add(text.len().saturating_mul(ROOM_PER_BYTE)))
    }

    /// Takes `bytes` to be looked at; whether there is room for them.
    fn take(&mut self, bytes: usize) -> bool {
        let left = self.0.checked_sub(bytes);
        self.0 = left.unwrap_or(0);
        left.is_some()
    }
}

/// An address of a text: where it stands and the link it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    pub place: Range<usize>,
    pub target: String,
}

/// Whether an address ends before `c`, whatever it is.
fn ends(c: char) -> bool {
    c.is_whitespace()
        || c.is_control()
        || matches!(
            c,
            '<' | '>'
                | '"'
                | '\\'
                | '`'
                | '{'
                | '}'
                | '|'
                | '^'
                | '\u{ab}'
                | '\u{bb}'
                | '\u{fffc}'
                | '\u{2018}'
                ..='\u{201f}' | '\u{2039}' | '\u{203a}' | '\u{200b}' | '\u{2060}'
        )
}

/// Whether an address may begin behind `before`: not within a word or another address.
fn begins(before: Option<char>) -> bool {
    before.is_none_or(|c| {
        !c.is_alphanumeric()
            && !matches!(c, '.' | '-' | '_' | '/' | '@' | '+' | '%' | '=' | '&' | '#')
    })
}

/// `word` without what belongs to the sentence: punctuation, and closing brackets it did not
/// open.
fn trimmed(mut word: &str) -> &str {
    let count = |bracket: char| word.matches(bracket).count();
    // How many closing brackets there are more than opening ones.
    let mut round = count(')').saturating_sub(count('('));
    let mut square = count(']').saturating_sub(count('['));
    loop {
        let Some(last) = word.chars().next_back() else {
            return word;
        };
        let cut = match last {
            '.' | ',' | ';' | ':' | '!' | '?' | '\'' | '*' | '_' | '\u{2026}' => true,
            ')' if round > 0 => {
                round -= 1;
                true
            }
            ']' if square > 0 => {
                square -= 1;
                true
            }
            _ => false,
        };
        if !cut {
            return word;
        }
        word = &word[..word.len() - last.len_utf8()];
    }
}

/// Whether `text` begins with `start`, whatever the case.
fn starts(text: &str, start: &str) -> bool {
    text.get(..start.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(start))
}

/// The host of what stands behind a scheme.
fn host(rest: &str) -> &str {
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    host.split(':').next().unwrap_or_default()
}

/// The link `word` is as a web address.
fn web(word: &str) -> Option<String> {
    let typed = if starts(word, "www.") {
        // A name behind it, not `www.` alone.
        let named = looks_like_domain(host(word)) && host(word).split('.').count() > 2;
        named.then(|| format!("https://{word}"))?
    } else if starts(word, "https://") || starts(word, "http://") {
        word.to_owned()
    } else {
        return None;
    };
    url::link(&typed)
}

/// The part of `word` that is a mail address: where it begins, and its end in `word`.
fn mail(word: &str) -> Option<Range<usize>> {
    let at = word.find('@')?;
    let local = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '+' | '\'');
    let before = &word[..at];
    let start = before
        .char_indices()
        .rev()
        .take_while(|(_, c)| local(*c))
        .last()
        .map(|(at, _)| at)?;
    let start =
        start + before[start..].len() - before[start..].trim_start_matches(['\'', '.']).len();
    let behind = &word[at + 1..];
    let end = behind
        .find(|c: char| !(c.is_alphanumeric() || matches!(c, '.' | '-')))
        .unwrap_or(behind.len());
    let domain = behind[..end].trim_end_matches(['.', '-']);
    let rest = &behind[domain.len()..];
    let good = start < at
        && !before.ends_with('.')
        && begins(word[..start].chars().next_back())
        && looks_like_domain(domain)
        // `a@bxyz.test@c`, `a@bxyz.test/x`: something else.
        && !rest.starts_with(['@', '/', '_']);
    good.then(|| start..at + 1 + domain.len())
}

/// The first address with a scheme, or `www.`, in `word`.
fn written_out(word: &str, room: &mut Room) -> Option<(Range<usize>, String)> {
    let lowered = word.to_ascii_lowercase();
    let mut first: Option<(Range<usize>, String)> = None;
    for scheme in ["https://", "http://", "www.", "mailto:"] {
        for (at, _) in lowered.match_indices(scheme) {
            if first.as_ref().is_some_and(|(place, _)| place.start <= at) {
                break;
            }
            if !begins(word[..at].chars().next_back()) {
                continue;
            }
            if !room.take(word.len() - at) {
                return first;
            }
            let found = trimmed(&word[at..]);
            let target = if scheme == "mailto:" {
                let behind = found.get(scheme.len()..).unwrap_or_default();
                mail(behind.split('?').next().unwrap_or_default())
                    .filter(|one| one.start == 0)
                    .and_then(|_| url::link(found))
            } else {
                web(found)
            };
            if let Some(target) = target {
                first = Some((at..at + found.len(), target));
                break;
            }
        }
    }
    first
}

/// The first address in `word`, which holds no blank: its place in it and its link.
fn address(word: &str, room: &mut Room) -> Option<(Range<usize>, String)> {
    let written = written_out(word, room);
    let before = written
        .as_ref()
        .map_or(word, |(place, _)| &word[..place.start]);
    if before.contains("://") {
        return written;
    }
    let bare = mail(before).and_then(|place| {
        let target = url::link(&format!("mailto:{}", &word[place.clone()]))?;
        Some((place, target))
    });
    bare.or(written)
}

/// The addresses of `text`, in their order.
#[must_use]
pub fn addresses(text: &str) -> Vec<Address> {
    addresses_within(text, &mut Room::of(text))
}

/// The addresses of `text`, a part of the text `room` is for.
pub(crate) fn addresses_within(text: &str, room: &mut Room) -> Vec<Address> {
    let mut found = Vec::new();
    let mut at = 0;
    for word in text.split(ends) {
        let start = at;
        // Behind the character that ended it.
        at += word.len();
        at += text[at..].chars().next().map_or(0, char::len_utf8);
        let mut from = 0;
        // Several in one word: `a@bxyz.test,c@dxyz.test`.
        while word.len() - from >= 5
            && word.len() - from <= MAX_ADDRESS
            && room.take(word.len() - from)
        {
            let Some((place, target)) = address(&word[from..], room) else {
                break;
            };
            let place = from + place.start..from + place.end;
            from = place.end;
            found.push(Address {
                place: start + place.start..start + place.end,
                target,
            });
        }
    }
    found
}

#[cfg(all(test, feature = "html"))]
#[path = "addresses_tests.rs"]
mod tests;
