//! HTML from outside, read into a tree of the elements that a document can hold. Nothing is ever
//! loaded: no picture, no style sheet, no frame. Scripts, forms and handlers are left out. It is
//! bounded in bytes, depth, elements and time, whatever comes.

pub(crate) mod attrs;
mod build;
pub(crate) mod css;
mod css_names;
pub(crate) mod flow;
mod sheet;
pub(crate) mod tree;

use std::time::Duration;

pub(crate) use tree::{Element, Named, Node, Tag};

/// The largest HTML body read, in bytes; the rest is cut. No ordinary page comes near it.
pub const MAX_HTML_BYTES: usize = 8 * 1024 * 1024;

/// The deepest nesting of elements kept; deeper ones are unwrapped, their text stays. Office
/// HTML nests tables and `div`s some 30 levels; Blink's parser stops at 512, and a native widget
/// tree costs stack per level, so 64.
pub const MAX_DEPTH: usize = 64;

/// The most nodes (elements and runs of text) of one tree.
pub const MAX_NODES: usize = 200_000;

/// How long building a tree may take; past it, what is built so far is shown. A body at
/// [`MAX_HTML_BYTES`] takes well under a second.
pub const MAX_TIME: Duration = Duration::from_secs(2);

/// The limits of one rendering; [`Limits::default`] holds the constants above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub bytes: usize,
    pub depth: usize,
    pub nodes: usize,
    pub time: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            bytes: MAX_HTML_BYTES,
            depth: MAX_DEPTH,
            nodes: MAX_NODES,
            time: MAX_TIME,
        }
    }
}

/// Which limits cut a document short.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cuts {
    /// The body had more than [`Limits::bytes`].
    pub size: bool,
    /// Elements deeper than [`Limits::depth`] were unwrapped.
    pub depth: bool,
    /// The tree reached [`Limits::nodes`].
    pub nodes: bool,
    /// Building took longer than [`Limits::time`].
    pub time: bool,
}

impl Cuts {
    /// Whether any limit cut the document.
    #[must_use]
    pub fn any(&self) -> bool {
        *self != Self::default()
    }
}

/// Where an image would come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageSource {
    /// A part beside the text (`cid:`), which may be shown.
    Cid(String),
    /// Anything else: shown as a placeholder with its address, never fetched.
    Blocked(String),
}

/// What was read.
pub(crate) struct Read {
    pub tree: Vec<Node>,
    /// Which limits cut it short.
    pub cut: Cuts,
}

/// `html` within the usual limits.
pub(crate) fn read(html: &str) -> Read {
    build::build(html, &Limits::default())
}
