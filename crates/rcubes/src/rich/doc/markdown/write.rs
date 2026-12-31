//! A document as Markdown. What Markdown has no mark for is left out: fonts, colours, sizes,
//! underlines and where the lines stand. A picture is its words.

use super::super::{Block, Document, Format, Kind, List, Picture, Style, text::count};
use super::inline::mono;

/// Bold, italic, struck through.
type Marks = [bool; 3];
const MARKS: [&str; 3] = ["**", "*", "~~"];

/// `doc` as Markdown, which [`from_markdown`](super::from_markdown) reads again.
#[must_use]
pub fn to_markdown(doc: &Document) -> String {
    let mut out = String::with_capacity(doc.size() + doc.blocks.len() * 4);
    let mut counts: Vec<(List, u32)> = Vec::new();
    // The levels of the open list's items, the outermost first.
    let mut levels: Vec<u8> = Vec::new();
    let mut above: Option<&Block> = None;
    let mut at = 0;
    while let Some(block) = doc.blocks.get(at) {
        let start = at;
        at += 1;
        let is_item = matches!(block.shape.kind, Kind::Item { .. });
        // A blank line parts all others anyway, and an item without words is none.
        if block.text().trim().is_empty() && !block.is_rule() && block.cell().is_none() {
            continue;
        }
        let quote = usize::from(block.shape.quote);
        if let Some(last) = above {
            let deep = usize::from(last.shape.quote);
            let is_list = matches!(last.shape.kind, Kind::Item { .. });
            if !(is_list && is_item && deep == quote) {
                counts.clear();
                levels.clear();
                out.push_str("> ".repeat(quote.min(deep)).trim_end());
                out.push('\n');
            }
        }
        above = Some(block);
        let quoted = "> ".repeat(quote);
        let mut put = |before: &str, line: &str| {
            let line = format!("{quoted}{before}{line}");
            out.push_str(line.trim_end());
            out.push('\n');
        };
        if let Some(cell) = block.cell() {
            let cell_quote = block.shape.quote;
            let columns = usize::from(cell.columns).max(1);
            let rest = &doc.blocks[start..];
            let same = |block: &&Block| {
                let own = block.cell();
                own.is_some_and(|own| own.columns == cell.columns)
                    && block.shape.quote == cell_quote
            };
            let count = rest.iter().take_while(same).count();
            for (number, row) in rest[..count].chunks(columns).enumerate() {
                let cells: Vec<String> = row.iter().map(|cell| in_cell(cell, number)).collect();
                put("", &format!("| {} |", cells.join(" | ")));
                if number == 0 {
                    put("", &format!("|{}", " --- |".repeat(columns)));
                }
            }
            at = start + count.max(1);
            continue;
        }
        if block.is_rule() {
            put("", "---");
            continue;
        }
        let words = block.in_words(&Picture::words);
        let level = match block.shape.para.style {
            Style::Heading1 | Style::Title => 1,
            Style::Heading2 | Style::Subtitle => 2,
            Style::Heading3 => 3,
            Style::Normal | Style::NoSpacing => 0,
        };
        if let Kind::Item { list, level } = block.shape.kind {
            while levels.last().is_some_and(|last| *last >= level) {
                levels.pop();
            }
            let depth = levels.len();
            levels.push(level);
            let number = count(&mut counts, list, u8::try_from(depth).unwrap_or(u8::MAX));
            let mark = match list {
                List::Bullets => "- ".to_owned(),
                List::Numbers => format!("{number}. "),
            };
            let indent = "    ".repeat(depth);
            let next = format!("{indent}{}", " ".repeat(mark.len()));
            let mut lines = lines(&words, false).into_iter();
            let first = lines.next().unwrap_or_default();
            let boxed = [("\u{2610}", "[ ]"), ("\u{2611}", "[x]")];
            let done = boxed.iter().find_map(|(sign, mark)| {
                let rest = first.strip_prefix(sign)?;
                rest.starts_with(' ').then(|| format!("{mark}{rest}"))
            });
            let mut line = done.unwrap_or(first);
            let mut before = format!("{indent}{mark}");
            for more in lines {
                put(&before, &(line + "\\"));
                (before, line) = (next.clone(), more);
            }
            put(&before, &line);
        } else if level > 0 {
            let line = in_one(&words, true);
            put(&format!("{} ", "#".repeat(level)), &closed(line));
        } else if let Some(fence) = fence(&words) {
            put("", fence);
            words.text().split('\n').for_each(|line| put("", line));
            put("", fence);
        } else {
            let lines = lines(&words, false);
            for (at, line) in lines.iter().enumerate() {
                let end = if at + 1 < lines.len() { "\\" } else { "" };
                put("", &format!("{line}{end}"));
            }
        }
    }
    out
}

/// The words of a cell in one line; those of the first row are bold by themselves.
fn in_cell(cell: &Block, row: usize) -> String {
    let words = cell.in_words(&Picture::words);
    in_one(&words, row == 0).replace('|', "\\|")
}

/// A heading that ends with `#` behind a blank keeps it.
fn closed(line: String) -> String {
    let rest = line.trim_end_matches('#');
    if rest.len() < line.len() && (rest.is_empty() || rest.ends_with(' ')) {
        return format!("{rest}\\{}", &line[rest.len()..]);
    }
    line
}

/// The fence for a paragraph that is all code.
fn fence(block: &Block) -> Option<&'static str> {
    let code = mono().face;
    if !block
        .runs()
        .all(|(_, format)| format.face == code && format.link.is_none())
    {
        return None;
    }
    let fits = |fence: &&str| {
        let mut lines = block.text().split('\n');
        !lines.any(|line| line.trim().starts_with(fence))
    };
    ["```", "~~~"].into_iter().find(fits)
}

/// All of `block` in one line.
fn in_one(block: &Block, bold: bool) -> String {
    let mut out = Block::new(block.shape);
    for (range, format) in block.runs() {
        out.push(&block.text()[range].replace('\n', " "), format);
    }
    lines(&out, bold).join(" ")
}

/// A piece of a line whose marks are the same.
struct Piece {
    /// As it is written.
    words: String,
    marks: Marks,
    is_blank: bool,
}

/// The lines of `block` with their marks, those without words left out. `bold`: all of it is bold
/// without a mark.
fn lines(block: &Block, bold: bool) -> Vec<String> {
    let mut lines: Vec<Vec<Piece>> = vec![Vec::new()];
    let runs: Vec<_> = block.runs().collect();
    let mut at = 0;
    while let Some((range, format)) = runs.get(at) {
        let mut end = range.end;
        let mut marks = marks_of(format, bold);
        at += 1;
        // A link is one, whatever its words look like.
        while format.link.is_some()
            && let Some((next, more)) = runs.get(at).filter(|(_, more)| more.link == format.link)
        {
            let more = marks_of(more, bold);
            marks = [0, 1, 2].map(|mark| marks[mark] && more[mark]);
            end = next.end;
            at += 1;
        }
        for (nth, words) in block.text()[range.start..end].split('\n').enumerate() {
            if nth > 0 {
                lines.push(Vec::new());
            }
            let line = lines.last_mut().expect("one at least");
            pieces(line, words, format, marks);
        }
    }
    let lines = lines.into_iter().map(marked);
    lines.filter(|line| !line.is_empty()).collect()
}

fn marks_of(format: &Format, bold: bool) -> Marks {
    [format.bold && !bold, format.italic, format.strike]
}

/// Adds `words` in one format to a line.
fn pieces(line: &mut Vec<Piece>, words: &str, format: &Format, marks: Marks) {
    let is_blank = words.trim().is_empty();
    let whole = |words| Piece {
        words,
        marks,
        is_blank: false,
    };
    if let Some(target) = format.link.as_deref().filter(|_| !is_blank) {
        line.push(whole(link(words, target)));
        return;
    }
    if !is_blank && format.face == mono().face {
        line.push(whole(code(words)));
        return;
    }
    let mut rest = words;
    while let Some(first) = rest.chars().next() {
        let is_blank = first.is_whitespace();
        let end = rest.find(|c: char| c.is_whitespace() != is_blank);
        let (word, more) = rest.split_at(end.unwrap_or(rest.len()));
        rest = more;
        line.push(Piece {
            words: word.to_owned(),
            marks,
            is_blank,
        });
        if !is_blank {
            let last = line.last_mut().expect("just added");
            last.words = escaped(word);
        }
    }
}

/// The line, each mark beside a letter and one within the other.
fn marked(mut line: Vec<Piece>) -> String {
    while line.last().is_some_and(|last| last.is_blank) {
        line.pop();
    }
    let begin = line.iter().take_while(|piece| piece.is_blank).count();
    let line = &line[begin..];
    let mut out = String::new();
    let mut open: Vec<usize> = Vec::new();
    for (at, piece) in line.iter().enumerate() {
        // Over blanks a mark goes on only where all of them and the next letter have it.
        let end = line[at..].iter().position(|piece| !piece.is_blank);
        let gap = &line[at..=at + end.unwrap_or_default()];
        let wanted = |mark: &usize| gap.iter().all(|piece| piece.marks[*mark]);
        let keep = open.iter().take_while(|mark| wanted(mark)).count();
        // Stars that end something and stars that begin something would be read as one.
        let mut ended = false;
        for mark in open.drain(keep..).rev() {
            out.push_str(MARKS[mark]);
            ended |= MARKS[mark].starts_with('*');
        }
        if !piece.is_blank {
            let longs = |mark: &usize| {
                let rest = line[at..].iter();
                rest.take_while(|piece| piece.is_blank || piece.marks[*mark])
                    .count()
            };
            let new = |mark: &usize| {
                piece.marks[*mark]
                    && !open.contains(mark)
                    && !(ended && MARKS[*mark].starts_with('*'))
            };
            let mut new: Vec<usize> = (0..MARKS.len()).filter(new).collect();
            // The one that lasts longest goes around the others.
            new.sort_by_key(|mark| std::cmp::Reverse(longs(mark)));
            for mark in new {
                open.push(mark);
                out.push_str(MARKS[mark]);
            }
        }
        if out.is_empty() {
            out.push_str(&begun(&piece.words));
        } else {
            out.push_str(&piece.words);
        }
    }
    for mark in open.into_iter().rev() {
        out.push_str(MARKS[mark]);
    }
    out
}

/// `word` with a backslash before what would be a mark.
fn escaped(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut before = ' ';
    for (at, c) in word.char_indices() {
        let rest = &word[at + c.len_utf8()..];
        let next = rest.chars().next().unwrap_or(' ');
        let is_mark = match c {
            '\\' | '`' | '*' | '[' => true,
            '_' => !(before.is_alphanumeric() && next.is_alphanumeric()),
            '~' => before == '~' || next == '~',
            '<' => next.is_ascii_alphabetic() || "/!?".contains(next),
            '&' => {
                let name = rest.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '#');
                name.len() < rest.len() && name.starts_with(';')
            }
            _ => false,
        };
        if is_mark {
            out.push('\\');
        }
        out.push(c);
        before = c;
    }
    out
}

/// The first word of a line, which must not begin a list, a heading, a quote or a table.
fn begun(word: &str) -> String {
    let rest = word.trim_start_matches(|c: char| c.is_ascii_digit());
    let digits = word.len() - rest.len();
    if digits > 0 {
        let number = matches!(rest, "." | ")");
        return if number {
            format!("{}\\{rest}", &word[..digits])
        } else {
            word.to_owned()
        };
    }
    let next = word.chars().nth(1);
    let is_mark = match word.chars().next() {
        Some('-' | '+' | ':') => next.is_none_or(|next| !next.is_alphanumeric()),
        Some('#') => word.trim_start_matches('#').is_empty(),
        Some('>' | '|' | '=') => true,
        _ => false,
    };
    if is_mark {
        format!("\\{word}")
    } else {
        word.to_owned()
    }
}

/// Code within a line, between as many marks as it needs.
fn code(words: &str) -> String {
    let runs = words.split(|c| c != '`').map(str::len);
    let marks = "`".repeat(runs.max().unwrap_or(0) + 1);
    let edge = |c: char| c == '`' || c == ' ';
    let room = if words.starts_with(edge) || words.ends_with(edge) {
        " "
    } else {
        ""
    };
    format!("{marks}{room}{words}{room}{marks}")
}

fn link(words: &str, target: &str) -> String {
    let mut address = String::with_capacity(target.len());
    for c in target.chars() {
        match c {
            ' ' => address.push_str("%20"),
            '(' => address.push_str("%28"),
            ')' => address.push_str("%29"),
            '<' => address.push_str("%3C"),
            '>' => address.push_str("%3E"),
            c => address.push(c),
        }
    }
    let is_plain = ["https://", "http://", "mailto:"]
        .iter()
        .any(|start| address.starts_with(start));
    if words == address && is_plain {
        return format!("<{address}>");
    }
    format!("[{}]({address})", escaped(words).replace(']', "\\]"))
}
