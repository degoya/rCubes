//! What stands for a person whose picture is not there. Nothing here draws.
//!
//! fixed-colour: these are the colours that names get, moved for each theme

use unicode_segmentation::UnicodeSegmentation;

use crate::theme::Rgb;

/// One colour for each part of the names, far enough from each other to tell them apart at a glance.
const COLORS: [Rgb; 10] = [
    Rgb([0xc0, 0x39, 0x2b]),
    Rgb([0xb8, 0x5c, 0x00]),
    Rgb([0x8a, 0x72, 0x00]),
    Rgb([0x4f, 0x7d, 0x1c]),
    Rgb([0x12, 0x80, 0x5c]),
    Rgb([0x0f, 0x7c, 0x8f]),
    Rgb([0x2a, 0x6f, 0xc4]),
    Rgb([0x5b, 0x5b, 0xd6]),
    Rgb([0x8e, 0x4e, 0xc6]),
    Rgb([0xc2, 0x39, 0x8b]),
];

/// The words of a name that count: those with a letter or a digit, without what stands in brackets behind the
/// first one, such as a company or a nickname. A bracket that nobody closes ends the name.
fn words(name: &str) -> impl Iterator<Item = &str> {
    let mut closing = None;
    let words = name.split_whitespace().enumerate();
    let words = words.filter(move |(nth, word)| {
        if *nth > 0 && closing.is_none() {
            closing = match word.chars().next() {
                Some('(') => Some(')'),
                Some('[') => Some(']'),
                Some('<') => Some('>'),
                _ => None,
            };
        }
        let counts = closing.is_none();
        if closing.is_some_and(|sign| word.contains(sign)) {
            closing = None;
        }
        counts
    });
    words
        .map(|(_, word)| word)
        .filter(|word| first(word).is_some())
}

/// The first sign that somebody would write alone, a letter with all its marks.
fn first(word: &str) -> Option<&str> {
    let mut signs = word.graphemes(true);
    signs.find(|sign| sign.starts_with(char::is_alphanumeric) && !sign.contains('\u{20e3}'))
}

/// Whether two of these beside each other are two letters and nothing else. In Chinese one sign is a whole
/// word, Arabic letters would join into another word, and other scripts have no capital letters.
fn stands_beside(sign: &str) -> bool {
    sign.chars().next().is_some_and(|letter| {
        let has_capital = letter.is_lowercase() || letter.is_uppercase();
        letter.is_ascii_digit() || (has_capital && !is_georgian(letter))
    })
}

/// Few fonts have the capital letters of Georgian, and nobody writes a name with them.
fn is_georgian(letter: char) -> bool {
    matches!(letter, '\u{10a0}'..='\u{10ff}' | '\u{1c90}'..='\u{1cbf}')
}

/// The capital letter, where it is one. An ß stays what it is and does not become two.
fn capital(letter: char) -> char {
    let mut all = letter.to_uppercase();
    match (all.next(), all.next()) {
        (Some(one), None) if !is_georgian(letter) => one,
        _ => letter,
    }
}

/// The letters that stand for a name: the first ones of its first and its last word, in capitals. "Mia van
/// Example (Garden)" and "Mia (Mimi) Example" are ME, and a single word has one letter.
///
/// It takes the bare name. With a title in front, such as "Dr. Mia Example", it is DE.
///
/// Emoji and signs are passed over. In scripts without capital letters, such as Chinese and Arabic, it is one
/// letter only. A name without letters and digits gives an empty text.
pub fn initials(name: &str) -> String {
    let mut words = words(name).filter_map(first);
    let Some(one) = words.next() else {
        return String::new();
    };
    let last = words
        .last()
        .filter(|last| stands_beside(one) && stands_beside(last));
    let signs = [Some(one), last].into_iter().flatten();
    signs.flat_map(str::chars).map(capital).collect()
}

/// The colour that belongs to a name, or `None` for a name without [`initials`].
///
/// The same characters give the same one in every run, on every system and in every version of a program.
/// Further spaces change nothing, but all else does: capital letters, a title, a company in brackets, and an é
/// that is one character here and two there. A program with names from several sources brings them into one form
/// first. Two names may have the same colour.
pub fn color(name: &str) -> Option<Rgb> {
    words(name).next()?;
    // FNV-1a, which is fixed for good. The hashers of the standard library may change.
    let mut sum = 0xcbf2_9ce4_8422_2325_u64;
    let mut count = |byte: u8| sum = (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    for (nth, word) in name.split_whitespace().enumerate() {
        if nth > 0 {
            count(b' ');
        }
        word.bytes().for_each(&mut count);
    }
    // It mixes the last letters too little for names that differ only there, so this does it once more.
    sum = (sum ^ (sum >> 33)).wrapping_mul(0xff51_afd7_ed55_8ccd);
    sum ^= sum >> 33;
    let place = sum % COLORS.len() as u64;
    COLORS.get(place as usize).copied()
}
