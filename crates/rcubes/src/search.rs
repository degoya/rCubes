//! What somebody typed to find something.

use std::ops::Range;

use crate::focus::small;

/// The words that were typed, in small letters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Query(Vec<String>);

/// A text in small letters, one for one, so that the places stay those of the text.
pub(crate) fn folded(text: &str) -> String {
    if text.is_ascii() {
        // Most texts, and many times faster.
        return text.to_ascii_lowercase();
    }
    let small = |letter| small(letter).unwrap_or(letter);
    text.chars().map(small).collect()
}

impl Query {
    /// `None` when nothing was typed.
    pub fn new(text: &str) -> Option<Self> {
        let words: Vec<_> = text.split_whitespace().map(folded).collect();
        (!words.is_empty()).then_some(Self(words))
    }

    /// Whether each word stands in one of the texts.
    pub fn finds<'a>(&self, texts: impl IntoIterator<Item = &'a str>) -> bool {
        let texts: Vec<_> = texts.into_iter().map(folded).collect();
        self.finds_in(&texts.join("\n"))
    }

    /// The same for a text that is [`folded`] already. Texts that are put together need a space
    /// between them, because no word has one.
    pub fn finds_in(&self, folded: &str) -> bool {
        self.0.iter().all(|word| folded.contains(word.as_str()))
    }

    /// Where the words stand in a text, counted in characters, in order and never one over another.
    pub fn marks(&self, text: &str) -> Vec<Range<usize>> {
        let text: Vec<char> = folded(text).chars().collect();
        let mut hit = vec![false; text.len()];
        for word in &self.0 {
            let word: Vec<char> = word.chars().collect();
            for (at, part) in text.windows(word.len()).enumerate() {
                if part == word {
                    hit[at..at + word.len()].fill(true);
                }
            }
        }
        let mut marks: Vec<Range<usize>> = Vec::new();
        for (at, _) in hit.iter().enumerate().filter(|(_, hit)| **hit) {
            match marks.last_mut() {
                Some(last) if last.end == at => last.end += 1,
                _ => marks.push(at..at + 1),
            }
        }
        marks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_has_to_stand_somewhere() {
        let query = Query::new(" GRÖSSE  schrift ").unwrap();
        assert!(query.finds(["Schriftart", "Die Grösse in Punkt"]));
        assert!(!query.finds(["Schriftart", "Farbe"]));
        assert!(!query.finds([]));
        assert!(Query::new(" \t").is_none());
    }

    #[test]
    fn what_was_found_is_marked_once() {
        let marks = |typed: &str, text| Query::new(typed).unwrap().marks(text);
        assert_eq!(marks("an", "Übertrag an Anna"), [9..11, 12..14]);
        assert_eq!(marks("anna nna", "Anna"), vec![0..4]);
        assert_eq!(marks("ber üb", "Übersicht"), vec![0..4]);
        assert_eq!(marks("longer than", "a"), Vec::<Range<usize>>::new());
    }
}
