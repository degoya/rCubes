//! What somebody has opened, chosen, searched and typed.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use iced_core::Point;

use super::{Change, Data, Id, Value, json};
use crate::list;
use crate::search::Query;
use crate::table::{self, CellChoice, CellEvent, CellTyping};

/// A column of a [`DataTree`](super::DataTree).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// What an entry is called.
    Name,
    /// What it holds.
    Value,
}

/// What somebody did with a [`DataTree`](super::DataTree), for [`Explorer::follow`].
#[derive(Debug, Clone, PartialEq)]
pub struct Event(pub(super) Did);

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Did {
    /// The second says whether something can be changed.
    Cell(CellEvent<Id, Part>, bool),
    Row(list::Event<Id>),
    Typing(CellTyping<Id, Part>),
    Column(table::Event<Part>),
}

impl Event {
    /// A right click or the menu key on an entry, and where the menu belongs in the window.
    pub fn menu(&self) -> Option<(Id, Point)> {
        match &self.0 {
            Did::Row(list::Event::Menu { key, at }) => Some((*key, *at)),
            _ => None,
        }
    }

    /// Somebody wants to change a text that is too long for a field in a row, with more than
    /// [`Explorer::LONGEST`] characters. The place for a window with a text area.
    pub fn long_text(&self, data: &Data) -> Option<Id> {
        let Did::Cell(CellEvent::Edit { row, column, .. }, true) = &self.0 else {
            return None;
        };
        let is_long = *column == Part::Value && is_long(data.value(*row)?);
        is_long.then_some(*row)
    }
}

fn is_long(value: &Value) -> bool {
    matches!(value, Value::Text(text) if text.chars().nth(Explorer::LONGEST).is_some())
}

/// The cell that is being edited.
#[derive(Debug, Clone)]
pub(super) struct Typed {
    pub id: Id,
    pub part: Part,
    pub text: String,
    /// It began with a letter.
    pub at_end: bool,
}

/// Why something that was typed cannot be taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Refused {
    /// Another entry has this name.
    Taken,
    Unfit,
}

impl Typed {
    /// What is to be changed then.
    pub fn change(&self, data: &Data) -> Result<Change, Refused> {
        match self.part {
            Part::Name => {
                let name = json::from_a_line(&self.text).ok_or(Refused::Unfit)?;
                let beside = data
                    .parent(self.id)
                    .map(|above| data.entries_named(above, &name));
                let is_taken = beside.is_some_and(|ids| ids.iter().any(|id| *id != self.id));
                // It had this name already.
                if is_taken && data.name(self.id) != Some(&*name) {
                    return Err(Refused::Taken);
                }
                Ok(Change::Name(self.id, name))
            }
            Part::Value => {
                let value = match data.value(self.id) {
                    Some(Value::Text(_)) => json::from_a_line(&self.text).map(Value::Text),
                    _ => json::literal(&self.text),
                };
                let value = value.ok_or(Refused::Unfit)?;
                Ok(Change::Put(self.id, value.into()))
            }
        }
    }
}

/// A row that is to be seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Row {
    /// The number of its node.
    pub at: usize,
    /// Its number in the one that it is in.
    pub place: usize,
}

/// What was found out for data with this stamp.
type Known<T> = RefCell<Option<(u64, Rc<[T]>)>>;

/// What somebody has opened, chosen, searched and typed in [`Data`]. The program keeps it beside them.
#[derive(Debug, Clone)]
pub struct Explorer {
    open: BTreeSet<Id>,
    pub(super) choice: CellChoice<Id, Part>,
    pub(super) typed: Option<Typed>,
    pub(super) query: Option<Query>,
    pub(super) name_width: Option<f32>,
    rows: Known<Row>,
    hits: Known<Id>,
}

impl Explorer {
    /// A text with more characters is not edited in its row, see [`Event::long_text`].
    pub const LONGEST: usize = 10_000;

    /// The outermost entry is open and chosen.
    pub fn new(data: &Data) -> Self {
        Self {
            open: [data.root()].into(),
            choice: CellChoice::one(data.root(), Part::Name),
            typed: None,
            query: None,
            name_width: None,
            rows: Known::default(),
            hits: Known::default(),
        }
    }

    /// The entry with the cursor.
    pub fn cursor(&self) -> Option<Id> {
        self.choice.cursor().map(|(id, _)| *id)
    }

    /// Whether what is in an entry is shown.
    pub fn is_open(&self, id: Id) -> bool {
        self.open.contains(&id)
    }

    /// Opens or closes an entry.
    pub fn turn(&mut self, id: Id, open: bool) {
        self.rows.take();
        if open {
            self.open.insert(id);
        } else {
            self.open.remove(&id);
        }
    }

    /// Opens all entries, or all but the outermost are closed.
    pub fn turn_all(&mut self, data: &Data, open: bool) {
        self.rows.take();
        let holds = data.nodes.iter().filter(|node| node.value.holds());
        let holds = holds.map(|node| node.id);
        self.open = holds.take(if open { usize::MAX } else { 1 }).collect();
        if !open {
            let cursor = self.cursor().and_then(|id| data.at(id));
            let first = data.nodes[0].size.min(data.nodes.len());
            // The cursor does not stay where nobody sees it.
            if cursor.is_some_and(|at| at < first && data.nodes[at].depth > 1) {
                self.choice = CellChoice::one(data.root(), Part::Name);
            }
        }
    }

    /// Goes to an entry and opens all that it is in.
    pub fn go_to(&mut self, data: &Data, id: Id) {
        let mut above = data.at(id).and_then(|at| data.above(at));
        while let Some(at) = above {
            self.open.insert(data.nodes[at].id);
            above = data.above(at);
        }
        self.rows.take();
        let part = self.choice.cursor().map_or(Part::Name, |(_, part)| *part);
        self.choice = CellChoice::one(id, part);
    }

    /// Marks what is found in names and values, also in entries that are closed. [`next`](Self::next) goes
    /// there.
    pub fn search(&mut self, text: &str) {
        self.query = Query::new(text);
        self.hits.take();
    }

    /// The entries that were found, from the top.
    pub fn hits(&self, data: &Data) -> Rc<[Id]> {
        known(&self.hits, data, || {
            let Some(query) = &self.query else {
                return Vec::new();
            };
            let is_hit = |node: &&super::Node| {
                let value = match &node.value {
                    Value::Text(text) | Value::Number(text) => text,
                    Value::Bool(true) => "true",
                    Value::Bool(false) => "false",
                    Value::Null => "null",
                    Value::Object | Value::List => "",
                };
                query.finds(node.name.as_deref().into_iter().chain([value]))
            };
            let hits = data.nodes.iter().filter(is_hit);
            hits.map(|node| node.id).collect()
        })
    }

    /// Goes to the next entry that was found below the cursor, or above it when `back`, and round at the end.
    pub fn next(&mut self, data: &Data, back: bool) {
        let hits = self.hits(data);
        let place = |id: &Id| data.at(*id);
        let now = self.cursor().as_ref().and_then(place);
        // They stand in the order of the data, and only those round the cursor count.
        let ids: BTreeSet<Id> = hits.iter().copied().collect();
        let mut found = data.nodes.iter().map(|node| node.id).enumerate();
        let to = if back {
            let mut before = found.take(now.unwrap_or(0));
            let before = before.rfind(|(_, id)| ids.contains(id));
            before.map(|(_, id)| id).or(hits.last().copied())
        } else {
            let after = found.find(|(at, id)| Some(*at) > now && ids.contains(id));
            after.map(|(_, id)| id).or(hits.first().copied())
        };
        if let Some(id) = to {
            self.go_to(data, id);
        }
    }

    /// The rows that are to be seen.
    pub(super) fn rows(&self, data: &Data) -> Rc<[Row]> {
        known(&self.rows, data, || {
            let mut rows = Vec::new();
            // The ends of those that are open, and how many of theirs were seen.
            let mut above: Vec<(usize, usize)> = Vec::new();
            let mut at = 0;
            while let Some(node) = data.nodes.get(at) {
                while above.pop_if(|(end, _)| *end <= at).is_some() {}
                let place = above.last_mut().map_or(0, |(_, seen)| {
                    *seen += 1;
                    *seen - 1
                });
                rows.push(Row { at, place });
                if node.value.holds() && self.open.contains(&node.id) {
                    above.push((at + node.size, 0));
                    at += 1;
                } else {
                    at += node.size;
                }
            }
            rows
        })
    }

    /// Does what an event asks for, where it is about what is seen, and says what is to be changed. The
    /// program gives that to [`Data::apply`], or does not.
    #[must_use = "without it nothing is changed"]
    pub fn follow(&mut self, event: Event, data: &Data) -> Vec<Change> {
        match event.0 {
            Did::Row(list::Event::Turn { key, open }) => self.turn(key, open),
            Did::Column(table::Event::Width(Part::Name, width)) => self.name_width = width,
            Did::Row(_) | Did::Column(_) => {}
            Did::Cell(event, can_change) => {
                self.choice.follow(&event);
                return self.done(event, can_change, data);
            }
            Did::Typing(CellTyping::Typed(text)) => {
                if let Some(typed) = &mut self.typed {
                    typed.text = text;
                }
            }
            Did::Typing(CellTyping::Drop) => self.typed = None,
            Did::Typing(CellTyping::Take { next }) => {
                let change = self.take(data);
                if self.typed.is_none() {
                    self.choice = CellChoice::one(next.0, next.1);
                }
                return change;
            }
            Did::Typing(CellTyping::Left) => return self.take(data),
            Did::Typing(_) => {}
        }
        Vec::new()
    }

    fn take(&mut self, data: &Data) -> Vec<Change> {
        let change = self.typed.as_ref().map(|typed| typed.change(data));
        match change {
            Some(Ok(change)) => {
                self.typed = None;
                vec![change]
            }
            _ => Vec::new(),
        }
    }

    fn done(&mut self, event: CellEvent<Id, Part>, can: bool, data: &Data) -> Vec<Change> {
        match event {
            CellEvent::Edit { row, column, typed } => {
                let Some(node) = data.node(row) else {
                    return Vec::new();
                };
                let is_key = typed.as_deref().is_none_or(|typed| typed == " ");
                if node.value.holds() && (column == Part::Value || node.name.is_none() || !can) {
                    if is_key {
                        self.turn(row, !self.is_open(row));
                    }
                    return Vec::new();
                }
                if !can {
                    return Vec::new();
                }
                let text = match (column, &node.value) {
                    (Part::Name, _) => match &node.name {
                        Some(name) => json::on_a_line(name),
                        None => return Vec::new(),
                    },
                    (_, Value::Bool(is)) if is_key => {
                        return vec![Change::Put(row, Value::Bool(!is).into())];
                    }
                    (_, value) if is_long(value) => return Vec::new(),
                    (_, value) => written(value),
                };
                let at_end = typed.is_some();
                self.typed = Some(Typed {
                    id: row,
                    part: column,
                    text: typed.unwrap_or(text),
                    at_end,
                });
                Vec::new()
            }
            CellEvent::Clear { rows, .. } if can => self.removed(rows, data),
            CellEvent::Paste { cells, whole, .. } if can => {
                if let Some((id, Part::Value)) = self.choice.cursor()
                    && self.choice.is_one()
                {
                    let id = *id;
                    return match data.value(id) {
                        Some(Value::Text(_)) => {
                            vec![Change::Put(id, Value::Text(whole).into())]
                        }
                        _ => Data::read(&whole)
                            .map(|new| Change::Put(id, new))
                            .into_iter()
                            .collect(),
                    };
                }
                let changes = cells.into_iter().filter_map(|(id, part, text)| {
                    if data.value(id)?.holds() && part == Part::Value {
                        return None;
                    }
                    let typed = Typed {
                        id,
                        part,
                        text,
                        at_end: false,
                    };
                    typed.change(data).ok()
                });
                changes.collect()
            }
            _ => Vec::new(),
        }
    }

    /// These go, and the cursor to what is there then.
    fn removed(&mut self, rows: Vec<Id>, data: &Data) -> Vec<Change> {
        let gone: BTreeSet<Id> = rows.into_iter().filter(|id| *id != data.root()).collect();
        let seen = self.rows(data);
        let mut left = Vec::new();
        let mut until = 0;
        // What is in one that goes, goes with it.
        for (row, one) in seen.iter().enumerate() {
            let node = &data.nodes[one.at];
            if one.at >= until && gone.contains(&node.id) {
                until = one.at + node.size;
            } else if one.at >= until {
                left.push((row, node.id));
            }
        }
        let first = seen
            .iter()
            .position(|one| gone.contains(&data.nodes[one.at].id));
        if let Some(first) = first {
            let below = left.iter().find(|(row, _)| *row > first);
            if let Some((_, id)) = below.or(left.last()) {
                let part = self.choice.cursor().map_or(Part::Name, |(_, part)| *part);
                self.choice = CellChoice::one(*id, part);
            }
        }
        gone.into_iter().map(Change::Remove).collect()
    }
}

/// A value as somebody edits it.
pub(super) fn written(value: &Value) -> String {
    match value {
        Value::Object => "{}".to_owned(),
        Value::List => "[]".to_owned(),
        Value::Text(text) => json::on_a_line(text),
        Value::Number(number) => number.clone(),
        Value::Bool(is) => is.to_string(),
        Value::Null => "null".to_owned(),
    }
}

fn known<T>(kept: &Known<T>, data: &Data, find: impl FnOnce() -> Vec<T>) -> Rc<[T]> {
    let mut kept = kept.borrow_mut();
    match &*kept {
        Some((stamp, known)) if *stamp == data.stamp => Rc::clone(known),
        _ => {
            let found: Rc<[T]> = find().into();
            *kept = Some((data.stamp, Rc::clone(&found)));
            found
        }
    }
}

impl Data {
    fn entries_named(&self, id: Id, name: &str) -> Vec<Id> {
        let inside = self.at(id).into_iter().flat_map(|at| self.inside(at));
        let named = inside.filter(|at| self.nodes[*at].name.as_deref() == Some(name));
        named.map(|at| self.nodes[at].id).collect()
    }
}
