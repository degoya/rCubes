//! What the block knows beside the conditions, and what comes of an event.

use std::collections::{BTreeMap, BTreeSet};

use super::data::{Group, Key, Node, Rule, Value};
use super::fields::{Field, fault};
use crate::guide;
use crate::list::{self, Arrows, Chosen, Keys};

/// What somebody did, for [`State::update`].
#[derive(Debug, Clone, PartialEq)]
pub struct Event(pub(super) Did);

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Did {
    /// In the lines as a tree.
    Tree(list::Event<Key>),
    /// The pointer went down in this line.
    Go(Key),
    /// This group is joined by "or" or by "and".
    Any(Option<Key>, bool),
    /// A condition says this now, and this text was typed for its value.
    Set(Box<Rule>, Option<String>),
    /// A condition like this one comes into the group, or a new group with one.
    Add {
        to: Option<Key>,
        rule: Box<Rule>,
        grouped: bool,
    },
    Remove(Key),
    /// The keyboard has left the controls of this condition.
    Left(Key),
}

/// Where the keyboard goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Goal {
    /// The buttons above the lines.
    Head,
    Lines,
    /// The first control in this line.
    Line(Key),
}

/// What [`Rules`](super::Rules) knows beside the conditions: which one is chosen, what is typed, which groups are
/// closed, and which conditions somebody has left. The program keeps it.
#[derive(Debug, Clone, Default)]
pub struct State {
    pub(super) chosen: Chosen<Key>,
    /// What stands in the field for a value, as long as it is not written as the program would, and the value that
    /// was read from it. When the condition has another one by now, such as after an undo, it counts no more.
    pub(super) typed: BTreeMap<Key, (String, Value)>,
    /// The line that was entered last, and has not been left since.
    inside: Option<Key>,
    /// Where somebody was, so that it is said what is missing.
    pub(super) left: BTreeSet<Key>,
    pub(super) closed: BTreeSet<Key>,
    /// The number of the last time that the keyboard was led somewhere, and where to.
    pub(super) goes: (u64, Option<Goal>),
}

impl State {
    /// The condition or the group that is chosen.
    pub fn chosen(&self) -> Option<Key> {
        self.chosen.cursor().copied()
    }

    /// Takes an event and changes the conditions as it says. Whether they are others now.
    ///
    /// A group is removed with all that is in it. A program that wants to bring it back keeps a clone from
    /// before.
    pub fn update(&mut self, rules: &mut Group, event: Event) -> bool {
        match event.0 {
            Did::Tree(event) => return self.hears(rules, &event),
            Did::Go(key) => {
                // One that was scrolled away meanwhile cannot say itself that it was left.
                if let Some(last) = self.inside.replace(key).filter(|last| *last != key) {
                    self.leave(rules, last);
                }
                self.chosen = Chosen::one(key);
            }
            Did::Any(key, any) => {
                let Some(group) = rules.group_mut(key) else {
                    return false;
                };
                return std::mem::replace(&mut group.any, any) != any;
            }
            Did::Set(new, typed) => return self.set(rules, *new, typed),
            Did::Add { to, rule, grouped } => {
                let rule = rule.again();
                let key = rule.key();
                let node = if grouped {
                    Group::all([rule.into()]).into()
                } else {
                    Node::Rule(rule)
                };
                let Some(group) = rules.group_mut(to) else {
                    return false;
                };
                group.nodes.push(node);
                self.show(rules, key);
                return true;
            }
            Did::Remove(key) => return self.remove(rules, key),
            Did::Left(key) => {
                self.inside.take_if(|inside| *inside == key);
                self.leave(rules, key);
            }
        }
        false
    }

    fn leave(&mut self, rules: &Group, key: Key) {
        let Some(rule) = rules.rule(key) else {
            return;
        };
        if rule.value != Value::Nothing {
            // It was read, so it stands there as it is written.
            self.typed.remove(&key);
        }
        self.left.insert(key);
    }

    /// Says what is missing in all conditions and leads to the first one, as somebody wants to use them. Whether
    /// all are complete.
    #[must_use]
    pub fn check(&mut self, rules: &Group, fields: &[Field]) -> bool {
        let all = rules.rules().into_iter();
        let wrong = all.filter(|rule| fault(rule, fields).is_some());
        let wrong: Vec<Key> = wrong.map(Rule::key).collect();
        let first = wrong.first().copied();
        self.left.extend(wrong);
        if let Some(key) = first {
            self.show(rules, key);
        }
        first.is_none()
    }

    fn set(&mut self, rules: &mut Group, new: Rule, typed: Option<String>) -> bool {
        let key = new.key();
        let Some(rule) = rules.rule_mut(key) else {
            return false;
        };
        self.chosen = Chosen::one(key);
        match typed {
            Some(typed) => _ = self.typed.insert(key, (typed, new.value.clone())),
            None => _ = self.typed.remove(&key),
        }
        let is_other = *rule != new;
        *rule = new;
        is_other
    }

    /// Opens what a condition is in, chooses it and gives the keyboard to its first control.
    fn show(&mut self, rules: &Group, key: Key) {
        for around in rules.around(key).unwrap_or_default() {
            self.closed.remove(&around);
        }
        self.chosen = Chosen::one(key);
        self.go(Goal::Line(key));
    }

    fn go(&mut self, goal: Goal) {
        if let Goal::Line(key) = goal {
            self.inside = Some(key);
        }
        self.goes = (guide::next(), Some(goal));
    }

    fn remove(&mut self, rules: &mut Group, key: Key) -> bool {
        let is_open = |group| !self.closed.contains(&group);
        let lines = rules.lines(&is_open);
        let Some(at) = lines.iter().position(|line| line.node.key() == key) else {
            return false;
        };
        let depth = lines[at].depth;
        let next = lines[at + 1..].iter().find(|line| line.depth <= depth);
        let next = next.or_else(|| lines[..at].last());
        let next = next.map(|line| line.node.key());
        self.chosen = next.map_or_else(Chosen::default, Chosen::one);
        rules.take(key);
        let there = |key: &Key| rules.find(*key).is_some();
        self.typed.retain(|key, _| there(key));
        self.left.retain(there);
        self.closed.retain(there);
        self.go(if next.is_some() {
            Goal::Lines
        } else {
            Goal::Head
        });
        true
    }

    fn hears(&mut self, rules: &mut Group, event: &list::Event<Key>) -> bool {
        // One is chosen at a time, so nobody has to know the others.
        self.chosen
            .follow(event, Arrows::Choose, &Keys::from(&[][..]));
        match event {
            list::Event::Turn { key, open: true } => _ = self.closed.remove(key),
            list::Event::Turn { key, open: false } => _ = self.closed.insert(*key),
            list::Event::Open(key) => self.go(Goal::Line(*key)),
            list::Event::Nest { keys, spot } => {
                return keys.first().is_some_and(|key| rules.bring(*key, spot));
            }
            _ => {}
        }
        false
    }
}
