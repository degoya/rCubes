use super::{Attrs, Element, Kind, Node, Tag, is_void, kind};
use crate::rich::html::css::Style;

#[test]
fn names_map_onto_the_closed_set() {
    assert_eq!(kind("strong"), Kind::Keep(Tag::B));
    assert_eq!(kind("h3"), Kind::Keep(Tag::Heading(3)));
    assert_eq!(kind("section"), Kind::Keep(Tag::Div));
    assert_eq!(kind("font"), Kind::Keep(Tag::Span));
    assert_eq!(kind("o:p"), Kind::Unwrap);
    assert_eq!(kind("body"), Kind::Unwrap);
    for dropped in [
        "script", "style", "iframe", "object", "svg", "math", "template", "textarea",
    ] {
        assert_eq!(kind(dropped), Kind::Drop, "{dropped}");
    }
    for void in ["img", "br", "input", "embed", "link", "meta", "source"] {
        assert!(is_void(void), "{void}");
    }
    assert!(!is_void("div"));
    assert!(Tag::Table.is_block());
    assert!(!Tag::A.is_block());
}

fn element(tag: Tag, hidden: bool, children: Vec<Node>) -> Node {
    Node::Element(Box::new(Element {
        tag,
        attrs: Attrs {
            style: Style {
                hidden,
                ..Style::default()
            },
            ..Attrs::default()
        },
        children,
    }))
}

#[test]
fn text_leaves_hidden_parts_out_and_parts_blocks() {
    let Node::Element(root) = element(
        Tag::Div,
        false,
        vec![
            Node::Text("one".into()),
            element(Tag::P, false, vec![Node::Text("two".into())]),
            element(Tag::Span, true, vec![Node::Text("hidden".into())]),
            element(Tag::B, false, vec![Node::Text("three".into())]),
        ],
    ) else {
        unreachable!("an element was made");
    };
    assert_eq!(root.text(), "one two three");
}
