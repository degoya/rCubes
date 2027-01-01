//! Conditions and groups of them, as the program keeps them.

use std::sync::atomic::{AtomicU64, Ordering};

use crate::date::Day;
use crate::tree::Spot;

/// Names a condition or a group for as long as the program runs, so that it stays the same one when others
/// come or go. It is not to be saved: a new one comes with [`Rule::new`] and [`Group::new`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key(u64);

impl Key {
    fn fresh() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// What something is compared with.
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
pub enum Value {
    /// Nothing yet, or the comparison needs none.
    #[default]
    Nothing,
    /// Any text.
    Text(String),
    /// A number.
    Number(f64),
    /// A day.
    Day(Day),
    /// One of several, by the name that the program gave it.
    Choice(String),
    /// Yes or no.
    Yes(bool),
    /// What a control of the program has made, in the words that the program saves.
    Own(String),
}

/// A condition: a field, how it is compared, and with what. Field and comparison are the names that the
/// program gave them, so that one that is no longer known stays as it is.
///
/// Two are equal when they say the same. A clone has the same [`Key`]; for another one with the same words take
/// [`again`](Self::again).
#[derive(Debug, Clone)]
pub struct Rule {
    key: Key,
    /// The name of the field.
    pub field: String,
    /// The name of the comparison.
    pub compare: String,
    /// What the field is compared with.
    pub value: Value,
}

impl PartialEq for Rule {
    fn eq(&self, other: &Self) -> bool {
        (&self.field, &self.compare, &self.value) == (&other.field, &other.compare, &other.value)
    }
}

impl Rule {
    /// A condition from its parts, such as from a file.
    pub fn new(field: impl Into<String>, compare: impl Into<String>, value: Value) -> Self {
        Self {
            key: Key::fresh(),
            field: field.into(),
            compare: compare.into(),
            value,
        }
    }

    /// Another one that says the same.
    #[must_use]
    pub fn again(&self) -> Self {
        Self {
            key: Key::fresh(),
            ..self.clone()
        }
    }

    /// What it is known by.
    pub fn key(&self) -> Key {
        self.key
    }
}

/// Conditions and other groups, joined by "and" or by "or".
///
/// Two are equal when they say the same. A clone has the same [`Key`]s.
#[derive(Debug, Clone)]
pub struct Group {
    key: Key,
    /// Whether one of them is enough, "or". Else all have to hold, "and".
    pub any: bool,
    /// What is in it, in its order.
    pub nodes: Vec<Node>,
}

/// What is in a [`Group`].
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    /// A condition.
    Rule(Rule),
    /// A group in the group.
    Group(Group),
}

impl From<Rule> for Node {
    fn from(rule: Rule) -> Self {
        Self::Rule(rule)
    }
}

impl From<Group> for Node {
    fn from(group: Group) -> Self {
        Self::Group(group)
    }
}

impl Node {
    /// What it is known by.
    pub fn key(&self) -> Key {
        match self {
            Self::Rule(rule) => rule.key,
            Self::Group(group) => group.key,
        }
    }

    /// How many groups stand in each other here, itself among them.
    pub(super) fn levels(&self) -> usize {
        match self {
            Self::Rule(_) => 0,
            Self::Group(group) => {
                let inside = group.nodes.iter().map(Self::levels).max();
                inside.unwrap_or(0) + 1
            }
        }
    }
}

impl PartialEq for Group {
    fn eq(&self, other: &Self) -> bool {
        (self.any, &self.nodes) == (other.any, &other.nodes)
    }
}

impl Default for Group {
    /// Without conditions, joined by "and".
    fn default() -> Self {
        Self::all([])
    }
}

/// A line of the block.
#[derive(Debug, Clone, Copy)]
pub(super) struct Line<'r> {
    pub node: &'r Node,
    pub depth: usize,
    /// Whether it is the first one in its group, and whether that is joined by "or".
    pub first: bool,
    pub any: bool,
}

impl Group {
    /// From its parts, such as from a file.
    pub fn new(any: bool, nodes: Vec<Node>) -> Self {
        Self {
            key: Key::fresh(),
            any,
            nodes,
        }
    }

    /// All of them have to hold.
    pub fn all(nodes: impl IntoIterator<Item = Node>) -> Self {
        Self::new(false, nodes.into_iter().collect())
    }

    /// One of them is enough.
    pub fn any(nodes: impl IntoIterator<Item = Node>) -> Self {
        Self::new(true, nodes.into_iter().collect())
    }

    /// What it is known by.
    pub fn key(&self) -> Key {
        self.key
    }

    /// Whether the conditions hold together, from the answer of the program for each. A group with nothing in it
    /// says nothing and is passed over, and when there is no condition at all, everything fits.
    pub fn holds(&self, mut is: impl FnMut(&Rule) -> bool) -> bool {
        self.says(&mut is).unwrap_or(true)
    }

    fn says(&self, is: &mut dyn FnMut(&Rule) -> bool) -> Option<bool> {
        let mut said = None;
        for node in &self.nodes {
            let one = match node {
                Node::Rule(rule) => Some(is(rule)),
                Node::Group(group) => group.says(is),
            };
            if one == Some(self.any) {
                return one;
            }
            said = one.or(said);
        }
        said
    }

    /// The condition with this key, wherever it is.
    pub fn rule(&self, key: Key) -> Option<&Rule> {
        self.nodes.iter().find_map(|node| match node {
            Node::Rule(rule) => (rule.key == key).then_some(rule),
            Node::Group(group) => group.rule(key),
        })
    }

    /// The same to change it, for what a control of the program has made.
    pub fn rule_mut(&mut self, key: Key) -> Option<&mut Rule> {
        self.nodes.iter_mut().find_map(|node| match node {
            Node::Rule(rule) => (rule.key == key).then_some(rule),
            Node::Group(group) => group.rule_mut(key),
        })
    }

    /// The group with this key in it, or itself without one.
    pub(super) fn group_mut(&mut self, key: Option<Key>) -> Option<&mut Self> {
        if key.is_none_or(|key| self.key == key) {
            return Some(self);
        }
        self.nodes.iter_mut().find_map(|node| match node {
            Node::Rule(_) => None,
            Node::Group(group) => group.group_mut(key),
        })
    }

    /// The node with this key, and in how many groups it stands beside this one.
    pub(super) fn find(&self, key: Key) -> Option<(&Node, usize)> {
        self.nodes.iter().find_map(|node| match node {
            node if node.key() == key => Some((node, 0)),
            Node::Rule(_) => None,
            Node::Group(group) => group.find(key).map(|(node, depth)| (node, depth + 1)),
        })
    }

    /// The keys of the groups around a node, from the outside.
    pub(super) fn around(&self, key: Key) -> Option<Vec<Key>> {
        self.nodes.iter().find_map(|node| match node {
            node if node.key() == key => Some(Vec::new()),
            Node::Rule(_) => None,
            Node::Group(group) => {
                let mut around = group.around(key)?;
                around.insert(0, group.key);
                Some(around)
            }
        })
    }

    pub(super) fn take(&mut self, key: Key) -> Option<Node> {
        if let Some(at) = self.nodes.iter().position(|node| node.key() == key) {
            return Some(self.nodes.remove(at));
        }
        self.nodes.iter_mut().find_map(|node| match node {
            Node::Rule(_) => None,
            Node::Group(group) => group.take(key),
        })
    }

    /// Moves a node to another place. Nothing happens when that is gone or in the node itself.
    pub(super) fn bring(&mut self, key: Key, spot: &Spot<Key>) -> bool {
        if let Some(parent) = spot.parent {
            let around = self.around(parent);
            let is_group = matches!(self.find(parent), Some((Node::Group(_), _)));
            if !is_group || parent == key || around.is_none_or(|around| around.contains(&key)) {
                return false;
            }
        }
        let Some(node) = self.take(key) else {
            return false;
        };
        if let Some(group) = self.group_mut(spot.parent) {
            let before = |before| group.nodes.iter().position(|node| node.key() == before);
            let at = spot.before.and_then(before).unwrap_or(group.nodes.len());
            group.nodes.insert(at, node);
        }
        true
    }

    /// The conditions in the order of the block.
    pub(super) fn rules(&self) -> Vec<&Rule> {
        let lines = self.lines(&|_| true).into_iter();
        let rules = lines.filter_map(|line| match line.node {
            Node::Rule(rule) => Some(rule),
            Node::Group(_) => None,
        });
        rules.collect()
    }

    /// The lines that are to be seen, without those in a closed group.
    pub(super) fn lines(&self, is_open: &dyn Fn(Key) -> bool) -> Vec<Line<'_>> {
        let mut lines = Vec::new();
        self.add_lines(0, is_open, &mut lines);
        lines
    }

    fn add_lines<'r>(
        &'r self,
        depth: usize,
        is_open: &dyn Fn(Key) -> bool,
        lines: &mut Vec<Line<'r>>,
    ) {
        for (at, node) in self.nodes.iter().enumerate() {
            lines.push(Line {
                node,
                depth,
                first: at == 0,
                any: self.any,
            });
            if let Node::Group(group) = node
                && is_open(group.key)
            {
                group.add_lines(depth + 1, is_open, lines);
            }
        }
    }
}
