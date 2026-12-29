//! What a key does that is still held when something else gets the focus.

use iced_widget::{column, text};

use super::{NOWHERE, *};
use crate::float::{Entry, Menu, Popover};

/// What is open, and the text and the answers of its field.
#[derive(Default)]
struct App {
    open: &'static str,
    text: String,
    sent: Vec<&'static str>,
}

#[derive(Debug, Clone)]
enum Message {
    Open(&'static str),
    /// Gives the focus to the field of the page.
    Field,
    Text(String),
    Send(&'static str),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Open(what) => app.open = what,
        Message::Field => return iced_runtime::widget::operation::focus("page"),
        Message::Text(text) => app.text = text,
        Message::Send(what) => app.sent.push(what),
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let button = |label: &'static str, message: Message| {
        Stop::button(text(label), label, Some(message)).letter(label.chars().next())
    };
    let field = |name: &'static str| {
        let field = text_input("", &app.text).id(name).on_input(Message::Text);
        Stop::field(field.on_submit(Message::Send(name)), name)
    };
    let entries = (app.open == "menu").then(|| {
        let ask = |label| Entry::new(label, Some(Message::Open("question")));
        vec![ask("Rename").into(), ask("Delete").into()]
    });
    let panel = (app.open == "card").then(|| field("card").into());
    let page = column![
        Menu::new(
            button("edit", Message::Open("menu")),
            "edit",
            entries,
            Message::Open("")
        ),
        Popover::new(
            button("options", Message::Open("card")),
            "options",
            panel,
            Message::Open("")
        ),
        button("ask", Message::Open("question")),
        button("blind", Message::Open("unasked")),
        button("find", Message::Field),
        field("page"),
    ];
    let question = match app.open {
        "question" => Some(Area::new(field("question"), "question")),
        "unasked" => Some(Area::new(field("question"), "question").unasked()),
        _ => None,
    };
    Window::new(stack![page].push(question.map(opaque))).into()
}

/// The button of this name has the focus.
fn on(label: &str) -> Rig<App, Message> {
    let mut rig = Rig::new(App::default(), view, update, (400.0, 400.0));
    while focused(&mut rig) != label {
        rig.named(Named::Tab);
    }
    rig
}

fn key(rig: &mut Rig<App, Message>, key: impl Into<Key>, repeat: bool) {
    let key = key.into();
    let text = match &key {
        Key::Named(Named::Space) => Some(" ".into()),
        Key::Character(text) => Some(text.clone()),
        _ => None,
    };
    rig.send(Event::Keyboard(keyboard::Event::KeyPressed {
        modified_key: key.clone(),
        key,
        physical_key: NOWHERE,
        location: Location::Standard,
        modifiers: Modifiers::empty(),
        text,
        repeat,
    }));
}

/// Presses a key and holds it.
fn hold(rig: &mut Rig<App, Message>, held: impl Into<Key>) {
    let held = held.into();
    key(rig, held.clone(), false);
    for _ in 0..3 {
        key(rig, held.clone(), true);
    }
}

#[test]
fn the_key_that_opened_something_does_not_answer_it() {
    for (label, name) in [("ask", "question"), ("options", "card"), ("find", "page")] {
        for held in [Named::Enter, Named::Space] {
            let mut rig = on(label);
            hold(&mut rig, held);
            assert_eq!(focused(&mut rig), name);
            assert!(rig.app.sent.is_empty(), "{label} {held:?}");
            assert_eq!(rig.app.text, "", "{label} {held:?}");
            // Pressed anew it counts.
            rig.write("a");
            rig.named(Named::Enter);
            assert_eq!(
                (rig.app.text.as_str(), &rig.app.sent[..]),
                ("a", &[name][..])
            );
        }
    }
}

#[test]
fn the_key_that_chose_in_a_menu_does_not_answer_what_opens() {
    for held in [Key::Named(Named::Enter), Key::Character("d".into())] {
        let mut rig = on("edit");
        rig.named(Named::Enter);
        hold(&mut rig, held.clone());
        assert_eq!(rig.app.open, "question");
        assert!(rig.app.sent.is_empty(), "{held:?}");
        assert_eq!(rig.app.text, "", "{held:?}");
    }
}

#[test]
fn the_key_that_opened_a_menu_chooses_nothing_in_it() {
    for held in [Named::Enter, Named::Space] {
        let mut rig = on("edit");
        hold(&mut rig, held);
        assert_eq!(rig.app.open, "menu", "{held:?}");
    }
}

#[test]
fn a_key_that_a_question_ignored_does_not_answer_it_later() {
    let mut rig = on("blind");
    rig.named(Named::Enter);
    key(&mut rig, Key::Named(Named::Enter), false);
    crate::clock::pass(crate::focus::guard::PAUSE);
    key(&mut rig, Key::Named(Named::Enter), true);
    assert!(rig.app.sent.is_empty());
}

#[test]
fn in_a_field_a_held_key_goes_on_writing() {
    for label in ["options", "find"] {
        let mut rig = on(label);
        rig.named(Named::Enter);
        hold(&mut rig, Key::Character("a".into()));
        hold(&mut rig, Named::Space);
        assert_eq!(rig.app.text, "aaaa    ", "{label}");
    }
}
