use iced::Task;
use iced::widget::column;
use iced::widget::text_editor::{Action, Content};
use rcubes::Element;
use rcubes::chat::{Chat, Entry, Post, Side};
use rcubes::list::Keys;

struct Said {
    side: Side,
    words: String,
}

struct App {
    talk: Vec<Said>,
    draft: Content,
    /// The last message is an answer that still arrives.
    answers: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Edit(Action),
    Send,
    More(String),
    Stop,
}

fn view(app: &App) -> Element<'_, Message> {
    let keys = Keys::new(app.talk.len(), |at| at);
    let chat = Chat::new("Messages", keys, |at| {
        let Said { side, words } = &app.talk[at];
        let from = if *side == Side::Own { "You" } else { "Helper" };
        let post = Post::text(*side, from, words);
        if app.answers && at + 1 == app.talk.len() {
            post.grows("Writing …")
        } else {
            post
        }
    });
    let mut entry = Entry::new("Message", "Send", &app.draft).on_action(Message::Edit);
    if app.answers {
        entry = entry.on_cancel("Stop the answer", Message::Stop);
    } else {
        entry = entry.on_send(Message::Send);
    }
    column![chat.to_end("To the newest"), entry]
        .spacing(8)
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    let empty = |side| Said {
        side,
        words: String::new(),
    };
    match message {
        Message::Edit(action) => app.draft.perform(action),
        Message::Send => {
            let words = app.draft.text().trim().to_owned();
            app.draft = Content::new();
            app.talk.extend([
                Said {
                    words,
                    ..empty(Side::Own)
                },
                empty(Side::Other),
            ]);
            app.answers = true;
            // Ask for the answer here, and send `More` for each part of it.
        }
        Message::More(words) => {
            if let Some(last) = app.talk.last_mut().filter(|_| app.answers) {
                last.words.push_str(&words);
            }
        }
        Message::Stop => app.answers = false,
    }
    Task::none()
}

// Below: only for the pictures and the test.

use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<App, Message> {
    let app = App {
        talk: Vec::new(),
        draft: Content::new(),
        answers: false,
    };
    let mut rig = Rig::new(app, |app| framed(view(app)), update, (440.0, 440.0));
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.write("When do I water the roses?");
    rig.named(Named::Enter);
    rig
}

const ANSWER: &str = "Early in the morning. Water them at the root and not over the leaves.";

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("chat", || {
        let mut rig = open();
        rig.carry_out(vec![Message::More(ANSWER.to_owned()), Message::Stop]);
        rig.frame();
        rig.write("And in winter?");
        rig.named(Named::Enter);
        rig.carry_out(vec![Message::More("In winter they".to_owned())]);
        rig.frame();
        rig
    });
}

#[test]
fn an_answer_arrives_and_can_be_stopped() {
    let mut rig = open();
    assert_eq!(rig.app.talk[0].words, "When do I water the roses?");
    rig.carry_out(vec![Message::More("Early".to_owned())]);
    rig.frame();
    rig.write("x");
    rig.named(Named::Enter);
    assert_eq!(rig.app.talk.len(), 2, "one after the other");
    rig.named(Named::Escape);
    assert!(!rig.app.answers);
    rig.carry_out(vec![Message::More(" more".to_owned())]);
    assert_eq!(rig.app.talk[1].words, "Early");
}
