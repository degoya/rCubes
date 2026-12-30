use iced::Task;
use iced::widget::{column, text};
use rcubes::Element;
use rcubes::input;
use rcubes::input::text_editor::{Action, Content};
use rcubes::theme::space;

#[derive(Default)]
struct Order {
    note: Content,
    sent: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Note(Action),
    Send,
}

fn view(order: &Order) -> Element<'_, Message> {
    column![
        input::text_area("Note", &order.note)
            .placeholder("What should we know?")
            .help("Ctrl+Enter sends it.")
            .on_action(Message::Note)
            .on_submit(Message::Send),
        order.sent.as_ref().map(|_| text("Sent.")),
    ]
    .spacing(space::LARGE)
    .into()
}

fn update(order: &mut Order, message: Message) -> Task<Message> {
    match message {
        // `action.is_edit()` says whether it changes the text, or only the caret.
        Message::Note(action) => order.note.perform(action),
        Message::Send => order.sent = Some(order.note.text()),
    }
    Task::none()
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use rcubes_test::Rig;

use super::{JUMP, Shoot, framed};

const NOTE: &str = "Please ring at the side door.\n\nThe parcel is for the second floor. The lift is out of order until Friday.";

fn open(note: &str, height: f32) -> Rig<Order, Message> {
    let order = Order {
        note: Content::with_text(note),
        sent: None,
    };
    let size = (320.0, height);
    Rig::new(order, |order| framed(view(order)), update, size)
}

/// Others that are wrong, scrolled and disabled.
fn more(notes: &[Content; 3]) -> Element<'_, Message> {
    let [wrong, long, locked] = notes;
    let more = column![
        input::text_area("Reason", wrong)
            .lines(2..=6)
            .error(Some("Please a few words."))
            .on_action(Message::Note),
        input::text_area("Rules", long)
            .height(90)
            .on_action(Message::Note),
        input::text_area("Remark", locked).lines(2..=2),
    ];
    framed(more.spacing(space::LARGE))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("text-area", || {
        let mut rig = open(NOTE, 176.0);
        rig.named(Named::Tab);
        rig.press(Key::Named(Named::End), JUMP);
        rig
    });
    shoot.take("text-area-more", || {
        let lines: Vec<_> = (1..=30).map(|rule| format!("Rule {rule}")).collect();
        let notes = ["", &lines.join("\n"), "Nobody can change this."];
        let notes = notes.map(Content::with_text);
        let mut rig = Rig::new(notes, more, |_, _| Task::none(), (320.0, 356.0));
        rig.wheel(iced::Point::new(100.0, 180.0), -2.0);
        rig.point(iced::Point::new(319.0, 1.0));
        rig
    });
}

#[test]
fn ctrl_and_enter_send_what_is_written() {
    let mut rig = open("", 300.0);
    rig.named(Named::Tab);
    rig.write("one");
    rig.named(Named::Enter);
    rig.write("two");
    assert_eq!(rig.app.sent, None);
    rig.press(Key::Named(Named::Enter), Modifiers::COMMAND);
    assert_eq!(rig.app.sent.as_deref(), Some("one\ntwo"));
}
