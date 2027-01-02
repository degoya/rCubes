//! The room between two paragraphs of foreign HTML as an empty line: the editor has
//! none, its paragraphs are lines, so what a browser shows apart would stand together in
//! an answer. And what a word processor's list is known by.

use crate::rich::html::{Element, Node, Tag};

use super::{Block, List, Shape, html_in::Reader, html_para::says_room};

impl Reader<'_> {
    /// Whether `element` has room above and below itself. Between lists and quotes the indent
    /// parts, and an item's paragraphs are its lines.
    pub(super) fn room_of(&self, element: &Element) -> (bool, bool) {
        let paragraph = matches!(element.tag, Tag::P | Tag::Pre | Tag::Dl | Tag::Heading(_));
        if self.spaced && paragraph && self.items.is_empty() {
            let (above, below) = crate::rich::html::flow::room_around(element);
            // Room the element names itself is the paragraph's own.
            let (before, after) = says_room(element);
            (above && !before, below && !after)
        } else {
            (false, false)
        }
    }

    /// The empty line for the room above what comes next, of `shape`; none at the start and
    /// beside an empty one.
    pub(super) fn part(&mut self, shape: Shape, blank: bool) {
        let room = self.room.take() == Some(self.blocks.len());
        let Some(last) = self.blocks.last().filter(|_| room && !blank) else {
            return;
        };
        if last.cell().is_none() && last.text().trim().is_empty() {
            return;
        }
        let before = last.shape;
        self.blocks.push(Block::new(Shape {
            quote: before.quote.min(shape.quote),
            mark: before.mark.filter(|_| before.mark == shape.mark),
            ..Shape::default()
        }));
    }
}

/// The kind of a word processor's list, by the mark in its text: `1.`, `a)` or a sign.
pub(super) fn office_list(nodes: &[Node]) -> List {
    fn mark(nodes: &[Node]) -> Option<String> {
        nodes.iter().find_map(|node| match node {
            Node::Element(element) if element.attrs.style.list_mark => Some(element.text()),
            Node::Element(element) => mark(&element.children),
            Node::Text(_) => None,
        })
    }
    let mark = mark(nodes).unwrap_or_default();
    let numbered = mark.ends_with(['.', ')']) && mark.contains(char::is_alphanumeric);
    if numbered {
        List::Numbers
    } else {
        List::Bullets
    }
}

/// Whether an item is only there to hold a deeper list.
pub(super) fn holds_list(item: &Element) -> bool {
    item.children.iter().any(
        |node| matches!(node, Node::Element(element) if matches!(element.tag, Tag::Ul | Tag::Ol)),
    )
}
