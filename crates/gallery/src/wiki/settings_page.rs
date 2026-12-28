use iced::widget::{container, scrollable};
use rcubes::Element;
use rcubes::float::Select;
use rcubes::input::{self, field, switch};
use rcubes::layout::{Entry, Group, Settings};
use rcubes::theme::space;

#[derive(Debug, Clone)]
enum Message {
    Search(String),
    Look(&'static str),
    Sound(bool),
    Name(String),
    Reset,
}

struct App {
    typed: String,
    look: &'static str,
    sound: bool,
    name: String,
}

fn view(app: &App) -> Element<'_, Message> {
    let look = Select::new("Colours", ["Light", "Dark"], Some(app.look), Message::Look);
    let sound = switch("Sounds", app.sound, Some(Message::Sound(!app.sound)));
    let name = field("Your name", &app.name).on_input(Message::Name);
    let general = [
        Entry::select(look).keywords("theme night"),
        Entry::tick(sound).about("When a letter comes in."),
    ];
    let letters = [
        Entry::field(name).about("Stands below each letter."),
        Entry::button("All settings", input::button("Reset", Some(Message::Reset))),
    ];
    let page = Settings::new([
        Group::new("General", general),
        Group::new("Letters", letters).about("What others see."),
    ])
    .search(
        field("Search", &app.typed).on_input(Message::Search),
        "No setting has these words.",
    )
    .letters();
    // It is as high as its entries, so it needs something that scrolls.
    scrollable(container(page).padding(space::MEDIUM)).into()
}

// Below: only for the picture and the test.

use iced::keyboard::{self, Key, key::Named};
use iced::{Event, Task};
use rcubes::focus::Window;
use rcubes_test::Rig;

use super::{LETTER, Shoot};

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Search(typed) => app.typed = typed,
        Message::Look(look) => app.look = look,
        Message::Sound(on) => app.sound = on,
        Message::Name(name) => app.name = name,
        Message::Reset => app.name.clear(),
    }
    Task::none()
}

fn open(typed: &str, height: f32) -> Rig<App, Message> {
    let app = App {
        typed: typed.into(),
        look: "Light",
        sound: true,
        name: "Mia Example".into(),
    };
    Rig::new(
        app,
        |app| Window::new(view(app)).into(),
        update,
        (400.0, height),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("settings-page", || open("", 490.0));
    shoot.take("settings-page-search", || open("letter", 440.0));
    shoot.take("settings-page-letters", || {
        let mut rig = open("", 490.0);
        let held = keyboard::Event::ModifiersChanged(LETTER);
        rig.send(Event::Keyboard(held));
        rig
    });
}

fn shows(rig: &mut Rig<App, Message>, words: &str) -> bool {
    rig.texts().iter().any(|(text, _)| text == words)
}

#[test]
fn the_search_leaves_what_has_every_word() {
    let mut rig = open("", 490.0);
    rig.named(Named::Tab);
    rig.write("night");
    assert!(shows(&mut rig, "Colours") && !shows(&mut rig, "Sounds"));
    rig.write(" zzz");
    assert!(shows(&mut rig, "No setting has these words."));
}

#[test]
fn a_letter_switches() {
    let mut rig = open("", 490.0);
    // Search has the s.
    rig.press(Key::Character("o".into()), LETTER);
    assert!(!rig.app.sound);
}
