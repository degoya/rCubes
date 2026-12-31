//! Which lines belong together.

use std::ops::Range;
use std::time::{Duration, Instant};

use super::block::{MOST, TAB};
use similar::{Algorithm, DiffOp, capture_diff_slices_deadline};
use unicode_segmentation::UnicodeSegmentation;

/// So long it looks for the fewest changes. What it has found by then is right, too, only longer.
const LONGEST: Duration = Duration::from_secs(5);
/// The same within a line, where it is asked for each picture.
const LONGEST_IN_LINE: Duration = Duration::from_millis(5);
/// In longer lines nobody looks for words, and they would hold up each picture.
const LONG_LINE: usize = 20_000;

/// What does not count as a difference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Ignore {
    /// Spaces, tabs and all other white space within a line.
    pub spaces: bool,
    /// Upper and lower case.
    pub case: bool,
    /// How a line ends, and whether the last one ends at all.
    pub endings: bool,
}

/// How a line ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ending {
    /// Not at all, as the last one of a text may.
    None,
    /// As on Linux and on a Mac.
    Lf,
    /// As on Windows.
    CrLf,
    /// As on a Mac long ago.
    Cr,
}

/// The version at the left, or the one at the right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The one before.
    Left,
    /// The one after.
    Right,
}

/// How the rows stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Form {
    /// Both versions beside each other.
    #[default]
    Beside,
    /// In one column: first the lines that went, then those that came. For a narrow place.
    Below,
}

/// What a row is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The same line in both.
    Same,
    /// A line in both that is not the same.
    Changed,
    /// A line only at the left.
    Removed,
    /// A line only at the right.
    Added,
}

/// A row with the numbers of its lines, counted from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    /// What it is.
    pub kind: Kind,
    /// Its line at the left.
    pub left: Option<usize>,
    /// Its line at the right.
    pub right: Option<usize>,
    /// With [`Form::Below`] the line of the other version that a changed one was compared with.
    pub(super) other: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Line {
    text: String,
    ending: Ending,
}

/// Two versions of a text and which of their lines belong together.
#[derive(Debug, Clone)]
pub struct Compared {
    left: Vec<Line>,
    right: Vec<Line>,
    steps: Vec<DiffOp>,
    rows: Vec<Row>,
    /// The first row of each difference.
    starts: Vec<usize>,
    form: Form,
    widest: usize,
}

impl Compared {
    /// Compares them. For long texts that takes a moment, but never more than some seconds.
    pub fn new(left: &str, right: &str, ignore: Ignore) -> Self {
        let (left, right) = (lines(left), lines(right));
        let keys = |lines: &[Line]| lines.iter().map(|line| key(line, ignore)).collect();
        let (before, after): (Vec<_>, Vec<_>) = (keys(&left), keys(&right));
        let until = Some(Instant::now() + LONGEST);
        let steps = capture_diff_slices_deadline(Algorithm::Myers, &before, &after, until);
        let rows = beside(&steps);
        Self {
            starts: starts(&rows),
            widest: left.iter().chain(&right).map(wide).max().unwrap_or(0),
            left,
            right,
            steps,
            rows,
            form: Form::Beside,
        }
    }

    /// The same with its rows in this form. They have other numbers then.
    #[must_use]
    pub fn form(mut self, form: Form) -> Self {
        if self.form != form {
            self.rows = beside(&self.steps);
            if form == Form::Below {
                self.rows = apart(&self.rows);
            }
            self.starts = starts(&self.rows);
            self.form = form;
        }
        self
    }

    /// The form of its rows.
    pub fn has_form(&self) -> Form {
        self.form
    }

    /// All rows from above.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// How many lines a version has.
    pub fn count(&self, side: Side) -> usize {
        self.lines(side).len()
    }

    /// A line without its ending.
    pub fn line(&self, side: Side, number: usize) -> &str {
        self.lines(side)
            .get(number)
            .map_or("", |line| line.text.as_str())
    }

    /// How a line ends.
    pub fn ending(&self, side: Side, number: usize) -> Ending {
        self.lines(side)
            .get(number)
            .map_or(Ending::None, |line| line.ending)
    }

    /// The longest line as it is drawn, in characters.
    pub(super) fn widest(&self) -> usize {
        self.widest
    }

    fn lines(&self, side: Side) -> &[Line] {
        match side {
            Side::Left => &self.left,
            Side::Right => &self.right,
        }
    }

    /// Whether nothing is different.
    pub fn is_same(&self) -> bool {
        self.starts.is_empty()
    }

    /// How many differences there are. Rows one after the other are one.
    pub fn differences(&self) -> usize {
        self.starts.len()
    }

    /// The first row of the next difference after this row, or of the first one.
    pub fn next(&self, after: Option<usize>) -> Option<usize> {
        let from = after.map_or(0, |row| self.starts.partition_point(|start| *start <= row));
        self.starts.get(from).copied()
    }

    /// The first row of the last difference that begins before this row.
    pub fn previous(&self, before: usize) -> Option<usize> {
        let to = self.starts.partition_point(|start| *start < before);
        to.checked_sub(1).map(|at| self.starts[at])
    }

    /// The number of the difference that this row belongs to, counted from 0.
    pub fn difference_at(&self, row: usize) -> Option<usize> {
        if self.rows.get(row)?.kind == Kind::Same {
            return None;
        }
        let to = self.starts.partition_point(|start| *start <= row);
        to.checked_sub(1)
    }

    /// Which parts of the line at this side of a changed row are not in the other version. None in
    /// lines of more than 20,000 bytes.
    pub fn parts(&self, row: &Row, side: Side) -> Vec<Range<usize>> {
        if row.kind != Kind::Changed {
            return Vec::new();
        }
        let (own, other) = match side {
            Side::Left => (row.left, row.right.or(row.other)),
            Side::Right => (row.right, row.left.or(row.other)),
        };
        let (Some(own), Some(other)) = (own, other) else {
            return Vec::new();
        };
        let that = match side {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        };
        differs(self.line(side, own), self.line(that, other))
    }

    /// The differences as `diff -u` writes them, with so many equal lines round each. The two lines
    /// with the names of the files are up to the program.
    pub fn unified(&self, around: usize) -> String {
        if self.form == Form::Below {
            return self.clone().form(Form::Beside).unified(around);
        }
        // The lines before each row.
        let mut before = Vec::with_capacity(self.rows.len() + 1);
        let mut at = (0, 0);
        for row in &self.rows {
            before.push(at);
            at.0 += usize::from(row.left.is_some());
            at.1 += usize::from(row.right.is_some());
        }
        before.push(at);
        let mut written = String::new();
        for hunk in self.hunks(around) {
            let (from, to) = (before[hunk.start], before[hunk.end]);
            let (left, right) = (to.0 - from.0, to.1 - from.1);
            // An empty side names the line before it.
            let first = |line: usize, count: usize| if count == 0 { line } else { line + 1 };
            written += &format!(
                "@@ -{},{left} +{},{right} @@\n",
                first(from.0, left),
                first(from.1, right)
            );
            let mut put = |sign: char, line: &Line| {
                written.push(sign);
                written.push_str(&line.text);
                written.push('\n');
                if line.ending == Ending::None {
                    written.push_str("\\ No newline at end of file\n");
                }
            };
            let rows = &self.rows[hunk];
            for block in rows.chunk_by(is_same) {
                let left = block.iter().filter_map(|row| row.left);
                if block[0].kind == Kind::Same {
                    left.for_each(|line| put(' ', &self.left[line]));
                } else {
                    left.for_each(|line| put('-', &self.left[line]));
                    let right = block.iter().filter_map(|row| row.right);
                    right.for_each(|line| put('+', &self.right[line]));
                }
            }
        }
        written
    }

    /// The rows of each difference with so many round it. Those that touch are one.
    fn hunks(&self, around: usize) -> Vec<Range<usize>> {
        let mut hunks: Vec<Range<usize>> = Vec::new();
        for start in &self.starts {
            let rest = self.rows[*start..].iter();
            let long = rest.take_while(|row| row.kind != Kind::Same).count();
            let from = start.saturating_sub(around);
            let to = (start + long).saturating_add(around).min(self.rows.len());
            match hunks.last_mut() {
                Some(last) if last.end >= from => last.end = to,
                _ => hunks.push(from..to),
            }
        }
        hunks
    }
}

fn lines(text: &str) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let at = rest.find(['\n', '\r']).unwrap_or(rest.len());
        let (line, end) = rest.split_at(at);
        let (ending, long) = if end.starts_with("\r\n") {
            (Ending::CrLf, 2)
        } else if end.starts_with('\r') {
            (Ending::Cr, 1)
        } else if end.starts_with('\n') {
            (Ending::Lf, 1)
        } else {
            (Ending::None, 0)
        };
        lines.push(Line {
            text: line.to_owned(),
            ending,
        });
        rest = &end[long..];
    }
    lines
}

fn wide(line: &Line) -> usize {
    let letters = line.text.chars().take(MOST);
    // With its ending, which may stand behind it.
    letters
        .map(|one| if one == '\t' { TAB.len() } else { 1 })
        .sum::<usize>()
        + 5
}

/// What of a line is compared.
fn key(line: &Line, ignore: Ignore) -> (String, Option<Ending>) {
    let mut text = if ignore.spaces {
        line.text
            .chars()
            .filter(|one| !one.is_whitespace())
            .collect()
    } else {
        line.text.clone()
    };
    if ignore.case {
        text = text.to_lowercase();
    }
    (text, (!ignore.endings).then_some(line.ending))
}

/// Lines that were replaced are changed ones in pairs. What is left of the longer side was removed or
/// added.
fn beside(steps: &[DiffOp]) -> Vec<Row> {
    let mut rows = Vec::new();
    for step in steps {
        let (left, right) = (step.old_range(), step.new_range());
        let same = matches!(step, DiffOp::Equal { .. });
        for nth in 0..left.len().max(right.len()) {
            let one = |range: &Range<usize>| (nth < range.len()).then(|| range.start + nth);
            let (left, right) = (one(&left), one(&right));
            let kind = match (left, right) {
                _ if same => Kind::Same,
                (Some(_), Some(_)) => Kind::Changed,
                (Some(_), None) => Kind::Removed,
                _ => Kind::Added,
            };
            rows.push(Row {
                kind,
                left,
                right,
                other: None,
            });
        }
    }
    rows
}

fn is_same(one: &Row, two: &Row) -> bool {
    (one.kind == Kind::Same) == (two.kind == Kind::Same)
}

/// In each difference first what went, then what came.
fn apart(rows: &[Row]) -> Vec<Row> {
    let mut all = Vec::with_capacity(rows.len());
    for block in rows.chunk_by(is_same) {
        if block[0].kind == Kind::Same {
            all.extend_from_slice(block);
            continue;
        }
        all.extend(
            block
                .iter()
                .filter(|row| row.left.is_some())
                .map(|row| Row {
                    right: None,
                    other: row.right,
                    ..*row
                }),
        );
        all.extend(
            block
                .iter()
                .filter(|row| row.right.is_some())
                .map(|row| Row {
                    left: None,
                    other: row.left,
                    ..*row
                }),
        );
    }
    all
}

fn starts(rows: &[Row]) -> Vec<usize> {
    let differs = |at: usize| rows[at].kind != Kind::Same;
    (0..rows.len())
        .filter(|at| differs(*at) && (*at == 0 || !differs(at - 1)))
        .collect()
}

/// The parts of the first one that the second one does not have, by words.
fn differs(own: &str, other: &str) -> Vec<Range<usize>> {
    if own.len().max(other.len()) > LONG_LINE {
        return Vec::new();
    }
    let words = |text| -> Vec<(usize, &str)> {
        UnicodeSegmentation::split_word_bound_indices(text).collect()
    };
    let (own_words, other_words) = (words(own), words(other));
    let own_keys: Vec<_> = own_words.iter().map(|(_, word)| *word).collect();
    let other_keys: Vec<_> = other_words.iter().map(|(_, word)| *word).collect();
    let until = Some(Instant::now() + LONGEST_IN_LINE);
    let steps = capture_diff_slices_deadline(Algorithm::Myers, &own_keys, &other_keys, until);
    let at = |word: usize| own_words.get(word).map_or(own.len(), |(at, _)| *at);
    let mut parts: Vec<Range<usize>> = Vec::new();
    for step in steps {
        let words = step.old_range();
        if matches!(step, DiffOp::Equal { .. }) || words.is_empty() {
            continue;
        }
        let part = at(words.start)..at(words.end);
        match parts.last_mut() {
            // A space alone between two of them says nothing.
            Some(last) if own[last.end..part.start].trim().is_empty() => last.end = part.end,
            _ => parts.push(part),
        }
    }
    parts
}
