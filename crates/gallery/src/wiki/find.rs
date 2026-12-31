use iced::widget::column;
use rcubes::Element;
use rcubes::code::{Action, Code, editor};
use rcubes::find::{Event, Find, Words, find_bar};
use rcubes::theme::space;

struct State {
    code: Code,
    find: Find,
    with: String,
}

#[derive(Debug, Clone)]
enum Message {
    Code(Action),
    Find(Event),
}

fn view(state: &State) -> Element<'_, Message> {
    let words = Words {
        find: "Find".into(),
        with: "Replace with".into(),
        previous: "Previous".into(),
        next: "Next".into(),
        replace: "Replace".into(),
        all: "Replace all".into(),
        case: "Match case".into(),
        whole: "Whole words".into(),
        close: "Close".into(),
    };
    let count = state.code.places(&state.find).len();
    let bar = find_bar(&state.find, words, Message::Find)
        .replace(&state.with)
        .found(format!("{count} found"));
    let text = editor("Text", &state.code)
        .on_action(Message::Code)
        .found(&state.find);
    column![bar, text].spacing(space::SMALL).into()
}

fn update(state: &mut State, message: Message) {
    let State { code, find, with } = state;
    match message {
        Message::Code(action) => _ = code.act(action),
        Message::Find(event) => match event {
            Event::Text(text) => find.text = text,
            Event::With(text) => *with = text,
            Event::Case(case) => find.case = case,
            Event::Whole(whole) => find.words = whole,
            Event::Next => _ = code.find(find, false),
            Event::Previous => _ = code.find(find, true),
            Event::Replace => _ = code.replace_next(find, with),
            Event::All => _ = code.replace_all(find, with),
            // The program takes the bar away and puts the keyboard into the text.
            Event::Close => {}
            _ => {}
        },
    }
}

// Below: only for the picture and the test.

use iced::Task;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<State, Message> {
    let text = "Water the beans in the evening.\nThe beans need a stake.\nPick the beans in July.";
    let mut state = State {
        code: Code::new(text),
        find: Find::new("beans"),
        with: "peas".into(),
    };
    state.code.find(&state.find, false);
    let update = |state: &mut State, message| {
        update(state, message);
        Task::none()
    };
    Rig::new(state, |state| framed(view(state)), update, (720.0, 200.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("find", open);
}

#[test]
fn replace_all_is_one_step() {
    let mut rig = open();
    let before = rig.app.code.text();
    let all = rig.find("Replace all");
    rig.click(all);
    assert_eq!(rig.app.code.text(), before.replace("beans", "peas"));
    rig.app.code.act(Action::Undo);
    assert_eq!(rig.app.code.text(), before);
}
