//! Each fault once on purpose, and the ways to put it right.

use super::*;

const RULES: Rules<'_> = Rules {
    stops: &["Stop", "focus::ring", ".stop"],
    labels: &["caption", "captioned"],
    colours: &["Rgb"],
};

#[track_caller]
fn only(source: &str, line: usize, wanted: &str) {
    let found = read(source, &RULES);
    assert!(
        found.len() == 1 && found[0].0 == line && found[0].1.contains(wanted),
        "wanted {wanted:?} in line {line} of {source}, found {found:?}"
    );
}

#[track_caller]
fn none(source: &str) {
    assert_eq!(read(source, &RULES), [], "{source}");
}

#[test]
fn a_control_needs_a_stop() {
    for call in [
        "button(a)",
        "widget::checkbox(on)",
        "iced::widget::slider(r, 1, m)",
        "radio(a, b, c, d)",
        "button::Button::new(a)",
    ] {
        only(&format!("fn a() {{\n    {call}.into()\n}}"), 2, "keyboard");
    }
    // Two buttons, and only one of them has a stop.
    only("column![Stop::new(button(a)),\nbutton(b)]", 2, "keyboard");
    // What is around the row does not reach its buttons.
    only("focus::ring(row![\nbutton(a)])", 2, "keyboard");
    only("// Stop::new(\nbutton(a)", 2, "keyboard");
}

#[test]
fn a_stop_in_each_shape() {
    none("Stop::toggle(checkbox(on).label(l), id)");
    none("rcubes::focus::ring(container(button(a)))");
    none("button(a).padding(4).stop(id)");
    none("{ let face = button(a)\n.padding(4);\nif x { y() }\nStop::new(face) }");
    // Only how a control looks, from `rcubes::look`.
    none("look::Button::new(style).padding(4)");
    // Names of others, a style and a function of the program.
    none("focus::button(a); x.button(b); my_button(c); button::primary; fn button(a: u8) {}");
}

#[test]
fn only_a_pressed_area_is_a_control() {
    none("mouse_area(row).on_enter(over)");
    none("mouse_area(captioned(x.on_press(y)))");
    only("mouse_area(row)\n.on_press(m)", 1, "keyboard");
    let bound = "{ let area = mouse_area(row);\narea.on_press(m) }";
    only(bound, 1, "keyboard");
}

#[test]
fn a_field_needs_a_label() {
    let placeholder = "fn a() {\n    column![text(help), text_input(\"Password\", v)]\n}";
    only(placeholder, 2, "label");
    only("fn a() { text_editor(content) }", 1, "label");
    // Too far away.
    only("caption(a);\n;\n;\n;\ntext_input(p, v)", 5, "label");
    none("captioned(l, text_input(p, v))");
    none("row![\ncaption(l),\ntext_input(p, v)]");
    none("{ let field = text_input(p, v);\n;\n;\n;\n;\ncaptioned(l, field) }");
}

#[test]
fn a_colour_comes_from_the_theme() {
    only("x(Color::from_rgb8(1, 2, 3))", 1, "colour");
    only("iced::Color::WHITE", 1, "colour");
    only("color!(0xff0000)", 1, "colour");
    let written = "let a =\nColor { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };";
    only(written, 2, "colour");
    only("Rgb([1, 2, 3])", 1, "colour");
    none("Color::TRANSPARENT; Color { a: 0.5, ..other }; fn a() -> Color { b }");
}

#[test]
fn an_exception_needs_its_reason() {
    none("// no-keyboard: Esc closes it, too\nbutton(a)");
    none("button(a) // no-keyboard: Esc closes it, too");
    none("// no-label: the question above\n// is the label\ntext_input(p, v)");
    none("//! Colours. fixed-colour: this is the theme\n\nRgb(a); Rgb(b)");
    only("// no-keyboard:\nbutton(a)", 2, "needs a reason");
    // The reason for something else, and one that is too far away.
    only("// no-label: x\nbutton(a)", 2, "keyboard");
    only("// no-keyboard: x\nb();\nbutton(a)", 3, "keyboard");
}

#[test]
fn a_folder_is_read_with_file_and_line() {
    let folder = std::env::temp_dir().join(format!("rcubes-lint-{}", std::process::id()));
    fs::create_dir_all(folder.join("page/tests")).expect("a folder");
    let broken = "fn a() {\n    button(b)\n}\n";
    for file in [
        "page/view.rs",
        "page/view_tests.rs",
        "page/tests/more.rs",
        "note.txt",
    ] {
        fs::write(folder.join(file), broken).expect("a file");
    }
    let found = check(&folder, &RULES);
    let nowhere = check(&folder.join("none"), &RULES);
    fs::remove_dir_all(&folder).expect("removed");
    let start = format!("{}:2: ", folder.join("page").join("view.rs").display());
    assert!(
        found.len() == 1 && found[0].starts_with(&start),
        "{found:?}"
    );
    assert!(nowhere[1].contains("no Rust files"), "{nowhere:?}");
}
