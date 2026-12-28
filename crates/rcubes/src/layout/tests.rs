use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::{Event, Length, Point, mouse};
use iced_runtime::Task;
use iced_widget::{column, container, scrollable, space, text, text_input};
use rcubes_test::{Element, Rig, load_font};

use super::*;
use crate::access::{self, Node, Role};
use crate::focus::Window;
use crate::input::{button, field};

mod pages;

/// What lies over the page.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Open {
    Save,
    Delete,
    Name,
    Long,
    Unasked,
}

#[derive(Default)]
struct App {
    open: Vec<Open>,
    name: String,
    file: String,
    /// What was sent, and the keys that came to the program.
    sent: Vec<&'static str>,
    keys: Vec<Named>,
}

#[derive(Debug, Clone)]
enum Message {
    Did(&'static str),
    Name(String),
    File(String),
    Key(Named),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Did(what) => {
            app.open.pop();
            app.sent.push(what);
        }
        Message::Name(name) => app.name = name,
        Message::File(file) => app.file = file,
        Message::Key(key) => app.keys.push(key),
    }
    Task::none()
}

fn unused(event: &Event) -> Option<Message> {
    match event {
        Event::Keyboard(iced_core::keyboard::Event::KeyPressed {
            key: Key::Named(key),
            ..
        }) => Some(Message::Key(*key)),
        _ => None,
    }
}

fn shown(app: &App, open: Open) -> Dialog<'_, Message> {
    let did = |what| Some(Message::Did(what));
    let buttons = Buttons::new().cancel("Cancel", Message::Did("cancel"));
    match open {
        Open::Save => question("Save the letter?", "It was changed.")
            .buttons(
                buttons
                    .apart("Help", did("help"))
                    .other("Don't save", did("lose"))
                    .accept("Save", did("save")),
            )
            .close("Close", Message::Did("close")),
        Open::Delete => question("Delete the folder?", "It is gone then.")
            .buttons(buttons.danger("Delete", did("delete"))),
        Open::Name => {
            let name = field("File", &app.file).on_input(Message::File);
            dialog("Rename", name)
                .buttons(buttons.accept("Rename it", None))
                .close("Close", Message::Did("close"))
        }
        Open::Long => {
            let lines = (0..60)
                .map(|line| format!("Line {line}"))
                .collect::<Vec<_>>();
            question("Read this", lines.join("\n")).buttons(buttons.accept("Agree", did("agree")))
        }
        Open::Unasked => question("Overwrite it?", "There is one already.")
            .buttons(buttons.accept("Overwrite", did("overwrite")))
            .unasked(),
    }
}

fn view(app: &App) -> Element<'_, Message> {
    let page = column![
        text_input("", &app.name).id("name").on_input(Message::Name),
        button("Below", Some(Message::Did("below"))),
        space().height(1000),
        "The end",
    ];
    let page = scrollable(page).width(Length::Fill).height(Length::Fill);
    Window::new(over(page, app.open.iter().map(|open| shown(app, *open)))).into()
}

const WINDOW: (f32, f32) = (640.0, 400.0);

fn rig(open: &[Open]) -> Rig<App, Message> {
    load_font(crate::icon::FONT);
    let app = App {
        open: open.to_vec(),
        ..App::default()
    };
    Rig::new(app, view, update, WINDOW).unused(unused)
}

fn nodes<App, Message: Send + 'static>(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn focused<App, Message: Send + 'static>(rig: &mut Rig<App, Message>) -> String {
    let mut focused = nodes(rig).into_iter().filter(|node| node.focused);
    let label = focused.next().map(|node| node.info.label);
    assert!(focused.next().is_none(), "only one has the focus");
    label.unwrap_or_default()
}

fn seen<App, Message: Send + 'static>(rig: &mut Rig<App, Message>, words: &str) -> bool {
    rig.texts().iter().any(|(text, _)| text == words)
}

/// Until a dialog takes clicks. It reads the real clock.
fn wait() {
    std::thread::sleep(std::time::Duration::from_millis(450));
}

fn left(rig: &mut Rig<App, Message>, label: &str) -> f32 {
    let node = nodes(rig).into_iter().find(|node| node.info.label == label);
    node.expect(label).bounds.x
}

#[test]
fn the_page_keeps_its_scrolling_its_caret_and_its_words() {
    let mut rig = rig(&[]);
    rig.click(Point::new(50.0, 10.0));
    rig.write("Mia");
    rig.named(Named::ArrowLeft);
    rig.wheel(Point::new(300.0, 300.0), -100.0);
    assert!(seen(&mut rig, "The end"));

    rig.app.open.push(Open::Save);
    rig.frame();
    assert!(seen(&mut rig, "The end"), "still scrolled");
    // Neither letters nor the wheel reach it, nor a click.
    rig.write("xy");
    rig.wheel(Point::new(20.0, 200.0), 100.0);
    rig.click(Point::new(20.0, 20.0));
    rig.write("z");
    assert!(seen(&mut rig, "The end"));
    assert_eq!((rig.app.name.as_str(), rig.app.sent.len()), ("Mia", 0));

    rig.named(Named::Escape);
    assert_eq!(rig.app.sent, ["close"]);
    rig.write("l");
    assert_eq!(rig.app.name, "Mila", "the caret is where it was");
}

/// Whoever clicks twice on "Delete …" has the red button of the question under the second click.
#[test]
fn the_second_click_of_a_double_click_answers_nothing() {
    // On a busy computer a round may take longer than the dialog waits, and then says nothing.
    let quick = (0..50).any(|_| {
        let begun = std::time::Instant::now();
        let mut rig = rig(&[Open::Delete]);
        let at = nodes(&mut rig)
            .into_iter()
            .find(|node| node.info.label == "Delete")
            .unwrap()
            .bounds
            .center();
        rig.click(at);
        let id = iced_core::touch::Finger(0);
        use iced_core::touch::Event::{FingerLifted, FingerPressed};
        rig.send(Event::Touch(FingerPressed { id, position: at }));
        rig.send(Event::Touch(FingerLifted { id, position: at }));
        if begun.elapsed() >= crate::focus::PAUSE {
            return false;
        }
        assert!(rig.app.sent.is_empty(), "{:?}", rig.app.sent);
        wait();
        rig.click(at);
        assert_eq!(rig.app.sent, ["delete"]);
        true
    });
    assert!(quick, "never in time");
}

#[test]
fn the_pointer_does_not_reach_the_page() {
    let mut rig = rig(&[Open::Save]);
    let below = nodes(&mut rig)
        .into_iter()
        .find(|node| node.info.label == "Below")
        .unwrap();
    rig.click(below.bounds.center());
    rig.hold(below.bounds.center(), mouse::Button::Right);
    let at = below.bounds.center();
    let id = iced_core::touch::Finger(0);
    use iced_core::touch::Event::{FingerLifted, FingerPressed};
    rig.send(Event::Touch(FingerPressed { id, position: at }));
    rig.send(Event::Touch(FingerLifted { id, position: at }));
    assert_eq!(rig.app.sent.len(), 0);
}

#[test]
fn keys_that_the_dialog_does_not_use_go_nowhere() {
    let mut rig = rig(&[Open::Save]);
    for key in [Named::Delete, Named::F5, Named::ArrowUp, Named::PageDown] {
        rig.named(key);
    }
    rig.press(Key::Character("s".into()), Modifiers::CTRL);
    assert_eq!(rig.app.keys, []);
    rig.named(Named::Escape);
    rig.named(Named::F5);
    assert_eq!(rig.app.keys, [Named::F5]);
}

#[test]
fn escape_and_the_cross_leave_it() {
    let mut rig = rig(&[Open::Delete]);
    rig.named(Named::Escape);
    assert_eq!(rig.app.sent, ["cancel"], "without a cross it is Cancel");
    rig.app.open = vec![Open::Delete, Open::Name];
    rig.frame();
    assert_eq!(focused(&mut rig), "File");
    rig.named(Named::Escape);
    assert_eq!(rig.app.sent, ["cancel", "close"], "out of a field at once");
    assert_eq!(rig.app.open, [Open::Delete], "only the one on top");
    rig.app.open = vec![Open::Name];
    rig.frame();
    let cross = nodes(&mut rig)
        .into_iter()
        .find(|node| node.info.label == "Close");
    wait();
    rig.click(cross.unwrap().bounds.center());
    assert_eq!(rig.app.open, []);
}

#[test]
fn the_focus_begins_where_it_belongs() {
    for (open, label) in [
        (Open::Save, "Save"),
        (Open::Delete, "Cancel"),
        (Open::Name, "File"),
    ] {
        let mut rig = rig(&[open]);
        assert_eq!(focused(&mut rig), label);
    }
}

#[test]
fn the_buttons_stand_as_in_windows_and_the_arrows_follow() {
    let mut rig = rig(&[Open::Save]);
    let order = ["Help", "Save", "Don't save", "Cancel"].map(|label| left(&mut rig, label));
    assert!(order.is_sorted(), "{order:?}");
    let mut go = |key| {
        rig.named(key);
        focused(&mut rig)
    };
    let right = [(); 4].map(|()| go(Named::ArrowRight));
    assert_eq!(right, ["Don't save", "Cancel", "Help", "Save"]);
    assert_eq!(go(Named::ArrowLeft), "Help");
    assert_eq!(go(Named::Tab), "Close", "the cross comes last");
    assert_eq!(go(Named::ArrowLeft), "Close", "it stands in no row");
    assert_eq!(go(Named::Tab), "Save");
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent, ["save"]);
}

#[test]
fn after_a_click_beside_everything_an_arrow_leads_to_the_safe_answer() {
    let mut rig = rig(&[Open::Delete]);
    wait();
    rig.click(Point::new(5.0, 5.0));
    assert_eq!(focused(&mut rig), "");
    rig.named(Named::ArrowLeft);
    assert_eq!(focused(&mut rig), "Cancel");
    rig.named(Named::ArrowLeft);
    assert_eq!(focused(&mut rig), "Delete");
}

#[test]
fn a_field_keeps_its_arrows() {
    let mut rig = rig(&[Open::Name]);
    rig.write("ac");
    rig.named(Named::ArrowLeft);
    rig.write("b");
    assert_eq!(focused(&mut rig), "File");
    assert_eq!(rig.app.file, "abc");
}

#[test]
fn title_and_buttons_stay_in_a_low_window() {
    let mut rig = rig(&[Open::Long]);
    // 1280 x 800 dots at 100, 150 and 200 percent, and a very low one.
    for size in [
        (1280.0, 800.0),
        (853.0, 533.0),
        (640.0, 400.0),
        (640.0, 220.0),
    ] {
        rig.resize(size);
        for words in ["Read this", "Agree", "Cancel"] {
            assert!(seen(&mut rig, words), "{words} at {size:?}");
        }
        for node in nodes(&mut rig) {
            if ["Agree", "Cancel", "Read this"].contains(&&*node.info.label) {
                let Point { x, y } = node.bounds.position();
                let end = (x + node.bounds.width, y + node.bounds.height);
                assert!(x >= 0.0 && y >= 0.0, "{node:?}");
                assert!(end.0 <= size.0 && end.1 <= size.1, "{node:?}");
            }
        }
    }
}

#[test]
fn the_keys_scroll_what_does_not_fit() {
    let mut rig = rig(&[Open::Long]);
    let theme = crate::theme::Colors::LIGHT.theme("light");
    let mut last = rig.picture(&theme, 1.0).1;
    for (key, moves) in [
        (Named::PageUp, false),
        (Named::ArrowDown, true),
        (Named::PageDown, true),
        (Named::ArrowUp, true),
    ] {
        rig.named(key);
        let now = rig.picture(&theme, 1.0).1;
        assert_eq!(now != last, moves, "{key:?}");
        last = now;
    }
    assert_eq!(focused(&mut rig), "Agree", "the focus stays");
}

#[test]
fn a_question_that_nobody_expected_ignores_blind_keys() {
    let mut rig = rig(&[]);
    rig.app.open.push(Open::Unasked);
    rig.frame();
    for key in [Named::Enter, Named::ArrowRight, Named::Space, Named::Tab] {
        rig.named(key);
    }
    assert_eq!(
        (rig.app.sent.len(), focused(&mut rig)),
        (0, "Overwrite".into())
    );
    rig.named(Named::Escape);
    assert_eq!(rig.app.sent, ["cancel"]);
}

#[test]
fn a_dialog_says_what_it_is() {
    let mut rig = rig(&[Open::Delete]);
    let node = nodes(&mut rig)
        .into_iter()
        .find(|node| node.info.role == Role::Dialog)
        .unwrap();
    assert_eq!(node.info.label, "Delete the folder?");
    assert_eq!(node.info.description.as_deref(), Some("It is gone then."));
}

#[test]
fn a_dialog_at_rest_draws_nothing() {
    for open in [Open::Save, Open::Long, Open::Unasked] {
        assert_eq!(rig(&[open]).restless(), None);
    }
}

#[test]
fn a_row_of_buttons_wraps_and_the_arrows_know_its_lines() {
    fn view(_: &App) -> Element<'_, Message> {
        let did = |what| Some(Message::Did(what));
        let buttons = Buttons::new()
            .accept("Replace all", did("all"))
            .other("Skip this one", did("skip"))
            .cancel("Cancel", Message::Did("cancel"));
        let page = column![text("Three"), container(buttons).width(200)];
        Window::new(page).into()
    }
    let mut rig = Rig::new(App::default(), view, update, WINDOW);
    let places: Vec<_> = nodes(&mut rig).iter().map(|node| node.bounds).collect();
    assert!(places[1].y > places[0].y, "{places:?}");
    let end = places[2].x + places[2].width;
    assert!((end - 200.0).abs() < 0.5, "at the right: {places:?}");
    rig.named(Named::ArrowDown);
    assert_eq!(
        focused(&mut rig),
        "",
        "no dialog, so nothing begins by itself"
    );
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    assert_eq!(focused(&mut rig), "Cancel", "the one below");
    rig.named(Named::ArrowUp);
    assert_eq!(focused(&mut rig), "Replace all");
}
