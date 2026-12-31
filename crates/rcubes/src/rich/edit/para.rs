//! What a paragraph looks like as a whole: its style, its lines and its room, its
//! shading and its frame, each one operation over the paragraphs the selection touches.

use crate::rich::doc::Edges;

use super::{Editor, Pos, Selection, history::Group};
use crate::rich::doc::{
    Block, Color, Format, Kind, MAX_BLOCKS, Style,
    para::{LINES, Para, is_paper},
};

/// A change of the chosen paragraphs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Set {
    /// A style; the ordinary one also ends a list, and in an ordinary paragraph the quote.
    Style(Style),
    /// The ordinary style in a quote.
    Quote,
    /// The height of a line in hundredths; `None`: the usual one.
    Line(Option<u16>),
    /// Room above, and below.
    Before(bool),
    /// Room below, or none.
    After(bool),
    /// The shading; in a table the cell's.
    Fill(Option<Color>),
    /// These lines of the frame drawn or not.
    Edges(Edges, bool),
}

impl Set {
    fn put(self, block: &mut Block, base: &Format) {
        let shape = &mut block.shape;
        if let Kind::Cell(cell) = &mut shape.kind {
            match self {
                Self::Fill(fill) => cell.fill = fill,
                Self::Line(line) => shape.para.line = line,
                _ => {}
            }
            return;
        }
        let para = &mut shape.para;
        match self {
            Self::Style(style) => {
                let ordinary = shape.kind == Kind::Paragraph && para.style == Style::Normal;
                if style == Style::Normal && ordinary {
                    shape.quote = 0;
                }
                shape.kind = Kind::Paragraph;
                block.restyle(style, base);
            }
            Self::Quote => {
                shape.quote = shape.quote.max(1);
                block.restyle(Style::Normal, base);
            }
            Self::Line(line) => para.line = line.filter(|line| LINES.contains(line)),
            Self::Before(on) => para.before = on,
            Self::After(on) => para.after = on,
            Self::Fill(fill) => para.fill = fill.filter(|color| !is_paper(*color)),
            Self::Edges(edges, on) => para.edges = para.edges.with(edges, on),
        }
    }
}

impl Editor {
    /// Does `set` to every paragraph the selection touches.
    pub(super) fn set_para(&mut self, set: Set) {
        let base = self.base.clone();
        self.change_parts(&|block, _| {
            // A horizontal line has no text to look like anything.
            if !block.is_covered() && !block.is_rule() {
                set.put(block, &base);
            }
        });
        if matches!(set, Set::Style(_) | Set::Quote) {
            // What is typed next looks as the style says.
            self.pending = None;
        }
    }

    /// Takes the formats of the chosen text away, and of a paragraph chosen whole its own.
    pub(super) fn clear(&mut self) {
        let base = self.base.clone();
        let bare = move |format: &mut Format| {
            let link = format.link.take();
            *format = Format {
                link,
                ..base.clone()
            };
        };
        if self.selection.is_empty() {
            return self.format(&bare);
        }
        self.change_parts(&|block, range| {
            block.format(range, &bare);
            if *range == (0..block.len()) {
                block.shape.para = Para::default();
            }
        });
    }

    /// What `of` says of every chosen paragraph; `None` where it says two things.
    #[must_use]
    pub fn shared_para<T: PartialEq>(&self, of: impl Fn(&Block) -> T) -> Option<T> {
        let parts = self.parts();
        let blocks = parts.iter().map(|(at, _)| self.block(*at));
        let said = blocks.filter(|block| !block.is_covered() && !block.is_rule());
        let mut said = said.map(of);
        let first = said.next()?;
        said.all(|other| other == first).then_some(first)
    }

    /// Whether nothing but cells of a table is chosen.
    #[must_use]
    pub fn in_cells(&self) -> bool {
        let parts = self.parts();
        parts.iter().all(|(at, _)| self.block(*at).cell().is_some())
    }

    /// The style of the chosen paragraphs, as it is set; `None` where they have several.
    #[must_use]
    pub fn style_here(&self) -> Option<Set> {
        self.shared_para(|block| match block.shape.para.style {
            Style::Normal if block.shape.quote > 0 => Set::Quote,
            style => Set::Style(style),
        })
    }

    /// Enter at the end of a heading, a title or the like goes on with an ordinary paragraph; at
    /// its start it makes room before it. `None`: Enter is the usual one here.
    pub(super) fn enter_styled(&mut self) -> Option<bool> {
        let (start, end) = self.selection.ends();
        let shape = self.block(start.block).shape;
        shape.para.style.look()?;
        let mut next = shape;
        next.para.style = Style::Normal;
        if start == end && start.offset == 0 && !self.block(start.block).is_empty() {
            if self.doc.blocks.len() >= MAX_BLOCKS {
                return Some(false);
            }
            let after = Selection::at(Pos::new(start.block + 1, 0));
            let at = start.block..start.block;
            self.replace(at, vec![Block::new(next)], Group::Single, after);
            self.pending = None;
            return Some(true);
        }
        if end.offset < self.block(end.block).len() {
            return None;
        }
        Some(self.put(&[Block::new(shape), Block::new(next)], Group::Single))
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "../para_edit_tests.rs"]
mod tests;
