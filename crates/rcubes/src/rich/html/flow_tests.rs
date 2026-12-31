use super::{LineHeight, ListStyle, Space, TextSize, apply, fonts, list_style, space, text_size};
use crate::rich::doc::Color;
use crate::rich::html::css::{Style, declarations};

fn layout(css: &str) -> super::Layout {
    let mut style = Style::default();
    declarations(&mut style, css);
    *style.layout.expect("a layout")
}

#[test]
fn units_are_pixels() {
    assert_eq!(space("1cm"), Some(Space::Px(3_780)));
    assert_eq!(space("-18.0pt"), Some(Space::Px(-2_400)));
    assert_eq!(space("0"), Some(Space::Px(0)));
    assert_eq!(space("1.5em"), Some(Space::Em(150)));
    assert_eq!(space("1e9px"), None, "no number of CSS we read");
    assert_eq!(space("99999999px"), Some(Space::Px(100_000)));
    for bad in ["", "px", "calc(1px)", "nan", "inf", "--1px"] {
        assert_eq!(space(bad), None, "{bad}");
    }
}

#[test]
fn sides_spread_as_in_css() {
    let px = |n| Some(Space::Px(n * 100));
    let found = layout("margin: 1px 2px 3px; margin-left: 9px; padding: 4px 5px");
    assert_eq!(found.margin, [px(1), px(2), px(3), px(9)]);
    assert_eq!(found.padding, [px(4), px(5), px(4), px(5)]);
    assert_eq!(layout("padding: 4px; padding-top: -3px").padding[0], px(4));
    assert_eq!(layout("margin:0 auto").margin[1], Some(Space::Auto));
}

#[test]
fn text_and_lines() {
    assert_eq!(text_size("120%"), Some(TextSize::Em(120)));
    assert_eq!(text_size("11.0pt"), Some(TextSize::Px(1_467)));
    assert_eq!(
        layout("line-height:107%").line_height,
        Some(LineHeight::Times(107))
    );
    assert_eq!(
        layout("line-height:1.5").line_height,
        Some(LineHeight::Times(150))
    );
    let font = layout("font: italic 700 11pt/1.5 'Segoe UI', Arial");
    assert_eq!(font.size, Some(TextSize::Px(1_467)));
    assert_eq!(font.line_height, Some(LineHeight::Times(150)));
    assert_eq!(font.fonts.as_deref(), Some("segoe ui,arial"));
    assert_eq!(fonts("'a;b', Arial").as_deref(), Some("arial"));
    assert_eq!(list_style("lower-roman"), Some(ListStyle::Roman));
}

#[test]
fn borders_have_widths_and_colours() {
    let found = layout("border:solid windowtext 1.0pt; border-left: 3px solid rgb(1, 2, 3)");
    assert_eq!(found.line, [Some(1), Some(1), Some(1), Some(3)]);
    assert_eq!(found.line_color[3], Some(Color { r: 1, g: 2, b: 3 }));
    assert_eq!(found.line_color[0], Some(Color { r: 0, g: 0, b: 0 }));
}

#[test]
fn what_is_no_place_takes_no_room() {
    let mut none = None;
    apply(&mut none, "position", "fixed");
    apply(&mut none, "z-index", "9");
    assert!(none.is_none());
}
