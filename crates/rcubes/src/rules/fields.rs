//! What a program can compare, and what is missing in a condition.

use std::rc::Rc;

use super::data::{Rule, Value};
use crate::input::Numbers;

/// What kind of value a comparison takes, and with it the control for it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Kind {
    /// Any text but an empty one.
    Text,
    /// A number, with the ones that it may be.
    Number(Numbers<'static>),
    /// A day. [`Rules::days`](super::Rules::days) says how it is written.
    Day,
    /// One of several: the name of each for the program, and its words.
    Choice(Vec<(String, String)>),
    /// Yes or no.
    YesNo,
    /// A control of the program, see [`Rules::own`](super::Rules::own).
    Own,
}

impl Kind {
    /// What a new condition begins with.
    pub(super) fn first(&self) -> Value {
        match self {
            Self::Text => Value::Text(String::new()),
            Self::YesNo => Value::Yes(true),
            _ => Value::Nothing,
        }
    }

    /// Whether the value is one of this kind and says something.
    pub(super) fn takes(&self, value: &Value) -> bool {
        match (self, value) {
            (Self::Text, Value::Text(text)) => !text.trim().is_empty(),
            (Self::Number(numbers), Value::Number(number)) => {
                numbers.read(&numbers.write(*number)).is_ok()
            }
            (Self::Choice(options), Value::Choice(chosen)) => {
                options.iter().any(|(name, _)| name == chosen)
            }
            (Self::Own, value) => *value != Value::Nothing,
            (Self::Day, Value::Day(_)) | (Self::YesNo, Value::Yes(_)) => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone)]
enum Needs {
    /// What the field takes.
    Same,
    Nothing,
    Other(Kind),
}

/// How a [`Field`] can be compared, such as "is" or "begins with".
#[derive(Debug, Clone)]
pub struct Compare {
    pub(super) key: String,
    pub(super) name: String,
    needs: Needs,
}

impl Compare {
    /// The program knows it by its key, which is saved with a condition. `name` is what somebody sees.
    pub fn new(key: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            needs: Needs::Same,
        }
    }

    /// It needs no value, such as "is empty".
    #[must_use]
    pub fn without_value(mut self) -> Self {
        self.needs = Needs::Nothing;
        self
    }

    /// It takes another kind of value than the field, such as a number for "in the last days".
    #[must_use]
    pub fn takes(mut self, kind: Kind) -> Self {
        self.needs = Needs::Other(kind);
        self
    }
}

type Check = Rc<dyn Fn(&Rule) -> Option<String>>;

/// Something that a condition can be about.
#[derive(Clone)]
pub struct Field {
    pub(super) key: String,
    pub(super) name: String,
    kind: Kind,
    pub(super) compares: Vec<Compare>,
    check: Option<Check>,
}

impl std::fmt::Debug for Field {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut out = out.debug_struct("Field");
        let out = out.field("key", &self.key).field("name", &self.name);
        out.field("kind", &self.kind).finish_non_exhaustive()
    }
}

impl Field {
    /// The program knows it by its key, which is saved with a condition. `name` is what somebody sees. The first
    /// comparison is that of a new condition.
    pub fn new(
        key: impl Into<String>,
        name: impl Into<String>,
        kind: Kind,
        compares: impl IntoIterator<Item = Compare>,
    ) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            kind,
            compares: compares.into_iter().collect(),
            check: None,
        }
    }

    /// Says what is wrong with a condition about this field that has all its parts, or `None`.
    #[must_use]
    pub fn check(mut self, check: impl Fn(&Rule) -> Option<String> + 'static) -> Self {
        self.check = Some(Rc::new(check));
        self
    }

    /// The kind of value that this comparison needs.
    pub(super) fn kind<'f>(&'f self, compare: &'f Compare) -> Option<&'f Kind> {
        match &compare.needs {
            Needs::Same => Some(&self.kind),
            Needs::Nothing => None,
            Needs::Other(kind) => Some(kind),
        }
    }

    pub(super) fn compare(&self, key: &str) -> Option<&Compare> {
        self.compares.iter().find(|compare| compare.key == key)
    }

    /// The rule turned to this field and to this comparison, else to the first one. Its value stays if it still fits.
    pub(super) fn turn(&self, rule: &Rule, compare: &str) -> Rule {
        let mut rule = rule.clone();
        let before = self
            .compare(&rule.compare)
            .filter(|_| rule.field == self.key);
        let was_own = before.and_then(|before| self.kind(before)) == Some(&Kind::Own);
        rule.field.clone_from(&self.key);
        let compare = self.compare(compare).or(self.compares.first());
        rule.compare = compare.map_or_else(String::new, |compare| compare.key.clone());
        let kind = compare.and_then(|compare| self.kind(compare));
        // Nobody but the program knows what its own control takes, so that gets nothing of another one.
        let is_own = was_own || matches!(rule.value, Value::Own(_));
        let fits = |kind: &Kind| kind.takes(&rule.value) && (*kind != Kind::Own || is_own);
        if !kind.is_some_and(fits) {
            rule.value = kind.map_or(Value::Nothing, Kind::first);
        }
        rule
    }
}

/// What is missing or wrong in a condition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Fault {
    /// The program does not know the field, or none is chosen.
    Field,
    Compare,
    Value,
    /// What the program says.
    Own(String),
}

pub(super) fn field<'f>(rule: &Rule, fields: &'f [Field]) -> Option<&'f Field> {
    fields.iter().find(|field| field.key == rule.field)
}

pub(super) fn fault(rule: &Rule, fields: &[Field]) -> Option<Fault> {
    let Some(field) = field(rule, fields) else {
        return Some(Fault::Field);
    };
    let Some(compare) = field.compare(&rule.compare) else {
        return Some(Fault::Compare);
    };
    if let Some(kind) = field.kind(compare)
        && !kind.takes(&rule.value)
    {
        return Some(Fault::Value);
    }
    let check = field.check.as_ref()?;
    check(rule).map(Fault::Own)
}

impl Rule {
    /// Whether nothing is missing in it and the field finds nothing wrong.
    pub fn is_complete(&self, fields: &[Field]) -> bool {
        fault(self, fields).is_none()
    }
}
