//! The safe document tree: what an HTML body may become. A closed set of elements
//! ([`Tag`]) with a closed set of attributes ([`Attrs`]) - no script, no event handler, no form,
//! no frame, no address that loads anything. An element outside the set is either unwrapped (its
//! text stays: an unknown name, `body`, `o:p`) or dropped with everything in it
//! (`script`, `style`, `iframe`, ...; `kind`).

use crate::rich::doc::Mark;
use crate::rich::html::{ImageSource, css::Style};

/// A node of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// Text as written; blanks are collapsed when drawn, except under `pre`.
    Text(String),
    /// Boxed: an element is many times the size of a run of text.
    Element(Box<Element>),
}

/// An element of the allowed set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub tag: Tag,
    pub attrs: Attrs,
    pub children: Vec<Node>,
}

/// The elements a safe tree may hold. Synonyms map onto one (`strong` is [`Tag::B`], `del` is
/// [`Tag::S`], `section` is [`Tag::Div`], ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    /// A link; its target is [`Attrs::link`], none when the `href` was not safe.
    A,
    B,
    Blockquote,
    Br,
    Caption,
    Center,
    Code,
    Dd,
    Div,
    Dl,
    Dt,
    /// `h1` to `h6`.
    Heading(u8),
    Hr,
    I,
    /// An image; its source is [`Attrs::image`].
    Img,
    Li,
    Ol,
    P,
    Pre,
    S,
    Small,
    Span,
    Sub,
    Sup,
    Table,
    Tbody,
    Td,
    Tfoot,
    Th,
    Thead,
    Tr,
    U,
    Ul,
}

impl Tag {
    /// Whether the element starts a new block of text.
    #[must_use]
    pub fn is_block(self) -> bool {
        !matches!(
            self,
            Self::A
                | Self::B
                | Self::Code
                | Self::I
                | Self::Img
                | Self::S
                | Self::Small
                | Self::Span
                | Self::Sub
                | Self::Sup
                | Self::U
        )
    }
}

/// Text direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Ltr,
    Rtl,
}

/// The style a word processor names a paragraph's with: three of its classes, by
/// which it knows them again. No other class is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Named {
    Title,
    Subtitle,
    NoSpacing,
}

impl Named {
    pub const ALL: [Self; 3] = [Self::Title, Self::Subtitle, Self::NoSpacing];

    /// The class.
    #[must_use]
    pub fn class(self) -> &'static str {
        match self {
            Self::Title => "MsoTitle",
            Self::Subtitle => "MsoSubtitle",
            Self::NoSpacing => "MsoNoSpacing",
        }
    }

    /// The style among the `classes` of an element.
    #[must_use]
    pub fn of(classes: &str) -> Option<Self> {
        let mut words = classes.split_ascii_whitespace();
        words.find_map(|word| Self::ALL.into_iter().find(|one| one.class() == word))
    }
}

/// An image element's source and alternative text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub alt: String,
    pub source: ImageSource,
}

/// The most `col`s of a table noted.
pub const MAX_COLS: usize = 256;

/// The attributes an element may keep. Everything not here is dropped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attrs {
    /// For [`Tag::A`]: the checked target.
    pub link: Option<String>,
    /// The same, where it is a mention: only a program's own text may have one.
    pub mention: Option<String>,
    /// For [`Tag::Img`].
    pub image: Option<Image>,
    /// A tooltip (`title`), at most 1 000 characters.
    pub title: Option<String>,
    /// For cells: 1 to 1 000, as a browser clamps it.
    pub colspan: Option<u16>,
    /// For cells: 1 to 65 534.
    pub rowspan: Option<u16>,
    /// For tables: the widths its `col`s name, in pixels, 0 for none; at most [`MAX_COLS`].
    pub columns: Vec<u16>,
    pub dir: Option<Dir>,
    /// The paragraph's style by its name (`class`).
    pub named: Option<Named>,
    /// What the program knows the block by (`class`).
    pub mark: Option<Mark>,
    pub style: Style,
}

/// What happens to an element of a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// It becomes an element of the tree.
    Keep(Tag),
    /// It goes; its content stays in the parent.
    Unwrap,
    /// It goes with everything in it.
    Drop,
}

/// The fate of an element by its lower-case name.
pub(crate) fn kind(name: &str) -> Kind {
    let tag = match name {
        "a" => Tag::A,
        "b" | "strong" => Tag::B,
        "blockquote" => Tag::Blockquote,
        "br" => Tag::Br,
        "caption" => Tag::Caption,
        "center" => Tag::Center,
        "code" | "kbd" | "samp" | "tt" => Tag::Code,
        "dd" => Tag::Dd,
        "div" | "section" | "article" | "header" | "footer" | "main" | "nav" | "aside"
        | "address" | "figure" | "figcaption" | "details" | "summary" | "fieldset" | "legend" => {
            Tag::Div
        }
        "dl" => Tag::Dl,
        "dt" => Tag::Dt,
        "h1" => Tag::Heading(1),
        "h2" => Tag::Heading(2),
        "h3" => Tag::Heading(3),
        "h4" => Tag::Heading(4),
        "h5" => Tag::Heading(5),
        "h6" => Tag::Heading(6),
        "hr" => Tag::Hr,
        "i" | "em" | "cite" | "var" | "dfn" => Tag::I,
        "img" => Tag::Img,
        "li" => Tag::Li,
        "ol" => Tag::Ol,
        "p" => Tag::P,
        "pre" | "listing" | "xmp" => Tag::Pre,
        "s" | "strike" | "del" => Tag::S,
        "small" => Tag::Small,
        "span" | "font" | "label" | "mark" | "abbr" | "q" | "time" | "bdi" | "bdo" => Tag::Span,
        "sub" => Tag::Sub,
        "sup" => Tag::Sup,
        "table" => Tag::Table,
        "tbody" => Tag::Tbody,
        "td" => Tag::Td,
        "tfoot" => Tag::Tfoot,
        "th" => Tag::Th,
        "thead" => Tag::Thead,
        "tr" => Tag::Tr,
        "u" | "ins" => Tag::U,
        "ul" | "menu" | "dir" => Tag::Ul,
        "script" | "style" | "head" | "title" | "template" | "noscript" | "noembed"
        | "noframes" | "svg" | "math" | "object" | "iframe" | "frame" | "frameset" | "applet"
        | "audio" | "video" | "canvas" | "select" | "textarea" | "xml" | "map" | "datalist"
        | "dialog" | "portal" | "plaintext" => return Kind::Drop,
        _ => return Kind::Unwrap,
    };
    Kind::Keep(tag)
}

/// Elements that have no end tag and no content.
pub(crate) fn is_void(name: &str) -> bool {
    matches!(
        name,
        "area"
            | "base"
            | "basefont"
            | "bgsound"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "image"
            | "img"
            | "input"
            | "keygen"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

impl Element {
    /// Whether a table draws its cells' borders: it has one, or a cell of it has.
    #[must_use]
    pub fn has_border(&self) -> bool {
        self.attrs.style.edges.any()
            || self.children.iter().any(|node| match node {
                Node::Element(part) => match part.tag {
                    Tag::Td | Tag::Th => part.attrs.style.edges.any(),
                    Tag::Tbody | Tag::Thead | Tag::Tfoot | Tag::Tr => part.has_border(),
                    _ => false,
                },
                Node::Text(_) => false,
            })
    }

    /// The text of the element and everything in it, blanks collapsed, hidden parts left out.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = String::new();
        collect_text(&self.children, &mut out);
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

fn collect_text(nodes: &[Node], out: &mut String) {
    for node in nodes {
        match node {
            Node::Text(text) => out.push_str(text),
            Node::Element(element) if !element.attrs.style.hidden => {
                if element.tag.is_block() {
                    out.push(' ');
                }
                collect_text(&element.children, out);
                if element.tag.is_block() {
                    out.push(' ');
                }
            }
            Node::Element(_) => {}
        }
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "tree_tests.rs"]
mod tests;
