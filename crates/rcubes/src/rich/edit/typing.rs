//! Typing and pasting: text and blocks in the place of the selection, Enter, and the format of
//! what is typed next.

use super::{
    super::{
        doc::{
            MAX_BLOCKS, MAX_TEXT, Style, clean, clean_plain,
            mentions::is_mention,
            text::{from_plain, from_text},
        },
        graphemes,
    },
    Block, Document, Editor, Format, Kind, Pos, Selection, Shape,
    history::Group,
};

impl Editor {
    /// The format the next typed text takes.
    #[must_use]
    pub fn typing_format(&self) -> Format {
        let mut format = self.format_here();
        format.picture = None;
        if is_mention(&format) {
            // Nobody else is meant by what is written in its place.
            format.link = None;
        }
        format
    }

    pub(super) fn format_here(&self) -> Format {
        if self.is_plain() {
            return Format::default();
        }
        if let Some(pending) = &self.pending {
            return pending.clone();
        }
        let start = self.begin();
        let block = self.block(start.block);
        if block.is_empty() {
            let mut format = self.base.clone();
            if let Some(look) = block.shape.para.style.look() {
                look.put(&mut format);
            }
            return format;
        }
        if !self.selection.is_empty() && start.offset < block.len() {
            return block.format_at(start.offset + 1);
        }
        let mut format = block.format_at(start.offset);
        // A link is typed in only between two of its characters.
        let inside = start.offset > 0
            && start.offset < block.len()
            && block.format_at(start.offset + 1).link == format.link;
        if !inside {
            format.link = None;
        }
        format
    }

    /// `text` typed at the caret, over the selection: one operation with what was typed before.
    /// Answers whether there was room.
    pub fn insert(&mut self, text: &str) -> bool {
        let text = if self.is_plain() {
            clean_plain(text)
        } else {
            clean(text)
        };
        if text.is_empty() {
            return true;
        }
        self.note_own();
        let format = self.typing_format();
        let mut piece = Block::new(Shape::default());
        // A line break alone says nothing yet.
        if let Some(prefix) = self.own_prefix().filter(|_| text != "\n") {
            let formatted = !self.is_plain();
            let marked = Format {
                bold: formatted,
                italic: formatted,
                link: None,
                ..format.clone()
            };
            piece.push(prefix, &marked);
        }
        piece.push(&text, &format);
        self.put(&[piece], Group::Typing)
    }

    /// `text` from outside in the place of the selection: a block per line, shaped as the one
    /// the caret is in. Answers whether there was room.
    pub fn paste_text(&mut self, text: &str) -> bool {
        // Its tabs stay what they are: nothing else says where a column begins.
        if self.is_plain() {
            return self.put(&from_plain(text), Group::Single);
        }
        let text = clean(text);
        let format = self.typing_format();
        let at = self.block(self.selection.ends().0.block);
        // A cell is never a line of its own.
        let shape = match at.cell() {
            Some(_) => Shape::default(),
            None => at.beside().shape,
        };
        let blocks = from_text(&text, shape, &format);
        self.put(&blocks, Group::Single)
    }

    /// `piece` in the place of the selection; a table over chosen columns goes into their cells
    /// (`columns`). Answers whether there was room.
    pub fn paste(&mut self, piece: &Document) -> bool {
        if self.selection.columns.is_some()
            && let Some(done) = self.put_table(piece)
        {
            return done;
        }
        let mut blocks = piece.blocks.clone();
        // What the program knew it by stays where it was copied.
        blocks.iter_mut().for_each(|block| block.shape.mark = None);
        self.put(&blocks, Group::Single)
    }

    /// `pieces` in the place of the selection: the first joins the text before it, the last the
    /// text after it.
    pub(super) fn put(&mut self, pieces: &[Block], group: Group) -> bool {
        let (start, end) = self.selection.ends();
        let Some((first, rest)) = pieces.split_first() else {
            return true;
        };
        if self.selection.columns.is_some() {
            return self.put_in_columns(pieces, group);
        }
        if self.touches_cell(start, end) {
            return self.put_in_cells(pieces, group);
        }
        if self.puts_by_rule(pieces) {
            return self.put_by_rule(pieces, group);
        }
        let adds: usize = pieces.iter().map(Block::len).sum();
        let table = first.cell().is_some();
        let blocks = self.doc.blocks.len() + rest.len() + usize::from(table);
        if self.size + adds > MAX_TEXT || blocks > MAX_BLOCKS + (end.block - start.block) {
            return false;
        }
        let head = self.block(start.block).slice(0..start.offset);
        let last = self.block(end.block);
        let tail = last.slice(end.offset..last.len());
        let mut joined = head;
        // An empty line takes the shape of what comes into it; a plain paragraph has none.
        let bare = joined.is_empty() && (tail.is_empty() || !rest.is_empty());
        if bare && !table && first.shape != Shape::default() {
            joined.shape = first.shape;
        }
        let mut new = Vec::with_capacity(pieces.len() + 1);
        if table {
            // A table joins nothing; an empty line before it stays only to part it from another.
            let before = start.block.checked_sub(1);
            let parts = before.is_some_and(|at| self.block(at).cell().is_some());
            if parts || !joined.is_empty() {
                new.push(joined);
            }
            new.push(first.clone());
        } else {
            joined.append(first);
            new.push(joined);
        }
        new.extend(rest.iter().cloned());
        let closing = new.last_mut().expect("the first piece is in it");
        let offset = closing.len();
        closing.append(&tail);
        // The join may have made one grapheme of two.
        let offset = graphemes::snap(closing.text(), offset);
        let group = if start == end { group } else { group.opened() };
        let after = Selection::at(Pos::new(start.block + new.len() - 1, offset));
        self.replace(start.block..end.block + 1, new, group, after);
        self.pending = None;
        true
    }

    /// Enter: the block is split. In an empty list item or quote it ends that instead.
    pub fn enter(&mut self) -> bool {
        let start = self.begin();
        let chosen = !self.selection.is_empty();
        let block = self.block(start.block);
        let (shape, empty) = (block.shape, block.is_empty());
        if !chosen && start == Pos::default() && block.cell().is_some() {
            // Before a table that begins the text: a line to write on.
            let after = Selection::default();
            self.replace(0..0, vec![Block::default()], Group::Single, after);
            return true;
        }
        if self.on_rule() {
            return self.enter_at_rule();
        }
        if !chosen && empty && self.leave() {
            return true;
        }
        if let Some(done) = self.enter_styled() {
            return done;
        }
        let format = self.typing_format();
        self.note_own();
        // A line of the writer's own, parted: both are.
        let own = self.is_own(start.block);
        let done = self.put(&[Block::new(shape), Block::new(shape)], Group::Single);
        if own && done {
            self.is_own_now(start.block);
            self.is_own_now(start.block + 1);
        }
        // The next line goes on in the same format.
        if done && format != Format::default() {
            self.pending = Some(Format {
                link: None,
                ..format
            });
        }
        done
    }

    /// Steps the caret's block out of its list, else out of one quote; `false` when it was a
    /// plain paragraph.
    fn leave(&mut self) -> bool {
        let at = self.selection.caret.block;
        let mut block = self.block(at).clone();
        let styled = block.shape.para.style.look().is_some();
        match &mut block.shape {
            Shape {
                kind: Kind::Cell(_),
                ..
            } => return false,
            Shape {
                kind: Kind::Item { level, .. },
                ..
            } if *level > 0 => *level -= 1,
            shape if shape.kind != Kind::Paragraph => shape.kind = Kind::Paragraph,
            shape if styled => shape.para.style = Style::Normal,
            shape if shape.quote > 0 => shape.quote -= 1,
            _ => return false,
        }
        self.replace(at..at + 1, vec![block], Group::Single, self.selection);
        if styled {
            self.pending = None;
        }
        true
    }
}
