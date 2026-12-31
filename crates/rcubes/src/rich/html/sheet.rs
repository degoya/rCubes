//! The reader of a `<style>`: office programs name a look by a class (`.xl65`,
//! `p.MsoNormal`) and write its declarations into the page's style sheet. Read are rules whose selector is an element, a class or both (`td`, `.xl65`,
//! `p.MsoNormal`), several parted by commas; every other selector and every at-rule (`@page`,
//! `@import`, `@media`) is passed over. A rule's declarations are those a `style` attribute may
//! have (`css::declarations`), an unknown property is skipped, so nothing loads and nothing runs. Bounded in bytes and in rules.

use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    sync::Arc,
};

use crate::rich::html::{
    attrs::cut_at,
    css::{self, Style},
};

/// The most bytes of style sheets read of one document.
pub const MAX_BYTES: usize = 256 * 1024;

/// The most selectors kept; a workbook has one per look of a cell.
pub const MAX_RULES: usize = 4_096;

/// The most rules kept for one selector, and the most declarations of a rule: what a hostile
/// sheet makes each element cost.
const MAX_SAME: usize = 32;
const MAX_DECLARATIONS: usize = 128;

/// The most classes of one element looked up.
pub const MAX_CLASSES: usize = 8;

/// The declarations of one rule, names and values checked and in lower case.
type Declarations = Arc<[(String, String)]>;

/// The rules read so far, by their selector in lower case, each with its place in the text.
#[derive(Debug, Default)]
pub struct Sheet {
    rules: HashMap<String, Vec<(usize, Declarations)>>,
    count: usize,
    bytes: usize,
    /// The bytes of the declarations applied since [`Sheet::worked`] was asked last.
    applied: Cell<usize>,
}

/// Whether `text` is the name of an element or a class.
fn is_name(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

/// `selector` as a key: `td`, `.xl65`, `td.xl65`; `None` for anything else.
fn key(selector: &str) -> Option<String> {
    let selector = selector.trim().to_ascii_lowercase();
    // A link not visited yet is every link here.
    let selector = selector.trim_end_matches(":link").to_owned();
    let good = match selector.split_once('.') {
        Some((element, class)) => (element.is_empty() || is_name(element)) && is_name(class),
        None => is_name(&selector),
    };
    good.then_some(selector)
}

/// Behind the block that begins with the brace at `open`, blocks inside it counted.
fn behind_block(css: &str, open: usize) -> usize {
    let mut depth = 0_usize;
    for (at, byte) in css.bytes().enumerate().skip(open) {
        match byte {
            b'{' => depth += 1,
            b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return at + 1;
                }
            }
            _ => {}
        }
    }
    css.len()
}

impl Sheet {
    /// Takes the rules of `css`, the text of a `<style>`, in.
    pub fn read(&mut self, css: &str) {
        let css = cut_at(css, MAX_BYTES - self.bytes);
        self.bytes += css.len();
        // An office program hides the whole sheet in a comment of HTML.
        let css = css::without_comments(css)
            .replace("<!--", " ")
            .replace("-->", " ");
        let mut rest = css.as_str();
        while let Some(open) = rest.find('{') {
            let selectors = rest[..open].trim();
            // A statement without a block (`@import ...;`) before it.
            let selectors = selectors.rsplit(';').next().unwrap_or_default().trim();
            if selectors.starts_with('@') {
                rest = &rest[behind_block(rest, open)..];
                continue;
            }
            let body = &rest[open + 1..];
            let end = body.find('}').unwrap_or(body.len());
            self.rule(selectors, &body[..end]);
            if self.count >= MAX_RULES {
                return;
            }
            rest = body.get(end + 1..).unwrap_or_default();
        }
    }

    fn rule(&mut self, selectors: &str, body: &str) {
        // One named twice in a rule is one.
        let mut had = HashSet::new();
        let keys = selectors.split(',').filter_map(key);
        let keys: Vec<String> = keys.filter(|key| had.insert(key.clone())).collect();
        if keys.is_empty() {
            return;
        }
        // Its addresses were noted with the text of the sheet.
        let mut declarations = css::checked(body);
        declarations.truncate(MAX_DECLARATIONS);
        let declarations: Declarations = declarations.into();
        for key in keys {
            if self.count >= MAX_RULES {
                return;
            }
            self.count += 1;
            let rules = self.rules.entry(key).or_default();
            if rules.len() >= MAX_SAME {
                // Every element of the name pays for each of them.
                rules.remove(0);
            }
            rules.push((self.count, declarations.clone()));
        }
    }

    /// The bytes of the declarations applied since this was asked last: the work it was.
    pub(crate) fn worked(&self) -> usize {
        self.applied.take()
    }

    /// Applies what the sheet says of an element: its name's rules, its classes', then those
    /// that name both, each in the order of the text. `element` is its name in lower case,
    /// `classes` its `class` attribute; a `style` attribute goes over it afterwards.
    pub fn apply(&self, element: &str, classes: &str, style: &mut Style) {
        if self.rules.is_empty() {
            return;
        }
        let named = classes.split_ascii_whitespace().take(MAX_CLASSES);
        let mut classes: Vec<String> = Vec::new();
        for class in named.map(str::to_ascii_lowercase) {
            if !classes.contains(&class) {
                classes.push(class);
            }
        }
        let step = |keys: Vec<String>, style: &mut Style| {
            let found = keys.iter().filter_map(|key| self.rules.get(key)).flatten();
            let mut found: Vec<&(usize, Declarations)> = found.collect();
            found.sort_by_key(|(place, _)| *place);
            for (name, value) in found.into_iter().flat_map(|(_, rule)| rule.iter()) {
                self.applied
                    .set(self.applied.get() + name.len() + value.len());
                css::apply(style, name, value);
            }
        };
        step(vec![element.to_owned()], style);
        step(
            classes.iter().map(|class| format!(".{class}")).collect(),
            style,
        );
        let both = classes.iter().map(|class| format!("{element}.{class}"));
        step(both.collect(), style);
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "sheet_tests.rs"]
mod tests;
