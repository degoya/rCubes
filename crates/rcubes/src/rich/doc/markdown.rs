//! Markdown as a piece of the text: headings, emphasis, code, links,
//! lists, quotes, rules and tables, as GitHub and the assistants write them. HTML between it
//! stays the text it is, a picture is its words, and an address goes through
//! `crate::rich::url::link` as everywhere; so nothing written here loads or runs. What is no
//! Markdown after all stays as it was typed.

mod inline;
mod write;

pub use write::to_markdown;

use inline::{mono, words};

use super::{
    Block, Document, Format, Kind, List, MAX_BLOCKS, MAX_LEVEL, MAX_QUOTE, MAX_RUNS, MAX_TEXT,
    Shape, Style, clean, split, table,
};

/// The headings' styles, the largest first; the rest are bold.
const HEADINGS: [Style; 3] = [Style::Heading1, Style::Heading2, Style::Heading3];

#[derive(Default)]
struct Reader {
    blocks: Vec<Block>,
    runs: usize,
    /// The indents of the open list's items, the outermost first.
    indents: Vec<usize>,
    /// The line before was blank.
    gap: bool,
    /// The last block takes another line of its paragraph.
    open: bool,
    /// The quote of the line before.
    quote: u8,
}

/// `text` as a document, and whether a limit left something out.
#[must_use]
pub fn from_markdown(text: &str) -> (Document, bool) {
    let mut end = text.len().min(MAX_TEXT);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let mut cut = end < text.len();
    let text = clean(&text[..end]);
    let lines: Vec<&str> = text.split('\n').collect();
    let mut reader = Reader::default();
    let mut at = 0;
    while at < lines.len() {
        at += reader.line(&lines[at..]);
        if reader.blocks.len() >= MAX_BLOCKS {
            cut |= at < lines.len();
            break;
        }
    }
    reader.part_tables();
    cut |= reader.blocks.len() > MAX_BLOCKS || size_of(&reader.blocks) > MAX_TEXT;
    if cut {
        // Cut between tables' rows no table would be whole.
        let mut size = 0;
        let fit = reader.blocks.iter().take(MAX_BLOCKS);
        let fit = fit.take_while(|block| {
            size += block.len();
            size <= MAX_TEXT
        });
        let mut fit = fit.count();
        while fit > 0 && reader.blocks[fit - 1].cell().is_some() {
            fit -= 1;
        }
        reader.blocks.truncate(fit);
    }
    (Document::new(reader.blocks), cut)
}

fn size_of(blocks: &[Block]) -> usize {
    blocks.iter().map(Block::len).sum()
}

impl Reader {
    /// Reads the first of `lines`, and those that belong to it; how many.
    fn line(&mut self, lines: &[&str]) -> usize {
        let (quote, line) = unquoted(lines[0]);
        if quote != self.quote {
            self.open = false;
            self.indents.clear();
            self.quote = quote;
        }
        let indent = line.len() - line.trim_start().len();
        let text = line.trim();
        if text.is_empty() {
            self.gap = !self.blocks.is_empty();
            self.open = false;
            return 1;
        }
        if let Some(fence) = fence(text) {
            return self.code(lines, fence);
        }
        if let Some(read) = self.table(lines) {
            return read;
        }
        if is_rule(text) {
            self.start(Kind::Rule);
            self.open = false;
            return 1;
        }
        if let Some((level, text)) = heading(text) {
            let mut format = Format {
                bold: true,
                ..Format::default()
            };
            let style = HEADINGS.get(level - 1).copied().unwrap_or_default();
            if let Some(look) = style.look() {
                look.put(&mut format);
            }
            self.start(Kind::Paragraph).shape.para.style = style;
            self.words(text, &format);
            self.open = false;
            return 1;
        }
        if let Some((list, rest)) = item(text) {
            while self.indents.last().is_some_and(|last| *last > indent) {
                self.indents.pop();
            }
            if self.indents.last().is_none_or(|last| indent > last + 1) {
                self.indents.push(indent);
            }
            let level = u8::try_from(self.indents.len() - 1).unwrap_or(MAX_LEVEL);
            let level = level.min(MAX_LEVEL);
            self.start(Kind::Item { list, level });
            let (done, rest) = task(rest);
            if let Some(done) = done {
                self.words(done, &Format::default());
            }
            self.words(rest, &Format::default());
            self.open = true;
        } else if self.open {
            // A line broken by the editor it was written in; two blanks or a backslash at its
            // end break it for the reader.
            let broken = self
                .blocks
                .last()
                .is_some_and(|last| last.text().ends_with('\n'));
            if !broken && let Some(last) = self.blocks.last_mut() {
                let format = last.format_at(last.len());
                last.push(
                    " ",
                    &Format {
                        link: None,
                        ..format
                    },
                );
            }
            self.words(text, &Format::default());
        } else {
            self.start(Kind::Paragraph);
            self.words(text, &Format::default());
            self.open = true;
        }
        // The next line decides: at the end of a paragraph a break is nothing.
        let marks = text.len() - text.trim_end_matches('\\').len();
        // Two of them are one that is meant.
        let hard = line.ends_with("  ") || marks % 2 == 1;
        let goes_on = lines
            .get(1)
            .is_some_and(|next| !unquoted(next).1.trim().is_empty());
        if hard
            && goes_on
            && self.open
            && let Some(last) = self.blocks.last_mut()
        {
            if marks % 2 == 1 && last.text().ends_with('\\') {
                *last = last.slice(0..last.len() - 1);
            }
            last.push("\n", &Format::default());
        }
        1
    }

    /// A new block, an empty one before it where a blank line stood; items stay together.
    fn start(&mut self, kind: Kind) -> &mut Block {
        let item = matches!(kind, Kind::Item { .. });
        if !item {
            self.indents.clear();
        }
        let shape = Shape {
            kind,
            quote: self.quote,
            ..Shape::default()
        };
        if let Some(last) = self.blocks.last() {
            let between = item && matches!(last.shape.kind, Kind::Item { .. });
            if self.gap && !between {
                let quote = last.shape.quote.min(self.quote);
                self.blocks.push(Block::new(Shape {
                    quote,
                    ..Shape::default()
                }));
            }
        }
        self.gap = false;
        let at = self.blocks.len();
        self.blocks.push(Block::new(shape));
        &mut self.blocks[at]
    }

    /// Adds `text` with its marks to the last block, a long one split.
    fn words(&mut self, text: &str, format: &Format) {
        let Some(mut block) = self.blocks.pop() else {
            return;
        };
        self.runs += words(&mut block, text, format, self.runs < MAX_RUNS);
        self.blocks.extend(split(block));
    }

    /// The lines up to the fence that ends the code, as they are.
    fn code(&mut self, lines: &[&str], fence: &str) -> usize {
        let quote = self.quote;
        let inside = lines[1..]
            .iter()
            .map(|line| if quote == 0 { *line } else { unquoted(line).1 })
            .take_while(|line| !line.trim().starts_with(fence));
        let inside: Vec<&str> = inside.collect();
        let mut block = std::mem::take(self.start(Kind::Paragraph));
        self.blocks.pop();
        block.push(&inside.join("\n"), &mono());
        self.blocks.extend(split(block));
        self.open = false;
        // The fences with it; the last may be missing.
        (inside.len() + 2).min(lines.len())
    }

    /// A table: a row, the line of hyphens under it, and the rows to the first other line.
    fn table(&mut self, lines: &[&str]) -> Option<usize> {
        let row = |line: &str| {
            let (quote, line) = unquoted(line);
            (quote == self.quote && line.contains('|')).then(|| cells(line))
        };
        let head = row(lines[0])?;
        let under = row(lines.get(1)?)?;
        let is_line = |cell: &String| {
            let cell = cell.strip_prefix(':').unwrap_or(cell);
            let cell = cell.strip_suffix(':').unwrap_or(cell);
            !cell.is_empty() && cell.bytes().all(|byte| byte == b'-')
        };
        let columns = head.len();
        if under.len() != columns
            || columns > usize::from(table::MAX_COLUMNS)
            || !under.iter().all(is_line)
        {
            return None;
        }
        // One more than there is room for, so the end that is missing is told.
        let room = MAX_BLOCKS.saturating_sub(self.blocks.len()) / columns + 1;
        let rows: Vec<Vec<String>> = lines[2..]
            .iter()
            .map_while(|line| row(line))
            .take(room)
            .collect();
        let quote = self.quote;
        // The blank line before it, as before every block.
        self.start(Kind::Paragraph);
        self.blocks.pop();
        for (number, row) in std::iter::once(&head).chain(&rows).enumerate() {
            for column in 0..columns {
                let mut cell = table::empty(columns, column, true, quote);
                let format = Format {
                    bold: number == 0,
                    ..Format::default()
                };
                let text = row.get(column).map_or("", String::as_str);
                self.runs += words(&mut cell, text, &format, self.runs < MAX_RUNS);
                self.blocks.push(cell);
            }
        }
        self.open = false;
        Some(rows.len() + 2)
    }

    /// An empty paragraph between two tables and behind one that ends the text.
    fn part_tables(&mut self) {
        let starts = |block: &Block| block.cell().is_some_and(|cell| cell.column == 0);
        let mut out: Vec<Block> = Vec::with_capacity(self.blocks.len() + 1);
        for block in self.blocks.drain(..) {
            let other = out.last().and_then(|last| {
                let before = last.cell()?;
                let cell = block.cell()?;
                Some(before.columns != cell.columns || last.shape.quote != block.shape.quote)
            });
            if other == Some(true) && starts(&block) {
                out.push(Block::default());
            }
            out.push(block);
        }
        if out.last().is_some_and(|last| last.cell().is_some()) {
            out.push(Block::default());
        }
        self.blocks = out;
    }
}

/// How deep `line` is quoted, and what it says.
fn unquoted(line: &str) -> (u8, &str) {
    let mut quote = 0;
    let mut rest = line;
    while let Some(inside) = rest.trim_start().strip_prefix('>') {
        // A blank belongs to the mark.
        rest = inside.strip_prefix(' ').unwrap_or(inside);
        quote += 1;
        if quote == MAX_QUOTE {
            break;
        }
    }
    (quote, rest)
}

/// The three marks that open code, without the language behind them.
fn fence(text: &str) -> Option<&'static str> {
    let fence = ["```", "~~~"]
        .into_iter()
        .find(|fence| text.starts_with(fence))?;
    // ```` ```code``` ```` on one line is words.
    (!text[fence.len()..].contains(fence)).then_some(fence)
}

fn is_rule(text: &str) -> bool {
    let mark = text.chars().next().filter(|mark| "-*_".contains(*mark));
    mark.is_some_and(|mark| {
        text.chars().all(|c| c == mark || c == ' ')
            && text.chars().filter(|c| *c == mark).count() >= 3
    })
}

fn heading(text: &str) -> Option<(usize, &str)> {
    let rest = text.trim_start_matches('#');
    let level = text.len() - rest.len();
    let rest = rest.strip_prefix(' ')?.trim();
    // The marks behind it belong to it only behind a blank: `C#` keeps its own.
    let closed = rest.trim_end_matches('#');
    let is_closed = closed.is_empty() || closed.ends_with(' ');
    let rest = if is_closed { closed.trim() } else { rest };
    (1..=6).contains(&level).then_some((level, rest))
}

fn item(text: &str) -> Option<(List, &str)> {
    if let Some(rest) = ["- ", "* ", "+ "]
        .iter()
        .find_map(|mark| text.strip_prefix(mark))
    {
        return Some((List::Bullets, rest.trim_start()));
    }
    let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
    let digits = text.len() - rest.len();
    let rest = rest
        .strip_prefix(". ")
        .or_else(|| rest.strip_prefix(") "))?;
    (1..=9)
        .contains(&digits)
        .then(|| (List::Numbers, rest.trim_start()))
}

/// The box of a task, done or not.
fn task(text: &str) -> (Option<&'static str>, &str) {
    if let Some(rest) = text.strip_prefix("[ ] ") {
        return (Some("\u{2610} "), rest);
    }
    let done = text
        .strip_prefix("[x] ")
        .or_else(|| text.strip_prefix("[X] "));
    done.map_or((None, text), |rest| (Some("\u{2611} "), rest))
}

/// The cells of a table's line; a bar behind a backslash is text.
fn cells(line: &str) -> Vec<String> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let mut cells = vec![String::new()];
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                chars.next();
                cells.last_mut().expect("one at least").push('|');
            }
            '|' => cells.push(String::new()),
            c => cells.last_mut().expect("one at least").push(c),
        }
    }
    // The bar that ends the line.
    if cells.len() > 1 && cells.last().is_some_and(|last| last.trim().is_empty()) {
        cells.pop();
    }
    cells.iter().map(|cell| cell.trim().to_owned()).collect()
}

#[cfg(all(test, feature = "html"))]
#[path = "../markdown_tests.rs"]
mod tests;
