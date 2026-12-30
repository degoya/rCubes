//! Every letter is one wide here.

use crate::calendar::lines::broken;

fn lines(words: &str, width: f32, rows: usize) -> Vec<String> {
    let long = |part: &str| f32::from(u16::try_from(part.chars().count()).expect("short"));
    let all = broken(words, width, rows, long);
    all.split('\n').map(str::to_owned).collect()
}

#[test]
fn words_break_between_words_only() {
    assert_eq!(
        lines("Projektplanung\nBesprechungsraum im zweiten Stock", 11.0, 6),
        [
            "Projektpla\u{2026}",
            "Besprechun\u{2026}",
            "im zweiten",
            "Stock"
        ]
    );
    assert_eq!(
        lines("Baubesprechung\nRaum 2", 20.0, 4),
        ["Baubesprechung", "Raum 2"]
    );
    assert_eq!(lines("E-Mail-Versand", 8.0, 3), ["E-Mail-", "Versand"]);
    // No line ends in the middle of a number or a date.
    assert_eq!(lines("Plan 2026-27", 8.0, 3), ["Plan", "2026-27"]);
}

#[test]
fn what_has_no_room_is_shortened() {
    let text = "Vorstellung der Entw\u{fc}rfe f\u{fc}r den Neubau";
    assert_eq!(
        lines(text, 12.0, 2),
        ["Vorstellung", "der Entw\u{fc}rf\u{2026}"]
    );
    assert_eq!(lines("Training\nTurnhalle", 12.0, 1), ["Training"]);
    assert_eq!(lines("", 12.0, 2), [""]);
    assert_eq!(lines("  \n Ort ", 12.0, 2), ["Ort"]);
    // Narrower than any letter: it ends, and nothing is lost but the words.
    assert_eq!(lines("ab cd", 0.0, 3), ["\u{2026}", "\u{2026}"]);
}
