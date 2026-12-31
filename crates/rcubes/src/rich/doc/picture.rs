//! A picture in the text: a character of its own ([`MARK`]) whose format names it.
//! The document knows its Content-ID, its size and what it shows in words; its bytes are the
//! editor's ([`crate::rich::Image`]), so a document stays cheap to copy and to undo.
//!
//! It stands where any other character may: between words, alone in its line, in a table's cell.

use std::sync::Arc;

use super::{Block, Format, Shape, clean};

/// The character that stands for a picture. No text holds it: [`clean`] takes it out.
pub const MARK: char = '\u{fffc}';

/// The longest side of a picture in the text, in pixels.
pub const MAX_SIDE: u16 = 4_096;

/// The shortest: an image one pixel wide or high is mostly there to count who looks at it, so it
/// is none here.
pub const MIN_SIDE: u16 = 2;

/// The longest alternative text, in characters.
pub const MAX_ALT: usize = 1_000;

/// The word for an image that brought no alternative text.
const NO_ALT: &str = "image";

/// A picture in the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// Its Content-ID, without angle brackets.
    pub id: Arc<str>,
    /// What it shows, for whoever does not see it; empty for none.
    pub alt: String,
    /// The size it is shown in, in pixels: [`MIN_SIDE`] to [`MAX_SIDE`].
    pub width: u16,
    /// The height it is shown in, in pixels.
    pub height: u16,
}

/// The size of a picture of `natural` size shown `width` wide or `height` high, the other side
/// in its ratio; with neither its own size. The longer side stays within [`MAX_SIDE`],
/// the shorter not under [`MIN_SIDE`].
#[must_use]
pub fn fitted(natural: (u32, u32), width: Option<u16>, height: Option<u16>) -> (u16, u16) {
    let (w, h) = (u64::from(natural.0.max(1)), u64::from(natural.1.max(1)));
    let most = u64::from(MAX_SIDE);
    let of = |side: u64, part: u64, whole: u64| ((side * part + whole / 2) / whole).max(1);
    let (mut width, mut height) = match (width, height) {
        (Some(width), Some(height)) => (u64::from(width), u64::from(height)),
        (Some(width), None) => (u64::from(width), of(u64::from(width), h, w)),
        (None, Some(height)) => (of(u64::from(height), w, h), u64::from(height)),
        (None, None) => (w, h),
    };
    if width > most {
        (width, height) = (most, of(most, height, width));
    }
    if height > most {
        (width, height) = (of(most, width, height), most);
    }
    let side = |side: u64| {
        let side = side.clamp(u64::from(MIN_SIDE), most);
        u16::try_from(side).unwrap_or(MAX_SIDE)
    };
    (side(width), side(height))
}

impl Picture {
    /// The picture `id`; `alt` in one line and without what no text holds.
    #[must_use]
    pub fn new(id: Arc<str>, alt: &str, (width, height): (u16, u16)) -> Self {
        let alt: String = clean(alt)
            .replace('\n', " ")
            .chars()
            .filter(|c| !c.is_control())
            .take(MAX_ALT)
            .collect();
        let alt = alt.trim();
        Self {
            id,
            alt: if alt == NO_ALT { "" } else { alt }.to_owned(),
            width: width.clamp(MIN_SIDE, MAX_SIDE),
            height: height.clamp(MIN_SIDE, MAX_SIDE),
        }
    }

    /// It in a plain text.
    #[must_use]
    pub fn words(&self) -> String {
        let alt = if self.alt.is_empty() {
            NO_ALT
        } else {
            &self.alt
        };
        format!("[{alt}]")
    }
}

impl Block {
    /// `picture` as a block; `link`: where a click on it goes.
    #[must_use]
    pub fn of_picture(shape: Shape, picture: Picture, link: Option<Arc<str>>) -> Self {
        let format = Format {
            link,
            ..Format::default()
        };
        let mut block = Self::new(shape);
        block.push_picture(picture, format);
        block
    }

    /// Adds `picture` at the end, in `format`.
    pub fn push_picture(&mut self, picture: Picture, format: Format) {
        let format = Format {
            picture: Some(Arc::new(picture)),
            ..format
        };
        self.push(MARK.encode_utf8(&mut [0; 4]), &format);
    }

    /// Whether a picture stands in it.
    #[must_use]
    pub fn has_picture(&self) -> bool {
        self.runs.iter().any(|run| run.format.picture.is_some())
    }

    /// The pictures in it, each with the byte it stands at.
    pub fn pictures(&self) -> impl Iterator<Item = (usize, &Arc<Picture>)> {
        self.runs().flat_map(|(run, format)| {
            let picture = format.picture.as_ref();
            let places = run.step_by(MARK.len_utf8());
            places.filter_map(move |at| Some((at, picture?)))
        })
    }

    /// The picture at the byte `at`.
    #[must_use]
    pub fn picture_at(&self, at: usize) -> Option<&Arc<Picture>> {
        let (_, format) = self.runs().find(|(run, _)| run.contains(&at))?;
        format.picture.as_ref()
    }

    /// It with `words` in the place of every picture, for a text that shows none.
    #[must_use]
    pub fn in_words(&self, words: &dyn Fn(&Picture) -> String) -> Self {
        let mut out = Self::new(self.shape);
        for (run, format) in self.runs() {
            let Some(picture) = &format.picture else {
                out.push(&self.text[run], format);
                continue;
            };
            let format = Format {
                picture: None,
                ..format.clone()
            };
            for _ in run.step_by(MARK.len_utf8()) {
                out.push(&words(picture), &format);
            }
        }
        out
    }
}
