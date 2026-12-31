//! Text with tabs as a table: what a spreadsheet puts on the clipboard beside its
//! HTML - a line a row, a tab between two cells, a cell with a line break, a tab or a quote in
//! it in quotes.

use super::{
    Block, Document, Format, Shape, clean, split,
    table::{Grid, MAX_CELLS, MAX_COLUMNS, empty},
};

/// The cells of `text` by rows, at most `most` of them; the `bool`: there are more.
fn rows(text: &str, most: usize) -> (Vec<Vec<String>>, bool) {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut rest = text.trim_end_matches('\n');
    let mut rows = vec![Vec::new()];
    let mut count = 0;
    loop {
        if count == most {
            return (rows, true);
        }
        let (cell, behind) = quoted(rest).unwrap_or_else(|| {
            let end = rest.find(['\t', '\n']).unwrap_or(rest.len());
            (rest[..end].to_owned(), end)
        });
        if let Some(row) = rows.last_mut() {
            row.push(cell);
        }
        count += 1;
        match rest[behind..].chars().next() {
            None => return (rows, false),
            Some('\n') => rows.push(Vec::new()),
            Some(_) => {}
        }
        rest = &rest[behind + 1..];
    }
}

/// The quoted cell `text` begins with, and where it ends; `None` when the quotes are the
/// text's own.
fn quoted(text: &str) -> Option<(String, usize)> {
    let inside = text.strip_prefix('"')?;
    let mut cell = String::new();
    let mut chars = inside.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if c != '"' {
            cell.push(c);
        } else if chars.next_if(|(_, next)| *next == '"').is_some() {
            cell.push('"');
        } else {
            let end = at + 2;
            let good = matches!(text[end..].chars().next(), None | Some('\t' | '\n'));
            // Without one of the reasons for quotes they were typed.
            let needed = cell.contains(['\t', '\n', '"']);
            return (good && needed).then_some((cell, end));
        }
    }
    None
}

/// Whether `text` looks like a table: several columns, as many in every row.
#[must_use]
pub fn is_table(text: &str) -> bool {
    if !text.contains('\t') {
        return false;
    }
    let (mut rows, cut) = rows(text, MAX_CELLS);
    if cut {
        rows.pop();
    }
    let columns = rows.first().map_or(0, Vec::len);
    (2..=usize::from(MAX_COLUMNS)).contains(&columns) && rows.iter().all(|row| row.len() == columns)
}

/// `text` as a table with lines, its short rows filled up; the `bool`: not all of it. `None`:
/// it has no tab, or more columns than a table.
#[must_use]
pub fn table(text: &str) -> Option<(Document, bool)> {
    if !text.contains('\t') {
        return None;
    }
    let (mut rows, mut cut) = rows(text, MAX_CELLS);
    let columns = rows.iter().map(Vec::len).max()?;
    if !(2..=usize::from(MAX_COLUMNS)).contains(&columns) {
        return None;
    }
    // Empty cells count as well.
    if rows.len() > MAX_CELLS / columns {
        rows.truncate(MAX_CELLS / columns);
        cut = true;
    }
    let mut cells = Vec::with_capacity(rows.len() * columns);
    for row in rows {
        for column in 0..columns {
            let mut cell = empty(1, 0, true, 0);
            let mut text = Block::new(Shape::default());
            let words = row.get(column).map_or("", String::as_str);
            text.push(&clean(words), &Format::default());
            let mut pieces = split(text).into_iter();
            cell.append(&pieces.next().unwrap_or_default());
            cut |= pieces.next().is_some();
            cells.push(cell);
        }
    }
    let grid = Grid {
        columns,
        widths: Vec::new(),
        places: (0..cells.len()).collect(),
        cells,
    };
    let mut blocks = grid.done();
    // A line to go on in.
    blocks.push(Block::default());
    Some((Document::new(blocks), cut))
}

#[cfg(all(test, feature = "html"))]
#[path = "../tabs_tests.rs"]
mod tests;
