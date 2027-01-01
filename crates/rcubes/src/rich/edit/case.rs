//! Capitals and small letters: the text itself is changed, as one operation; its
//! formats and the targets of its links stay. With nothing chosen it is the word at the caret.

use std::ops::Range;

use super::{
    super::doc::{MAX_TEXT, mentions::is_mention},
    Block, Editor, Group, Pos, Selection, graphemes,
};

/// Abbreviations that end with a dot in the middle of a sentence.
const GERMAN: &[&str] = &[
    "abs", "abt", "allg", "art", "bspw", "bzgl", "bzw", "ca", "dipl", "dr", "evtl", "exkl", "ff",
    "fr", "ggf", "hr", "inkl", "max", "min", "mio", "mrd", "nr", "prof", "sog", "st", "std", "str",
    "tel", "usw", "vgl", "vs", "zzgl",
];
const ENGLISH: &[&str] = &[
    "approx", "apt", "corp", "dept", "dr", "est", "etc", "fig", "inc", "jr", "ltd", "max", "min",
    "mr", "mrs", "ms", "mt", "no", "prof", "sr", "st", "vs",
];

/// The abbreviations of [`GERMAN`] and [`ENGLISH`] that are words too.
const WORDS: &[&str] = &["art", "est", "max", "min", "no"];

/// Whether `text`, up to a sentence's mark, ends a sentence in either language: a dot behind an
/// abbreviation, a letter or a day's number does not.
fn ends_sentence(text: &str) -> bool {
    if text.ends_with(['!', '?', '\u{2026}']) || text.ends_with("..") {
        return true;
    }
    let Some(sentence) = text.strip_suffix('.') else {
        return false;
    };
    let last = sentence.rsplit(char::is_whitespace).next().unwrap_or("");
    let last = last.trim_start_matches(|c: char| !c.is_alphanumeric());
    let last = last.to_lowercase();
    let short = |piece: &str| {
        let digits = piece.chars().all(|c| c.is_ascii_digit());
        piece.chars().count() <= if digits { 2 } else { 1 }
    };
    let listed = GERMAN.contains(&last.as_str()) || ENGLISH.contains(&last.as_str());
    !last.split('.').all(short) && (!listed || WORDS.contains(&last.as_str()))
}

/// How text is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    /// A capital at the start of each sentence, the rest small.
    Sentence,
    /// All letters small.
    Lower,
    /// All letters capitals.
    Upper,
    /// A capital at the start of each word, the rest small.
    Words,
    /// Capitals small, small letters capitals.
    Toggle,
}

/// The text as it was before Shift+F3 was pressed the first time: `ss` made of a sharp s is one
/// again when it goes back to small letters.
#[derive(Debug, Clone)]
pub(super) struct Round {
    from: Source,
    /// The document's state after the last step, and what was chosen there.
    state: u64,
    selection: Selection,
}

/// Text to be written anew.
#[derive(Debug, Clone)]
struct Source {
    /// The first of `blocks` in the document.
    at: usize,
    blocks: Vec<Block>,
    /// The bytes of each that are meant, the blocks counted in the document.
    parts: Vec<(usize, Range<usize>)>,
    selection: Selection,
}

/// Where a character stood and where it stands now, in bytes.
type Moved = Vec<(usize, usize)>;

fn is_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}')
}

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '\u{2019}')
}

/// What may stand between a sentence's mark and the blank behind it.
fn closes(c: char) -> bool {
    matches!(
        c,
        '"' | '\''
            | ')'
            | ']'
            | '\u{ab}'
            | '\u{bb}'
            | '\u{2018}'
            | '\u{2019}'
            | '\u{201c}'
            | '\u{201d}'
    )
}

/// The characters of a block's text as `case` writes them.
struct Writer<'a> {
    text: &'a str,
    case: Case,
    /// The next letter starts a sentence.
    fresh: bool,
}

impl<'a> Writer<'a> {
    fn new(text: &'a str, case: Case) -> Self {
        Self {
            text,
            case,
            fresh: true,
        }
    }

    /// Whether the letter at `at` is the first of its word.
    fn starts_word(&self, at: usize) -> bool {
        let mut before = self.text[..at].chars().rev();
        match before.next() {
            Some(c) if is_apostrophe(c) => !before.next().is_some_and(char::is_alphanumeric),
            Some(c) => !c.is_alphanumeric() && c != '_' && !is_mark(c),
            None => true,
        }
    }

    /// Whether the letter at `at`, `len` bytes long, is the last of a word of several.
    fn ends_word(&self, at: usize, len: usize) -> bool {
        !self.starts_word(at)
            && !self.text[at + len..]
                .chars()
                .find(|c| !is_mark(*c))
                .is_some_and(char::is_alphabetic)
    }

    fn small(&self, at: usize, c: char, out: &mut String) {
        if c == '\u{3a3}' && self.ends_word(at, c.len_utf8()) {
            out.push('\u{3c2}');
        } else {
            out.extend(c.to_lowercase());
        }
    }

    /// A capital at a word's start: of a sharp s only the first of the two is one.
    fn first(c: char, out: &mut String) {
        let mut upper = c.to_uppercase();
        out.extend(upper.next());
        out.extend(upper.flat_map(char::to_lowercase));
    }

    /// Reads the character `c` at `at`; with `out` it is written there. Every character of the
    /// block comes by once, in order: the ones before the chosen text say where a sentence starts.
    fn step(&mut self, at: usize, c: char, out: Option<&mut String>) {
        let starts = self.case == Case::Sentence && {
            let after_blank = c.is_whitespace() && self.behind_sentence(at);
            let here = self.fresh;
            self.fresh = c == '\n' || after_blank || (here && !c.is_alphanumeric());
            here && c.is_alphabetic()
        };
        let Some(out) = out else { return };
        match self.case {
            Case::Upper => out.extend(c.to_uppercase()),
            Case::Sentence if starts => Self::first(c, out),
            Case::Words if c.is_alphabetic() && self.starts_word(at) => Self::first(c, out),
            Case::Toggle if c.is_lowercase() => out.extend(c.to_uppercase()),
            Case::Toggle if !c.is_uppercase() => out.push(c),
            Case::Lower | Case::Sentence | Case::Words | Case::Toggle => self.small(at, c, out),
        }
    }

    /// Whether a sentence ends before the blank at `at`.
    fn behind_sentence(&self, at: usize) -> bool {
        // An abbreviation is short: more than the last words need not be read.
        let line = &self.text[..at];
        let line = line.trim_end_matches(closes);
        let word = line
            .char_indices()
            .rev()
            .find(|(_, c)| c.is_whitespace())
            .map_or(0, |(start, c)| start + c.len_utf8());
        ends_sentence(&line[word..])
    }
}

/// `block` with its bytes in `range` as `case` writes them.
fn rewritten(block: &Block, range: &Range<usize>, case: Case) -> (Block, Moved) {
    let mut writer = Writer::new(block.text(), case);
    let mut new = Block::new(block.shape);
    let mut moved = Moved::new();
    for (run, format) in block.runs() {
        let mut out = String::with_capacity(run.len());
        // A name is written as it is.
        let fixed = is_mention(format);
        for (at, c) in block.text()[run.clone()].char_indices() {
            let at = run.start + at;
            moved.push((at, new.len() + out.len()));
            if range.contains(&at) && !fixed {
                writer.step(at, c, Some(&mut out));
            } else {
                writer.step(at, c, None);
                out.push(c);
            }
        }
        new.push(&out, format);
    }
    moved.push((block.len(), new.len()));
    (new, moved)
}

impl Editor {
    /// Writes the chosen text, or the word at the caret, in `case`. `false`: there is no room.
    pub fn change_case(&mut self, case: Case) -> bool {
        self.round = None;
        self.source().is_none_or(|from| self.write(&from, case))
    }

    /// Shift+F3: small letters, a capital at each word's start - at each sentence's where the
    /// text ends one -, capitals, and round again. `false`: there is no room.
    pub fn next_case(&mut self) -> bool {
        let here = (self.state(), self.selection);
        let round = self.round.take();
        let round = round.filter(|round| (round.state, round.selection) == here);
        let Some(now) = self.source() else {
            return true;
        };
        let case = now.next();
        let from = round.map_or(now, |round| round.from);
        let room = self.write(&from, case);
        self.round = Some(Round {
            from,
            state: self.state(),
            selection: self.selection,
        });
        room
    }

    /// The chosen text, or the word at the caret; none: there is no word.
    fn source(&self) -> Option<Source> {
        let parts = if self.selection.is_empty() {
            let Pos { block, offset } = self.selection.caret;
            let text = self.block(block).text();
            let word = graphemes::word_at(text, offset);
            if !text[word.clone()].contains(char::is_alphabetic) {
                return None;
            }
            vec![(block, word)]
        } else {
            self.parts()
        };
        let (at, last) = (parts.first()?.0, parts.last()?.0);
        Some(Source {
            at,
            blocks: self.doc.blocks[at..=last].to_vec(),
            parts,
            selection: self.selection,
        })
    }

    /// Puts `from` in its place, written in `case`.
    fn write(&mut self, from: &Source, case: Case) -> bool {
        let mut new = from.blocks.clone();
        let mut after = from.selection;
        for (at, range) in &from.parts {
            let (block, moved) = rewritten(&from.blocks[at - from.at], range, case);
            for pos in [&mut after.anchor, &mut after.caret] {
                if pos.block == *at {
                    let to = moved.partition_point(|(old, _)| *old < pos.offset);
                    let to = moved.get(to).map_or(block.len(), |(_, new)| *new);
                    pos.offset = graphemes::snap(block.text(), to);
                }
            }
            new[at - from.at] = block;
        }
        let range = from.at..from.at + new.len();
        let gone: usize = self.doc.blocks[range.clone()].iter().map(Block::len).sum();
        let come: usize = new.iter().map(Block::len).sum();
        if self.size - gone + come > MAX_TEXT {
            return false;
        }
        if self.doc.blocks[range.clone()] != new[..] {
            self.replace(range, new, Group::Single, after);
        }
        true
    }
}

impl Source {
    fn chosen(&self) -> impl Iterator<Item = &str> {
        let part =
            |(at, range): &(usize, Range<usize>)| &self.blocks[at - self.at].text()[range.clone()];
        self.parts.iter().map(part)
    }

    /// What Shift+F3 makes of it.
    fn next(&self) -> Case {
        let has = |is: fn(char) -> bool| self.chosen().any(|text| text.contains(is));
        if !has(char::is_uppercase) {
            let sentence = |text: &str| {
                let text = text.trim_end().trim_end_matches(closes);
                let inside = text.match_indices(char::is_whitespace);
                ends_sentence(text)
                    || inside.into_iter().any(|(at, _)| {
                        let before = text[..at].trim_end_matches(closes);
                        ends_sentence(before)
                    })
            };
            if self.chosen().any(sentence) {
                Case::Sentence
            } else {
                Case::Words
            }
        } else if has(char::is_lowercase) {
            Case::Upper
        } else {
            Case::Lower
        }
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "../case_tests.rs"]
mod tests;
