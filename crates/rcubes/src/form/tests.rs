use iced_core::keyboard::key::Named;
use iced_core::mouse::Button;
use iced_core::{Length, Point, window};
use iced_runtime::Task;
use iced_widget::{column, scrollable, space};
use rcubes_test::{Element, Rig};

use super::{Form, Submit};
use crate::access::{self, Node};
use crate::float::Select;
use crate::focus::Window;
use crate::input::{button, checkbox, field};

#[derive(Debug, Clone, Default, PartialEq)]
struct Data {
    name: String,
    first: String,
    again: String,
    agreed: bool,
    kind: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Name,
    First,
    Again,
    Agreed,
    Kind,
}

const NO_NAME: &str = "Enter a name.";
const SHORT: &str = "Three letters at least.";
const DIFFERS: &str = "This is not the same.";
const NOT_AGREED: &str = "Agree first.";
const NO_KIND: &str = "Choose a kind.";

fn rules(data: &Data) -> [(Key, Option<&'static str>); 5] {
    [
        (Key::Name, data.name.is_empty().then_some(NO_NAME)),
        (Key::Name, (data.name.len() < 3).then_some(SHORT)),
        (Key::Again, (data.first != data.again).then_some(DIFFERS)),
        (Key::Agreed, (!data.agreed).then_some(NOT_AGREED)),
        (Key::Kind, data.kind.is_none().then_some(NO_KIND)),
    ]
}

fn good() -> Data {
    Data {
        name: "Ada".to_owned(),
        agreed: true,
        kind: Some("one"),
        ..Data::default()
    }
}

const NOTHING: Option<&str> = None;

#[test]
fn nothing_is_said_before_somebody_leaves_the_field() {
    let mut data = Data::default();
    let mut form = Form::new(data.clone());
    assert_eq!(form.error(&Key::Name), None);
    data.name = "A".to_owned();
    form.changed(&Key::Name, rules(&data));
    assert_eq!(form.error(&Key::Name), None, "with the first letter");
    form.left(&Key::Name, rules(&data));
    assert_eq!(form.error(&Key::Name), Some(SHORT));
    assert_eq!(form.error(&Key::Agreed), None, "nobody was there");
}

#[test]
fn it_goes_with_the_letter_that_makes_it_right() {
    let mut data = Data::default();
    let mut form = Form::new(data.clone());
    form.left(&Key::Name, rules(&data));
    assert_eq!(form.error(&Key::Name), Some(NO_NAME), "the first rule");
    data.name = "Ad".to_owned();
    form.changed(&Key::Name, rules(&data));
    assert_eq!(form.error(&Key::Name), Some(SHORT), "still wrong");
    data.name = "Ada".to_owned();
    form.changed(&Key::Name, rules(&data));
    assert_eq!(form.error(&Key::Name), None);
    // Somebody writes in it, so it waits again.
    data.name.clear();
    form.changed(&Key::Name, rules(&data));
    assert_eq!(form.error(&Key::Name), None);
    form.left(&Key::Name, rules(&data));
    assert_eq!(form.error(&Key::Name), Some(NO_NAME));
}

#[test]
fn a_rule_over_two_fields_is_looked_at_with_both() {
    let mut data = good();
    let mut form = Form::new(data.clone());
    form.left(&Key::Again, rules(&data));
    data.first = "secret".to_owned();
    form.changed(&Key::First, rules(&data));
    assert_eq!(form.error(&Key::Again), None, "while somebody types");
    form.left(&Key::First, rules(&data));
    assert_eq!(form.error(&Key::Again), Some(DIFFERS));
    data.first.clear();
    form.changed(&Key::First, rules(&data));
    assert_eq!(form.error(&Key::Again), None);
}

#[test]
fn sending_says_all_and_names_the_first() {
    let mut data = Data {
        first: "secret".to_owned(),
        ..good()
    };
    data.agreed = false;
    let mut form = Form::new(data.clone());
    assert_eq!(form.submit(rules(&data)), Submit::Wrong(Key::Again));
    assert_eq!(form.error(&Key::Again), Some(DIFFERS));
    assert_eq!(form.error(&Key::Agreed), Some(NOT_AGREED));
    form.tell(&Key::Name, "taken");
    assert_eq!(form.submit(rules(&data)), Submit::Wrong(Key::Name));
    assert_eq!(form.submit(rules(&good())), Submit::Wrong(Key::Name));
    form.changed(&Key::Name, rules(&good()));
    assert_eq!(form.submit(rules(&good())), Submit::Ready);
    // One that has no rule comes last.
    form.tell(&Key::First, "too old");
    assert_eq!(form.submit(rules(&good())), Submit::Wrong(Key::First));
}

#[test]
fn an_answer_counts_only_for_the_value_it_was_asked_for() {
    let data = good();
    let mut form = Form::new(data.clone());
    let old = form.ask(&Key::Name);
    assert_eq!(old.key(), &Key::Name);
    assert!(form.is_asked(&Key::Name));
    form.changed(&Key::Name, rules(&data));
    assert!(!form.is_asked(&Key::Name));
    let new = form.ask(&Key::Name);
    assert!(!form.answer(&old, Some("taken")));
    assert_eq!(form.error(&Key::Name), None);
    assert!(form.is_asked(&Key::Name));
    assert!(!form.answer(&new, Some("taken")), "nobody has sent it");
    assert_eq!(form.error(&Key::Name), Some("taken"));
    let before = form.ask(&Key::Name);
    form.begin(data);
    let _ = form.ask(&Key::Name);
    assert!(!form.answer(&before, Some("taken")));
    assert_eq!(form.error(&Key::Name), None, "from before the beginning");
}

#[test]
fn what_was_told_can_be_taken_back() {
    let data = good();
    let mut form = Form::new(data.clone());
    let asked = form.ask(&Key::Name);
    let _ = form.answer(&asked, Some("no server"));
    form.tell(&Key::First, "not saved");
    let again = form.ask(&Key::Name);
    assert_eq!(form.error(&Key::Name), Some("no server"));
    let _ = form.answer(&again, NOTHING);
    assert_eq!(form.error(&Key::Name), None);
    assert_eq!(form.submit(rules(&data)), Submit::Wrong(Key::First));
    form.take_back(&Key::First);
    assert_eq!(form.error(&Key::First), None);
    assert_eq!(form.submit(rules(&data)), Submit::Ready);
}

#[test]
fn sending_waits_for_the_answer() {
    let data = good();
    let mut form = Form::new(data.clone());
    let asked = form.ask(&Key::Name);
    let other = form.ask(&Key::First);
    assert_eq!(form.submit(rules(&data)), Submit::Waits);
    assert!(!form.answer(&asked, NOTHING), "one is still to come");
    assert!(form.answer(&other, NOTHING));
    assert_eq!(form.submit(rules(&data)), Submit::Ready);
    // What somebody changes meanwhile is not sent by itself.
    let asked = form.ask(&Key::First);
    assert_eq!(form.submit(rules(&data)), Submit::Waits);
    form.changed(&Key::Name, rules(&data));
    assert!(!form.answer(&asked, NOTHING));
}

#[test]
fn it_knows_what_would_be_lost() {
    let mut data = good();
    let mut form = Form::new(data.clone());
    assert!(!form.is_changed(&data));
    data.name = "Eva".to_owned();
    assert!(form.is_changed(&data));
    assert_eq!(form.saved().name, "Ada");
    form.left(&Key::Again, rules(&Data::default()));
    form.begin(data.clone());
    assert!(!form.is_changed(&data));
    data.first = "secret".to_owned();
    form.left(&Key::Name, rules(&data));
    assert_eq!(form.error(&Key::Again), None, "nobody was there since");
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Name(String),
    Again(String),
    Agreed,
    Kind(&'static str),
    Left(Key),
    Send,
}

struct App {
    data: Data,
    form: Form<Key, Data>,
    /// Between the name and the rest.
    gap: f32,
    /// The checkbox cannot be used.
    locked: bool,
    window: Option<window::Id>,
    sent: Vec<Message>,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    app.sent.push(message.clone());
    match message {
        Message::Name(name) => {
            app.data.name = name;
            app.form.changed(&Key::Name, rules(&app.data));
        }
        Message::Again(again) => {
            app.data.again = again;
            app.form.changed(&Key::Again, rules(&app.data));
        }
        Message::Agreed => {
            app.data.agreed = !app.data.agreed;
            app.form.changed(&Key::Agreed, rules(&app.data));
        }
        Message::Kind(kind) => {
            app.data.kind = Some(kind);
            app.form.changed(&Key::Kind, rules(&app.data));
        }
        Message::Left(key) => app.form.left(&key, rules(&app.data)),
        Message::Send => {
            if let Submit::Wrong(key) = app.form.submit(rules(&app.data)) {
                return match app.window {
                    Some(window) => app.form.jump_in(window, &key),
                    None => app.form.jump(&key),
                };
            }
        }
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let App { data, form, .. } = app;
    let name = field("Name", &data.name)
        .on_input(Message::Name)
        .on_submit(Message::Send)
        .error(form.error(&Key::Name));
    let again = field("Again", &data.again)
        .on_input(Message::Again)
        .error(form.error(&Key::Again));
    let agreed = checkbox(
        "I agree",
        data.agreed,
        (!app.locked).then_some(Message::Agreed),
    );
    let kind = Select::new("Kind", ["one", "two"], data.kind, Message::Kind);
    let agreed = form.part(&Key::Agreed, agreed, Message::Left(Key::Agreed));
    let kind = form.part(&Key::Kind, kind, Message::Left(Key::Kind));
    let page = column![
        form.part(&Key::Name, name, Message::Left(Key::Name)),
        space().height(app.gap),
        form.part(&Key::Again, again, Message::Left(Key::Again)),
        agreed.says_error(),
        kind.says_error(),
        button("Send", Some(Message::Send)),
    ];
    let page = scrollable(page.spacing(8).padding(8)).width(Length::Fill);
    let whole = Window::new(page);
    match app.window {
        Some(window) => whole.id(window).into(),
        None => whole.into(),
    }
}

fn opened(data: Data, change: impl FnOnce(&mut App)) -> Rig<App, Message> {
    rcubes_test::load_font(crate::icon::FONT);
    let mut app = App {
        form: Form::new(data.clone()),
        data,
        gap: 0.0,
        locked: false,
        window: None,
        sent: Vec::new(),
    };
    change(&mut app);
    Rig::new(app, view, update, (300.0, 320.0))
}

fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn node(rig: &mut Rig<App, Message>, label: &str) -> Node {
    let mut all = nodes(rig).into_iter();
    all.find(|node| node.info.label == label).expect(label)
}

fn focused(rig: &mut Rig<App, Message>) -> Option<String> {
    let all = nodes(rig).into_iter();
    all.filter(|node| node.focused)
        .map(|node| node.info.label)
        .next()
}

fn shows(rig: &mut Rig<App, Message>, words: &str) -> bool {
    rig.texts().iter().any(|(text, _)| text == words)
}

#[test]
fn tab_leaves_a_field_and_a_letter_does_not() {
    let mut rig = opened(Data::default(), |_| {});
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig).as_deref(), Some("Name"));
    rig.write("A");
    assert_eq!(rig.app.sent, [Message::Name("A".to_owned())]);
    rig.named(Named::Tab);
    assert_eq!(rig.app.sent.last(), Some(&Message::Left(Key::Name)));
    assert_eq!(rig.app.sent.len(), 2, "once: {:?}", rig.app.sent);
    assert_eq!(focused(&mut rig).as_deref(), Some("Again"));
    assert!(shows(&mut rig, SHORT));
    assert!(!shows(&mut rig, DIFFERS));
}

#[test]
fn a_button_below_is_pressed_although_words_come_above_it() {
    let mut rig = opened(Data::default(), |_| {});
    rig.named(Named::Tab);
    let send = rig.find("Send");
    rig.hold(send, Button::Left);
    assert!(rig.app.sent.is_empty(), "nothing moves while it is down");
    rig.let_go(Button::Left);
    assert_eq!(rig.app.sent, [Message::Left(Key::Name), Message::Send]);
    assert_ne!(rig.find("Send"), send, "now it has moved");
}

#[test]
fn a_click_beside_everything_leaves_it() {
    let mut rig = opened(Data::default(), |_| {});
    rig.named(Named::Tab);
    rig.click(Point::new(2.0, 315.0));
    assert_eq!(rig.app.sent, [Message::Left(Key::Name)]);
}

#[test]
fn an_open_list_belongs_to_its_control() {
    let mut rig = opened(good(), |_| {});
    for _ in 0..4 {
        rig.named(Named::Tab);
    }
    assert_eq!(focused(&mut rig).as_deref(), Some("Kind"));
    rig.app.sent.clear();
    rig.named(Named::Enter);
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent, [Message::Kind("two")]);
    rig.named(Named::Tab);
    assert_eq!(rig.app.sent.last(), Some(&Message::Left(Key::Kind)));
}

/// All of the field, with its label and what is wrong, lies in the window.
fn is_in_sight(rig: &mut Rig<App, Message>, words: [&str; 2]) {
    let height = rig.size().height;
    for words in words {
        let texts = rig.texts();
        let place = texts.iter().find(|(text, _)| text == words);
        let (_, place) = place.unwrap_or_else(|| panic!("{words} is not in sight"));
        assert!(place.y >= 0.0 && place.y + place.height <= height);
    }
}

#[test]
fn sending_leads_to_the_first_fault_out_of_sight() {
    for window in [None, Some(window::Id::unique())] {
        let mut rig = opened(Data::default(), |app| {
            (app.gap, app.window) = (900.0, window);
        });
        rig.wheel(Point::new(100.0, 100.0), -100.0);
        assert!(!shows(&mut rig, "Name"));
        let send = rig.find("Send");
        rig.click(send);
        assert_eq!(focused(&mut rig).as_deref(), Some("Name"));
        is_in_sight(&mut rig, ["Name", NO_NAME]);

        // And down again, with Enter in the field.
        rig.write("Ada");
        rig.app.data.first = "secret".to_owned();
        rig.named(Named::Enter);
        assert_eq!(focused(&mut rig).as_deref(), Some("Again"));
        is_in_sight(&mut rig, ["Again", DIFFERS]);
        let name = node(&mut rig, "Name");
        assert!(!name.focused && !name.info.state.invalid);
    }
}

#[test]
fn what_cannot_be_used_does_not_get_the_keyboard() {
    let mut rig = opened(good(), |app| (app.locked, app.data.agreed) = (true, false));
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent, [Message::Send]);
    assert_eq!(focused(&mut rig).as_deref(), Some("Name"));
}

#[test]
fn what_is_wrong_is_told_with_its_control() {
    let mut rig = opened(Data::default(), |app| {
        app.data.first = "secret".to_owned();
    });
    for label in ["Name", "Again", "I agree", "Kind"] {
        let node = node(&mut rig, label);
        assert!(!node.info.state.invalid, "{label}");
    }
    rig.carry_out(vec![Message::Send]);
    rig.frame();
    for (label, words) in [
        ("Name", NO_NAME),
        ("Again", DIFFERS),
        ("I agree", NOT_AGREED),
        ("Kind", NO_KIND),
    ] {
        let node = node(&mut rig, label);
        assert!(node.info.state.invalid, "{label}");
        assert_eq!(node.info.description.as_deref(), Some(words), "{label}");
        assert!(shows(&mut rig, words), "{words}");
    }
}
