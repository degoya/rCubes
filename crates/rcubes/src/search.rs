//! What somebody typed to find something, and whether a text has it.
//!
//! The blocks of `rcubes` search like this themselves, so a program that takes it too finds the same everywhere:
//! each word that was typed has to be there, in any order, and capital letters do not matter.
//!
//! ```
//! use rcubes::search::Query;
//!
//! let names = ["Apple pie", "Pear", "Pie with pears"];
//! let query = Query::new("pie PEAR");
//! // Without anything typed all are there.
//! let found = names.iter().filter(|name| query.as_ref().is_none_or(|query| query.finds([**name])));
//! assert_eq!(found.count(), 1);
//! ```

use std::ops::Range;

use crate::focus::small;

/// The words that were typed, in small letters, and whether only letters and digits count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query(Vec<String>, bool);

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
        (!words.is_empty()).then_some(Self(words, false))
    }

    /// Blanks and signs count neither in what was typed nor in a text: `candybasins` and `candy-b`
    /// find "Candy Basins".
    pub fn loose(text: &str) -> Option<Self> {
        let words = text.split(|letter: char| !letter.is_alphanumeric());
        let words: Vec<_> = words.filter(|word| !word.is_empty()).map(folded).collect();
        (!words.is_empty()).then_some(Self(words, true))
    }

    /// Whether each word stands in one of the texts, such as the title and the author of a book. For one text
    /// alone it is `finds([text])`.
    pub fn finds<'a>(&self, texts: impl IntoIterator<Item = &'a str>) -> bool {
        let part = |text| {
            let mut text = folded(text);
            if self.1 {
                text.retain(char::is_alphanumeric);
            }
            text
        };
        let texts: Vec<_> = texts.into_iter().map(part).collect();
        self.finds_in(&texts.join("\n"))
    }

    /// The same for a text that is [`folded`] already. Texts that are put together need a space
    /// between them, because no word has one.
    pub(crate) fn finds_in(&self, folded: &str) -> bool {
        self.0.iter().all(|word| folded.contains(word.as_str()))
    }

    /// Where the words stand in a text, counted in characters, in order and never one over another.
    pub fn marks(&self, text: &str) -> Vec<Range<usize>> {
        let whole: Vec<char> = folded(text).chars().collect();
        let counts = |at: &usize| !self.1 || whole[*at].is_alphanumeric();
        let places: Vec<usize> = (0..whole.len()).filter(counts).collect();
        let text: Vec<char> = places.iter().map(|at| whole[*at]).collect();
        let mut hit = vec![false; whole.len()];
        for word in &self.0 {
            let word: Vec<char> = word.chars().collect();
            for (at, part) in text.windows(word.len()).enumerate() {
                if part == word {
                    // With the blanks between its letters.
                    hit[places[at]..=places[at + word.len() - 1]].fill(true);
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
    fn a_loose_one_passes_over_blanks_and_signs() {
        let finds = |typed: &str, text| Query::loose(typed).unwrap().finds([text]);
        for typed in ["candybasins", "candy-b", "CANDY basins", "sins, can"] {
            assert!(finds(typed, "Candy Basins"), "{typed}");
        }
        assert!(finds("ac dc", "AC/DC") && finds("größe", "GRÖßE (M)"));
        assert!(!finds("candybasin", "Candy"));
        let song = Query::loose("ac-dc backinblack").unwrap();
        assert!(song.finds(["AC/DC", "Back in Black"]) && !song.finds(["AC/DC"]));
        assert!(!Query::loose("acdcback").unwrap().finds(["AC/DC", "Back"]));
        assert!(Query::loose(" - ").is_none());
        assert!(!Query::new("candybasins").unwrap().finds(["Candy Basins"]));
        let marks = |typed: &str| -> Vec<_> {
            let marks = Query::loose(typed).unwrap().marks("Candy Basins");
            marks.iter().map(|at| (at.start, at.end)).collect()
        };
        assert_eq!(
            (marks("candyb"), marks("sins")),
            (vec![(0, 7)], vec![(8, 12)])
        );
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
