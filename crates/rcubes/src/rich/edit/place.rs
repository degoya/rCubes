//! Places in the document and the selection between two of them.

/// A place in the document: a block and a byte of its text, between two graphemes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pos {
    /// The block, counted from 0.
    pub block: usize,
    /// The byte in the block's text.
    pub offset: usize,
}

impl Pos {
    /// The byte `offset` of the block `block`.
    #[must_use]
    pub fn new(block: usize, offset: usize) -> Self {
        Self { block, offset }
    }
}

/// The selection: from where it was started to the caret; equal when nothing is chosen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Selection {
    /// Where choosing began.
    pub anchor: Pos,
    /// Where the caret is.
    pub caret: Pos,
    /// The columns of the table both ends are in, when whole columns are chosen (`columns`): the
    /// ends then stand in the chosen cells of one row, and the other rows' are chosen too.
    pub columns: Option<Columns>,
}

/// Chosen columns beside each other: the one it began with and the one it was drawn to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Columns {
    /// The byte where choosing began.
    pub anchor: usize,
    /// The byte where the caret is.
    pub caret: usize,
}

impl Columns {
    /// The first and the last one.
    #[must_use]
    pub fn ends(&self) -> (usize, usize) {
        (self.anchor.min(self.caret), self.anchor.max(self.caret))
    }
}

impl Selection {
    /// Nothing chosen, the caret at `pos`.
    #[must_use]
    pub fn at(pos: Pos) -> Self {
        Self::of(pos, pos)
    }

    /// The text from `anchor` to `caret`.
    #[must_use]
    pub fn of(anchor: Pos, caret: Pos) -> Self {
        Self {
            anchor,
            caret,
            columns: None,
        }
    }

    /// The first and the last place; of chosen columns those in one row.
    #[must_use]
    pub fn ends(&self) -> (Pos, Pos) {
        (self.anchor.min(self.caret), self.anchor.max(self.caret))
    }

    /// Whether nothing is chosen.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        // A chosen column is chosen with nothing in its cells too.
        self.anchor == self.caret && self.columns.is_none()
    }
}
