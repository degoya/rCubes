//! Where a text is cut that has too little room. What fits is asked from outside, so this knows
//! neither fonts nor windows.

use unicode_segmentation::UnicodeSegmentation;

/// Which part of a text goes when its room is too small. An ellipsis takes its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Cut {
    /// The end goes: titles and sentences.
    #[default]
    End,
    /// The middle goes: names of files, paths and addresses. The ending of a file stays longest.
    Middle,
    /// The start goes: where the end tells more, or somebody is typing.
    Start,
    /// Runs over several lines, at most this many, and loses its end.
    Lines(u16),
}

/// More characters than this fit into no line, so a longer text is not measured whole.
const MOST: usize = 2000;
/// The longest ending of a file that is taken for one.
const ENDING: usize = 16;

/// The longest form of `text` that `fits`, or `None` when it fits as it is. Cuts only between
/// characters as a person sees them.
pub(crate) fn shorten(text: &str, cut: Cut, mut fits: impl FnMut(&str) -> bool) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    let most = match cut {
        Cut::Lines(lines) => MOST * usize::from(lines.max(1)),
        _ => MOST,
    };
    let starts = |(at, _)| at;
    let heads: Vec<usize> = text
        .grapheme_indices(true)
        .map(starts)
        .take(most + 1)
        .collect();
    if heads.len() <= most && fits(text) {
        return None;
    }
    let tails: Vec<usize> = match cut {
        Cut::Middle | Cut::Start => {
            let from_the_end = text.grapheme_indices(true).rev();
            from_the_end.map(starts).take(most).collect()
        }
        _ => Vec::new(),
    };
    let head = |count: usize| &text[..heads[count]];
    let tail = |count: usize| count.checked_sub(1).map_or("", |last| &text[tails[last]..]);
    let ending = ending(text);
    let short = |count: usize| match cut {
        Cut::End | Cut::Lines(_) => format!("{}\u{2026}", head(count).trim_end()),
        Cut::Start => format!("\u{2026}{}", tail(count).trim_start()),
        Cut::Middle => {
            let behind = (count / 2).max(ending.min(count));
            format!("{}\u{2026}{}", head(count - behind), tail(behind))
        }
    };
    // The most characters that fit, found by halving: the room they need grows with them.
    let (mut good, mut over) = (0, heads.len());
    while over - good > 1 {
        let middle = usize::midpoint(good, over);
        if fits(&short(middle)) {
            good = middle;
        } else {
            over = middle;
        }
    }
    Some(short(good))
}

/// How many characters the ending of a file has, with its dot. 0 without one.
fn ending(name: &str) -> usize {
    let Some(at) = name.rfind('.').filter(|at| *at > 0) else {
        return 0;
    };
    let ending = &name[at..];
    let count = ending.graphemes(true).take(ENDING + 2).count();
    let other = |c: char| c.is_whitespace() || matches!(c, '/' | '\\');
    if (2..=ENDING + 1).contains(&count) && !ending.contains(other) {
        count
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every character is one wide.
    fn to(text: &str, cut: Cut, room: usize) -> String {
        let fits = |part: &str| part.graphemes(true).count() <= room;
        shorten(text, cut, fits).unwrap_or_else(|| text.to_owned())
    }

    #[test]
    fn the_end_goes_only_where_it_does_not_fit() {
        let end = |text, room| to(text, Cut::End, room);
        assert_eq!(end("Jörg", 4), "Jörg");
        assert_eq!(end("Late night coding", 8), "Late ni…");
        assert_eq!(end("Late night coding", 6), "Late…", "no blank before it");
        assert_eq!(end("音楽音楽", 3), "音楽…");
        assert_eq!(end("abc", 0), "…");
        assert_eq!(end("", 0), "");
    }

    #[test]
    fn the_start_goes() {
        assert_eq!(to("Planning", Cut::Start, 8), "Planning");
        assert_eq!(to("Planning", Cut::Start, 4), "…ing");
        assert_eq!(to("a b", Cut::Start, 2), "…b");
        assert_eq!(to("Planning", Cut::Start, 0), "…");
    }

    #[test]
    fn the_middle_goes_and_the_ending_stays() {
        let middle = |text, room| to(text, Cut::Middle, room);
        assert_eq!(middle("a@b.test", 8), "a@b.test");
        assert_eq!(middle("anna@example.test", 11), "anna@….test");
        assert_eq!(middle("abcdefghij", 6), "abc…ij");
        assert_eq!(middle("Minutes of Monday.docx", 9), "Min….docx");
        assert_eq!(middle("Minutes of Monday.docx", 6), "….docx");
        assert_eq!(middle("Minutes of Monday.docx", 3), "…cx");
        assert_eq!(middle("abcdef", 1), "…");
    }

    #[test]
    fn only_the_ending_of_a_file_is_one() {
        assert_eq!(ending("report.tar.gz"), 3);
        for none in [
            "report",
            ".profile",
            "One. Two three",
            "End.",
            "v1.2/notes",
            "a.12345678901234567",
        ] {
            assert_eq!(ending(none), 0, "{none}");
        }
    }

    #[test]
    fn a_character_is_never_split() {
        let one = "äöü-e\u{301}-👨\u{200d}👩\u{200d}👧-文件-x\u{fe0f}-👍🏽-🇩🇪🇫🇷-नि-한";
        let text = one.repeat(3);
        let whole: Vec<&str> = text.graphemes(true).collect();
        for cut in [Cut::End, Cut::Middle, Cut::Start, Cut::Lines(2)] {
            for room in 1..whole.len() {
                let short = to(&text, cut, room);
                let (head, tail) = short.split_once('…').expect("it is cut");
                let (head, tail): (Vec<_>, Vec<_>) = (
                    head.graphemes(true).collect(),
                    tail.graphemes(true).collect(),
                );
                assert!(
                    whole.starts_with(&head) && whole.ends_with(&tail),
                    "{short}"
                );
                assert_eq!(head.len() + tail.len() + 1, room, "{short}");
            }
        }
    }

    #[test]
    fn an_endless_text_is_never_measured_whole() {
        let text = "x".repeat(1_000_000);
        for cut in [Cut::End, Cut::Middle, Cut::Start, Cut::Lines(3)] {
            let mut asked = 0;
            let short = shorten(&text, cut, |part| {
                asked += 1;
                assert!(part.len() < 10_000);
                part.chars().count() <= 100
            });
            assert_eq!(short.map(|short| short.chars().count()), Some(100));
            assert!(asked < 20, "{asked}");
        }
    }
}
