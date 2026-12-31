//! The links of a block: each once, whatever formats its words have.

use std::{ops::Range, sync::Arc};

use super::{Block, Document};

/// A link in a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InBlock {
    /// Where the link stands, in bytes of the block.
    pub place: Range<usize>,
    /// Where it goes.
    pub target: Arc<str>,
}

/// Gives each link of `doc` the target `clean` makes of its own, where it makes one,
/// as to clean a pasted link; how many changed.
pub fn retarget(doc: &mut Document, clean: &dyn Fn(&str) -> Option<String>) -> usize {
    let mut changed = 0;
    for block in &mut doc.blocks {
        let new = |link: InBlock| Some((link.place, Arc::from(clean(&link.target)?)));
        let new: Vec<_> = links(block).into_iter().filter_map(new).collect();
        block.link(&new);
        changed += new.len();
    }
    changed
}

/// The links of `block` in their order.
#[must_use]
pub fn links(block: &Block) -> Vec<InBlock> {
    let mut found: Vec<InBlock> = Vec::new();
    for (run, format) in block.runs() {
        let Some(target) = &format.link else { continue };
        match found.last_mut() {
            Some(last) if last.place.end == run.start && last.target == *target => {
                last.place.end = run.end;
            }
            _ => found.push(InBlock {
                place: run,
                target: target.clone(),
            }),
        }
    }
    found
}
