//! Somebody or something named in a text. The words are those of a link whose target says who is
//! meant, `mention:` and the key of the program, so a mention goes along with undo, with what is
//! copied and with the HTML. The editor keeps it in one piece.

use std::{fmt::Write as _, ops::Range, sync::Arc};

use super::{Block, Document, Format};

/// What the target of a mention begins with. No link from outside has it.
const SCHEME: &str = "mention:";

/// A mention in a text.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Mentioned {
    /// Who or what is meant, as the program calls it.
    pub key: String,
    /// The words that stand there, with their sign.
    pub words: String,
    /// The block it stands in, counted from 0.
    pub block: usize,
    /// Its bytes in the text of the block.
    pub place: Range<usize>,
}

/// The target of a mention of `key`.
pub(crate) fn target(key: &str) -> Arc<str> {
    let mut out = SCHEME.to_owned();
    for byte in key.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out.into()
}

/// The key in the target of a link, as [`Event::Follow`](crate::rich::Event::Follow) brings it; `None`
/// where that is no mention.
#[must_use]
pub fn key_of(target: &str) -> Option<String> {
    let rest = target.strip_prefix(SCHEME)?;
    let mut bytes = rest.bytes();
    let mut key = Vec::with_capacity(rest.len());
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let mut digit = || char::from(bytes.next()?).to_digit(16);
            let both = digit()? * 16 + digit()?;
            key.push(u8::try_from(both).ok()?);
        } else if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_') {
            key.push(byte);
        } else {
            return None;
        }
    }
    String::from_utf8(key).ok().filter(|key| !key.is_empty())
}

/// Whether letters in this format are those of a mention.
pub(crate) fn is_mention(format: &Format) -> bool {
    let link = format.link.as_ref();
    link.is_some_and(|link| link.starts_with(SCHEME))
}

/// The bytes of the mentions of `block`, in their order.
fn places(block: &Block) -> impl Iterator<Item = (Range<usize>, Arc<str>)> {
    // Most blocks have none, and this is asked with every step of the caret.
    let any = block.runs().any(|(_, format)| is_mention(format));
    let links = if any { super::links(block) } else { Vec::new() };
    let own = links
        .into_iter()
        .filter(|link| link.target.starts_with(SCHEME));
    own.map(|link| (link.place, link.target))
}

/// Where the last mention ends before `offset`.
pub(crate) fn last(block: &Block, offset: usize) -> Option<usize> {
    let ends = places(block).map(|(place, _)| place.end);
    ends.take_while(|end| *end <= offset).last()
}

/// The mention of `block` that `offset` cuts into two.
pub(crate) fn cut(block: &Block, offset: usize) -> Option<Range<usize>> {
    let mut places = places(block).map(|(place, _)| place);
    places.find(|place| place.start < offset && offset < place.end)
}

/// The mention of `block` that `offset` is in or beside.
pub(crate) fn beside(block: &Block, offset: usize) -> Option<(Range<usize>, Arc<str>)> {
    places(block).find(|(place, _)| place.start <= offset && offset <= place.end)
}

/// Whether something of a mention stands in `range` of `block`.
pub(crate) fn touches(block: &Block, range: &Range<usize>) -> bool {
    places(block).any(|(place, _)| place.start < range.end && range.start < place.end)
}

/// `range` of `block`, larger where it would cut a mention.
pub(crate) fn widened(block: &Block, range: Range<usize>) -> Range<usize> {
    let start = cut(block, range.start).map_or(range.start, |place| place.start);
    let end = cut(block, range.end).map_or(range.end, |place| place.end);
    start..end
}

impl Document {
    /// Who and what is mentioned in the text, in reading order.
    #[must_use]
    pub fn mentions(&self) -> Vec<Mentioned> {
        let blocks = self.blocks.iter().enumerate();
        let found = blocks.flat_map(|(at, block)| {
            places(block).filter_map(move |(place, target)| {
                Some(Mentioned {
                    key: key_of(&target)?,
                    words: block.text()[place.clone()].to_owned(),
                    block: at,
                    place,
                })
            })
        });
        found.collect()
    }
}
