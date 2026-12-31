use super::{MAX_RULES, Sheet};
use crate::rich::doc::{Color, Edges};
use crate::rich::html::{
    Node, Tag,
    css::{Align, Style},
    read,
};

fn styled(css: &str, element: &str, classes: &str) -> Style {
    let mut sheet = Sheet::default();
    sheet.read(css);
    let mut style = Style::default();
    sheet.apply(element, classes, &mut style);
    style
}

/// As Excel writes it: the whole sheet in a comment, at-rules, quoted separators.
const EXCEL: &str = "<!--table\n\t{mso-displayed-decimal-separator:\"\\,\";}\n@page\n\t{margin:.75in;}\n\
    td\n\t{color:black;font-weight:400;text-align:general;border:none;}\n\
    .xl65\n\t{font-weight:700;background:#E7E6E6;border:.5pt solid windowtext;}\n\
    .xl66 {text-align:center}\n-->";

#[test]
fn a_class_stands_over_its_element() {
    let plain = styled(EXCEL, "td", "");
    assert!(!plain.bold && plain.unbold && plain.align.is_none());
    let head = styled(EXCEL, "td", "xl65 XL66");
    assert!(head.bold && !head.unbold);
    let (r, b) = (0xe7, 0xe6);
    assert_eq!(head.background, Some(Color { r, g: b, b }));
    assert_eq!(head.edges, Edges::ALL);
    assert_eq!(head.align, Some(Align::Center));
    // The element with the class is nearer than the class, wherever it stands.
    let both = "td.a {color:red} .a, .b {color:blue;font-style:italic} p.a {color:lime}";
    let style = styled(both, "td", "a");
    assert_eq!(style.color, crate::rich::html::css::color("red"));
    assert!(style.italic);
}

#[test]
fn grouped_selectors_share_a_rule_and_unknown_properties_are_skipped() {
    let word = "p.MsoNormal, li.MsoNormal, div.MsoNormal {margin:0cm; mso-style-unhide:no;\n\
        font-size:11.0pt; font-family:\"Calibri\",sans-serif;}";
    for element in ["p", "li", "div"] {
        let style = styled(word, element, "MsoNormal");
        assert_eq!(
            style.font_size,
            Some(crate::rich::html::css::Length::Px(15)),
            "{element}"
        );
        assert_eq!(style.font_family.as_deref(), Some("calibri"));
    }
    assert_eq!(styled(word, "p", ""), Style::default());
    assert_eq!(styled(word, "td", "MsoNormal"), Style::default());
}

#[test]
fn only_plain_selectors_and_safe_declarations_count() {
    let css = "@import url(https://e.test/a.css); @media print { td {color:red} .x {color:red} } \
        div td {color:red} td:hover {color:red} #x {color:red} * {color:red} \
        td {background:url(https://e.test/b.png);position:fixed;color:expression(steal())} \
        .x {font-style:italic}";
    let style = styled(css, "td", "x");
    let wanted = Style {
        italic: true,
        ..Style::default()
    };
    assert_eq!(style, wanted);
    for broken in [
        "{",
        "}",
        "td",
        "td {",
        "@page {",
        "{}{}",
        ".x {color:red",
        "-->",
        ",",
    ] {
        let _ = styled(broken, "td", "x");
    }
    assert_eq!(
        styled(".x {color:red", "td", "x").color,
        crate::rich::html::css::color("red")
    );
}

#[test]
fn a_sheet_is_bounded() {
    let mut sheet = Sheet::default();
    sheet.read(&".a {color:red} ".repeat(MAX_RULES + 10));
    assert_eq!(sheet.count, MAX_RULES);
    let mut sheet = Sheet::default();
    for _ in 0..3 {
        sheet.read(&format!("/*{}*/", "\u{e4}".repeat(super::MAX_BYTES / 3)));
    }
    assert!(sheet.bytes <= super::MAX_BYTES);
}

#[test]
fn a_page_reads_its_sheet() {
    let html = "<html><head><style>.x {color:red} td {font-weight:bold}</style></head><body>\
        <table><colgroup width=85></colgroup><colgroup><col width=64 span=2><col \
        style='width:48pt'></colgroup><tr><td class=x>a</td></tr></table></body></html>";
    let cell = |nodes: &[Node]| {
        let Some(Node::Element(table)) = nodes.first() else {
            panic!("a table: {nodes:?}");
        };
        assert_eq!(table.tag, Tag::Table);
        assert_eq!(table.attrs.columns, [85, 64, 64, 64]);
        let Node::Element(row) = &table.children[0] else {
            panic!("a row");
        };
        let Node::Element(cell) = &row.children[0] else {
            panic!("a cell");
        };
        cell.attrs.style.clone()
    };
    let style = cell(&read(html).tree);
    assert!(style.bold && style.color == crate::rich::html::css::color("red"));
}

/// A long value is passed over, in a sheet and in an attribute; the rest of its rule counts.
#[test]
fn a_value_beyond_measure_is_passed_over() {
    let fonts = "'Segoe UI', 'Helvetica Neue', ".repeat(15) + "Arial";
    let long = "a ".repeat(2_000);
    let css = format!("font-family:{fonts};background:red {long};color:blue");
    let seen = |style: Style| {
        assert_eq!(style.font_family.as_deref(), Some("segoe ui"));
        assert_eq!(style.background, None);
        assert_eq!(style.color, crate::rich::html::css::color("blue"));
    };
    seen(styled(&format!("p {{{css}}}"), "p", ""));
    let mut style = Style::default();
    crate::rich::html::css::declarations(&mut style, &css);
    seen(style);
}

#[test]
fn a_class_or_a_selector_named_twice_counts_once() {
    let mut sheet = Sheet::default();
    sheet.read(".a,.a,.A,p.a,.a {color:red}");
    assert_eq!(sheet.count, 2);
    let mut style = Style::default();
    sheet.apply("p", "a A a a", &mut style);
    assert_eq!(sheet.worked(), 2 * "colorred".len());
    assert_eq!(sheet.worked(), 0);
    assert_eq!(style.color, crate::rich::html::css::color("red"));
}

/// A megabyte whose rules all fit every element, and one of a single value: read in time, by a
/// sheet and by an attribute.
#[test]
fn rules_that_fit_everything_are_applied_in_time() {
    let classes = "a b c d e f g h";
    let names: Vec<String> = classes.split(' ').map(|c| format!(".{c},p.{c}")).collect();
    let many = format!("background:{};", "x ".repeat(500)).repeat(8);
    let rules = format!("{},p {{{many}}}", names.join(",")).repeat(31);
    let single = "x ".repeat(120_000);
    let text = format!("<p class='{classes}'>x</p>").repeat(25_000);
    let attribute = format!("<p style='background:{}'>x</p>", "x ".repeat(500_000));
    for html in [
        format!("<style>{rules}</style>{text}"),
        format!(
            "<style>{}</style>{text}",
            format!("p{{background:{single}}}").repeat(4)
        ),
        attribute,
    ] {
        let started = std::time::Instant::now();
        let document = read(&html);
        assert!(started.elapsed() < std::time::Duration::from_secs(20));
        assert!(!document.tree.is_empty());
    }
}
