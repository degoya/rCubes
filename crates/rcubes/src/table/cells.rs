//! Cells of a table that are chosen, copied and edited one by one.

use std::ops::Range;
use std::rc::Rc;

use iced_core::{Font, text};

use super::block::Named;
use crate::Element;
use crate::float::Tooltip;
use crate::input;
use crate::list::{Across, CellMode, Celled, Chosen, Did, Keys, Naming, Next, Renamed};
use crate::look;

/// Which cell has the cursor, and which are chosen: that one alone, or all between two corners.
///
/// The program keeps it and lets it [`follow`](Self::follow) what the table tells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellChoice<Key, Of> {
    rows: Chosen<Key>,
    column: Option<Of>,
    corners: Option<[(Key, Of); 2]>,
}

impl<Key: Ord + Clone, Of> Default for CellChoice<Key, Of> {
    fn default() -> Self {
        Self {
            rows: Chosen::default(),
            column: None,
            corners: None,
        }
    }
}

impl<Key: Ord + Clone, Of: Clone + PartialEq> CellChoice<Key, Of> {
    /// This cell alone.
    pub fn one(row: Key, column: Of) -> Self {
        let mut choice = Self::default();
        choice.go(row, column);
        choice
    }

    fn go(&mut self, row: Key, column: Of) {
        self.rows = Chosen::default();
        self.rows.look_at(row);
        self.column = Some(column);
        self.corners = None;
    }

    /// The row and the column of the cursor.
    pub fn cursor(&self) -> Option<(&Key, &Of)> {
        self.rows.cursor().zip(self.column.as_ref())
    }

    /// Whether no other cell is chosen than that of the cursor.
    pub(crate) fn is_one(&self) -> bool {
        self.corners.is_none()
    }

    /// Only the row of the cursor, for [`Table::new`](super::Table::new). It is never marked.
    pub fn rows(&self) -> &Chosen<Key> {
        &self.rows
    }

    /// Does what an event asks for, where it is about the choice.
    pub fn follow(&mut self, event: &CellEvent<Key, Of>) {
        match event.clone() {
            CellEvent::Go {
                row,
                column,
                extend,
            } => {
                let before = self.cursor().map(|(row, of)| (row.clone(), of.clone()));
                let from = match &self.corners {
                    Some([from, _]) => Some(from.clone()),
                    None => before,
                };
                self.go(row.clone(), column.clone());
                let to = (row, column);
                self.corners = from
                    .filter(|from| extend && *from != to)
                    .map(|from| [from, to]);
            }
            CellEvent::All { from, to } => {
                if self.cursor().is_none() {
                    self.go(from.0.clone(), from.1.clone());
                }
                self.corners = Some([from, to]);
            }
            CellEvent::Edit { .. } | CellEvent::Clear { .. } | CellEvent::Paste { .. } => {}
        }
    }
}

/// What somebody did with the cells of a table. It is only about columns that are in sight: one that has
/// no room is never cleared or written over.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum CellEvent<Key, Of> {
    /// The cursor goes to a cell, by a click or a key.
    Go {
        /// The row.
        row: Key,
        /// The column.
        column: Of,
        /// All between the first cell and this one are to be chosen.
        extend: bool,
    },
    /// All cells are to be chosen. The cursor stays.
    All {
        /// The first cell.
        from: (Key, Of),
        /// The last one.
        to: (Key, Of),
    },
    /// Enter, F2, a double click or a letter: the program gives the cell an [`Edit`], turns its tick, or does
    /// nothing when it cannot be changed.
    Edit {
        /// The row.
        row: Key,
        /// The column.
        column: Of,
        /// What was typed to begin. It takes the place of what is in the cell.
        typed: Option<String>,
    },
    /// Delete, or what was cut: these cells are to be empty.
    Clear {
        /// The rows from the top.
        rows: Vec<Key>,
        /// The columns from the left.
        columns: Vec<Of>,
    },
    /// What was copied comes into these cells. One text alone fills all that are chosen.
    Paste {
        /// Each cell and its new text.
        cells: Vec<(Key, Of, String)>,
        /// The lines that have no row any more, below the last one.
        rest: Vec<Vec<String>>,
        /// All that was copied, as it is, for a program that reads it in its own way.
        whole: String,
    },
}

/// What somebody does while a cell is edited, see [`Edit`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CellTyping<Key, Of> {
    /// The whole text after each change.
    Typed(String),
    /// Enter or Tab: the cell is to have this text.
    Take {
        /// The cell to go to then: below it or, with Shift, above it, with Tab beside it.
        next: (Key, Of),
    },
    /// Escape: it stays as it was.
    Drop,
    /// A press elsewhere. Most programs take the text then.
    Left,
    /// The cell is out of sight or no longer there. The program still has what was typed.
    Gone,
}

type Say<'a, Key, Of, Message> = Rc<dyn Fn(CellTyping<Key, Of>) -> Message + 'a>;
type Own<'a, Message, R> = Rc<dyn Fn() -> Element<'a, Message, R> + 'a>;

/// A field in a cell, or another control, as long as the program gives it to [`Cells::edit`]. It gets the
/// keyboard at once, and afterwards the table has it again.
pub struct Edit<'a, Key, Of, Message, Renderer = iced_widget::Renderer> {
    row: Key,
    column: Of,
    error: Option<String>,
    own: Own<'a, Message, Renderer>,
    say: Say<'a, Key, Of, Message>,
    /// The content is a control of the program, which has its own Enter.
    is_own: bool,
    at_end: bool,
}

impl<'a, Key, Of, Message, Renderer> Edit<'a, Key, Of, Message, Renderer>
where
    Key: 'a,
    Of: 'a,
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    /// A field with this text, which is marked at first. The label says what it is for, to whoever cannot see
    /// it.
    pub fn new(
        row: Key,
        column: Of,
        label: impl Into<String>,
        text: &'a str,
        say: impl Fn(CellTyping<Key, Of>) -> Message + 'a,
    ) -> Self {
        let (say, label): (Say<'a, Key, Of, Message>, _) = (Rc::new(say), label.into());
        let typed = Rc::clone(&say);
        let own = move || {
            let typed = Rc::clone(&typed);
            input::field(label.clone(), text)
                .on_input(move |text| typed(CellTyping::Typed(text)))
                .look(look::Field::inside(None))
                .into()
        };
        Self {
            row,
            column,
            error: None,
            own: Rc::new(own),
            say,
            is_own: false,
            at_end: false,
        }
    }

    /// A control of the program, such as a select. Its own messages say what was chosen; Tab, Escape and a
    /// press elsewhere come as with a field, and Enter does when the control has no use for it.
    pub fn with(
        row: Key,
        column: Of,
        content: impl Fn() -> Element<'a, Message, Renderer> + 'a,
        say: impl Fn(CellTyping<Key, Of>) -> Message + 'a,
    ) -> Self {
        Self {
            row,
            column,
            error: None,
            own: Rc::new(content),
            say: Rc::new(say),
            is_own: true,
            at_end: false,
        }
    }

    /// Nothing is marked and typing goes on at the end: for an edit that began with a letter.
    #[must_use]
    pub fn at_end(mut self, at_end: bool) -> Self {
        self.at_end = at_end;
        self
    }

    /// What is wrong with the text. It stands below the cell, and the cursor stays there until the program
    /// takes the edit away.
    #[must_use]
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }
}

impl<Key: Clone, Of: Clone, Message, R> Clone for Edit<'_, Key, Of, Message, R> {
    fn clone(&self) -> Self {
        Self {
            row: self.row.clone(),
            column: self.column.clone(),
            error: self.error.clone(),
            own: Rc::clone(&self.own),
            say: Rc::clone(&self.say),
            ..*self
        }
    }
}

type Texts<'a, Of> = Rc<dyn Fn(usize, &Of) -> String + 'a>;
type Tell<'a, Key, Of, Message> = Rc<dyn Fn(CellEvent<Key, Of>) -> Message + 'a>;

/// Makes the cells of a table the things to choose, for [`Table::cells`](super::Table::cells).
pub struct Cells<'a, Key, Of, Message, Renderer = iced_widget::Renderer> {
    choice: &'a CellChoice<Key, Of>,
    text: Texts<'a, Of>,
    copies: Option<Texts<'a, Of>>,
    on_event: Tell<'a, Key, Of, Message>,
    edit: Option<Edit<'a, Key, Of, Message, Renderer>>,
    look: look::Cells,
}

impl<Key: Clone, Of: Clone, Message, R> Clone for Cells<'_, Key, Of, Message, R> {
    fn clone(&self) -> Self {
        Self {
            choice: self.choice,
            text: Rc::clone(&self.text),
            copies: self.copies.clone(),
            on_event: Rc::clone(&self.on_event),
            edit: self.edit.clone(),
            look: self.look.clone(),
        }
    }
}

/// What a list needs to have cells, and the edit of one of them.
type Mode<'a, Key, Message, R> = (
    CellMode<'a, Key, Message>,
    Option<Renamed<'a, Key, Message, R>>,
);

/// Where the columns stand in a row: the id, the title, the left edge and the width.
pub(super) type Stands<Of> = Vec<(Of, String, f32, f32)>;

impl<'a, Key, Of, Message, Renderer> Cells<'a, Key, Of, Message, Renderer>
where
    Key: Ord + Clone + 'static,
    Of: Clone + PartialEq + 'static,
    Message: 'a,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    /// `text` gives what a cell holds, for the clipboard and for whoever cannot see it. For a secret give
    /// something else.
    pub fn new(
        choice: &'a CellChoice<Key, Of>,
        text: impl Fn(usize, &Of) -> String + 'a,
        on_event: impl Fn(CellEvent<Key, Of>) -> Message + 'a,
    ) -> Self {
        Self {
            choice,
            text: Rc::new(text),
            copies: None,
            on_event: Rc::new(on_event),
            edit: None,
            look: look::Cells::default(),
        }
    }

    /// The cell that is being edited.
    #[must_use]
    pub fn edit(mut self, edit: Option<Edit<'a, Key, Of, Message, Renderer>>) -> Self {
        self.edit = edit;
        self
    }

    /// Another text for the clipboard than for whoever cannot see the cell, such as the whole of what is only
    /// shown in part. One cell alone is copied without the quotes that several need.
    #[must_use]
    pub fn copies(mut self, text: impl Fn(usize, &Of) -> String + 'a) -> Self {
        self.copies = Some(Rc::new(text));
        self
    }

    /// The cells look as the program says.
    #[must_use]
    pub fn look(mut self, look: look::Cells) -> Self {
        self.look = look;
        self
    }

    /// The cell that has to be in sight: the one that is edited, else that of the cursor.
    pub(super) fn shows(&self) -> Option<(Key, Of)> {
        let edited = self.edit.as_ref();
        let edited = edited.map(|edit| (edit.row.clone(), edit.column.clone()));
        edited.or_else(|| {
            Some((
                self.choice.rows.cursor()?.clone(),
                self.choice.column.clone()?,
            ))
        })
    }

    pub(super) fn is_edited(&self) -> bool {
        self.edit.is_some()
    }

    /// What a list needs of it.
    pub(super) fn mode(
        self,
        keys: Keys<'a, Key>,
        stands: Stands<Of>,
        gap: f32,
        named: &Named<Key>,
        across: Option<Rc<Across>>,
    ) -> Mode<'a, Key, Message, Renderer> {
        let Self {
            choice,
            text,
            copies,
            on_event,
            edit,
            look,
        } = self;
        let ids: Rc<[Of]> = stands.iter().map(|(id, ..)| id.clone()).collect();
        let column = |of: &Of| ids.iter().position(|id| id == of);
        let cursor = choice.column.as_ref().and_then(column);
        let area = choice.corners.as_ref().and_then(|[from, to]| {
            let rows = span(keys.find(&from.0)?, keys.find(&to.0)?);
            Some((rows, span(column(&from.1)?, column(&to.1)?)))
        });
        let area = area.or_else(|| {
            let row = keys.find(choice.rows.cursor()?)?;
            let column = cursor?;
            Some((row..row + 1, column..column + 1))
        });
        let renamed = edit.and_then(|edit| {
            let at = column(&edit.column)?;
            let (_, _, left, width) = stands[at];
            let sign = if at == 0 { named(&edit.row) } else { None };
            let sign = sign.unwrap_or(0.0);
            Some(edited(edit, &keys, &ids, at, (left + sign, width - sign)))
        });
        let copied = {
            let as_is = copies.is_some();
            let text = copies.unwrap_or_else(|| Rc::clone(&text));
            let (ids, area) = (Rc::clone(&ids), area.clone());
            move || {
                let (rows, columns) = area.clone()?;
                if as_is && (rows.len(), columns.len()) == (1, 1) {
                    return Some(text(rows.start, &ids[columns.start]));
                }
                let line = |row| columns.clone().map(|at| text(row, &ids[at])).collect();
                Some(written(rows.map(line)))
            }
        };
        let spoken = Rc::clone(&ids);
        let texts = Rc::clone(&text);
        let place = area.clone();
        let tell = move |did| {
            let event = match did {
                Did::Go {
                    key,
                    column,
                    extend,
                } => CellEvent::Go {
                    row: key,
                    column: ids.get(column)?.clone(),
                    extend,
                },
                Did::All => {
                    let last = keys.get(keys.len().checked_sub(1)?)?;
                    CellEvent::All {
                        from: (keys.get(0)?, ids.first()?.clone()),
                        to: (last, ids.last()?.clone()),
                    }
                }
                Did::Edit { key, column, typed } => CellEvent::Edit {
                    row: key,
                    column: ids.get(column)?.clone(),
                    typed,
                },
                Did::Clear => {
                    let (rows, columns) = area.clone()?;
                    CellEvent::Clear {
                        rows: rows.filter_map(|row| keys.get(row)).collect(),
                        columns: ids[columns].to_vec(),
                    }
                }
                Did::Paste(text) => {
                    let (cells, rest) = spread(&read(&text), area.clone()?, keys.len(), ids.len());
                    let cells = cells.into_iter().filter_map(|(row, column, text)| {
                        Some((keys.get(row)?, ids[column].clone(), text))
                    });
                    CellEvent::Paste {
                        cells: cells.collect(),
                        rest,
                        whole: text,
                    }
                }
            };
            Some(on_event(event))
        };
        let mode = CellMode {
            places: stands
                .iter()
                .map(|(.., left, width)| (*left, *width))
                .collect(),
            titles: stands.into_iter().map(|(_, title, ..)| title).collect(),
            gap,
            cursor,
            area: place,
            text: Rc::new(move |row, column| texts(row, &spoken[column])),
            copied: Rc::new(copied),
            tell: Rc::new(tell),
            look,
            across,
        };
        (mode, renamed)
    }
}

fn span(one: usize, other: usize) -> Range<usize> {
    one.min(other)..one.max(other) + 1
}

/// The cell that Enter or Tab leads to. Tab goes on in the next row, and nothing goes beyond the ends.
fn beside(at: (usize, usize), next: Next, (rows, columns): (usize, usize)) -> (usize, usize) {
    let (row, column) = at;
    match next {
        Next::Down => ((row + 1).min(rows.saturating_sub(1)), column),
        Next::Up => (row.saturating_sub(1), column),
        Next::On if column + 1 < columns => (row, column + 1),
        Next::On if row + 1 < rows => (row + 1, 0),
        Next::Back if column > 0 => (row, column - 1),
        Next::Back if row > 0 => (row - 1, columns.saturating_sub(1)),
        Next::On | Next::Back => at,
    }
}

fn edited<'a, Key, Of, Message, R>(
    edit: Edit<'a, Key, Of, Message, R>,
    keys: &Keys<'a, Key>,
    ids: &Rc<[Of]>,
    column: usize,
    place: (f32, f32),
) -> Renamed<'a, Key, Message, R>
where
    Key: Ord + Clone + 'static,
    Of: Clone + PartialEq + 'static,
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let Edit {
        row,
        error,
        own,
        say,
        is_own,
        at_end,
        ..
    } = edit;
    let (keys, ids, from) = (keys.clone(), Rc::clone(ids), row.clone());
    let steps = {
        let say = Rc::clone(&say);
        move |next| {
            // The rows may have changed since it began.
            let at = keys.find(&from);
            let to = at.map(|row| beside((row, column), next, (keys.len(), ids.len())));
            let to = to.and_then(|(row, column)| Some((keys.get(row)?, ids[column].clone())));
            let next = to.unwrap_or_else(|| (from.clone(), ids[column].clone()));
            say(CellTyping::Take { next })
        }
    };
    let ends = move |naming| {
        say(match naming {
            Naming::Typed(text) => CellTyping::Typed(text),
            Naming::Take | Naming::Left => CellTyping::Left,
            Naming::Drop => CellTyping::Drop,
            Naming::Gone => CellTyping::Gone,
        })
    };
    let is_wrong = error.is_some();
    let content = move || {
        // Also without a word, or the first letter would send away what a later one has to say.
        let tip = Tooltip::new(own(), error.clone().unwrap_or_default());
        let look = look::Tooltip::default().delay(std::time::Duration::ZERO);
        tip.look(look.stays()).into()
    };
    let cell = Celled {
        column,
        place,
        content: Rc::new(content),
        say: Rc::new(ends),
        steps: Rc::new(steps),
        is_own,
        at_end,
        is_wrong,
    };
    Renamed::cell(row, cell)
}

/// Lines and cells as programs for tables write them: a tab between two cells, quotes round a text that has
/// a tab, a line or a quote in it.
fn written(lines: impl Iterator<Item = Vec<String>>) -> String {
    let cell = |text: &String| {
        if text.contains(['\t', '\n', '\r', '"']) {
            format!("\"{}\"", text.replace('"', "\"\""))
        } else {
            text.clone()
        }
    };
    let line = |cells: Vec<String>| cells.iter().map(cell).collect::<Vec<_>>().join("\t");
    lines.map(line).collect::<Vec<_>>().join("\n")
}

/// The other way round. A quote in the middle of a text, or one without its end, is only a quote.
fn read(text: &str) -> Vec<Vec<String>> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut rest = text.strip_suffix('\n').unwrap_or(&text);
    let mut lines = vec![Vec::new()];
    loop {
        let (cell, after) = quoted(rest).unwrap_or_else(|| {
            let end = rest.find(['\t', '\n']).unwrap_or(rest.len());
            (rest[..end].to_owned(), &rest[end..])
        });
        if let Some(line) = lines.last_mut() {
            line.push(cell);
        }
        let mut signs = after.chars();
        match signs.next() {
            None => return lines,
            Some('\n') => lines.push(Vec::new()),
            Some(_) => {}
        }
        rest = signs.as_str();
    }
}

/// A cell in quotes, and what comes after it.
fn quoted(text: &str) -> Option<(String, &str)> {
    let inside = text.strip_prefix('"')?;
    let mut from = 0;
    loop {
        let end = from + inside[from..].find('"')?;
        let after = &inside[end + 1..];
        if after.starts_with('"') {
            from = end + 2;
        } else if after.is_empty() || after.starts_with(['\t', '\n']) {
            return Some((inside[..end].replace("\"\"", "\""), after));
        } else {
            return None;
        }
    }
}

type Spread = (Vec<(usize, usize, String)>, Vec<Vec<String>>);

/// Which cell gets which text, and the lines below the last row.
fn spread(
    lines: &[Vec<String>],
    (rows, columns): (Range<usize>, Range<usize>),
    len: usize,
    width: usize,
) -> Spread {
    if let [line] = lines
        && let [text] = &line[..]
    {
        let all = rows.flat_map(|row| columns.clone().map(move |column| (row, column)));
        return (
            all.map(|(row, of)| (row, of, text.clone())).collect(),
            Vec::new(),
        );
    }
    let (now, rest) = lines.split_at(lines.len().min(len.saturating_sub(rows.start)));
    let cells = (rows.start..).zip(now).flat_map(|(row, line)| {
        let cells = (columns.start..width).zip(line);
        cells.map(move |(column, text)| (row, column, text.clone()))
    });
    (cells.collect(), rest.to_vec())
}

#[cfg(test)]
mod tests;
