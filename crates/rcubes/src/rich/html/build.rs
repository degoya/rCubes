//! HTML into the safe tree: one pass of html5gum's tokenizer (never a DOM, never a
//! script engine) and a small tree builder - the open elements on a stack, the end tags a browser
//! implies (`p` before a block, `li` before `li`, cells and rows), misnested end tags closing what
//! they can. Everything is bounded: the input's bytes, the nesting depth (deeper elements are
//! unwrapped), the number of nodes, the time. What would load or run is left out.

use std::time::Instant;

use html5gum::{DefaultEmitter, Token, Tokenizer};

use crate::rich::html::{
    Cuts, Limits, Read,
    attrs::{Start, attrs, column, cut_at},
    css::Length,
    sheet::Sheet,
    tree::{self, Attrs, Element, Kind, MAX_COLS, Node, Tag},
};

/// How many tokens pass between two looks at the clock.
const CHECK_EVERY: usize = 256;

/// How many bytes - of tags, their attributes and the rules applied to them - pass between two
/// looks at the clock at most: a few milliseconds of work.
const CHECK_BYTES: usize = 64 * 1024;

struct Builder<'l> {
    limits: &'l Limits,
    /// The open elements; `stack[0]` is the root and never closed.
    stack: Vec<Element>,
    cut: Cuts,
    /// The open elements whose content is dropped.
    dropped: Vec<String>,
    nodes: usize,
    /// The style sheets read so far.
    sheet: Sheet,
    /// Where the columns of the open `colgroup` begin: its own `col`s take their place.
    group: Option<usize>,
}

impl Builder<'_> {
    /// One more node, if the limit allows.
    fn grow(&mut self) -> bool {
        if self.nodes >= self.limits.nodes {
            self.cut.nodes = true;
            return false;
        }
        self.nodes += 1;
        true
    }

    fn top(&mut self) -> &mut Element {
        self.stack.last_mut().expect("the root stays on the stack")
    }

    fn append(&mut self, node: Node) {
        if self.grow() {
            self.top().children.push(node);
        }
    }

    /// Closes the open element at `at` and every one above it.
    fn close_to(&mut self, at: usize) {
        while self.stack.len() > at.max(1) {
            let Some(element) = self.stack.pop() else {
                return;
            };
            self.top().children.push(Node::Element(Box::new(element)));
        }
    }

    /// Closes the nearest open element that `target` names, unless a `boundary` comes first.
    fn close_open(&mut self, target: impl Fn(Tag) -> bool, boundary: impl Fn(Tag) -> bool) {
        for at in (1..self.stack.len()).rev() {
            let tag = self.stack[at].tag;
            if target(tag) {
                self.close_to(at);
                return;
            }
            if boundary(tag) {
                return;
            }
        }
    }

    /// The end tags a browser implies before `tag` starts.
    fn close_implied(&mut self, tag: Tag) {
        let cell = |t: Tag| matches!(t, Tag::Td | Tag::Th | Tag::Caption | Tag::Table);
        match tag {
            Tag::Li => self.close_open(
                |t| t == Tag::Li,
                |t| matches!(t, Tag::Ul | Tag::Ol) || cell(t),
            ),
            Tag::Dt | Tag::Dd => self.close_open(
                |t| matches!(t, Tag::Dt | Tag::Dd),
                |t| t == Tag::Dl || cell(t),
            ),
            Tag::Td | Tag::Th => self.close_open(
                |t| matches!(t, Tag::Td | Tag::Th),
                |t| matches!(t, Tag::Tr | Tag::Table),
            ),
            Tag::Tr => self.close_open(|t| t == Tag::Tr, |t| t == Tag::Table),
            Tag::Thead | Tag::Tbody | Tag::Tfoot => self.close_open(
                |t| matches!(t, Tag::Thead | Tag::Tbody | Tag::Tfoot),
                |t| t == Tag::Table,
            ),
            Tag::A => self.close_open(|t| t == Tag::A, cell),
            Tag::Heading(_) => self.close_open(
                |t| matches!(t, Tag::Heading(_)),
                |t| !matches!(t, Tag::Heading(_)) && t.is_block(),
            ),
            _ => {}
        }
        let closes_p = matches!(
            tag,
            Tag::P
                | Tag::Div
                | Tag::Heading(_)
                | Tag::Ul
                | Tag::Ol
                | Tag::Dl
                | Tag::Table
                | Tag::Blockquote
                | Tag::Pre
                | Tag::Hr
                | Tag::Center
        );
        if closes_p {
            self.close_open(|t| t == Tag::P, cell);
        }
    }

    fn start(&mut self, start: &Start, self_closing: bool) {
        let name = start.name.as_str();
        let void = tree::is_void(name);
        let kind = tree::kind(name);
        if !self.dropped.is_empty() {
            if kind == Kind::Drop && !void && !self_closing {
                self.dropped.push(name.to_owned());
            }
            return;
        }
        match kind {
            Kind::Drop if !void && !self_closing => self.dropped.push(name.to_owned()),
            Kind::Unwrap if matches!(name, "col" | "colgroup") => self.columns(start),
            Kind::Drop | Kind::Unwrap => {}
            Kind::Keep(tag) => self.keep(tag, start, void || self_closing),
        }
    }

    /// Notes the widths a `col` or a `colgroup` gives the table it stands in.
    fn columns(&mut self, start: &Start) {
        let Some(table) = self.stack.last_mut().filter(|one| one.tag == Tag::Table) else {
            return;
        };
        let columns = &mut table.attrs.columns;
        if start.name == "colgroup" {
            self.group = Some(columns.len());
        } else if let Some(first) = self.group.take() {
            columns.truncate(first);
        }
        let (count, width) = column(start);
        let room = MAX_COLS.saturating_sub(columns.len());
        columns.extend(std::iter::repeat_n(width, count.min(room)));
    }

    fn keep(&mut self, tag: Tag, start: &Start, leaf: bool) {
        self.group = None;
        let attrs = attrs(tag, start, &self.sheet);
        if attrs.image.is_some() {
            let tiny = |side: Option<Length>| matches!(side, Some(Length::Px(0 | 1)));
            let style = &attrs.style;
            if style.hidden || tiny(style.width) || tiny(style.height) {
                // Nobody is to see it.
                return;
            }
        }
        self.close_implied(tag);
        let element = Element {
            tag,
            attrs,
            children: Vec::new(),
        };
        if self.stack.len() > self.limits.depth {
            // Too deep: the element is unwrapped, its content goes to the deepest open one; a
            // leaf (an image, a break) at that depth is left out (fuzz finding 1).
            self.cut.depth = true;
        } else if leaf || matches!(tag, Tag::Br | Tag::Hr | Tag::Img) {
            self.append(Node::Element(Box::new(element)));
        } else if self.grow() {
            self.stack.push(element);
        }
    }

    fn end(&mut self, name: &str) {
        if !self.dropped.is_empty() {
            if let Some(at) = self.dropped.iter().rposition(|open| open == name) {
                self.dropped.truncate(at);
            }
            return;
        }
        if name == "colgroup" {
            self.group = None;
        }
        let Kind::Keep(tag) = tree::kind(name) else {
            return;
        };
        if tag == Tag::Br {
            // `</br>` is a line break to a browser as well.
            self.append(Node::Element(Box::new(Element {
                tag,
                attrs: Attrs::default(),
                children: Vec::new(),
            })));
            return;
        }
        let table_part = matches!(
            tag,
            Tag::Table
                | Tag::Tbody
                | Tag::Thead
                | Tag::Tfoot
                | Tag::Tr
                | Tag::Td
                | Tag::Th
                | Tag::Caption
        );
        if table_part {
            self.close_open(|t| t == tag, |t| t == Tag::Table && tag != Tag::Table);
        } else {
            self.close_open(
                |t| t == tag,
                |t| matches!(t, Tag::Td | Tag::Th | Tag::Caption | Tag::Table),
            );
        }
    }

    fn text(&mut self, text: &str) {
        if let Some(open) = self.dropped.last() {
            if open == "style" {
                self.sheet.read(text);
            }
            return;
        }
        let clean: String = text
            .chars()
            .filter(|&c| !c.is_control() || c == '\n' || c == '\t')
            .collect();
        if clean.is_empty() {
            return;
        }
        if let Some(Node::Text(last)) = self.top().children.last_mut() {
            last.push_str(&clean);
            return;
        }
        self.append(Node::Text(clean));
    }
}

/// `html` as a safe tree, within `limits`, the rules of its style sheets applied.
pub(crate) fn build(html: &str, limits: &Limits) -> Read {
    let mut cut = Cuts::default();
    let html = if html.len() > limits.bytes {
        cut.size = true;
        cut_at(html, limits.bytes)
    } else {
        html
    };
    let mut builder = Builder {
        limits,
        stack: vec![Element {
            tag: Tag::Div,
            attrs: Attrs::default(),
            children: Vec::new(),
        }],
        cut,
        dropped: Vec::new(),
        nodes: 0,
        sheet: Sheet::default(),
        group: None,
    };
    let started = Instant::now();
    let mut emitter = DefaultEmitter::default();
    emitter.naively_switch_states(true);
    let lower = |bytes: &[u8]| String::from_utf8_lossy(bytes).to_ascii_lowercase();
    let mut passed = 0;
    for (n, token) in Tokenizer::new_with_emitter(html, emitter)
        .flatten()
        .enumerate()
    {
        // Not before the first token: a short text is read whole however busy the machine is.
        passed += builder.sheet.worked();
        if n > 0 && (n % CHECK_EVERY == 0 || passed >= CHECK_BYTES) {
            passed = 0;
            if started.elapsed() >= limits.time {
                builder.cut.time = true;
                break;
            }
        }
        if builder.cut.nodes {
            break;
        }
        match token {
            Token::StartTag(tag) => {
                let start = Start {
                    name: lower(&tag.name),
                    attrs: tag
                        .attributes
                        .iter()
                        .map(|(name, value)| {
                            (lower(name), String::from_utf8_lossy(value).into_owned())
                        })
                        .collect(),
                };
                let bytes = start
                    .attrs
                    .iter()
                    .map(|(name, value)| name.len() + value.len());
                passed += bytes.sum::<usize>();
                builder.start(&start, tag.self_closing);
            }
            Token::EndTag(tag) => builder.end(&lower(&tag.name)),
            Token::String(text) => builder.text(&String::from_utf8_lossy(&text)),
            _ => {}
        }
    }
    builder.close_to(1);
    let root = builder
        .stack
        .pop()
        .map(|root| root.children)
        .unwrap_or_default();
    Read {
        tree: root,
        cut: builder.cut,
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "build_tests.rs"]
mod tests;
