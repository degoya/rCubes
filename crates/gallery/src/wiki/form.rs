use iced::Task;
use iced::widget::column;
use rcubes::Element;
use rcubes::float::Select;
use rcubes::focus::Window;
use rcubes::form::{Asked, Form, Submit};
use rcubes::input::field;
use rcubes::layout::{Buttons, over, question};
use rcubes::theme::space;

#[derive(Debug, Clone, Default, PartialEq)]
struct Account {
    name: String,
    password: String,
    again: String,
    kind: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Name,
    Password,
    Again,
    Kind,
}

/// What is wrong now, in the order of the fields.
fn rules(account: &Account) -> [(Key, Option<&'static str>); 4] {
    let name = account.name.trim().is_empty();
    let short = account.password.chars().count() < 8;
    let differs = account.password != account.again;
    [
        (Key::Name, name.then_some("Enter a name.")),
        (Key::Password, short.then_some("Take 8 characters or more.")),
        (Key::Again, differs.then_some("This is another password.")),
        (
            Key::Kind,
            account.kind.is_none().then_some("Choose a kind."),
        ),
    ]
}

struct App {
    account: Account,
    form: Form<Key, Account>,
    /// The question before changes are lost.
    asks: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Name(String),
    Password(String),
    Again(String),
    Kind(&'static str),
    Left(Key),
    /// Whether the name is taken.
    Answer(Asked<Key>, bool),
    Save,
    Close,
    Discard,
    Stay,
}

fn view(app: &App) -> Element<'_, Message> {
    let App { account, form, .. } = app;
    let mut name = field("Name", &account.name)
        .on_input(Message::Name)
        .on_submit(Message::Save)
        .error(form.error(&Key::Name));
    if form.is_asked(&Key::Name) {
        name = name.help("Looking whether it is free …");
    }
    let password = field("Password", &account.password)
        .secret()
        .on_input(Message::Password)
        .on_submit(Message::Save)
        .error(form.error(&Key::Password));
    let again = field("Password again", &account.again)
        .secret()
        .on_input(Message::Again)
        .on_submit(Message::Save)
        .error(form.error(&Key::Again));
    let kind = Select::new("Kind", ["Reader", "Writer"], account.kind, Message::Kind)
        .placeholder("Kind of account");
    let page = column![
        form.part(&Key::Name, name, Message::Left(Key::Name)),
        form.part(&Key::Password, password, Message::Left(Key::Password)),
        form.part(&Key::Again, again, Message::Left(Key::Again)),
        // A select has no words of its own for what is wrong.
        form.part(&Key::Kind, kind, Message::Left(Key::Kind))
            .says_error(),
        Buttons::new()
            .accept("Save", Some(Message::Save))
            .cancel("Close", Message::Close),
    ];
    let page = page.spacing(space::MEDIUM).padding(space::LARGE);
    let ask = app.asks.then(|| {
        let buttons = Buttons::new()
            .danger("Discard the changes", Some(Message::Discard))
            .cancel("Go on editing", Message::Stay);
        question("Discard the changes?", "This account is not saved yet.").buttons(buttons)
    });
    Window::new(over(page, ask)).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    let App { account, form, .. } = app;
    match message {
        Message::Name(name) => {
            account.name = name;
            form.changed(&Key::Name, rules(account));
        }
        Message::Password(password) => {
            account.password = password;
            form.changed(&Key::Password, rules(account));
        }
        Message::Again(again) => {
            account.again = again;
            form.changed(&Key::Again, rules(account));
        }
        Message::Kind(kind) => {
            account.kind = Some(kind);
            form.changed(&Key::Kind, rules(account));
        }
        Message::Left(key) => {
            form.left(&key, rules(account));
            if key == Key::Name && form.error(&key).is_none() {
                let asked = form.ask(&key);
                return Task::perform(is_taken(account.name.clone()), move |taken| {
                    Message::Answer(asked.clone(), taken)
                });
            }
        }
        Message::Answer(asked, taken) => {
            // Somebody pressed Save meanwhile, so it goes on now.
            if form.answer(&asked, taken.then_some("Somebody has this name.")) {
                return update(app, Message::Save);
            }
        }
        Message::Save => match form.submit(rules(account)) {
            // Here the program would also save it.
            Submit::Ready => form.begin(account.clone()),
            Submit::Wrong(key) => return form.jump(&key),
            // `Submit::Waits`: a check is still running.
            _ => {}
        },
        Message::Close if form.is_changed(account) => app.asks = true,
        Message::Stay => app.asks = false,
        // Here the program would also close the window.
        Message::Close | Message::Discard => {
            app.asks = false;
            *account = form.saved().clone();
            form.begin(account.clone());
        }
    }
    Task::none()
}

/// Asks a server, for example.
async fn is_taken(name: String) -> bool {
    name == "Ada"
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use rcubes::access;
use rcubes_test::Rig;

use super::Shoot;

fn shown(height: f32) -> Rig<App, Message> {
    let account = Account::default();
    let app = App {
        form: Form::new(account.clone()),
        account,
        asks: false,
    };
    Rig::new(app, view, update, (360.0, height))
}

fn focused(rig: &mut Rig<App, Message>) -> String {
    let all = rig.result(access::tree()).unwrap_or_default();
    let focused = all.into_iter().find(|node| node.focused);
    focused.map(|node| node.info.label).unwrap_or_default()
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("form", || {
        let mut rig = shown(345.0);
        rig.named(Named::Tab);
        rig.write("Eva");
        rig.named(Named::Enter);
        rig
    });
}

#[test]
fn it_leads_from_fault_to_fault_until_all_is_right() {
    let mut rig = shown(410.0);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "Name");
    rig.find("Enter a name.");
    rig.write("Eva");
    assert!(!super::shows(&mut rig, "Enter a name."));
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "Password");
    rig.write("a long one");
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "Password again");
    rig.write("a long one");
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "Kind");
    rig.named(Named::ArrowDown);
    assert!(rig.app.form.is_changed(&rig.app.account));
    let save = rig.find("Save");
    rig.click(save);
    assert_eq!(rig.app.account.kind, Some("Reader"));
    assert!(!rig.app.form.is_changed(&rig.app.account), "it is saved");
}

#[test]
fn a_name_that_is_taken_is_said_after_the_field() {
    let mut rig = shown(410.0);
    rig.named(Named::Tab);
    rig.write("Ada");
    rig.named(Named::Tab);
    rig.find("Somebody has this name.");
    rig.app.account.password = "a long one".to_owned();
    rig.app.account.again = "a long one".to_owned();
    rig.app.account.kind = Some("Reader");
    let save = rig.find("Save");
    rig.click(save);
    assert_eq!(focused(&mut rig), "Name");
}

#[test]
fn it_asks_only_when_something_would_be_lost() {
    let mut rig = shown(410.0);
    let close = rig.find("Close");
    rig.click(close);
    assert!(!rig.app.asks);
    rig.named(Named::Tab);
    rig.write("Eva");
    let close = rig.find("Close");
    rig.click(close);
    assert!(rig.app.asks);
    assert_eq!(focused(&mut rig), "Go on editing");
    rig.named(Named::Enter);
    assert_eq!(
        (rig.app.asks, rig.app.account.name.as_str()),
        (false, "Eva")
    );
    let close = rig.find("Close");
    rig.click(close);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Discard the changes");
    rig.named(Named::Enter);
    assert_eq!((rig.app.asks, rig.app.account.name.as_str()), (false, ""));
}
