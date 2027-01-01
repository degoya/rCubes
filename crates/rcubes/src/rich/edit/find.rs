//! Find and replace in the text being written, and the format taken from
//! one place to another.

use std::ops::Range;

use super::{Editor, Group, Pos, Selection, graphemes};
use crate::find::Find;
use crate::rich::doc::{Block, Format, MAX_TEXT, clean, mentions::widened};

/// The most places counted and replaced at once.
pub const MAX_FOUND: usize = 10_000;

/// The places in `text`, not overlapping, between whole graphemes.
fn places(find: &Find, text: &str) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(place) = find.first(text, from) {
        let Range { start, end } = place;
        if graphemes::snap(text, start) == start && graphemes::snap(text, end) == end {
            found.push((start, end));
            from = end;
        } else {
            let letter = text[start..].chars().next();
            from = start + letter.map_or(1, char::len_utf8);
        }
    }
    found
}

impl Editor {
    /// Every place of `what`, in reading order, at most 10 000.
    #[must_use]
    pub fn find(&self, what: &Find) -> Vec<(Pos, Pos)> {
        let blocks = self.doc.blocks.iter().enumerate();
        blocks
            .flat_map(|(at, block)| {
                let places = places(what, block.text()).into_iter();
                // A mention is found as a whole, and once.
                let mut found: Vec<_> = places
                    .map(|(from, to)| widened(block, from..to))
                    .map(|place| (Pos::new(at, place.start), Pos::new(at, place.end)))
                    .collect();
                found.dedup();
                found
            })
            .take(MAX_FOUND)
            .collect()
    }

    /// Chooses the next place of `what` (`back`: the one before), going round at the end.
    /// `false`: there is none.
    pub fn find_next(&mut self, what: &Find, back: bool) -> bool {
        let found = self.find(what);
        let (start, end) = self.selection.ends();
        let next = if back {
            found.iter().rev().find(|(_, to)| *to <= start)
        } else {
            found.iter().find(|(from, _)| *from >= end)
        };
        let round = if back { found.last() } else { found.first() };
        let Some((from, to)) = next.or(round).copied() else {
            return false;
        };
        self.select(from, to);
        true
    }

    /// Puts `with` in the place of the chosen one, when that is a place of `what`, in its
    /// format; then chooses the next. `false`: no room.
    pub fn replace_next(&mut self, what: &Find, with: &str) -> bool {
        let chosen = self.selection.ends();
        let mut room = true;
        if self.selection.columns.is_none()
            && !self.has_mention(chosen.0.block, chosen.0.offset..chosen.1.offset)
            && self.find(what).contains(&chosen)
        {
            let mut piece = Block::default();
            piece.push(&one_line(with), &self.format_of(chosen.0));
            room = self.put(&[piece], Group::Single);
        }
        self.find_next(what, false);
        room
    }

    /// Puts `with` in every place of `what` outside of a mention, each in its format, as one
    /// operation. Answers how many; `None`: no room for them.
    pub fn replace_all(&mut self, what: &Find, with: &str) -> Option<usize> {
        let mut found = self.find(what);
        // Other words would still mean the same one.
        found.retain(|(from, to)| !self.has_mention(from.block, from.offset..to.offset));
        let (Some((first, _)), Some((last, _))) = (found.first(), found.last()) else {
            return Some(0);
        };
        let with = one_line(with);
        let gone: usize = found.iter().map(|(from, to)| to.offset - from.offset).sum();
        if self.size - gone + with.len() * found.len() > MAX_TEXT {
            return None;
        }
        let range = first.block..last.block + 1;
        let mut after = *last;
        let mut new = Vec::with_capacity(range.len());
        for at in range.clone() {
            let block = self.block(at);
            let mut out = Block::new(block.shape);
            let mut from = 0;
            for (start, end) in found.iter().filter(|(start, _)| start.block == at) {
                out.append(&block.slice(from..start.offset));
                out.push(&with, &self.format_of(*start));
                from = end.offset;
                after = Pos::new(at, out.len());
            }
            out.append(&block.slice(from..block.len()));
            new.push(out);
        }
        self.replace(range, new, Group::Single, Selection::at(after));
        // The join may have made one grapheme of two.
        self.select(after, after);
        Some(found.len())
    }

    /// The format of the character behind `pos`.
    fn format_of(&self, pos: Pos) -> Format {
        self.block(pos.block).format_at(pos.offset + 1)
    }

    /// The format to take elsewhere: that of the chosen text's start, without its link.
    #[must_use]
    pub fn format_to_take(&self) -> Format {
        Format {
            link: None,
            ..self.typing_format()
        }
    }

    /// Gives the chosen text `format`, with nothing chosen the word the caret is in; links
    /// stay. `false`: there was no text to take it.
    pub fn paint(&mut self, format: &Format) -> bool {
        if self.selection.is_empty() {
            let caret = self.selection.caret;
            let text = self.block(caret.block).text();
            let word = graphemes::word_at(text, caret.offset);
            if text[word].trim().is_empty() {
                return false;
            }
            self.select_word(caret);
        }
        self.format(&|old| {
            let link = old.link.take();
            *old = Format {
                link,
                ..format.clone()
            };
        });
        true
    }
}

/// What a field holds as text of one block.
fn one_line(text: &str) -> String {
    clean(text).replace('\n', " ")
}

#[cfg(all(test, feature = "html"))]
#[path = "../find_tests.rs"]
mod tests;
