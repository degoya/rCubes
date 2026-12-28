//! What a person cannot see in a text, written out. A name with a mark that turns the direction,
//! `photo<U+202E>gpj.exe`, would show as `photoexe.jpg`.

use std::borrow::Cow;

/// More blanks than this in a row can push the ending of a name out of sight.
const BLANKS: usize = 3;

/// `text` on one line, with everything written out that hides or misleads: marks of direction,
/// controls and characters without a picture as `\u{202e}`, line breaks and tabs as `\n` and `\t`,
/// and a long row of blanks as one `\u{20}`. What joins an emoji or the letters of a script stays.
/// Borrowed when there is nothing to show.
pub fn reveal(text: &str) -> Cow<'_, str> {
    write_out(text, false)
}

/// As [`reveal`], for text that may run over lines: its breaks, tabs, blanks and soft hyphens
/// stay.
pub fn reveal_lines(text: &str) -> Cow<'_, str> {
    write_out(text, true)
}

fn write_out(text: &str, lines: bool) -> Cow<'_, str> {
    let wide = |c: char| !lines && c.is_whitespace();
    let mut row = 0;
    let suspect = text.chars().any(|c| {
        row = if wide(c) { row + 1 } else { 0 };
        row > BLANKS || invisible(c)
    });
    if !suspect {
        return Cow::Borrowed(text);
    }
    let chars: Vec<char> = text.chars().collect();
    let mut shown = String::with_capacity(text.len() + 16);
    let mut at = 0;
    while let Some(&c) = chars.get(at) {
        let blank = |c: &&char| wide(**c) && !invisible(**c);
        let blanks = chars[at..].iter().take_while(blank).count();
        if blanks > BLANKS {
            shown.push_str("\\u{20}");
            at += blanks;
            continue;
        }
        let flag = flag(&chars[at..]);
        if flag > 0 {
            shown.extend(&chars[at..at + flag]);
            at += flag;
            continue;
        }
        if !hides(&chars, at, lines) {
            shown.push(c);
        } else if matches!(c, '\r' | '\n' | '\t') {
            shown.extend(c.escape_default());
        } else {
            shown.extend(c.escape_unicode());
        }
        at += 1;
    }
    if shown == text {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(shown)
    }
}

/// How many characters the flag at the start has that is made of a black flag and tags, such as
/// that of Scotland. 0 when there is none.
fn flag(chars: &[char]) -> usize {
    let Some(('\u{1f3f4}', tags)) = chars.split_first() else {
        return 0;
    };
    let letter = |c: &&char| matches!(c, '\u{e0030}'..='\u{e0039}' | '\u{e0061}'..='\u{e007a}');
    let count = tags.iter().take_while(letter).count();
    if (3..=6).contains(&count) && tags.get(count) == Some(&'\u{e007f}') {
        count + 2
    } else {
        0
    }
}

/// Whether the character at `at` has to be written out where it stands.
fn hides(chars: &[char], at: usize, lines: bool) -> bool {
    let c = chars[at];
    if !invisible(c) || (lines && matches!(c, '\r' | '\n' | '\t' | '\u{ad}')) {
        return false;
    }
    if matches!(c, '\u{200c}' | '\u{200d}') {
        let joins =
            |near: Option<&char>| near.is_some_and(|&near| !near.is_ascii() && !invisible(near));
        let before = at.checked_sub(1).and_then(|before| chars.get(before));
        return !(joins(before) && joins(chars.get(at + 1)));
    }
    true
}

/// Whether `c` shows as nothing, or changes how the text around it shows: controls, everything of
/// Unicode's category Cf, the separators of lines, and letters without a picture.
fn invisible(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{ad}'
                | '\u{34f}'
                | '\u{600}'..='\u{605}'
                | '\u{61c}'
                | '\u{6dd}'
                | '\u{70f}'
                | '\u{890}'..='\u{891}'
                | '\u{8e2}'
                | '\u{115f}'..='\u{1160}'
                | '\u{180e}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{2800}'
                | '\u{3164}'
                | '\u{feff}'
                | '\u{ffa0}'
                | '\u{fff9}'..='\u{fffb}'
                | '\u{110bd}'
                | '\u{110cd}'
                | '\u{13430}'..='\u{1343f}'
                | '\u{1bca0}'..='\u{1bca3}'
                | '\u{1d173}'..='\u{1d17a}'
                | '\u{e0001}'
                | '\u{e0020}'..='\u{e007f}'
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turned_ending_is_seen() {
        assert_eq!(reveal("photo\u{202e}gpj.exe"), "photo\\u{202e}gpj.exe");
    }

    #[test]
    fn every_invisible_character_is_written_out() {
        for c in "\u{202a}\u{202b}\u{202c}\u{202d}\u{202e}\u{2066}\u{2067}\u{2068}\u{2069}\u{200e}\
            \u{200f}\u{61c}\u{200b}\u{feff}\u{ad}\u{2060}\u{2028}\u{2029}\u{2800}\u{3164}\u{e0001}\
            \u{e0041}\u{7}\u{1b}\u{85}"
            .chars()
        {
            let shown = format!("a{}b", c.escape_unicode());
            assert_eq!(reveal(&format!("a{c}b")), shown);
        }
        assert_eq!(reveal("a\nb\tc\rd"), "a\\nb\\tc\\rd");
    }

    #[test]
    fn a_long_row_of_blanks_does_not_push_the_ending_away() {
        for blank in [" ", "\u{a0}", "\u{3000}", " \u{2003}"] {
            let name = format!("bill.pdf{}.exe", blank.repeat(40));
            assert_eq!(reveal(&name), "bill.pdf\\u{20}.exe");
        }
        assert_eq!(
            reveal(&format!(
                "a.pdf{}\u{200b}{}.exe",
                " ".repeat(9),
                " ".repeat(9)
            )),
            "a.pdf\\u{20}\\u{200b}\\u{20}.exe"
        );
    }

    #[test]
    fn what_hides_nothing_is_borrowed() {
        for text in [
            "plain.txt",
            "ä文.txt",
            "two  blanks",
            "👨\u{200d}👩\u{200d}👧.png",
            "❤\u{fe0f}\u{200d}🔥",
            "🏴\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}.png",
            "می\u{200c}خواهم.txt",
        ] {
            assert!(matches!(reveal(text), Cow::Borrowed(_)), "{text}");
        }
    }

    #[test]
    fn a_joiner_that_joins_nothing_is_written_out() {
        assert_eq!(reveal("a\u{200d}b"), "a\\u{200d}b");
        assert_eq!(reveal("\u{200c}م"), "\\u{200c}م");
        assert_eq!(reveal("م\u{200d}\u{202e}"), "م\\u{200d}\\u{202e}");
    }

    #[test]
    fn a_message_keeps_its_lines() {
        let text = "one\n    two\tthree\r\nfo\u{ad}ur";
        assert!(matches!(reveal_lines(text), Cow::Borrowed(_)));
        assert_eq!(reveal_lines("one\n\u{202e}two"), "one\n\\u{202e}two");
    }
}
