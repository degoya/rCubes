//! What the rules read of a Rust source: the code without comments, texts and tests, its calls, and
//! what stands around them.

use std::ops::Range;

/// A call as `path::to::name(`.
pub struct Call {
    /// Where the path begins.
    pub at: usize,
    /// Without what stands before the last dot.
    pub path: String,
    /// Called on a value: `.name(`.
    pub method: bool,
    /// Where its bracket is.
    open: usize,
}

impl Call {
    /// Whether this is what `name` means, see `Rules`.
    pub fn is(&self, name: &str) -> bool {
        if let Some(method) = name.strip_prefix('.') {
            return self.method && self.path == method;
        }
        !self.method && format!("::{}::", self.path).contains(&format!("::{name}::"))
    }
}

pub struct Code {
    text: String,
    pub calls: Vec<Call>,
}

fn is_name(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

impl Code {
    pub fn new(source: &str) -> Self {
        let text = without_tests(code_only(source));
        let calls = text.match_indices('(').filter_map(|(open, _)| {
            let in_path = |letter: char| is_name(letter) || letter == ':';
            let path = &text[text[..open].trim_end_matches(in_path).len()..open];
            let path = path.trim_start_matches(':');
            let at = open - path.len();
            let before = text[..at].trim_end();
            let is_new = before
                .strip_suffix("fn")
                .is_some_and(|before| !before.ends_with(is_name));
            (!path.is_empty() && !is_new).then(|| Call {
                at,
                path: path.to_owned(),
                method: before.ends_with('.') && !before.ends_with(".."),
                open,
            })
        });
        let calls = calls.collect();
        Self { text, calls }
    }

    /// The line of a place, from 1.
    pub fn line(&self, at: usize) -> usize {
        self.text[..at].matches('\n').count() + 1
    }

    /// The calls in these lines, with both ends.
    pub fn calls_between(&self, first: usize, last: usize) -> impl Iterator<Item = &Call> {
        let start = |line: usize| {
            let lines = self.text.split_inclusive('\n');
            let before = lines.take(line.saturating_sub(1));
            before.map(str::len).sum::<usize>()
        };
        let area = start(first)..start(last + 1);
        self.calls
            .iter()
            .filter(move |call| area.contains(&call.at))
    }

    /// The calls that have this place in their brackets, up to the first list, block or statement:
    /// what is put around a whole row is not put around each of its buttons.
    pub fn around(&self, at: usize) -> impl Iterator<Item = &Call> {
        let mut depth = 0_usize;
        let mut opened = Vec::new();
        for (place, letter) in self.text[..at].char_indices().rev() {
            match letter {
                ')' | ']' | '}' => depth += 1,
                '(' if depth == 0 => opened.push(place),
                '[' | '{' | ';' if depth == 0 => break,
                '(' | '[' | '{' => depth -= 1,
                _ => {}
            }
        }
        self.calls
            .iter()
            .filter(move |call| opened.contains(&call.open))
    }

    /// To the end of the expression that begins here.
    fn expression(&self, at: usize) -> Range<usize> {
        let mut depth = 0_usize;
        for (place, letter) in self.text[at..].char_indices() {
            match letter {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' | ';' | ',' if depth == 0 => return at..at + place,
                ')' | ']' | '}' => depth -= 1,
                _ => {}
            }
        }
        at..self.text.len()
    }

    /// The methods that are called on the expression that begins here, not those in its brackets.
    pub fn chain(&self, at: usize) -> impl Iterator<Item = &Call> {
        let area = self.expression(at);
        self.calls.iter().filter(move |call| {
            let on_it = || {
                let before = &self.text[at..call.at];
                before.matches(['(', '[', '{']).count() == before.matches([')', ']', '}']).count()
            };
            call.method && area.contains(&call.at) && on_it()
        })
    }

    /// The name in `let name = …`, when the expression begins here.
    fn name(&self, at: usize) -> Option<&str> {
        let before = self.text[..at].trim_end().strip_suffix('=')?;
        let start = before.rfind([';', '{', '}']).map_or(0, |end| end + 1);
        let name = before[start..].trim().strip_prefix("let ")?.trim_start();
        let name = name.strip_prefix("mut ").unwrap_or(name);
        let name = name.split(':').next()?.trim();
        (!name.is_empty() && name.chars().all(is_name)).then_some(name)
    }

    /// Where the name that this expression gets is used later in the same block.
    pub fn uses(&self, at: usize) -> Vec<usize> {
        let Some(name) = self.name(at) else {
            return Vec::new();
        };
        let start = self.expression(at).end;
        let mut depth = 0_usize;
        let end = self.text[start..].char_indices().find(|(_, letter)| {
            match letter {
                '{' => depth += 1,
                '}' if depth == 0 => return true,
                '}' => depth -= 1,
                _ => {}
            }
            false
        });
        let block = &self.text[start..end.map_or(self.text.len(), |(end, _)| start + end)];
        let found = block.match_indices(name).filter(|(place, _)| {
            let after = &block[place + name.len()..];
            !block[..*place].ends_with(|before| is_name(before) || before == '.')
                && !after.starts_with(is_name)
        });
        found.map(|(place, _)| start + place).collect()
    }

    /// Fixed colours that are no calls: iced's names for some, its macro, and a colour written out.
    pub fn colours(&self) -> Vec<(usize, &'static str)> {
        let mut found = Vec::new();
        for name in ["Color::BLACK", "Color::WHITE", "color!", "Color {"] {
            for (at, _) in self.text.match_indices(name) {
                let after = &self.text[at + name.len()..];
                let own = !self.text[..at].ends_with(is_name) && !after.starts_with(is_name);
                // `Color { a: 0.5, ..other }` changes a colour, `-> Color {` begins a function.
                let written = name != "Color {" || {
                    let inside = after.split('}').next().unwrap_or_default();
                    inside.trim_start().starts_with("r:") && !inside.contains("..")
                };
                if own && written {
                    found.push((at, name));
                }
            }
        }
        found
    }
}

/// Blanks what stands below `#[cfg(test)]`, and all of a file that begins with `#![cfg(test)]`.
fn without_tests(mut code: String) -> String {
    if code.contains("#![cfg(test)]") {
        return String::new();
    }
    while let Some(start) = code.find("#[cfg(test)]") {
        let mut depth = 0_usize;
        let end = code[start..].char_indices().find(|(_, letter)| {
            match letter {
                '{' => depth += 1,
                '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
            depth == 0 && matches!(letter, '}' | ';')
        });
        let end = end.map_or(code.len(), |(end, _)| start + end + 1);
        let blanks: String = code[start..end].chars().map(blank).collect();
        code.replace_range(start..end, &blanks);
    }
    code
}

fn blank(letter: char) -> char {
    if letter == '\n' { '\n' } else { ' ' }
}

/// The source with all comments and texts blanked. Lines keep their number.
fn code_only(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let mut at = 0;
    while at < chars.len() {
        let next = chars.get(at + 1);
        let end = match chars[at] {
            '/' if next == Some(&'/') => line_end(&chars, at),
            '/' if next == Some(&'*') => comment_end(&chars, at),
            '"' => string_end(&chars, at + 1),
            'r' => raw_string_end(&chars, at).unwrap_or(at),
            '\'' => letter_end(&chars, at).unwrap_or(at),
            _ => at,
        };
        if end == at {
            out.push(chars[at]);
            at += 1;
        } else {
            out.extend(chars[at..end].iter().copied().map(blank));
            at = end;
        }
    }
    out
}

fn line_end(chars: &[char], at: usize) -> usize {
    let length = chars[at..].iter().position(|letter| *letter == '\n');
    length.map_or(chars.len(), |length| at + length)
}

/// Comments can stand in comments.
fn comment_end(chars: &[char], mut at: usize) -> usize {
    let mut depth = 0_usize;
    while at < chars.len() {
        match (chars[at], chars.get(at + 1)) {
            ('/', Some('*')) => depth += 1,
            ('*', Some('/')) => depth -= 1,
            _ => {
                at += 1;
                continue;
            }
        }
        at += 2;
        if depth == 0 {
            return at;
        }
    }
    chars.len()
}

/// From behind the first quote to behind the last.
fn string_end(chars: &[char], mut at: usize) -> usize {
    while at < chars.len() {
        match chars[at] {
            '\\' => at += 2,
            '"' => return at + 1,
            _ => at += 1,
        }
    }
    chars.len()
}

/// `r"…"`, `r#"…"#` and so on, when one begins here.
fn raw_string_end(chars: &[char], at: usize) -> Option<usize> {
    let before = at.checked_sub(1).map(|before| chars[before]);
    if before.is_some_and(|before| is_name(before) && !matches!(before, 'b' | 'c')) {
        return None;
    }
    let hashes = |from: usize| {
        let signs = chars.get(from..).unwrap_or_default().iter();
        signs.take_while(|letter| **letter == '#').count()
    };
    let wanted = hashes(at + 1);
    let start = at + 1 + wanted;
    if chars.get(start) != Some(&'"') {
        return None;
    }
    let last =
        (start + 1..chars.len()).find(|place| chars[*place] == '"' && hashes(place + 1) >= wanted);
    Some(last.map_or(chars.len(), |last| last + 1 + wanted))
}

/// `'x'` or `'\n'`, but not the lifetime `'a`.
fn letter_end(chars: &[char], at: usize) -> Option<usize> {
    if chars.get(at + 1) == Some(&'\\') {
        let last = (at + 3..chars.len()).find(|place| chars[*place] == '\'');
        return last.map(|last| last + 1);
    }
    (chars.get(at + 2) == Some(&'\'')).then_some(at + 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comments_and_texts_are_blanked_and_lines_stay() {
        let source = "let a = \"x(); // no\"; // f(\n/* g( /* h( */ */ b('(', r#\"i(\"#, 'a);\nc";
        let code = code_only(source);
        assert_eq!(code.lines().count(), source.lines().count());
        assert!(!code.contains(['x', 'f', 'g', 'h', 'i', '"']), "{code}");
        assert!(code.contains("b(") && code.contains("'a)"), "{code}");
        assert_eq!(code_only("for r in rows"), "for r in rows");
    }

    #[test]
    fn tests_are_left_out() {
        let source = "a(); #[cfg(test)] mod tests { b(); { } } c();\n#[cfg(test)]\nmod d; e()";
        let code = without_tests(source.into());
        assert!(code.contains("a()") && code.contains("c()") && code.contains("e()"));
        assert!(!code.contains("b()") && !code.contains("mod"), "{code}");
        assert_eq!(without_tests("#![cfg(test)]\na()".into()), "");
    }

    #[test]
    fn calls_and_what_is_around_them() {
        let code = Code::new("fn a(x: u8) { b(c::d(e), row![f(1)]).g(h); if (i) {} }");
        let paths: Vec<_> = code.calls.iter().map(|call| call.path.as_str()).collect();
        assert_eq!(paths, ["b", "c::d", "f", "g"]);
        let around = |path: &str| -> Vec<&str> {
            let call = code.calls.iter().find(|call| call.path == path);
            let around = code.around(call.expect("there").at);
            around.map(|call| call.path.as_str()).collect()
        };
        assert_eq!(around("c::d"), ["b"]);
        assert_eq!(around("f"), [""; 0]);
        let chain: Vec<_> = code.chain(code.calls[0].at).collect();
        assert!(chain.len() == 1 && chain[0].path == "g");
    }

    #[test]
    fn a_name_is_followed_to_the_end_of_its_block() {
        let code = Code::new("{ let mut b: T = a(1); x.b; bb; c(b); { b.d() } } b");
        assert_eq!(code.uses(code.calls[0].at).len(), 2);
    }
}
