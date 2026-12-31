use iced::Task;
use iced::widget::{column, container};
use iced::widget::operation::focus;
use rcubes::Element;
use rcubes::focus::Window;
use rcubes::input::{self, EditMenu, EditWords};
use rcubes::theme::space;

#[derive(Default)]
struct Letter {
    name: String,
    mail: String,
    wrong: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Name(String),
    Clear,
    Mail(String),
    Done,
}

fn view(letter: &Letter) -> Element<'_, Message> {
    let wrong = letter.wrong.then_some("An @ is missing.");
    column![
        input::field("Name", &letter.name)
            .id("name")
            .help("It stands above the letter.")
            .clear("Empty the name", Message::Clear)
            .on_input(Message::Name),
        input::field("Mail", &letter.mail)
            .placeholder("mia@example.org")
            .error(wrong)
            .on_input(Message::Mail)
            .on_submit(Message::Done),
    ]
    .spacing(space::LARGE)
    .into()
}

fn update(letter: &mut Letter, message: Message) -> Task<Message> {
    match message {
        Message::Name(name) => letter.name = name,
        Message::Clear => {
            letter.name.clear();
            // The button is gone, so the field gets the focus back.
            return focus("name");
        }
        Message::Mail(mail) => (letter.mail, letter.wrong) = (mail, false),
        Message::Done => letter.wrong = !letter.mail.contains('@'),
    }
    Task::none()
}

/// The words in the language of the program. One menu serves all fields.
fn edit_menu() -> EditMenu {
    EditMenu::new(EditWords {
        name: "Edit".to_owned(),
        undo: "&Undo".to_owned(),
        redo: "&Redo".to_owned(),
        cut: "Cu&t".to_owned(),
        copy: "&Copy".to_owned(),
        paste: "&Paste".to_owned(),
        delete: "&Delete".to_owned(),
        select_all: "Select &all".to_owned(),
    })
    // With signs on a Mac. The function gives the names of the keys in another language.
    .keys(|chord| chord.shown(|_key| None))
}

fn window(letter: &Letter) -> Element<'_, Message> {
    let page = container(view(letter)).padding(16);
    // What a program has round its content anyway.
    Window::new(page).field_menu(&edit_menu()).into()
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use rcubes::access;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(name: &str) -> Rig<Letter, Message> {
    let letter = Letter {
        name: name.to_owned(),
        ..Letter::default()
    };
    Rig::new(letter, |letter| framed(view(letter)), update, (320.0, 176.0))
}

/// The keyboard is in the first field.
fn with_menu() -> Rig<Letter, Message> {
    let letter = Letter {
        name: "Mia".to_owned(),
        ..Letter::default()
    };
    let mut rig = Rig::new(letter, window, update, (320.0, 340.0));
    rig.named(Named::Tab);
    rig.press(Key::Named(Named::End), Modifiers::empty());
    rig
}

/// A password, a unit and a disabled one.
fn more((): &()) -> Element<'_, Message> {
    let more = column![
        input::field("Password", "example")
            .reveal("Show the password")
            .on_input(Message::Name),
        input::field("Length", "30")
            .unit("cm")
            .width(120)
            .on_input(Message::Name),
        input::field("Server", "example.org"),
    ];
    framed(more.spacing(space::LARGE))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("text-field", || {
        let mut rig = open("Mia Example");
        rig.named(Named::Tab);
        rig
    });
    shoot.take("text-field-error", || {
        let mut rig = open("Mia Example");
        rig.resize((320.0, 200.0));
        for _ in 0..3 {
            rig.named(Named::Tab);
        }
        rig.write("mia.example.org");
        rig.named(Named::Enter);
        rig
    });
    shoot.all_looks("text-field-menu", || {
        let mut rig = with_menu();
        rig.copy("Max");
        rig.write(" Example");
        rig.press(Key::Named(Named::Home), Modifiers::SHIFT);
        rig.named(Named::ContextMenu);
        rig
    });
    shoot.take("text-field-more", || {
        Rig::new((), more, |(), _| Task::none(), (320.0, 224.0))
    });
}

#[test]
fn the_button_empties_the_field_and_the_focus_stays() {
    let mut rig = open("Mia");
    rig.named(Named::Tab);
    // The button in the field is the next stop.
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(rig.app.name, "");
    rig.write("Max");
    assert_eq!(rig.app.name, "Max");
}

#[test]
fn enter_says_what_is_wrong_and_typing_takes_it_away() {
    let mut rig = open("");
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.write("mia");
    assert!(!rig.app.wrong);
    rig.named(Named::Enter);
    assert!(rig.app.wrong);
    let all = rig.result(access::tree()).expect("the controls");
    let mail = all.iter().find(|node| node.info.label == "Mail");
    let mail = mail.expect("the field");
    assert!(mail.focused && mail.info.state.invalid);
    assert_eq!(mail.info.description.as_deref(), Some("An @ is missing."));
    rig.write("@example.org");
    assert_eq!((&*rig.app.mail, rig.app.wrong), ("mia@example.org", false));
}

#[test]
fn a_letter_too_much_is_taken_back_and_done_again() {
    let mut rig = with_menu();
    rig.write(" x");
    rig.press(Key::Character("z".into()), Modifiers::COMMAND);
    assert_eq!(rig.app.name, "Mia ");
    rig.named(Named::ContextMenu);
    let redo = rig.find("Redo");
    rig.click(redo);
    assert_eq!(rig.app.name, "Mia x");
}
