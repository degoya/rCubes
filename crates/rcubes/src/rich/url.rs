//! Which address may be the target of a link.

use std::fmt::Write as _;

/// The longest target, in bytes.
pub const MAX_TARGET_BYTES: usize = 8 * 1024;

/// `href` as the target of a link, or `None` where it may not be one: another scheme than http, https and
/// mailto, such as `javascript:` or `file:`, an address without a host, a control character, more than
/// [`MAX_TARGET_BYTES`], also once it is written out. Tabs and line breaks in it and blanks around it go
/// first, as in a browser, so `java&#9;script:` is still `javascript:`. Blanks and what cannot be seen are
/// written out as `%20`.
#[must_use]
pub fn link(href: &str) -> Option<String> {
    if href.len() > MAX_TARGET_BYTES {
        return None;
    }
    let kept = |c: &char| !matches!(c, '\t' | '\n' | '\r');
    let target = href.trim_matches(|c: char| c <= ' ').chars();
    let target: String = target.filter(kept).collect();
    let (scheme, rest) = target.split_once(':')?;
    let fine = match scheme.to_ascii_lowercase().as_str() {
        "http" | "https" => has_host(rest),
        "mailto" => true,
        _ => false,
    };
    if !fine || target.chars().any(char::is_control) {
        return None;
    }
    let mut out = String::with_capacity(target.len());
    for c in target.chars() {
        if is_unseen(c) {
            let mut bytes = [0; 4];
            for byte in c.encode_utf8(&mut bytes).bytes() {
                let _ = write!(out, "%{byte:02X}");
            }
        } else {
            out.push(c);
        }
    }
    // Written out it may be longer than a link may be.
    (out.len() <= MAX_TARGET_BYTES).then_some(out)
}

/// Whether `c` cannot be seen in an address, or changes how the rest of it is seen.
fn is_unseen(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{feff}' | '\u{fff0}'..='\u{fffb}'
        )
        // Fillers, the signs that choose a form of a letter, and tags.
        || matches!(c, '\u{115f}' | '\u{1160}' | '\u{3164}' | '\u{ffa0}' | '\u{180b}'..='\u{180f}')
        // An empty Braille sign, vowels of Khmer that are not written, shorthand and notes.
        || matches!(c, '\u{2800}' | '\u{17b4}' | '\u{17b5}')
        || matches!(c, '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}')
        || matches!(c, '\u{fe00}'..='\u{fe0f}' | '\u{e0000}'..='\u{e0fff}')
        || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}')
}

/// Whether a host stands behind the scheme of a web address, a user and a port left out. A browser
/// takes `\` for `/`.
fn has_host(rest: &str) -> bool {
    let after = rest.trim_start_matches(['/', '\\']);
    let place = after.split(['/', '\\', '?', '#']).next();
    let place = place.unwrap_or_default().rsplit('@').next();
    let host = place.unwrap_or_default();
    host.starts_with('[')
        || !host
            .split(':')
            .next()
            .unwrap_or_default()
            .trim_end_matches('.')
            .is_empty()
}

/// Two or more labels of letters, digits and dashes, the last one letters only (a top-level
/// domain): `bank.example`, not `2.0` or `e.g`.
pub(crate) fn looks_like_domain(word: &str) -> bool {
    let labels: Vec<&str> = word.split('.').collect();
    let Some(last) = labels.last() else {
        return false;
    };
    labels.len() >= 2
        && labels.iter().all(|label| {
            !label.is_empty() && label.chars().all(|c| c.is_alphanumeric() || c == '-')
        })
        && last.chars().count() >= 2
        && last.chars().all(char::is_alphabetic)
}

#[cfg(all(test, feature = "html"))]
#[path = "url_tests.rs"]
mod tests;
