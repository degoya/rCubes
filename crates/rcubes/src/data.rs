//! Objects, lists and values, such as JSON has them, to look at, to search and to change.
//!
//! [`Data`] holds them, [`Explorer`] what somebody has opened, chosen and typed, and [`DataTree`] draws both.
//! The program keeps the two and gives each [`Event`] to [`Explorer::follow`], which says what is to be
//! changed; [`Data::apply`] does it.

mod block;
mod explorer;
mod json;

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

pub use block::{DataTree, Words};
pub use explorer::{Event, Explorer, Part};
pub use json::Wrong;

/// What the program knows an entry by. It stays the same whatever else is changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(u64);

/// A value, or the sort of what holds others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// Entries with names.
    Object,
    /// Entries without names, in their order.
    List,
    /// A text.
    Text(String),
    /// A number as it was written, so that `1.0` and `1e400` stay what they are.
    Number(String),
    /// Yes or no.
    Bool(bool),
    /// Nothing.
    Null,
}

impl Value {
    /// Whether it can hold others.
    pub fn holds(&self) -> bool {
        matches!(self, Self::Object | Self::List)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Node {
    id: Id,
    /// In an object.
    name: Option<String>,
    value: Value,
    depth: usize,
    /// How many entries it holds itself.
    count: usize,
    /// How many nodes it takes with all that is in it.
    size: usize,
}

/// Objects, lists and values in each other, made by [`Data::read`] or with a [`Builder`].
///
/// They stand one after the other and not in each other, so that data as deep as you like overflow nothing.
#[derive(Clone)]
pub struct Data {
    /// The outermost first, each followed by what is in it. Never empty.
    nodes: Vec<Node>,
    next: u64,
    /// Another one after each change.
    stamp: u64,
}

fn stamp() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, Ordering::Relaxed)
}

/// The same entries with the same values, whatever their ids are.
impl PartialEq for Data {
    fn eq(&self, other: &Self) -> bool {
        let same = |(one, two): (&Node, &Node)| {
            one.name == two.name && one.value == two.value && one.size == two.size
        };
        self.nodes.len() == other.nodes.len() && self.nodes.iter().zip(&other.nodes).all(same)
    }
}

impl fmt::Debug for Data {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Data({} entries)", self.nodes.len())
    }
}

impl From<Value> for Data {
    fn from(value: Value) -> Self {
        let node = Node {
            id: Id(0),
            name: None,
            value,
            depth: 0,
            count: 0,
            size: 1,
        };
        Self {
            nodes: vec![node],
            next: 1,
            stamp: stamp(),
        }
    }
}

/// What [`Explorer::follow`] says is to be changed, for [`Data::apply`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Change {
    /// An entry of an object gets another name.
    Name(Id, String),
    /// This takes the place of an entry, with all that is in it. The entry keeps its name and its id.
    Put(Id, Data),
    /// The entry goes, with all that is in it.
    Remove(Id),
}

impl Data {
    /// The outermost entry.
    pub fn root(&self) -> Id {
        self.nodes[0].id
    }

    /// How many entries there are, the outermost and all that hold others included.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Never: there is always the outermost.
    pub fn is_empty(&self) -> bool {
        false
    }

    fn at(&self, id: Id) -> Option<usize> {
        self.nodes.iter().position(|node| node.id == id)
    }

    fn node(&self, id: Id) -> Option<&Node> {
        self.at(id).map(|at| &self.nodes[at])
    }

    /// What an entry is.
    pub fn value(&self, id: Id) -> Option<&Value> {
        self.node(id).map(|node| &node.value)
    }

    /// The name of an entry of an object.
    pub fn name(&self, id: Id) -> Option<&str> {
        self.node(id)?.name.as_deref()
    }

    /// The one that an entry is in.
    pub fn parent(&self, id: Id) -> Option<Id> {
        self.above(self.at(id)?).map(|at| self.nodes[at].id)
    }

    fn above(&self, at: usize) -> Option<usize> {
        let depth = self.nodes[at].depth;
        (0..at).rev().find(|above| self.nodes[*above].depth < depth)
    }

    /// The numbers of the entries that one holds itself.
    fn inside(&self, at: usize) -> impl Iterator<Item = usize> + '_ {
        let end = at + self.nodes[at].size;
        let first = Some(at + 1).filter(|next| *next < end);
        std::iter::successors(first, move |last| {
            Some(last + self.nodes[*last].size).filter(|next| *next < end)
        })
    }

    /// The entries that one holds itself.
    pub fn entries(&self, id: Id) -> Vec<Id> {
        let at = self.at(id);
        let inside = at.into_iter().flat_map(|at| self.inside(at));
        inside.map(|at| self.nodes[at].id).collect()
    }

    /// Where an entry is, such as `$.garden.beds[2]["name of a plant"]`.
    pub fn path(&self, id: Id) -> Option<String> {
        let mut at = self.at(id)?;
        let mut steps = Vec::new();
        while let Some(above) = self.above(at) {
            steps.push(match &self.nodes[at].name {
                Some(name) if json::is_plain(name) => format!(".{name}"),
                Some(name) => format!("[{}]", json::quoted(name)),
                None => {
                    let place = self.inside(above).position(|one| one == at);
                    format!("[{}]", place.unwrap_or(0))
                }
            });
            at = above;
        }
        steps.push("$".to_owned());
        steps.reverse();
        Some(steps.concat())
    }

    /// Does what is to be changed. What is about an entry that is gone does nothing, and the outermost one
    /// has no name and stays.
    pub fn apply(&mut self, change: Change) {
        match change {
            Change::Name(id, name) => {
                let Some(at) = self.at(id).filter(|at| self.nodes[*at].name.is_some()) else {
                    return;
                };
                self.nodes[at].name = Some(name);
                self.stamp = stamp();
            }
            Change::Put(id, data) => {
                if let Some(at) = self.at(id) {
                    let (name, depth) = (self.nodes[at].name.take(), self.nodes[at].depth);
                    let mut nodes = self.taken(data, name, depth);
                    nodes[0].id = id;
                    self.replace(at, self.nodes[at].size, nodes);
                }
            }
            Change::Remove(id) => {
                if let Some(at) = self.at(id).filter(|at| *at > 0) {
                    if let Some(above) = self.above(at) {
                        self.nodes[above].count -= 1;
                    }
                    self.replace(at, self.nodes[at].size, Vec::new());
                }
            }
        }
    }

    /// Puts something at the end of an object or a list, and gives its id. In an object it needs a name, in a
    /// list it loses it. `None` when the entry holds nothing or is not there.
    pub fn add(&mut self, to: Id, name: Option<&str>, data: impl Into<Data>) -> Option<Id> {
        let at = self.at(to)?;
        let name = match self.nodes[at].value {
            Value::Object => Some(name.unwrap_or_default().to_owned()),
            Value::List => None,
            _ => return None,
        };
        let nodes = self.taken(data.into(), name, self.nodes[at].depth + 1);
        let id = nodes[0].id;
        self.nodes[at].count += 1;
        let end = at + self.nodes[at].size;
        // It is in the one that it is added to, although it stands behind it.
        self.grow(Some(at), nodes.len(), 0);
        self.nodes.splice(end..end, nodes);
        self.stamp = stamp();
        Some(id)
    }

    /// The nodes of other data with ids of this one.
    fn taken(&mut self, data: Data, name: Option<String>, depth: usize) -> Vec<Node> {
        let mut nodes = data.nodes;
        for node in &mut nodes {
            node.id = Id(self.next);
            node.depth += depth;
            self.next += 1;
        }
        nodes[0].name = name;
        nodes
    }

    fn grow(&mut self, from: Option<usize>, more: usize, less: usize) {
        let mut at = from;
        while let Some(one) = at {
            self.nodes[one].size = self.nodes[one].size + more - less;
            at = self.above(one);
        }
    }

    fn replace(&mut self, at: usize, size: usize, nodes: Vec<Node>) {
        self.grow(self.above(at), nodes.len(), size);
        self.nodes.splice(at..at + size, nodes);
        self.stamp = stamp();
    }
}

/// Puts [`Data`] together from what a program has, one entry after the other: what comes after
/// [`object`](Self::object) or [`list`](Self::list) is in it, up to [`end`](Self::end).
#[derive(Debug, Default)]
pub struct Builder {
    nodes: Vec<Node>,
    /// The numbers of those that are not at their end.
    open: Vec<usize>,
    name: Option<String>,
}

impl Builder {
    /// The name of the next entry, in an object.
    pub fn name(&mut self, name: impl Into<String>) -> &mut Self {
        self.name = Some(name.into());
        self
    }

    /// A text, a number, yes, no or nothing. A [`Value::Object`] or [`Value::List`] is an empty one.
    pub fn value(&mut self, value: Value) -> &mut Self {
        let name = self.name.take();
        let above = self.open.last().copied();
        let name = match above.map(|above| &self.nodes[above].value) {
            Some(Value::Object) => Some(name.unwrap_or_default()),
            _ => None,
        };
        if let Some(above) = above {
            self.nodes[above].count += 1;
        } else if !self.nodes.is_empty() {
            // Only one is the outermost.
            return self;
        }
        self.nodes.push(Node {
            id: Id(self.nodes.len() as u64),
            name,
            value,
            depth: self.open.len(),
            count: 0,
            size: 1,
        });
        self
    }

    fn holder(&mut self, value: Value) -> &mut Self {
        let before = self.nodes.len();
        self.value(value);
        if self.nodes.len() > before {
            self.open.push(before);
        }
        self
    }

    /// What follows is in an object.
    pub fn object(&mut self) -> &mut Self {
        self.holder(Value::Object)
    }

    /// What follows is in a list.
    pub fn list(&mut self) -> &mut Self {
        self.holder(Value::List)
    }

    /// The last object or list that was begun is whole.
    pub fn end(&mut self) -> &mut Self {
        if let Some(at) = self.open.pop() {
            self.nodes[at].size = self.nodes.len() - at;
        }
        self
    }

    /// All of it. What was not ended ends here, and nothing at all is [`Value::Null`].
    pub fn finish(mut self) -> Data {
        while !self.open.is_empty() {
            self.end();
        }
        if self.nodes.is_empty() {
            return Value::Null.into();
        }
        Data {
            next: self.nodes.len() as u64,
            nodes: self.nodes,
            stamp: stamp(),
        }
    }
}

#[cfg(test)]
mod tests;
