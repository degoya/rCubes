//! A table of foreign HTML as the document's: its rows made whole, with its lines,
//! fills, widths and merged cells. A cell holds text of one piece: its
//! paragraphs become lines, a list's marks letters. What is only a page's frame stays text as
//! before - a table around other tables, one column without a border.

use crate::rich::html::{Element, Node, Tag, css::Length};

use super::{
    Align, Block, Format, Kind, MAX_BLOCKS, Shape,
    html_in::{Around, Reader},
    html_para::line_of,
    picture::{MARK, Picture},
    table::{Grid, MAX_COLUMNS, WIDTHS, empty},
    text::flat,
};

/// A table's cells as they were found, by row: each with its row's element.
type Rows<'a> = Vec<(&'a Element, Vec<&'a Element>)>;

/// The rows of `table`; `None` when something else stands in it.
fn rows<'a>(table: &'a Element, found: &mut Rows<'a>) -> Option<()> {
    for node in &table.children {
        let element = match node {
            Node::Text(text) if text.trim().is_empty() => continue,
            Node::Text(_) => return None,
            Node::Element(element) => element,
        };
        match element.tag {
            Tag::Caption => {}
            Tag::Tbody | Tag::Thead | Tag::Tfoot => rows(element, found)?,
            Tag::Tr if !element.attrs.style.hidden => {
                let mut cells: Vec<&Element> = Vec::new();
                for node in &element.children {
                    match node {
                        Node::Element(cell) if matches!(cell.tag, Tag::Td | Tag::Th) => {
                            cells.push(cell);
                        }
                        Node::Text(text) if text.trim().is_empty() => {}
                        _ => return None,
                    }
                }
                found.push((element, cells));
            }
            Tag::Tr => {}
            _ => return None,
        }
    }
    Some(())
}

/// Whether another table stands in `nodes`.
fn holds_table(nodes: &[Node]) -> bool {
    nodes.iter().any(|node| match node {
        Node::Element(element) => element.tag == Tag::Table || holds_table(&element.children),
        Node::Text(_) => false,
    })
}

/// The elements of `rows` at their places, every row whole: the cells in the order they were
/// found, and for each place the number of the one that lies there. A place nobody took has a
/// number of its own, behind those.
struct Found<'a> {
    columns: usize,
    cells: Vec<(usize, &'a Element)>,
    places: Vec<usize>,
}

fn places<'a>(rows: &Rows<'a>) -> Option<Found<'a>> {
    const NOBODY: usize = usize::MAX;
    let mut cells = Vec::new();
    let mut lines: Vec<Vec<usize>> = Vec::with_capacity(rows.len());
    // The columns still taken from above: for how many rows, and by which cell.
    let mut taken: Vec<(u16, usize)> = Vec::new();
    for (row, (_, found)) in rows.iter().enumerate() {
        let mut line: Vec<usize> = Vec::new();
        let skip = |line: &mut Vec<usize>, taken: &mut [(u16, usize)]| {
            while let Some((rows, cell)) = taken.get_mut(line.len()).filter(|one| one.0 > 0) {
                *rows -= 1;
                line.push(*cell);
            }
        };
        for cell in found {
            skip(&mut line, &mut taken);
            let number = cells.len();
            cells.push((row, *cell));
            let across = cell.attrs.colspan.unwrap_or(1);
            // A long text over empty cells is no merged one.
            let parts = cell.attrs.style.unmerged;
            for part in 0..across {
                let column = line.len();
                if column >= usize::from(MAX_COLUMNS) {
                    return None;
                }
                let here = if part > 0 && parts { NOBODY } else { number };
                line.push(here);
                if taken.len() <= column {
                    taken.resize(column + 1, (0, NOBODY));
                }
                taken[column] = (cell.attrs.rowspan.unwrap_or(1) - 1, here);
            }
        }
        // What is left of the cells above.
        for (column, (rows, cell)) in taken.iter_mut().enumerate().skip(line.len()) {
            if *rows > 0 {
                *rows -= 1;
                line.resize(column, NOBODY);
                line.push(*cell);
            }
        }
        lines.push(line);
    }
    let columns = lines.iter().map(Vec::len).max()?;
    let mut next = cells.len();
    let places = lines.into_iter().flat_map(|mut line| {
        line.resize(columns, NOBODY);
        line
    });
    let places = places.map(|cell| {
        if cell == NOBODY {
            next += 1;
            next - 1
        } else {
            cell
        }
    });
    Some(Found {
        columns,
        places: places.collect(),
        cells,
    })
}

/// The room between a cell's edges and what stands in it, both sides together.
const PADDING: usize = 12;

/// About how wide a letter is.
const LETTER: usize = 8;

/// About how wide `cell` has to be: for its widest picture, and for its longest line. 0 for none.
fn taken(cell: &Block) -> (usize, usize) {
    let room = |wide: usize| if wide > 0 { wide + PADDING } else { 0 };
    let wide = |(_, picture): (usize, &std::sync::Arc<Picture>)| usize::from(picture.width);
    // One pass over both: a cell may have many lines and many pictures.
    let mut pictures = cell.pictures().peekable();
    let mut start = 0;
    let mut longest = 0;
    for line in cell.text().split('\n') {
        let end = start + line.len();
        let letters = line.chars().filter(|c| *c != MARK).count();
        let mut taken = letters * LETTER;
        while let Some(picture) = pictures.next_if(|(at, _)| *at < end) {
            taken += wide(picture);
        }
        longest = longest.max(taken);
        start = end + 1;
    }
    let picture = cell.pictures().map(wide).max().unwrap_or_default();
    (room(picture), room(longest))
}

/// The width of every column in pixels, by the table's `col`s, else by its cells; none (0) when
/// nothing says one. A column without one gets what the others have on average. Where pictures
/// stand in `cells` a mail program makes room for them: no column is narrower than
/// its pictures, and one without a width is as wide as what stands in it.
fn widths(table: &Element, found: &Found<'_>, cells: &[Block]) -> Vec<u16> {
    let mut widths = table.attrs.columns.clone();
    widths.resize(found.columns, 0);
    if widths.contains(&0) {
        for (at, number) in found.places.iter().enumerate() {
            let width = &mut widths[at % found.columns];
            if *width == 0
                && let Some((_, cell)) = found.cells.get(*number)
                && cell.attrs.colspan.unwrap_or(1) == 1
                && let Some(Length::Px(px)) = cell.attrs.style.width
            {
                *width = px;
            }
        }
    }
    let shared = widths.iter().all(|px| *px == 0)
        && matches!(table.attrs.style.width, Some(Length::Percent(_)));
    if !shared && cells.iter().any(Block::has_picture) {
        // One that goes over many rows stands in as many places.
        let taken: Vec<_> = cells.iter().map(taken).collect();
        let mut least = vec![(0, 0); found.columns];
        for (at, number) in found.places.iter().enumerate() {
            let merged = found.cells.get(*number);
            let merged = merged.is_some_and(|(_, cell)| cell.attrs.colspan.unwrap_or(1) > 1);
            if let Some((picture, all)) = taken.get(*number).copied().filter(|_| !merged) {
                let least = &mut least[at % found.columns];
                *least = (least.0.max(picture), least.1.max(all));
            }
        }
        for (width, (picture, all)) in widths.iter_mut().zip(least) {
            let least = if *width == 0 { all } else { picture };
            *width = (*width).max(u16::try_from(least).unwrap_or(*WIDTHS.end()));
        }
    }
    let known: Vec<usize> = widths.iter().map(|px| usize::from(*px)).collect();
    let count = known.iter().filter(|px| **px > 0).count();
    if count == 0 {
        return widths;
    }
    let average = known.iter().sum::<usize>() / count;
    for width in &mut widths {
        if *width == 0 {
            *width = u16::try_from(average).unwrap_or(*WIDTHS.end());
        }
        *width = (*width).clamp(*WIDTHS.start(), *WIDTHS.end());
    }
    widths
}

impl Reader<'_> {
    /// Reads `table` as a table; `false`: as text, it is none of the document's.
    pub(super) fn table(&mut self, table: &Element, format: &Format, around: Around) -> bool {
        let mut found = Rows::new();
        if around.item || rows(table, &mut found).is_none() || holds_table(&table.children) {
            return false;
        }
        let Some(mut grid) = places(&found).filter(|grid| grid.columns > 0) else {
            return false;
        };
        let columns = grid.columns;
        if columns < 2 && !table.has_border() {
            return false;
        }
        for node in &table.children {
            if let Node::Element(caption) = node
                && caption.tag == Tag::Caption
            {
                self.element(caption, format, around);
            }
        }
        self.finish();
        let shape = Shape {
            quote: around.quote,
            mark: around.mark,
            ..Shape::default()
        };
        self.part(shape, false);
        // The rows there is room for; a line before it when another table ends there, and one
        // after it.
        let room = self
            .cells
            .min(MAX_BLOCKS.saturating_sub(self.blocks.len() + 2));
        let room = room / columns * columns;
        if grid.places.len() > room {
            grid.places.truncate(room);
            self.cut = true;
            if room == 0 {
                return true;
            }
        }
        self.part_tables();
        // The table's own border is all its cells'; else each has the lines it says.
        let all = table.attrs.style.edges.any();
        let rows = grid.places.len() / columns;
        let mut cells = Vec::with_capacity(grid.cells.len());
        for (row, cell) in &grid.cells {
            let mut block = empty(1, 0, all, around.quote);
            if *row >= rows {
                break;
            }
            let row = &found[*row].0.attrs.style;
            let mut format = format.clone();
            self.style(Tag::Tr, row, &mut format);
            let style = &cell.attrs.style;
            self.style(cell.tag, style, &mut format);
            let around = around.aligned(row).aligned(style);
            block.shape.align = around.align;
            block.shape.para.line = line_of(style).flatten();
            if let Kind::Cell(look) = &mut block.shape.kind {
                if !all {
                    look.edges = style.edges;
                }
                let behind = row.background.or(table.attrs.style.background);
                look.fill = style.background.or(behind);
            }
            if !style.hidden {
                self.cell(cell, &format, around, &mut block);
            }
            cells.push(block);
        }
        // Cells nobody wrote; the numbers of the rows left out are not asked for.
        let nobody = grid.places.iter().max().map_or(0, |last| last + 1);
        cells.resize(nobody.max(cells.len()), empty(1, 0, all, around.quote));
        for cell in &mut cells {
            cell.shape.mark = around.mark;
        }
        let grid = Grid {
            columns,
            widths: widths(table, &grid, &cells),
            places: grid.places,
            cells,
        };
        self.blocks.extend(grid.done());
        true
    }

    /// An empty line when the last block is a table's.
    pub(super) fn part_tables(&mut self) {
        if self.blocks.last().is_some_and(|last| last.cell().is_some()) {
            self.blocks.push(Block::default());
        }
    }

    /// The content of `cell` in one piece, within what the whole document may still take.
    fn cell(&mut self, cell: &Element, format: &Format, around: Around, into: &mut Block) {
        let mut inner = self.inner();
        inner.nodes(&cell.children, format, around.inside());
        inner.finish();
        (self.text, self.count, self.links) = (inner.text, inner.count, inner.links);
        self.cut |= inner.cut;
        // Word aligns the paragraphs in a cell, not the cell.
        let align = inner.blocks.first().map(|first| first.shape.align);
        if let Some(align) = align.filter(|align| *align != Align::default())
            && inner.blocks.iter().all(|block| block.shape.align == align)
        {
            into.shape.align = align;
        }
        let line = inner.blocks.first().and_then(|first| first.shape.para.line);
        if line.is_some() && inner.blocks.iter().all(|one| one.shape.para.line == line) {
            into.shape.para.line = line;
        }
        into.append(&flat(&inner.blocks));
    }
}
