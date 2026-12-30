use iced_core::widget::operation::TextInput;
use iced_core::{Event, InputMethod, input_method::Purpose, window};

use iced_widget::column;

use super::*;
use crate::input::search;

#[derive(Default)]
struct Find {
    text: String,
    heard: Vec<&'static str>,
    dialog: bool,
    locked: bool,
    /// The password of another account stands at the same place.
    other: bool,
}

#[derive(Debug, Clone)]
enum Said {
    Text(String),
    Heard(&'static str),
}

fn update(find: &mut Find, said: Said) -> Task<Said> {
    match said {
        Said::Text(text) => find.text = text,
        Said::Heard(what) => find.heard.push(what),
    }
    Task::none()
}

type FindRig = Rig<Find, Said>;

fn rig_of(find: Find, view: fn(&Find) -> Element<'_, Said>) -> FindRig {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new(find, view, update, (300.0, 200.0))
}

fn looks(find: &Find) -> Element<'_, Said> {
    let mut field = search("Find", &find.text, "Empty the search").on_submit(Said::Heard("go"));
    if !find.locked {
        field = field.on_input(Said::Text);
    }
    let page = column![field, button("Next", Some(Said::Heard("next")))].spacing(20);
    if find.dialog {
        let dialog = crate::layout::dialog("Ask", page).close("Close", Said::Heard("closed"));
        return Window::new(crate::layout::over(container(""), [dialog])).into();
    }
    Window::new(page).into()
}

fn secret(find: &Find) -> Element<'_, Said> {
    let label = if find.other { "Old" } else { "New" };
    let mut field = field(label, &find.text).reveal("Show the password");
    if !find.locked {
        field = field.on_input(Said::Text);
    }
    let page = column![field, button("Next", Some(Said::Heard("next")))].spacing(20);
    Window::new(page).into()
}

fn typed(text: &str) -> Find {
    Find {
        text: text.to_owned(),
        ..Find::default()
    }
}

fn all(rig: &mut FindRig) -> Vec<(String, bool)> {
    let nodes = nodes(rig).into_iter();
    nodes.map(|node| (node.info.label, node.focused)).collect()
}

fn at(rig: &mut FindRig, label: &str) -> Node {
    let mut nodes = nodes(rig).into_iter();
    let found = nodes.find(|node| node.info.label == label);
    found.unwrap_or_else(|| panic!("no {label}"))
}

#[test]
fn escape_empties_a_search_and_then_leaves_it() {
    let mut rig = rig_of(typed("Mia"), looks);
    rig.named(Named::Tab);
    rig.named(Named::Escape);
    assert_eq!(rig.app.text, "");
    assert!(at(&mut rig, "Find").focused);
    rig.write("Max");
    assert_eq!(rig.app.text, "Max");
    rig.named(Named::Enter);
    assert_eq!(rig.app.heard, ["go"]);
    rig.named(Named::Escape);
    rig.named(Named::Escape);
    assert!(!at(&mut rig, "Find").focused);
}

#[test]
fn in_a_dialog_escape_empties_it_before_it_closes_that() {
    let mut rig = rig_of(
        Find {
            dialog: true,
            ..typed("Mia")
        },
        looks,
    );
    assert!(at(&mut rig, "Find").focused);
    rig.named(Named::Escape);
    assert_eq!((&*rig.app.text, rig.app.heard.len()), ("", 0));
    rig.named(Named::Escape);
    assert_eq!(rig.app.heard, ["closed"]);
}

#[test]
fn the_cross_empties_it_and_the_field_has_the_keyboard() {
    // With the pointer, while nothing has the keyboard.
    let mut rig = rig_of(typed("Mia"), looks);
    let cross = at(&mut rig, "Empty the search");
    assert!(cross.bounds.width >= 24.0 && cross.bounds.height >= 24.0);
    rig.click(cross.bounds.center());
    assert_eq!(rig.app.text, "");
    rig.write("Max");
    assert_eq!(rig.app.text, "Max");
    // With the keyboard, on the cross itself.
    rig.named(Named::Tab);
    assert!(at(&mut rig, "Empty the search").focused);
    rig.named(Named::Space);
    assert_eq!(rig.app.text, "");
    rig.write("Eva");
    assert_eq!(rig.app.text, "Eva");
}

#[test]
fn a_finger_on_the_cross_empties_it() {
    use iced_core::touch::{self, Finger};
    let mut rig = rig_of(typed("Mia"), looks);
    let position = at(&mut rig, "Empty the search").bounds.center();
    let id = Finger(1);
    rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
    rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(rig.app.text, "");
    assert!(at(&mut rig, "Find").focused);
}

#[test]
fn an_empty_and_a_disabled_search_have_no_cross() {
    let mut rig = rig_of(typed(""), looks);
    assert_eq!(all(&mut rig).len(), 2);
    rig.app = Find {
        locked: true,
        ..typed("Mia")
    };
    rig.frame();
    assert_eq!(all(&mut rig).len(), 2);
}

/// What stands in the field, dots or letters.
fn drawn(rig: &mut FindRig) -> String {
    struct Read(String);
    impl Operation for Read {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
            visit(self);
        }
        fn text_input(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn TextInput) {
            state.text().clone_into(&mut self.0);
        }
    }
    let mut read = Read(String::new());
    rig.operate(&mut read);
    assert_eq!(read.0.chars().count(), rig.app.text.chars().count());
    read.0
}

fn shown(rig: &mut FindRig) -> bool {
    let clear = drawn(rig).contains("tiger");
    let button = at(rig, "Show the password").info.state;
    assert_eq!(button.checked, Some(clear), "the button says so, too");
    let told = format!("{:?}", nodes(rig));
    assert!(!told.contains("tiger"), "never: {told}");
    clear
}

#[test]
fn a_password_is_shown_as_long_as_somebody_is_in_it() {
    let mut rig = rig_of(typed("tiger"), secret);
    assert!(!shown(&mut rig));
    // A click brings the keyboard along, or nothing would hide it again.
    let eye = at(&mut rig, "Show the password").bounds;
    assert!(eye.width >= 24.0 && eye.height >= 24.0);
    rig.click(eye.center());
    assert!(shown(&mut rig) && at(&mut rig, "New").focused);
    rig.write("s");
    assert_eq!(rig.app.text, "tigers");
    assert!(shown(&mut rig), "also while somebody writes");
    rig.click(eye.center());
    assert!(!shown(&mut rig) && at(&mut rig, "New").focused);

    // The keyboard goes from the field to the button and back.
    rig.named(Named::Tab);
    rig.named(Named::Space);
    assert!(shown(&mut rig) && at(&mut rig, "Show the password").focused);
    rig.press(
        Key::Named(Named::Tab),
        iced_core::keyboard::Modifiers::SHIFT,
    );
    assert!(shown(&mut rig) && at(&mut rig, "New").focused);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert!(at(&mut rig, "Next").focused && !shown(&mut rig));
}

#[test]
fn a_shown_password_hides_by_itself() {
    let open = || {
        let mut rig = rig_of(typed("tiger"), secret);
        let eye = at(&mut rig, "Show the password").bounds.center();
        rig.click(eye);
        assert!(shown(&mut rig));
        rig
    };
    let mut rig = open();
    rig.send(Event::Window(window::Event::Unfocused));
    assert!(!shown(&mut rig), "another window");
    rig.send(Event::Window(window::Event::Focused));
    assert!(!shown(&mut rig), "and it stays hidden");

    let mut rig = open();
    let next = at(&mut rig, "Next").bounds.center();
    rig.click(next);
    assert!(!shown(&mut rig), "a click elsewhere");
    assert_eq!(rig.app.heard, ["next"]);

    let mut rig = open();
    rig.named(Named::Escape);
    assert!(!shown(&mut rig), "Escape");

    let mut rig = open();
    rig.app.other = true;
    rig.frame();
    assert!(!shown(&mut rig), "another field at this place");

    let mut rig = open();
    rig.app.locked = true;
    rig.frame();
    assert!(!drawn(&mut rig).contains("tiger"), "a disabled one");
}

#[test]
fn no_keyboard_learns_a_shown_password() {
    let mut rig = rig_of(typed("tiger"), secret);
    let eye = at(&mut rig, "Show the password").bounds.center();
    rig.click(eye);
    assert!(shown(&mut rig));
    let InputMethod::Enabled { purpose, .. } = rig.input_method() else {
        panic!("somebody writes");
    };
    assert_eq!(purpose, Purpose::Secure);
}
