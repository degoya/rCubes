//! Reads the code of a program for what no window shows: controls without the keyboard, fields
//! without a label and fixed colours.
//!
//! It is no compiler. It knows the shapes that rustfmt writes and iced's own names, so it does not
//! see a control under another name, behind a macro of the program, or a wrapper that another
//! function puts around. It is a floor, not a proof.
//!
//! An exception stands in the code with its reason, on the line or in the comment right above it:
//!
//! ```text
//! // no-keyboard: closes the menu, Esc does the same
//! // no-label: the question above it is the label
//! // fixed-colour: the paper is white in every theme
//! ```
//!
//! In a comment `//!` it holds for the whole file.

mod code;
#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};

use code::{Call, Code};

/// Controls of iced that cannot get the focus by themselves.
const CONTROLS: &[&str] = &[
    "button",
    "Button::new",
    "checkbox",
    "Checkbox::new",
    "toggler",
    "Toggler::new",
    "radio",
    "Radio::new",
    "slider",
    "Slider::new",
    "vertical_slider",
    "VerticalSlider::new",
    "pick_list",
    "PickList::new",
    "mouse_area",
    "MouseArea::new",
];
/// What makes a control of a `mouse_area`.
const PRESSED: &[&str] = &["on_press", "on_double_click", "on_release"];
const FIELDS: &[&str] = &[
    "text_input",
    "TextInput::new",
    "text_editor",
    "TextEditor::new",
    "combo_box",
    "ComboBox::new",
];
const COLOURS: &[&str] = &[
    "Color::new",
    "Color::from_rgb",
    "Color::from_rgba",
    "Color::from_rgb8",
    "Color::from_rgba8",
    "Color::from_linear_rgba",
    "Color::from_packed_rgb8",
    "Color::from_packed_rgba8",
];
/// So many lines above a field its label may stand.
const ABOVE: usize = 3;

/// The names that a program uses.
///
/// A name is a function or a type, with as much of its path as is needed: `focus::ring`, or `Stop`
/// for everything `Stop::…(` makes. With a dot, `.stop`, it is a method called on the control.
#[derive(Default)]
pub struct Rules<'a> {
    /// What gives a control the keyboard and is put around it.
    pub stops: &'a [&'a str],
    /// What draws the label of a field: around it, or at most three lines above it.
    pub labels: &'a [&'a str],
    /// What makes a fixed colour, besides iced's `Color`.
    pub colours: &'a [&'a str],
}

/// Checks all Rust files in `folder` and below. Each finding begins with file and line.
///
/// Tests are left out: `tests.rs`, `*_tests.rs`, folders named `tests` and what stands below
/// `#[cfg(test)]`. A folder without sources is a finding, too.
pub fn check(folder: &Path, rules: &Rules<'_>) -> Vec<String> {
    let mut files = Vec::new();
    let mut found = Vec::new();
    if let Err(error) = sources(folder, &mut files) {
        found.push(error);
    }
    if files.is_empty() {
        found.push(format!("{}: no Rust files here", folder.display()));
    }
    files.sort();
    for file in files {
        match fs::read_to_string(&file) {
            Ok(source) => {
                for (line, what) in read(&source, rules) {
                    found.push(format!("{}:{line}: {what}", file.display()));
                }
            }
            Err(error) => found.push(format!("{}: {error}", file.display())),
        }
    }
    found
}

fn sources(folder: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let wrong = |error| format!("{}: {error}", folder.display());
    for entry in fs::read_dir(folder).map_err(wrong)? {
        let path = entry.map_err(wrong)?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_dir() {
            if name != "tests" {
                sources(&path, files)?;
            }
        } else if name.ends_with(".rs") && name != "tests.rs" && !name.ends_with("_tests.rs") {
            files.push(path);
        }
    }
    Ok(())
}

/// Line and finding.
fn read(source: &str, rules: &Rules<'_>) -> Vec<(usize, String)> {
    let code = Code::new(source);
    let mut found = Vec::new();
    let mut report = |at: usize, marker: &str, what: &str| {
        let line = code.line(at);
        match reason(source, line, marker) {
            Some("") => found.push((line, format!("`{marker}` needs a reason"))),
            Some(_) => {}
            None => found.push((line, format!("{what}, or say why not with `// {marker} …`"))),
        }
    };
    for call in &code.calls {
        let name = &call.path;
        if is_from_iced(call, CONTROLS) && is_control(&code, call) && !has_stop(&code, call, rules)
        {
            let what = format!("`{name}` cannot be reached with the keyboard, wrap it");
            report(call.at, "no-keyboard:", &what);
        }
        if is_from_iced(call, FIELDS) && !has_label(&code, call, rules) {
            let what = format!("`{name}` has no label, a placeholder is none");
            report(call.at, "no-label:", &what);
        }
        if !call.method && (any(call, COLOURS) || any(call, rules.colours)) {
            let what = format!("`{name}` is a fixed colour, take one of the theme");
            report(call.at, "fixed-colour:", &what);
        }
    }
    for (at, name) in code.colours() {
        let what = format!("`{name}` is a fixed colour, take one of the theme");
        report(at, "fixed-colour:", &what);
    }
    found.sort();
    found
}

/// What stands behind the marker, on the line, in the comment right above, or for the whole file.
fn reason<'a>(source: &'a str, line: usize, marker: &str) -> Option<&'a str> {
    let after = |text: &'a str| {
        let (_, comment) = text.split_once("//")?;
        Some(comment.split_once(marker)?.1.trim())
    };
    let lines: Vec<&str> = source.lines().collect();
    let is_comment = |line: &&&str| line.trim_start().starts_with("//");
    let above = lines[..line - 1].iter().rev().take_while(is_comment);
    let whole = lines.iter().filter(|line| line.starts_with("//!"));
    let mut places = lines[line - 1..line].iter().chain(above).chain(whole);
    places.find_map(|text| after(text))
}

fn any(call: &Call, names: &[&str]) -> bool {
    names.iter().any(|name| call.is(name))
}

/// Not `focus::button(`, which belongs to somebody else.
fn is_from_iced(call: &Call, names: &[&str]) -> bool {
    let of_iced = |name: &&str| {
        let Some(before) = call.path.strip_suffix(*name) else {
            return false;
        };
        // `button::Button::new(` names the module, too.
        before.is_empty()
            || before == "iced_widget::"
            || before == "widget::"
            || before.ends_with("::widget::")
            // `look::Button::new(` only says how one looks.
            || (name.contains("::") && before.ends_with("::") && !before.ends_with("look::"))
    };
    !call.method && names.iter().any(of_iced)
}

/// A `mouse_area` that only looks where the pointer is needs no keyboard.
fn is_control(code: &Code, call: &Call) -> bool {
    let is_area = call.path.ends_with("mouse_area") || call.path.ends_with("MouseArea::new");
    let pressed = |at| {
        code.chain(at)
            .any(|call| PRESSED.contains(&call.path.as_str()))
    };
    !is_area || pressed(call.at) || code.uses(call.at).into_iter().any(pressed)
}

fn has_stop(code: &Code, call: &Call, rules: &Rules<'_>) -> bool {
    let stopped = |at: usize| {
        code.around(at).any(|around| any(around, rules.stops))
            || code.chain(at).any(|method| any(method, rules.stops))
    };
    stopped(call.at) || code.uses(call.at).into_iter().any(stopped)
}

fn has_label(code: &Code, call: &Call, rules: &Rules<'_>) -> bool {
    let labelled = |at: usize| {
        let line = code.line(at);
        let near = code.calls_between(line.saturating_sub(ABOVE), line);
        near.chain(code.around(at))
            .chain(code.chain(at))
            .any(|other| other.at != call.at && any(other, rules.labels))
    };
    labelled(call.at) || code.uses(call.at).into_iter().any(labelled)
}
