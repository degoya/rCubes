//! The text, its caret, and the steps to undo.

use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

use unicode_segmentation::UnicodeSegmentation;

use crate::find::{Find, is_word};

/// How wide a tab counts when the caret goes up and down.
const TAB: usize = 4;
/// Not further than so many bytes it looks for the other bracket.
const FAR: usize = 200_000;
/// So many steps are kept.
const STEPS: usize = 10_000;
/// So many changes are known by the line they were in.
const TOUCHED: usize = 1000;

/// A place between two letters: the number of its line, counted from 0, and the byte in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Place {
    /// The line.
    pub line: usize,
    /// The byte in the line.
    pub byte: usize,
}

impl Place {
    /// This place.
    pub const fn new(line: usize, byte: usize) -> Self {
        Self { line, byte }
    }
}

/// What a line goes in with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Indent {
    /// So many spaces.
    Spaces(u8),
    /// A tab.
    Tab,
}

impl Indent {
    fn as_text(self) -> String {
        match self {
            Self::Spaces(count) => " ".repeat(count.max(1).into()),
            Self::Tab => "\t".into(),
        }
    }
}

/// A way of the caret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    /// A letter to the left.
    Left,
    /// A letter to the right.
    Right,
    /// So many lines up.
    Up(usize),
    /// So many lines down.
    Down(usize),
    /// To the beginning of a word.
    WordLeft,
    /// To the end of a word.
    WordRight,
    /// To the first letter of the line, and from there to its beginning.
    Home,
    /// To the end of the line.
    End,
    /// To the beginning of the text.
    First,
    /// To the end of the text.
    Last,
}

/// What somebody did, for [`Code::act`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Action {
    /// The caret goes somewhere.
    Go {
        /// Which way.
        to: Motion,
        /// What lies on it is selected.
        select: bool,
    },
    /// This is selected. The caret is at the end of it, which may stand before its beginning.
    Select(Place, Place),
    /// All is selected.
    All,
    /// Something was typed.
    Type(String),
    /// Something came from the clipboard.
    Paste(String),
    /// A new line, which goes in as the one before it.
    Enter,
    /// What is selected goes away, or else what lies on this way.
    Delete(Motion),
    /// The lines go in.
    Indent,
    /// The lines go out.
    Outdent,
    /// The last step is taken back.
    Undo,
    /// It is done again.
    Redo,
}

impl Action {
    /// Whether it changes the text. The others only move the caret.
    pub fn edits(&self) -> bool {
        !matches!(self, Self::Go { .. } | Self::Select(..) | Self::All)
    }
}

/// Where the selection begins, and where the caret is.
type Ends = (Place, Place);

/// What stood at a place, and what stands there now.
#[derive(Debug, Clone)]
struct Change {
    at: Place,
    old: String,
    new: String,
}

#[derive(Debug, Clone)]
struct Step {
    changes: Vec<Change>,
    before: Ends,
    after: Ends,
    /// The [`version`](Code::version) before it and after it.
    versions: (u64, u64),
    /// More of the same goes into it.
    open: Option<Open>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Open {
    Word,
    Space,
    Delete,
}

/// A text with its caret and with the steps to undo.
///
/// All its lines end in the same way when it is written, as the first one that was read.
#[derive(Debug, Clone)]
pub struct Code {
    /// Never empty.
    lines: Vec<String>,
    ending: &'static str,
    indent: Indent,
    anchor: Place,
    caret: Place,
    /// Where the caret wants to be when it goes up and down.
    column: Option<usize>,
    done: Vec<Step>,
    undone: Vec<Step>,
    version: u64,
    /// The last changes, each with a number of its own and the first line that it changed.
    touched: Vec<(u64, usize)>,
}

fn version() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, Ordering::Relaxed)
}

impl Default for Code {
    fn default() -> Self {
        Self::new("")
    }
}

/// A text with `\n` between its lines, whatever stood there.
fn with_lf(text: &str) -> String {
    if text.contains('\r') {
        text.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        text.to_owned()
    }
}

impl Code {
    /// This text with the caret at its beginning. How its lines end and what they go in with is taken
    /// from it, else it is `\n` and four spaces.
    pub fn new(text: &str) -> Self {
        let ending = match text.find(['\r', '\n']).map(|at| &text[at..]) {
            Some(end) if end.starts_with("\r\n") => "\r\n",
            Some(end) if end.starts_with('\r') => "\r",
            _ => "\n",
        };
        let lines: Vec<String> = with_lf(text).split('\n').map(str::to_owned).collect();
        let goes_in = lines.iter().find_map(|line| {
            let rest = line.trim_start_matches([' ', '\t']);
            let blank = &line[..line.len() - rest.len()];
            // One space alone is often the middle of a comment.
            let counts = blank.len() > 1 || blank.starts_with('\t');
            (counts && !rest.is_empty()).then_some(blank)
        });
        let indent = match goes_in {
            Some(blank) if blank.starts_with('\t') => Indent::Tab,
            Some(blank) if blank.len() <= 8 => Indent::Spaces(blank.len() as u8),
            _ => Indent::Spaces(4),
        };
        Self {
            lines,
            ending,
            indent,
            anchor: Place::default(),
            caret: Place::default(),
            column: None,
            done: Vec::new(),
            undone: Vec::new(),
            version: version(),
            touched: vec![(version(), 0)],
        }
    }

    /// The number of the last change.
    pub(super) fn touched(&self) -> u64 {
        self.touched.last().map_or(0, |(number, _)| *number)
    }

    /// The first line that is another one since the change with this number.
    pub(super) fn touched_since(&self, number: u64) -> Option<usize> {
        let Some(at) = self.touched.iter().rposition(|(one, _)| *one == number) else {
            // Another text, or too long ago.
            return Some(0);
        };
        let later = self.touched[at + 1..].iter();
        later.map(|(_, line)| *line).min()
    }

    /// What its lines go in with, where that is not what the text began with.
    #[must_use]
    pub fn with_indent(mut self, indent: Indent) -> Self {
        self.indent = indent;
        self
    }

    /// What its lines go in with.
    pub fn indent(&self) -> Indent {
        self.indent
    }

    /// All of it, to write it into a file.
    pub fn text(&self) -> String {
        self.lines.join(self.ending)
    }

    /// How many lines there are, at least one.
    pub fn count(&self) -> usize {
        self.lines.len()
    }

    /// A line without its ending.
    pub fn line(&self, number: usize) -> &str {
        self.lines.get(number).map_or("", String::as_str)
    }

    /// Where the caret is.
    pub fn caret(&self) -> Place {
        self.caret
    }

    /// Where the selection was begun. It is the caret when nothing is selected.
    pub fn anchor(&self) -> Place {
        self.anchor
    }

    /// What is selected, from its beginning to its end.
    pub fn selection(&self) -> Option<Range<Place>> {
        let (from, to) = (self.anchor.min(self.caret), self.anchor.max(self.caret));
        (from != to).then_some(from..to)
    }

    /// The selected text, with `\n` between its lines.
    pub fn selected(&self) -> String {
        self.selection()
            .map(|range| self.part(&range))
            .unwrap_or_default()
    }

    fn part(&self, range: &Range<Place>) -> String {
        let (from, to) = (range.start, range.end);
        if from.line == to.line {
            return self.lines[from.line][from.byte..to.byte].to_owned();
        }
        let mut text = self.lines[from.line][from.byte..].to_owned();
        for line in &self.lines[from.line + 1..to.line] {
            text.push('\n');
            text.push_str(line);
        }
        text.push('\n');
        text.push_str(&self.lines[to.line][..to.byte]);
        text
    }

    /// Another number for each text. Undo brings the number back with the text, so a program that
    /// remembers the one it has saved knows whether something is to be saved.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Whether there is a step to take back.
    pub fn can_undo(&self) -> bool {
        !self.done.is_empty()
    }

    /// Whether there is one to do again.
    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }

    /// The nearest place that there is, never within a letter.
    pub fn nearest(&self, place: Place) -> Place {
        let line = place.line.min(self.lines.len() - 1);
        let text = &self.lines[line];
        if place.line > line {
            return Place::new(line, text.len());
        }
        Place::new(line, text.floor_char_boundary(place.byte))
    }

    /// Selects from the first place to the second one, where the caret is then.
    pub fn select(&mut self, from: Place, to: Place) {
        (self.anchor, self.caret) = (self.nearest(from), self.nearest(to));
        self.column = None;
        self.close();
    }

    /// What is typed next is a step of its own.
    fn close(&mut self) {
        if let Some(step) = self.done.last_mut() {
            step.open = None;
        }
    }

    /// The caret goes to the first letter of this line, counted from 0.
    pub fn go_to(&mut self, line: usize) {
        let line = line.min(self.lines.len() - 1);
        let place = Place::new(line, self.blank(line).len());
        self.select(place, place);
    }

    /// Does it, and says whether the text is another one now.
    pub fn act(&mut self, action: Action) -> bool {
        let before = self.version;
        match action {
            Action::Go { to, select } => self.go(to, select),
            Action::Select(from, to) => self.select(from, to),
            Action::All => self.select(Place::default(), Place::new(usize::MAX, 0)),
            Action::Type(text) => self.write(&text),
            Action::Paste(text) => self.replace(self.chosen(), &text),
            Action::Enter => self.enter(),
            Action::Delete(way) => self.delete(way),
            Action::Indent => self.go_in(),
            Action::Outdent => self.go_out(),
            Action::Undo => self.undo(),
            Action::Redo => self.redo(),
        }
        self.version != before
    }

    /// The selection, or the caret with nothing in it.
    fn chosen(&self) -> Range<Place> {
        self.selection().unwrap_or(self.caret..self.caret)
    }

    /// Puts a text in place of what stands there, as one step to undo. The caret is behind it then.
    pub fn replace(&mut self, range: Range<Place>, text: &str) {
        let (from, to) = (self.nearest(range.start), self.nearest(range.end));
        self.step(vec![(from.min(to)..from.max(to), with_lf(text))], None);
    }

    /// Changes places that do not touch each other, given from the last one to the first one. The caret is
    /// behind the last one.
    fn step(&mut self, places: Vec<(Range<Place>, String)>, open: Option<Open>) {
        let before = (self.anchor, self.caret);
        let mut end: Option<Place> = None;
        let mut changes = Vec::with_capacity(places.len());
        for (range, new) in places {
            let old = self.part(&range);
            if old == new {
                end.get_or_insert(range.end);
                continue;
            }
            let last = self.splice(&range, &new);
            end = Some(match end {
                // What stands behind it moves along.
                Some(end) if end.line == range.end.line => Place {
                    line: last.line,
                    byte: end.byte - range.end.byte + last.byte,
                },
                Some(end) => Place {
                    line: end.line - range.end.line + last.line,
                    ..end
                },
                None => last,
            });
            changes.push(Change {
                at: range.start,
                old,
                new,
            });
        }
        if let Some(end) = end {
            (self.anchor, self.caret) = (end, end);
        }
        self.column = None;
        if changes.is_empty() {
            return;
        }
        self.keep(changes, before, open);
    }

    fn keep(&mut self, changes: Vec<Change>, before: Ends, open: Option<Open>) {
        let was = self.version;
        self.version = version();
        self.undone.clear();
        let after = (self.anchor, self.caret);
        if let Some(last) = self.done.last_mut()
            && open.is_some()
            && last.after == before
            && (last.open == open || (last.open, open) == (Some(Open::Word), Some(Open::Space)))
        {
            last.changes.extend(changes);
            (last.after, last.versions.1, last.open) = (after, self.version, open);
            return;
        }
        if self.done.len() == STEPS {
            self.done.remove(0);
        }
        self.done.push(Step {
            changes,
            before,
            after,
            versions: (was, self.version),
            open,
        });
    }

    /// Puts it there and says where it ends.
    fn splice(&mut self, range: &Range<Place>, new: &str) -> Place {
        let (from, to) = (range.start, range.end);
        if self.touched.len() == TOUCHED {
            self.touched.drain(..TOUCHED / 2);
        }
        self.touched.push((version(), from.line));
        let tail = self.lines[to.line].split_off(to.byte);
        let mut parts = new.split('\n');
        let first = parts.next().unwrap_or_default();
        self.lines[from.line].truncate(from.byte);
        self.lines[from.line].push_str(first);
        let more: Vec<String> = parts.map(str::to_owned).collect();
        let last = from.line + more.len();
        self.lines.splice(from.line + 1..=to.line, more);
        let end = Place::new(last, self.lines[last].len());
        self.lines[last].push_str(&tail);
        end
    }

    fn undo(&mut self) {
        let Some(step) = self.done.pop() else {
            return;
        };
        for change in step.changes.iter().rev() {
            self.put(change.at, &change.new, &change.old);
        }
        ((self.anchor, self.caret), self.version) = (step.before, step.versions.0);
        self.column = None;
        self.undone.push(step);
        self.close();
    }

    fn redo(&mut self) {
        let Some(mut step) = self.undone.pop() else {
            return;
        };
        for change in &step.changes {
            self.put(change.at, &change.old, &change.new);
        }
        ((self.anchor, self.caret), self.version) = (step.after, step.versions.1);
        self.column = None;
        step.open = None;
        self.done.push(step);
    }

    fn put(&mut self, at: Place, old: &str, new: &str) {
        let breaks = old.matches('\n').count();
        let tail = old.rsplit('\n').next().unwrap_or_default().len();
        let start = if breaks == 0 { at.byte } else { 0 };
        self.splice(&(at..Place::new(at.line + breaks, start + tail)), new);
    }

    /// The spaces and tabs that a line begins with.
    fn blank(&self, line: usize) -> &str {
        let text = &self.lines[line];
        &text[..text.len() - text.trim_start_matches([' ', '\t']).len()]
    }

    fn write(&mut self, text: &str) {
        let open = match text.chars().next() {
            Some(one) if text.len() == one.len_utf8() && self.selection().is_none() => {
                Some(if one.is_whitespace() {
                    Open::Space
                } else {
                    Open::Word
                })
            }
            _ => None,
        };
        let mut range = self.chosen();
        let mut text = with_lf(text);
        // A bracket that closes goes out to the line of the one that opens.
        if let (Some(closes @ ('}' | ']' | ')')), 1) = (text.chars().next(), text.len())
            && range.start == range.end
            && range.start.byte > 0
            && self.blank(range.start.line).len() == range.start.byte
            && let Some(opens) = self.opening(range.start, closes)
            && opens.line < range.start.line
        {
            text.insert_str(0, self.blank(opens.line));
            range.start.byte = 0;
        }
        self.step(vec![(range, text)], open);
    }

    fn enter(&mut self) {
        let range = self.chosen();
        let Place { line, byte } = range.start;
        let blank = self.blank(line);
        let blank = &blank[..blank.len().min(byte)];
        let before = self.lines[line][..byte].chars().next_back();
        let after = self.lines[range.end.line][range.end.byte..].chars().next();
        let mut text = format!("\n{blank}");
        let closing = before.filter(|_| byte > 0).and_then(closing);
        if closing.is_some() {
            text.push_str(&self.indent.as_text());
        }
        let inner = text.len() - 1;
        if closing.is_some() && closing == after {
            text.push('\n');
            text.push_str(blank);
        }
        self.step(vec![(range, text)], None);
        let place = Place::new(line + 1, inner);
        if self.caret != place {
            // Between the two brackets.
            (self.anchor, self.caret) = (place, place);
            if let Some(step) = self.done.last_mut() {
                step.after = (place, place);
            }
        }
    }

    fn delete(&mut self, way: Motion) {
        if let Some(range) = self.selection() {
            self.step(vec![(range, String::new())], None);
            return;
        }
        let caret = self.caret;
        let mut to = self.along(way).0;
        let before = &self.lines[caret.line][..caret.byte];
        if way == Motion::Left && !before.is_empty() && before.bytes().all(|one| one == b' ') {
            // As far out as the key for it goes.
            let Indent::Spaces(wide) = self.indent else {
                return self.step(vec![(to..caret, String::new())], Some(Open::Delete));
            };
            to.byte = (caret.byte - 1) / usize::from(wide.max(1)) * usize::from(wide.max(1));
        }
        let range = caret.min(to)..caret.max(to);
        let one = matches!(way, Motion::Left | Motion::Right);
        let open = one.then_some(Open::Delete);
        self.step(vec![(range, String::new())], open);
    }

    /// The lines that are selected. One in which only its beginning is does not count.
    fn chosen_lines(&self) -> Range<usize> {
        let range = self.chosen();
        let last = range.end.line;
        let left_out = last > range.start.line && range.end.byte == 0;
        range.start.line..last + usize::from(!left_out)
    }

    fn go_in(&mut self) {
        let unit = self.indent.as_text();
        let range = self.chosen();
        if range.start.line == range.end.line {
            let text = match self.indent {
                Indent::Spaces(wide) => {
                    let wide = usize::from(wide.max(1));
                    let column = self.column_of(range.start);
                    " ".repeat(wide - column % wide)
                }
                Indent::Tab => unit,
            };
            self.step(vec![(range, text)], None);
            return;
        }
        let lines = self.chosen_lines().rev();
        let lines = lines.filter(|line| !self.lines[*line].is_empty());
        let places = lines.map(|line| (Place::new(line, 0)..Place::new(line, 0), unit.clone()));
        self.each_line(places.collect());
    }

    fn go_out(&mut self) {
        let wide = match self.indent {
            Indent::Spaces(wide) => usize::from(wide.max(1)),
            Indent::Tab => TAB,
        };
        let lines = self.chosen_lines().rev();
        let places = lines.filter_map(|line| {
            let blank = self.blank(line);
            let spaces = blank.bytes().take_while(|one| *one == b' ').count();
            let out = if blank.starts_with('\t') {
                1
            } else {
                spaces.min(wide)
            };
            (out > 0).then(|| (Place::new(line, 0)..Place::new(line, out), String::new()))
        });
        self.each_line(places.collect());
    }

    /// Changes the beginnings of lines. What was selected stays so.
    fn each_line(&mut self, places: Vec<(Range<Place>, String)>) {
        let moved = |mut place: Place| {
            let own = places
                .iter()
                .find(|(range, _)| range.start.line == place.line);
            if let Some((range, new)) = own
                && (place.byte > 0 || range.end.byte > 0)
            {
                place.byte = place.byte.saturating_sub(range.end.byte) + new.len();
            }
            place
        };
        let after = (moved(self.anchor), moved(self.caret));
        if places.is_empty() {
            return;
        }
        self.step(places, None);
        (self.anchor, self.caret) = after;
        if let Some(step) = self.done.last_mut() {
            step.after = after;
        }
    }

    fn go(&mut self, way: Motion, select: bool) {
        let chosen = self.selection();
        let (to, column) = match (chosen, way) {
            (Some(range), Motion::Left) if !select => (range.start, None),
            (Some(range), Motion::Right) if !select => (range.end, None),
            _ => self.along(way),
        };
        let from = if select { self.anchor } else { to };
        self.select(from, to);
        self.column = column;
    }

    /// Where a way leads, and the column that is kept on it.
    fn along(&self, way: Motion) -> (Place, Option<usize>) {
        let Place { line, byte } = self.caret;
        let text = &self.lines[line];
        let end = |line: usize| Place::new(line, self.lines[line].len());
        let back = line.checked_sub(1).map_or(Place::default(), end);
        let on = if line + 1 < self.lines.len() {
            Place::new(line + 1, 0)
        } else {
            end(line)
        };
        let column = || self.column.unwrap_or_else(|| self.column_of(self.caret));
        let to = match way {
            Motion::Left => text[..byte]
                .graphemes(true)
                .next_back()
                .map_or(back, |one| Place::new(line, byte - one.len())),
            Motion::Right => text[byte..]
                .graphemes(true)
                .next()
                .map_or(on, |one| Place::new(line, byte + one.len())),
            Motion::WordLeft if byte == 0 => back,
            Motion::WordLeft => Place::new(line, byte - word(text[..byte].graphemes(true).rev())),
            Motion::WordRight if byte == text.len() => on,
            Motion::WordRight => Place::new(line, byte + word(text[byte..].graphemes(true))),
            Motion::Up(_) if line == 0 => Place::default(),
            Motion::Down(_) if line + 1 == self.lines.len() => end(line),
            Motion::Up(by) => {
                let line = line.saturating_sub(by);
                return (self.at_column(line, column()), Some(column()));
            }
            Motion::Down(by) => {
                let line = line.saturating_add(by).min(self.lines.len() - 1);
                return (self.at_column(line, column()), Some(column()));
            }
            Motion::Home => {
                let first = self.blank(line).len();
                Place::new(line, if byte == first { 0 } else { first })
            }
            Motion::End => end(line),
            Motion::First => Place::default(),
            Motion::Last => end(self.lines.len() - 1),
        };
        (to, None)
    }

    /// The column of a place, counted from 0 in letters. A tab goes to the next multiple of four.
    pub fn column_of(&self, place: Place) -> usize {
        let place = self.nearest(place);
        let letters = self.lines[place.line][..place.byte].graphemes(true);
        letters.fold(0, |column, one| column + wide(column, one))
    }

    fn at_column(&self, line: usize, wanted: usize) -> Place {
        let mut column = 0;
        let text = &self.lines[line];
        for (byte, one) in text.grapheme_indices(true) {
            let wide = wide(column, one);
            if column + wide.div_ceil(2) > wanted {
                return Place::new(line, byte);
            }
            column += wide;
        }
        Place::new(line, text.len())
    }

    /// The word at a place, or the blanks or the signs there. A double click selects it.
    pub fn word_at(&self, place: Place) -> Range<Place> {
        let Place { line, byte } = self.nearest(place);
        let text = &self.lines[line];
        let at = |byte| Place::new(line, byte);
        let sort = |one: &str| one.chars().next().map(sort);
        let right = text[byte..].graphemes(true).next().and_then(sort);
        let left = text[..byte].graphemes(true).next_back().and_then(sort);
        // At the end of a word it is this word.
        let Some(own) = right.max(left) else {
            return at(byte)..at(byte);
        };
        let same = |one: &&str| sort(one) == Some(own);
        let before: usize = text[..byte]
            .graphemes(true)
            .rev()
            .take_while(same)
            .map(str::len)
            .sum();
        let after: usize = text[byte..]
            .graphemes(true)
            .take_while(same)
            .map(str::len)
            .sum();
        at(byte - before)..at(byte + after)
    }

    /// The bracket beside the caret and the one that belongs to it. It does not know what a language
    /// means, so brackets in texts count, too.
    pub fn brackets(&self) -> Option<(Place, Place)> {
        let Place { line, byte } = self.caret;
        let text = &self.lines[line];
        let before = text[..byte].chars().next_back();
        let near = [
            text[byte..].chars().next().map(|one| (byte, one)),
            before.map(|one| (byte - one.len_utf8(), one)),
        ];
        near.into_iter().flatten().find_map(|(byte, one)| {
            let place = Place::new(line, byte);
            if let Some(closes) = closing(one) {
                return Some((place, self.other(place, one, closes, true)?));
            }
            opening(one)?;
            Some((place, self.opening(place, one)?))
        })
    }

    /// The bracket that this one before a place closes.
    fn opening(&self, place: Place, closes: char) -> Option<Place> {
        self.other(place, closes, opening(closes)?, false)
    }

    /// Goes from a bracket, or from the place where it will be, to the other one.
    fn other(&self, from: Place, own: char, wanted: char, on: bool) -> Option<Place> {
        let mut depth = 0_usize;
        let mut seen = 0;
        let mut line = from.line;
        loop {
            let text = self.lines[line].as_str();
            let part = match (line == from.line, on) {
                (true, true) => from.byte + own.len_utf8()..text.len(),
                (true, false) => 0..from.byte,
                (false, _) => 0..text.len(),
            };
            let start = part.start;
            let mut look = |(byte, one): (usize, char)| {
                if one == own {
                    depth += 1;
                } else if one == wanted {
                    if depth == 0 {
                        return Some(Place::new(line, start + byte));
                    }
                    depth -= 1;
                }
                None
            };
            let part = &text[part];
            seen += part.len() + 1;
            let found = if on {
                part.char_indices().find_map(&mut look)
            } else {
                part.char_indices().rev().find_map(&mut look)
            };
            if found.is_some() || seen > FAR {
                return found;
            }
            line = if on {
                Some(line + 1).filter(|line| *line < self.lines.len())
            } else {
                line.checked_sub(1)
            }?;
        }
    }

    /// Selects the next one behind the selection, or the one before it. After the last one the first one
    /// follows. Says whether there is one at all.
    pub fn find(&mut self, find: &Find, back: bool) -> bool {
        let chosen = self.chosen();
        let count = self.lines.len();
        let own = chosen.start.line;
        let found = if back {
            let last = |line: usize, before: usize| {
                let places = find.places(&self.lines[line]);
                places.into_iter().rfind(|place| place.end <= before)
            };
            let before = last(own, chosen.start.byte).map(|place| (own, place));
            before.or_else(|| {
                let lines = (0..own).rev().chain((own..count).rev());
                lines
                    .map(|line| (line, last(line, usize::MAX)))
                    .find_map(some)
            })
        } else {
            let (own, byte) = (chosen.end.line, chosen.end.byte);
            let first = |line: usize, from: usize| find.first(&self.lines[line], from);
            let after = first(own, byte).map(|place| (own, place));
            after.or_else(|| {
                let lines = (own + 1..count).chain(0..=own);
                lines.map(|line| (line, first(line, 0))).find_map(some)
            })
        };
        let Some((line, place)) = found else {
            return false;
        };
        self.select(Place::new(line, place.start), Place::new(line, place.end));
        true
    }

    /// Where it stands in all of the text.
    pub fn places(&self, find: &Find) -> Vec<Range<Place>> {
        let lines = self.lines.iter().enumerate();
        lines
            .flat_map(|(line, text)| {
                let places = find.places(text).into_iter();
                places.map(move |at| Place::new(line, at.start)..Place::new(line, at.end))
            })
            .collect()
    }

    /// Replaces the selection if it is what is looked for, and selects the next one. Says whether it
    /// replaced something.
    pub fn replace_next(&mut self, find: &Find, with: &str) -> bool {
        let range = self.chosen();
        let is_one = range.start.line == range.end.line
            && find.first(&self.lines[range.start.line], range.start.byte)
                == Some(range.start.byte..range.end.byte);
        if is_one {
            self.replace(range, with);
        }
        self.find(find, false);
        is_one
    }

    /// Replaces all as one step, and says how many there were.
    pub fn replace_all(&mut self, find: &Find, with: &str) -> usize {
        let places = self.places(find);
        let count = places.len();
        let with = with_lf(with);
        let all = places.into_iter().rev();
        self.step(all.map(|place| (place, with.clone())).collect(), None);
        count
    }
}

fn some<T>((line, place): (usize, Option<T>)) -> Option<(usize, T)> {
    place.map(|place| (line, place))
}

fn closing(opens: char) -> Option<char> {
    Some(match opens {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        _ => return None,
    })
}

fn opening(closes: char) -> Option<char> {
    Some(match closes {
        ')' => '(',
        ']' => '[',
        '}' => '{',
        _ => return None,
    })
}

fn wide(column: usize, one: &str) -> usize {
    if one == "\t" { TAB - column % TAB } else { 1 }
}

/// What stands together when the caret goes by words. A later one wins at a place between two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Sort {
    Blank,
    Sign,
    Word,
}

fn sort(one: char) -> Sort {
    if is_word(one) {
        Sort::Word
    } else if one.is_whitespace() {
        Sort::Blank
    } else {
        Sort::Sign
    }
}

/// How many bytes the blanks and the next word take.
fn word<'a>(letters: impl Iterator<Item = &'a str>) -> usize {
    let mut letters = letters.peekable();
    let of = |one: &&str| one.chars().next().map_or(Sort::Blank, sort);
    let mut long = 0;
    while let Some(one) = letters.next_if(|one| of(one) == Sort::Blank) {
        long += one.len();
    }
    if let Some(first) = letters.peek().map(of) {
        while let Some(one) = letters.next_if(|one| of(one) == first) {
            long += one.len();
        }
    }
    long
}
