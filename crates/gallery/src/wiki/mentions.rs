use iced::Task;
use iced::widget::text_editor::{Action, Content};
use rcubes::Element;
use rcubes::float::{Mention, Mentions, Suggestions};
use rcubes::input::text_area;

struct App {
    people: Vec<Mention>,
    note: Content,
    /// The keys of those who are to hear of it.
    told: Vec<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Note(Action),
    Mentioned(Mention),
}

fn view(app: &App) -> Element<'_, Message> {
    let note = text_area("Note", &app.note).on_action(Message::Note);
    Mentions::area(note, '@', Suggestions::of(&app.people))
        .on_choose(Message::Mentioned)
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Note(action) => app.note.perform(action),
        Message::Mentioned(person) => app.told.push(person.key),
    }
    Task::none()
}

// Below: only for the pictures and the test.

use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<App, Message> {
    let people = vec![
        Mention::new("17", "Anna Becker").detail("Workshop"),
        Mention::new("21", "Anna Berg").detail("Office"),
        Mention::new("34", "Ben Ott").detail("Office"),
        Mention::new("40", "Joanna Lind").detail("Garden"),
    ];
    let app = App {
        people,
        note: Content::new(),
        told: Vec::new(),
    };
    let mut rig = Rig::new(app, |app| framed(view(app)), update, (360.0, 260.0));
    rig.named(Named::Tab);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("mentions", || {
        let mut rig = open();
        rig.write("The key is with @an");
        rig.named(Named::ArrowDown);
        rig
    });
}

#[test]
fn the_name_stands_in_the_text_and_the_program_knows_who() {
    let mut rig = open();
    rig.write("Ask @be");
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(rig.app.note.text().trim_end(), "Ask @Anna Becker");
    assert_eq!(rig.app.told, ["17"]);
}
