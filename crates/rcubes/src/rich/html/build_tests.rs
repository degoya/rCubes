use std::time::Duration;

use super::build;
use crate::rich::doc::Color;
use crate::rich::html::{
    ImageSource, Limits,
    attrs::{cut_at, percent_decode},
    css::Length,
    tree::{Dir, Element, Node, Tag},
};
use crate::rich::starts_with_ci;

fn tree(html: &str) -> Vec<Node> {
    build(html, &Limits::default()).tree
}

/// The tags of `nodes` and their children, depth first, as `tag(children)`.
fn shape(nodes: &[Node]) -> String {
    nodes
        .iter()
        .map(|node| match node {
            Node::Text(text) => format!("'{}'", text.trim()),
            Node::Element(element) => format!("{:?}({})", element.tag, shape(&element.children)),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn first(nodes: &[Node]) -> &Element {
    nodes
        .iter()
        .find_map(|node| match node {
            Node::Element(element) => Some(element),
            Node::Text(_) => None,
        })
        .expect("an element")
}

#[test]
fn browsers_implied_end_tags_are_applied() {
    assert_eq!(shape(&tree("<p>a<p>b")), "P('a') P('b')");
    assert_eq!(shape(&tree("<p>a<div>b</div>")), "P('a') Div('b')");
    assert_eq!(shape(&tree("<ul><li>a<li>b</ul>")), "Ul(Li('a') Li('b'))");
    assert_eq!(
        shape(&tree("<table><tr><td>a<td>b<tr><td>c</table>")),
        "Table(Tr(Td('a') Td('b')) Tr(Td('c')))"
    );
    assert_eq!(shape(&tree("<p>a<br>b</p>")), "P('a' Br() 'b')");
    assert_eq!(shape(&tree("a</br>b")), "'a' Br() 'b'");
    assert_eq!(shape(&tree("<b>x<i>y</b>z</i>")), "B('x' I('y')) 'z'");
    // A link in a link closes the outer one.
    let links =
        tree("<a href='https://a.example.test/'>1<a href='https://b.example.test/'>2</a></a>");
    assert_eq!(shape(&links), "A('1') A('2')");
    // An end tag inside a cell does not close what is outside the table.
    assert_eq!(
        shape(&tree(
            "<div><table><tr><td>x</div>y</td></tr></table>z</div>"
        )),
        "Div(Table(Tr(Td('xy'))) 'z')"
    );
}

#[test]
fn dropped_elements_take_their_content_along() {
    let built = build(
        "<p>a<script>b<p>c</script>d<svg><g><text>e</text></g></svg>f<style>p{}</style>g\
         <object><p>h</p></object>i<svg/>j</p>",
        &Limits::default(),
    );
    assert_eq!(shape(&built.tree), "P('adfgij')");
}

#[test]
fn attributes_outside_the_set_are_gone_and_legacy_ones_read() {
    let built = build(
        "<font color=red face='Courier New' size=5 onclick=x>t</font>\
         <td bgcolor=#ffffff style='background: #000; color: rgb(0,0,255)' align=center \
         valign=top colspan=9999 rowspan=0 title='tip' dir=RTL>c</td>",
        &Limits::default(),
    );
    let font = first(&built.tree);
    assert_eq!(font.tag, Tag::Span);
    assert_eq!(font.attrs.style.color, Some(Color { r: 255, g: 0, b: 0 }));
    assert_eq!(font.attrs.style.font_family.as_deref(), Some("Courier New"));
    assert_eq!(font.attrs.style.font_size, Some(Length::Px(24)));
    let Node::Element(cell) = &built.tree[1] else {
        panic!("a cell: {:?}", built.tree);
    };
    // The style attribute wins over the legacy one.
    assert_eq!(
        cell.attrs.style.background,
        Some(Color { r: 0, g: 0, b: 0 })
    );
    assert_eq!(cell.attrs.colspan, Some(1_000));
    assert_eq!(cell.attrs.rowspan, Some(1));
    assert_eq!(cell.attrs.title.as_deref(), Some("tip"));
    assert_eq!(cell.attrs.dir, Some(Dir::Rtl));
}

#[test]
fn images_and_their_sources() {
    let built = build(
        "<img src='cid:part%40example.test' alt=a><img src='data:image/png;base64,AAAA' alt=b>\
         <img srcset='https://evil.invalid/1.png 1x, https://evil.invalid/2.png 2x' alt=c>\
         <img src='https://evil.invalid/t.gif' width=1><img src='cid:x@example.test' height=0>\
         <img src='https://evil.invalid/h.gif' style='visibility:hidden'>",
        &Limits::default(),
    );
    let sources: Vec<&ImageSource> = built
        .tree
        .iter()
        .filter_map(|node| match node {
            Node::Element(element) => element.attrs.image.as_ref().map(|image| &image.source),
            Node::Text(_) => None,
        })
        .collect();
    assert_eq!(
        sources,
        [
            &ImageSource::Cid("part@example.test".into()),
            &ImageSource::Blocked("data:image/png".into()),
            &ImageSource::Blocked("https://evil.invalid/1.png".into()),
        ]
    );
}

#[test]
fn every_limit_cuts_and_says_so() {
    let deep = format!("{}deep{}", "<div>".repeat(10_000), "</div>".repeat(10_000));
    let built = build(&deep, &Limits::default());
    assert!(built.cut.depth);
    assert!(shape(&built.tree).contains("'deep'"));
    let narrow = Limits {
        nodes: 10,
        ..Limits::default()
    };
    let built = build(&"<p>x</p>".repeat(100), &narrow);
    assert!(built.cut.nodes);
    assert_eq!(built.tree.len(), 5);
    let small = Limits {
        bytes: 9,
        ..Limits::default()
    };
    let built = build("<p>\u{e4}\u{e4}\u{e4}\u{e4}</p>", &small);
    assert!(built.cut.size);
    assert_eq!(shape(&built.tree), "P('\u{e4}\u{e4}\u{e4}')");
    let none = Limits {
        time: Duration::ZERO,
        ..Limits::default()
    };
    let built = build(&"<p>x</p>".repeat(1000), &none);
    assert!(built.cut.time);
    assert!(built.tree.len() < 1000);
    // A short text is whole even when the time was over before its first word.
    let built = build("<p>always</p>", &none);
    assert!(!built.cut.time);
    assert_eq!(shape(&built.tree), "P('always')");
}

#[test]
fn text_loses_control_characters() {
    assert_eq!(shape(&tree("<p>a\u{1}b\u{7f}c</p>")), "P('abc')");
}

#[test]
fn helpers() {
    assert!(starts_with_ci("CID:x", "cid:"));
    assert!(!starts_with_ci("ci", "cid:"));
    assert_eq!(cut_at("a\u{e4}b", 2), "a");
    assert_eq!(cut_at("ab", 10), "ab");
    assert_eq!(percent_decode("a%40b%zz%4"), "a@b%zz%4");
    assert_eq!(percent_decode("%C3%A4"), "\u{e4}");
}
