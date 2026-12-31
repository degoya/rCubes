//! Pictures in the edited text: put in, resized, named, exchanged. One is a character
//! between the others, in a table's cell too: what is typed, joined and deleted
//! beside it goes as beside any letter.

use std::sync::Arc;

use super::{Editor, Group, Pos, graphemes};
use crate::rich::doc::{Block, Format, Picture, Shape, picture::MARK};

/// The room between a cell's edges and its text, both sides together (`view::CELL_PAD`).
const PADDING: u16 = 12;

/// The least width a picture is given in a narrow cell.
const LEAST: u16 = 16;

impl Editor {
    /// Puts `picture` in the place of the selection, a cell's too; what is typed behind it looks
    /// as before. Answers whether there was room.
    pub fn insert_picture(&mut self, picture: Picture) -> bool {
        let mut block = Block::new(Shape::default());
        block.push_picture(picture, self.typing_format());
        self.put(&[block], Group::Single)
    }

    /// How wide a picture put in here is at most, where a line of the text has room for
    /// `page` pixels: a cell has its own.
    #[must_use]
    pub fn room_here(&self, page: u16) -> u16 {
        self.room_at(self.selection.ends().0.block, page)
    }

    /// The same for the block `at`.
    #[must_use]
    pub fn room_at(&self, at: usize, page: u16) -> u16 {
        let Some(cell) = self.block(at).cell() else {
            return page;
        };
        let across = usize::from(cell.across.max(1));
        let own = self.doc.blocks[at..].iter().take(across);
        let named = own.filter_map(Block::cell).map(|cell| cell.width);
        let named = named.fold(0_u16, u16::saturating_add);
        let wide = if named > 0 {
            named
        } else {
            page / u16::from(cell.columns.max(1)) * u16::from(cell.across.max(1))
        };
        wide.saturating_sub(PADDING).clamp(LEAST, page)
    }

    /// Where the picture stands that is chosen alone, or that the caret is behind or before.
    #[must_use]
    pub fn picture_place(&self) -> Option<Pos> {
        let (start, end) = self.selection.ends();
        if start.block != end.block || self.selection.columns.is_some() {
            return None;
        }
        let block = self.block(start.block);
        let text = block.text();
        let at = if start != end {
            (graphemes::next(text, start.offset) == end.offset).then_some(start.offset)?
        } else if text[..start.offset].ends_with(MARK) {
            start.offset - MARK.len_utf8()
        } else {
            start.offset
        };
        block.picture_at(at).map(|_| Pos::new(start.block, at))
    }

    /// The picture that is chosen, or that the caret stands beside.
    #[must_use]
    pub fn picture_here(&self) -> Option<&Arc<Picture>> {
        let at = self.picture_place()?;
        self.block(at.block).picture_at(at.offset)
    }

    /// Where the picture `id` stands: here, else the first of it in the text.
    #[must_use]
    pub fn place_of(&self, id: &str) -> Option<Pos> {
        let is_it = |at: &Pos| {
            let here = self.block(at.block).picture_at(at.offset);
            here.is_some_and(|picture| *picture.id == *id)
        };
        self.picture_place().filter(is_it).or_else(|| {
            self.doc.blocks.iter().enumerate().find_map(|(n, block)| {
                let (at, _) = block.pictures().find(|(_, one)| *one.id == *id)?;
                Some(Pos::new(n, at))
            })
        })
    }

    /// The picture here with another alternative text and size. `false`: there is none.
    pub fn set_picture(&mut self, alt: &str, size: (u16, u16)) -> bool {
        let Some(at) = self.picture_place() else {
            return false;
        };
        let Some(old) = self.block(at.block).picture_at(at.offset) else {
            return false;
        };
        let new = Picture::new(old.id.clone(), alt, size);
        self.exchange_picture(at, new);
        true
    }

    /// `new` in the place of the picture that stands at `at`, with its link.
    pub fn exchange_picture(&mut self, at: Pos, new: Picture) {
        let block = self.block(at.block);
        let end = at.offset + MARK.len_utf8();
        let format = Format {
            picture: None,
            ..block.format_at(end)
        };
        let mut changed = block.slice(0..at.offset);
        changed.push_picture(new, format);
        changed.append(&block.slice(end..block.len()));
        self.store(at.block, vec![changed]);
    }
}
