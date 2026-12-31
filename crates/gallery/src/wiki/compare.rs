use iced::widget::{column, row};
use rcubes::Element;
use rcubes::compare::{Compared, Ignore, Words, compare};
use rcubes::input;
use rcubes::list::{Arrows, Chosen, Event, Keys};
use rcubes::theme::space;

struct State {
    compared: Compared,
    /// The row that the reader is at.
    chosen: Chosen<usize>,
}

#[derive(Debug, Clone)]
enum Message {
    Row(Event<usize>),
    To(usize),
}

impl State {
    fn new(before: &str, after: &str) -> Self {
        let compared = Compared::new(before, after, Ignore::default());
        // It begins with the first difference.
        let chosen = compared.next(None).map(Chosen::one).unwrap_or_default();
        Self { compared, chosen }
    }
}

fn view(state: &State) -> Element<'_, Message> {
    let at = state.chosen.cursor().copied();
    let previous = at.and_then(|row| state.compared.previous(row));
    let next = state.compared.next(at);
    let buttons = row![
        input::button("Previous", previous.map(Message::To)),
        input::button("Next", next.map(Message::To)),
    ]
    .spacing(space::SMALL);
    let words = Words {
        changed: "Changed".into(),
        removed: "Removed".into(),
        added: "Added".into(),
    };
    let versions = compare("Versions", &state.compared, &state.chosen, words);
    column![buttons, versions.on_event(Message::Row)]
        .spacing(space::MEDIUM)
        .into()
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::Row(event) => {
            let keys = Keys::new(state.compared.rows().len(), |row| row);
            state.chosen.follow(&event, Arrows::Choose, &keys);
        }
        Message::To(row) => state.chosen = Chosen::one(row),
    }
}

// Below: only for the picture and the test.

use iced::Task;
use rcubes::compare::Form;
use rcubes_test::Rig;

use super::{Shoot, framed};

const BEFORE: &str = "Garden list\n\n12 beans\n8 leeks\n1 rake\nWater in the evening.\n";
const AFTER: &str = "Garden list\n\n24 beans\n8 leeks\nWater in the morning.\nClose the gate.\n";

fn open(state: State, size: (f32, f32)) -> Rig<State, Message> {
    let update = |state: &mut State, message| {
        update(state, message);
        Task::none()
    };
    Rig::new(state, |state| framed(view(state)), update, size)
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("compare", || open(State::new(BEFORE, AFTER), (640.0, 210.0)));
    shoot.take("compare-below", || {
        let mut state = State::new(BEFORE, AFTER);
        state.compared = state.compared.form(Form::Below);
        open(state, (340.0, 250.0))
    });
}

#[test]
fn next_goes_to_the_next_difference() {
    let mut rig = open(State::new(BEFORE, AFTER), (640.0, 210.0));
    let first = rig.app.chosen.cursor().copied();
    assert_eq!(first, Some(2));
    let next = rig.find("Next");
    rig.click(next);
    assert_eq!(rig.app.chosen.cursor().copied(), rig.app.compared.next(first));
}
