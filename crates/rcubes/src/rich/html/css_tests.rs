use crate::rich::doc::Color;

use super::{
    Align, Length, MAX_PX, Style, VAlign, align, color, declarations, font_family,
    font_size_attribute, length, valign,
};

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b }
}

#[test]
fn colours_in_every_notation() {
    assert_eq!(color("#00f"), Some(rgb(0, 0, 255)));
    assert_eq!(color("#00F8"), Some(rgb(0, 0, 255)));
    assert_eq!(color(" #FFEEDD "), Some(rgb(255, 238, 221)));
    assert_eq!(color("#ffeedd80"), Some(rgb(255, 238, 221)));
    assert_eq!(color("rgb(0, 128, 0)"), Some(rgb(0, 128, 0)));
    assert_eq!(color("rgba(0 0 0 / 50%)"), Some(rgb(0, 0, 0)));
    assert_eq!(color("rgb(100%, 0%, 300)"), Some(rgb(255, 0, 255)));
    assert_eq!(color("Navy"), Some(rgb(0, 0, 128)));
    for bad in [
        "#12",
        "#ggg",
        "rgb(1,2)",
        "rgb(a,b,c)",
        "transparent",
        "",
        "#\u{e9}e",
    ] {
        assert_eq!(color(bad), None, "{bad}");
    }
}

#[test]
fn lengths_and_sizes() {
    assert_eq!(length("12px"), Some(Length::Px(12)));
    assert_eq!(length("12pt"), Some(Length::Px(16)));
    assert_eq!(length("1.5em"), Some(Length::Px(24)));
    assert_eq!(length("600"), Some(Length::Px(600)));
    assert_eq!(length("150%"), Some(Length::Percent(100)));
    assert_eq!(length("1e9px"), Some(Length::Px(MAX_PX)));
    for bad in ["-1px", "NaNpx", "infpx", "auto", ""] {
        assert_eq!(length(bad), None, "{bad}");
    }
    assert_eq!(font_size_attribute("3"), Some(Length::Px(16)));
    assert_eq!(font_size_attribute("+9"), Some(Length::Px(48)));
    assert_eq!(font_size_attribute("x"), None);
    assert_eq!(
        font_family("'Segoe UI', sans-serif").as_deref(),
        Some("Segoe UI")
    );
    assert_eq!(font_family("url(x)"), None);
    assert_eq!(align("CENTER"), Some(Align::Center));
    assert_eq!(valign("bottom"), Some(VAlign::Bottom));
    assert_eq!(valign("baseline"), None);
}

#[test]
fn style_attributes_keep_the_look() {
    let mut style = Style::default();
    declarations(
        &mut style,
        "color: #00f; background: url('https://evil.invalid/bg.png'); font-weight: bold;\
         font-style: italic; text-decoration: underline line-through; text-align: center;\
         font-size: 14pt !important; font-family: Arial; width: 50%; display: none",
    );
    assert_eq!(style.color, Some(rgb(0, 0, 255)));
    assert_eq!(style.background, None);
    assert!(style.bold && style.italic && style.underline && style.strike && style.hidden);
    assert_eq!(style.align, Some(Align::Center));
    assert_eq!(style.font_size, Some(Length::Px(19)));
    assert_eq!(style.font_family.as_deref(), Some("arial"));
    assert_eq!(style.width, Some(Length::Percent(50)));
}

#[test]
fn dangerous_declarations_are_never_applied() {
    let mut style = Style::default();
    declarations(
        &mut style,
        "width: expression(steal()); color: u\\72l(x); background: #fff\\; \
         -moz-binding: url(https://evil.invalid/x.xml); behavior: url(evil.htc);\
         color: /* url(https://evil.invalid/c.png) */ red; font-family: <script>",
    );
    assert_eq!(style.width, None);
    assert_eq!(style.background, None);
    assert_eq!(style.color, Some(rgb(255, 0, 0)));
    assert_eq!(style.font_family, None);
}

/// What pasted text brings: no colour where nothing is painted, a weight taken
/// back, a word processor's list.
#[test]
fn transparent_colours_and_a_word_processors_lists() {
    for none in [
        "rgba(0, 0, 0, 0)",
        "rgba(9 9 9 / 0%)",
        "#0000",
        "#ffffff00",
        "rgba(1,2,3,0.0)",
    ] {
        assert_eq!(color(none), None, "{none}");
    }
    for some in ["rgba(0, 0, 0, 0.4)", "#000f", "rgb(0,0,0)"] {
        assert_eq!(color(some), Some(rgb(0, 0, 0)), "{some}");
    }
    let read = |css: &str| {
        let mut style = Style::default();
        declarations(&mut style, css);
        style
    };
    assert!(read("font-weight:normal").unbold && !read("font-weight:700").unbold);
    assert_eq!(read("mso-list:l0 level2 lfo1").list_level, Some(2));
    assert!(read("mso-list:Ignore").list_mark);
    assert_eq!(read("mso-list:l0 level99 lfo1"), Style::default());
}

/// A table's lines.
#[test]
fn a_border_is_one_when_it_is_drawn() {
    for (css, drawn) in [
        ("border:1px solid #808080", true),
        ("border:solid windowtext 1.0pt", true),
        ("border:none;border-left:solid red 1pt", true),
        ("border:solid black 1pt;border-top:none", true),
        ("border:0 solid red", false),
        ("border:0px solid red", false),
        ("border:none", false),
        ("border-collapse:collapse", false),
    ] {
        let mut style = Style::default();
        declarations(&mut style, css);
        assert_eq!(style.edges.any(), drawn, "{css}");
    }
}

#[test]
fn each_edge_has_its_own_line() {
    use super::Edges;
    let edges = |css: &str| {
        let mut style = Style::default();
        declarations(&mut style, css);
        style.edges
    };
    let left_off = Edges::ALL.with(Edges::LEFT, false);
    // Word's second cell of a row, Excel's dotted and hair lines.
    assert_eq!(
        edges("border:solid windowtext 1.0pt;border-left:none"),
        left_off
    );
    assert_eq!(edges("border:.5pt hairline windowtext"), Edges::ALL);
    assert_eq!(edges("border-style:solid none"), {
        Edges::TOP.with(Edges::BOTTOM, true)
    });
    assert_eq!(edges("border-style:solid solid solid none"), left_off);
    assert_eq!(edges("border-bottom:1.5pt dot-dash red"), Edges::BOTTOM);
    assert!(edges("border-style:").has(Edges::NONE) && !edges("border-style:").any());
    let mut style = Style::default();
    declarations(&mut style, "mso-ignore:padding");
    assert!(!style.unmerged);
    declarations(&mut style, "mso-ignore:colspan");
    assert!(style.unmerged);
}

#[test]
fn only_super_and_sub_raise_text() {
    use super::Script;
    let script = |css: &str| {
        let mut style = Style::default();
        declarations(&mut style, css);
        style.script
    };
    assert_eq!(script("vertical-align:super"), Some(Script::Super));
    assert_eq!(script("VERTICAL-ALIGN: Sub"), Some(Script::Sub));
    assert_eq!(script("vertical-align:super;vertical-align:baseline"), None);
    for other in [
        "top",
        "5px",
        "-900%",
        "superb",
        "super sub",
        "url(super)",
        "",
    ] {
        assert_eq!(script(&format!("vertical-align:{other}")), None, "{other}");
    }
}
