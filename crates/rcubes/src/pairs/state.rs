//! What somebody does with pairs, and what comes of it for the program.

use iced_core::Point;

use crate::list::Place;
use crate::sheet::{Sheet, Typed};
use crate::table::{CellEvent, CellTyping};

/// A row of the table.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Line<Key> {
    /// A pair, or what is typed to become the next one.
    Pair(Key),
    /// The empty row below them.
    Empty,
}

/// A part of a pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Of {
    /// The name.
    Name,
    /// The value.
    Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Tick,
    Text(Of),
}

/// What somebody did. Give it to [`State::update`].
#[derive(Debug, Clone)]
pub struct Event<Key>(pub(super) Did<Key>);

#[derive(Debug, Clone)]
pub(super) enum Did<Key> {
    /// Nothing that can be done.
    Nothing,
    Go(CellEvent<Line<Key>, Part>),
    /// A text is to be typed. With the row that the field gets: the empty one is the next pair by then.
    Edit {
        key: Key,
        is_new: bool,
        of: Of,
        text: String,
        typed: Option<String>,
    },
    Typing(CellTyping<Line<Key>, Part>),
    Change(Change<Key>),
    /// With the row that has the cursor then.
    Remove(Vec<Key>, Line<Key>),
}

/// A pair that is not there yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct New {
    /// Its name, which may be empty.
    pub name: String,
    /// Its value, which may be empty, too.
    pub value: String,
    /// Whether it counts.
    pub on: bool,
}

impl New {
    fn empty() -> Self {
        Self {
            name: String::new(),
            value: String::new(),
            on: true,
        }
    }

    fn set(&mut self, of: Of, text: String) {
        match of {
            Of::Name => self.name = text,
            Of::Value => self.value = text,
        }
    }
}

/// What the program is to do with its pairs.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Change<Key> {
    /// Texts were typed, emptied or put in from the clipboard.
    Write {
        /// The new texts of pairs that are there.
        texts: Vec<(Key, Of, String)>,
        /// Pairs that are on or off then.
        ticks: Vec<(Key, bool)>,
        /// New pairs, behind the last one. The first of them gets the key that
        /// [`Pairs::new`](super::Pairs::new) had for the next one, the others keys of their own.
        new: Vec<New>,
    },
    /// These pairs are switched on or off.
    Turn {
        /// The pairs.
        keys: Vec<Key>,
        /// Whether they count.
        on: bool,
    },
    /// The value of a [secret](super::Pair::secret) is to be seen, or no longer.
    Show {
        /// The pair.
        key: Key,
        /// Whether it is to be seen.
        shown: bool,
    },
    /// These pairs go to another place. [`Place::bring`] does it.
    Move {
        /// The pairs in their order.
        keys: Vec<Key>,
        /// Where they go.
        place: Place<Key>,
    },
    /// These pairs are to go.
    Remove(Vec<Key>),
    /// A right click on a pair, or the menu key, for a menu of the program.
    Menu {
        /// The pair.
        key: Key,
        /// Where the menu belongs, in the window.
        at: Point,
    },
}

/// Where the cursor is, and what is being typed. The program keeps it and never saves it.
#[derive(Debug, Clone)]
pub struct State<Key> {
    pub(super) sheet: Sheet<Line<Key>, Part, bool>,
    /// The rows of the first cell that is chosen and of the last one.
    pub(super) rows: Option<[Line<Key>; 2]>,
}

impl<Key: Ord + Clone> Default for State<Key> {
    fn default() -> Self {
        Self {
            sheet: Sheet::default(),
            rows: None,
        }
    }
}

impl<Key: Ord + Clone> State<Key> {
    /// The cursor is on this part of a pair.
    pub fn at(key: Key, of: Of) -> Self {
        let mut state = Self::default();
        state.go(Line::Pair(key), of);
        state
    }

    /// The pair where the cursor is. None in the empty row.
    pub fn cursor(&self) -> Option<&Key> {
        match self.sheet.choice.cursor()? {
            (Line::Pair(key), _) => Some(key),
            (Line::Empty, _) => None,
        }
    }

    fn go(&mut self, row: Line<Key>, of: Of) {
        self.sheet.go(row, Part::Text(of));
        self.look_at_cursor();
    }

    /// Only the row of the cursor is chosen.
    fn look_at_cursor(&mut self) {
        let cursor = self.sheet.choice.cursor();
        self.rows = cursor.map(|(row, _)| [row.clone(), row.clone()]);
    }

    /// Does what an event asks for, as far as it is about the cursor and what is typed, and says what is left
    /// for the program.
    pub fn update(&mut self, event: Event<Key>) -> Option<Change<Key>> {
        self.sheet.forget();
        match event.0 {
            Did::Nothing => None,
            Did::Go(event) => {
                self.follow(event);
                None
            }
            Did::Edit {
                key,
                is_new,
                of,
                text,
                typed,
            } => {
                let at = (Line::Pair(key), Part::Text(of));
                let other = self.sheet.begin(at, text, typed, is_new);
                self.look_at_cursor();
                other.and_then(taken)
            }
            Did::Typing(typing) => self.typing(typing),
            Did::Change(change) => {
                match &change {
                    Change::Turn { keys, .. } if keys.len() == 1 => {
                        self.sheet.go(Line::Pair(keys[0].clone()), Part::Tick);
                        self.look_at_cursor();
                    }
                    Change::Show { key, .. } => self.go(Line::Pair(key.clone()), Of::Value),
                    _ => {}
                }
                let is_empty = matches!(
                    &change,
                    Change::Write { texts, ticks, new }
                        if texts.is_empty() && ticks.is_empty() && new.is_empty()
                );
                (!is_empty).then_some(change)
            }
            Did::Remove(keys, next) => {
                self.sheet.edit = None;
                self.go(next, Of::Name);
                Some(Change::Remove(keys))
            }
        }
    }

    fn follow(&mut self, event: CellEvent<Line<Key>, Part>) {
        if self.sheet.is_held() {
            return;
        }
        self.sheet.follow(&event);
        match (event, &mut self.rows) {
            (
                CellEvent::Go {
                    row, extend: true, ..
                },
                Some([_, to]),
            ) => *to = row,
            (CellEvent::Go { row, .. }, rows) => *rows = Some([row.clone(), row]),
            (CellEvent::All { from, to }, rows) => *rows = Some([from.0, to.0]),
            _ => {}
        }
    }

    fn typing(&mut self, typing: CellTyping<Line<Key>, Part>) -> Option<Change<Key>> {
        let ends = !matches!(typing, CellTyping::Typed(_) | CellTyping::Gone);
        let new = self.sheet.edit.as_ref().filter(|edit| edit.with);
        let new = new.map(|edit| edit.row.clone());
        let change = self.sheet.typing(typing).and_then(taken);
        if ends {
            if change.is_none()
                && let Some((row, of)) = self.sheet.choice.cursor()
                && new.as_ref() == Some(row)
            {
                // Nothing came of it, so its row is the empty one again.
                self.sheet.choice = crate::table::CellChoice::one(Line::Empty, *of);
            }
            self.look_at_cursor();
        }
        change
    }

    /// What somebody has typed, when [`update`](Self::update) has just told that and nothing else: the key of
    /// the pair, for a new one the next key, then the part and the text. Look here for what may be
    /// [refused](Self::refuse).
    pub fn typed(&self) -> Option<(&Key, Of, &str)> {
        let typed = self.sheet.just_typed()?;
        match (&typed.row, typed.of) {
            (Line::Pair(key), Part::Text(of)) => Some((key, of, &typed.text)),
            _ => None,
        }
    }

    /// The program does not take the text that [`update`](Self::update) has just told it. It is back in its
    /// field, with the cursor, and the words say why.
    pub fn refuse(&mut self, why: impl Into<String>) {
        self.sheet.refuse(why.into());
        self.look_at_cursor();
    }
}

/// What a text that was typed changes. `with` says whether its pair is not there yet.
fn taken<Key>(typed: Typed<Line<Key>, Part, bool>) -> Option<Change<Key>> {
    let (Line::Pair(key), Part::Text(of)) = (typed.row, typed.of) else {
        return None;
    };
    let (mut texts, mut new) = (Vec::new(), Vec::new());
    if typed.with {
        let mut one = New::empty();
        one.set(of, typed.text);
        new.push(one);
    } else {
        texts.push((key, of, typed.text));
    }
    let ticks = Vec::new();
    Some(Change::Write { texts, ticks, new })
}

/// What was put in from the clipboard: texts of pairs that are there, and new pairs. `rest` are the lines
/// below the last row, and `ticks` the words for on and off.
pub(super) fn pasted<Key: Clone + PartialEq>(
    cells: Vec<(Line<Key>, Part, String)>,
    rest: Vec<Vec<String>>,
    ticks: [&str; 2],
) -> Change<Key> {
    // Two columns from elsewhere belong into the name and the value, also when the cursor is on a tick.
    let is_tick = |(_, part, text): &&(_, Part, String)| {
        *part == Part::Tick && !text.is_empty() && !ticks.contains(&&**text)
    };
    let shifts = cells.iter().any(|cell| is_tick(&cell));
    let mut parts = vec![Part::Tick, Part::Text(Of::Name), Part::Text(Of::Value)];
    if shifts {
        parts.remove(0);
    }
    let first = cells.first().map(|(_, part, _)| *part);
    let first = first.filter(|part| !(shifts && *part == Part::Tick));
    let from = first.and_then(|first| parts.iter().position(|part| *part == first));
    let (mut on, mut texts, mut new) = (Vec::new(), Vec::new(), Vec::new());
    let mut add = |line: Vec<(Part, String)>| {
        let mut one = New::empty();
        for (part, text) in line {
            match part {
                Part::Text(of) => one.set(of, text),
                Part::Tick => one.on = text != ticks[1],
            }
        }
        if !(one.name.is_empty() && one.value.is_empty()) {
            new.push(one);
        }
    };
    let mut empty = Vec::new();
    for (row, part, text) in cells {
        let part = match part {
            Part::Tick if shifts => Part::Text(Of::Name),
            Part::Text(Of::Name) if shifts => Part::Text(Of::Value),
            Part::Text(Of::Value) if shifts => continue,
            part => part,
        };
        match (row, part) {
            (Line::Empty, part) => empty.push((part, text)),
            (Line::Pair(key), Part::Tick) => on.push((key, text == ticks[0])),
            (Line::Pair(key), Part::Text(of)) => texts.push((key, of, text)),
        }
    }
    add(empty);
    for line in rest {
        let parts = parts.iter().skip(from.unwrap_or(0)).copied();
        add(parts.zip(line).collect());
    }
    let ticks = on;
    Change::Write { texts, ticks, new }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Cell = (Line<u32>, Part, String);

    fn cell(row: Option<u32>, part: Part, text: &str) -> Cell {
        (row.map_or(Line::Empty, Line::Pair), part, text.to_owned())
    }

    fn lines(all: &[&[&str]]) -> Vec<Vec<String>> {
        let line = |line: &&[&str]| line.iter().map(|&text| text.to_owned()).collect();
        all.iter().map(line).collect()
    }

    fn new(pairs: &[(&str, &str)]) -> Vec<New> {
        let pair = |(name, value): &(&str, &str)| New {
            name: (*name).to_owned(),
            value: (*value).to_owned(),
            on: true,
        };
        pairs.iter().map(pair).collect()
    }

    const NAME: Part = Part::Text(Of::Name);
    const VALUE: Part = Part::Text(Of::Value);

    #[test]
    fn lines_below_the_last_pair_are_new_ones() {
        let cells = vec![
            cell(Some(7), NAME, "a"),
            cell(Some(7), VALUE, "1"),
            cell(None, NAME, "b"),
            cell(None, VALUE, "2"),
        ];
        let rest = lines(&[&["c", "3"], &["", ""], &["d"]]);
        let change = pasted(cells, rest, ["On", "Off"]);
        let texts = vec![(7, Of::Name, "a".into()), (7, Of::Value, "1".into())];
        let new = new(&[("b", "2"), ("c", "3"), ("d", "")]);
        let ticks = Vec::new();
        assert_eq!(change, Change::Write { texts, ticks, new });
    }

    #[test]
    fn values_alone_stay_values() {
        let cells = vec![cell(None, VALUE, "1")];
        let change = pasted(cells, lines(&[&["2"]]), ["On", "Off"]);
        let new = new(&[("", "1"), ("", "2")]);
        let (texts, ticks) = (Vec::new(), Vec::new());
        assert_eq!(change, Change::Write { texts, ticks, new });
    }

    #[test]
    fn a_tick_takes_its_words_and_leaves_others_to_the_name() {
        let whole = vec![
            cell(Some(1), Part::Tick, "Off"),
            cell(Some(1), NAME, "a"),
            cell(Some(1), VALUE, "b"),
        ];
        let rest = lines(&[&["On", "c", "d"], &["Off", "e", ""]]);
        let change = pasted(whole, rest, ["On", "Off"]);
        let texts = vec![(1, Of::Name, "a".into()), (1, Of::Value, "b".into())];
        let mut new_ones = new(&[("c", "d"), ("e", "")]);
        new_ones[1].on = false;
        let (ticks, new_ones) = (vec![(1, false)], new_ones);
        let wanted = Change::Write {
            texts: texts.clone(),
            ticks,
            new: new_ones,
        };
        assert_eq!(change, wanted);

        let two = vec![cell(Some(1), Part::Tick, "a"), cell(Some(1), NAME, "b")];
        let change = pasted(two, lines(&[&["c", "d"]]), ["On", "Off"]);
        let (ticks, new) = (Vec::new(), new(&[("c", "d")]));
        assert_eq!(change, Change::Write { texts, ticks, new });
    }
}
