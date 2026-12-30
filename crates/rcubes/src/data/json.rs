//! JSON to data and back, without going into itself.

use std::fmt::{self, Write as _};

use super::{Builder, Data, Id, Value};

/// Why a text is no JSON, and where.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wrong {
    /// The line, from 1.
    pub line: usize,
    /// The character in the line, from 1.
    pub column: usize,
}

impl fmt::Display for Wrong {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no JSON at line {}, column {}", self.line, self.column)
    }
}

impl std::error::Error for Wrong {}

/// Beyond this nothing is moved in further, or very deep data would be mostly blanks.
const DEEPEST: usize = 100;

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Reader<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn blank(&mut self) {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start_matches([' ', '\t', '\n', '\r']).len();
    }

    fn takes(&mut self, sign: &str) -> bool {
        let is_there = self.rest().starts_with(sign);
        self.at += if is_there { sign.len() } else { 0 };
        is_there
    }

    /// A text with its quotes.
    fn string(&mut self) -> Option<String> {
        if !self.takes("\"") {
            return None;
        }
        let from = self.at;
        let bytes = self.text.as_bytes();
        loop {
            match bytes.get(self.at)? {
                b'"' => break,
                b'\\' => {
                    // The next one does not end it, whatever it is. It may be longer than a byte.
                    self.at += 1;
                    self.at += self.rest().chars().next()?.len_utf8();
                }
                0..0x20 => return None,
                _ => self.at += 1,
            }
        }
        let inner = &self.text[from..self.at];
        match unescaped(inner) {
            Ok(text) => {
                self.at += 1;
                Some(text)
            }
            Err(at) => {
                self.at = from + at;
                None
            }
        }
    }

    fn number(&mut self) -> Option<&'a str> {
        let rest = self.rest();
        let ends = |sign: char| !matches!(sign, '0'..='9' | '+' | '-' | '.' | 'e' | 'E');
        let number = &rest[..rest.find(ends).unwrap_or(rest.len())];
        is_number(number).then(|| {
            self.at += number.len();
            number
        })
    }

    /// One that holds nothing else.
    fn scalar(&mut self) -> Option<Value> {
        for (word, value) in [
            ("true", Value::Bool(true)),
            ("false", Value::Bool(false)),
            ("null", Value::Null),
        ] {
            if self.takes(word) {
                return Some(value);
            }
        }
        if self.rest().starts_with('"') {
            return self.string().map(Value::Text);
        }
        self.number().map(|number| Value::Number(number.to_owned()))
    }

    fn all(&mut self) -> Option<Data> {
        let mut data = Builder::default();
        // Whether what is open is an object.
        let mut open = Vec::new();
        self.blank();
        loop {
            // An entry begins here.
            if open.last() == Some(&true) {
                let name = self.string()?;
                data.name(name);
                self.blank();
                if !self.takes(":") {
                    return None;
                }
                self.blank();
            }
            let is_object = self.takes("{");
            if is_object || self.takes("[") {
                if is_object {
                    data.object();
                } else {
                    data.list();
                }
                open.push(is_object);
                self.blank();
                if !self.rest().starts_with(if is_object { '}' } else { ']' }) {
                    continue;
                }
            } else {
                data.value(self.scalar()?);
                self.blank();
            }
            // It ends here, and with it perhaps what it is in.
            loop {
                let Some(is_object) = open.last().copied() else {
                    return self.rest().is_empty().then(|| data.finish());
                };
                if self.takes(if is_object { "}" } else { "]" }) {
                    open.pop();
                    data.end();
                    self.blank();
                } else if self.takes(",") {
                    self.blank();
                    break;
                } else {
                    return None;
                }
            }
        }
    }
}

fn is_number(text: &str) -> bool {
    let text = text.strip_prefix('-').unwrap_or(text);
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|sign| sign.is_ascii_digit());
    let (text, power) = match text.split_once(['e', 'E']) {
        Some((text, power)) => (text, Some(power)),
        None => (text, None),
    };
    let (whole, part) = match text.split_once('.') {
        Some((whole, part)) => (whole, Some(part)),
        None => (text, None),
    };
    digits(whole)
        && (whole == "0" || !whole.starts_with('0'))
        && part.is_none_or(digits)
        && power.is_none_or(|power| digits(power.strip_prefix(['+', '-']).unwrap_or(power)))
}

/// What a text stands for that is written as in JSON, without its quotes, or where it is wrong.
fn unescaped(text: &str) -> Result<String, usize> {
    let mut found = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('\\') {
        found.push_str(&rest[..at]);
        let wrong = text.len() - rest.len() + at;
        rest = &rest[at + 1..];
        let sign = rest.chars().next().ok_or(wrong)?;
        rest = &rest[sign.len_utf8()..];
        found.push(match sign {
            '"' | '\\' | '/' => sign,
            'b' => '\u{8}',
            'f' => '\u{c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => {
                let first = unit(&mut rest).ok_or(wrong)?;
                match first {
                    0xD800..0xDC00 => {
                        let second = rest.strip_prefix("\\u").and_then(|after| {
                            rest = after;
                            unit(&mut rest)
                        });
                        let second = second.filter(|second| (0xDC00..0xE000).contains(second));
                        let second = second.ok_or(wrong)?;
                        let both = 0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00);
                        char::from_u32(both).ok_or(wrong)?
                    }
                    _ => char::from_u32(first).ok_or(wrong)?,
                }
            }
            _ => return Err(wrong),
        });
    }
    found.push_str(rest);
    Ok(found)
}

fn unit(rest: &mut &str) -> Option<u32> {
    let digits = rest.get(..4)?;
    let is_hex = digits.bytes().all(|sign| sign.is_ascii_hexdigit());
    *rest = &rest[4..];
    u32::from_str_radix(digits, 16).ok().filter(|_| is_hex)
}

fn escape(text: &str, quotes: bool, into: &mut String) {
    for sign in text.chars() {
        match sign {
            '"' if quotes => into.push_str("\\\""),
            '\\' => into.push_str("\\\\"),
            '\n' => into.push_str("\\n"),
            '\r' => into.push_str("\\r"),
            '\t' => into.push_str("\\t"),
            // Also those that a text hides or turns round.
            _ if sign.is_control() || matches!(sign, '\u{2028}' | '\u{2029}') => {
                // Writing to a text does not fail.
                let _ = write!(into, "\\u{:04x}", u32::from(sign));
            }
            _ => into.push(sign),
        }
    }
}

pub(super) fn quoted(text: &str) -> String {
    let mut into = String::from("\"");
    escape(text, true, &mut into);
    into.push('"');
    into
}

/// A text on one line, as somebody edits it: quotes are only quotes.
pub(super) fn on_a_line(text: &str) -> String {
    let mut into = String::new();
    escape(text, false, &mut into);
    into
}

/// The other way round.
pub(super) fn from_a_line(text: &str) -> Option<String> {
    unescaped(text).ok()
}

/// A number, yes, no or nothing.
pub(super) fn literal(text: &str) -> Option<Value> {
    let mut reader = Reader {
        text: text.trim(),
        at: 0,
    };
    let value = reader.scalar()?;
    reader.rest().is_empty().then_some(value)
}

/// Whether a name needs no quotes in a path.
pub(super) fn is_plain(name: &str) -> bool {
    let is_first = |sign: char| sign.is_alphabetic() || matches!(sign, '_' | '$');
    name.starts_with(is_first) && name.chars().all(|sign| is_first(sign) || sign.is_numeric())
}

impl Data {
    /// Reads JSON. The order of the entries stays, two of the same name are both there, and the numbers are
    /// as they were written.
    ///
    /// # Errors
    ///
    /// Where the text is no JSON.
    pub fn read(text: &str) -> Result<Self, Wrong> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut reader = Reader { text, at: 0 };
        reader.all().ok_or_else(|| {
            let before = &text[..reader.at];
            let line = before.rfind('\n').map_or(0, |at| at + 1);
            Wrong {
                line: before.matches('\n').count() + 1,
                column: before[line..].chars().count() + 1,
            }
        })
    }

    /// An entry with all that is in it as JSON: on one line, or with a line for each entry.
    pub fn json(&self, id: Id, lines: bool) -> Option<String> {
        let from = self.at(id)?;
        let mut into = String::new();
        // The ends of those that are open, and what closes them.
        let mut open: Vec<(usize, char)> = Vec::new();
        let line = |into: &mut String, deep: usize| {
            if lines {
                into.push('\n');
                into.extend(std::iter::repeat_n("  ", deep.min(DEEPEST)));
            }
        };
        let nodes = self.nodes.iter().enumerate();
        for (at, node) in nodes.skip(from).take(self.nodes[from].size) {
            if at > from {
                line(&mut into, open.len());
                if let Some(name) = &node.name {
                    into.push_str(&quoted(name));
                    into.push_str(if lines { ": " } else { ":" });
                }
            }
            match &node.value {
                Value::Object if node.count > 0 => {
                    into.push('{');
                    open.push((at + node.size, '}'));
                }
                Value::List if node.count > 0 => {
                    into.push('[');
                    open.push((at + node.size, ']'));
                }
                Value::Object => into.push_str("{}"),
                Value::List => into.push_str("[]"),
                Value::Text(text) => into.push_str(&quoted(text)),
                Value::Number(number) => into.push_str(number),
                Value::Bool(is) => into.push_str(if *is { "true" } else { "false" }),
                Value::Null => into.push_str("null"),
            }
            if !node.value.holds() || node.count == 0 {
                while let Some((_, sign)) = open.pop_if(|(end, _)| *end == at + 1) {
                    line(&mut into, open.len());
                    into.push(sign);
                }
                if !open.is_empty() {
                    into.push(',');
                }
            }
        }
        Some(into)
    }
}
