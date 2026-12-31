use iced::advanced::text::highlighter::Format;
use iced::{Font, Theme};
use rcubes::Element;
use rcubes::code::{Action, Code, editor};
use rcubes::theme::{Colors, Role, TEXT};

struct State {
    code: Code,
    /// The version that is in the file.
    saved: u64,
}

#[derive(Debug, Clone)]
enum Message {
    Code(Action),
    Save,
}

fn view(state: &State) -> Element<'_, Message> {
    editor("Source", &state.code)
        .on_action(Message::Code)
        .highlight::<Notes>((), colour)
        .into()
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::Code(action) => {
            state.code.act(action);
        }
        Message::Save => {
            // state.code.text() is what belongs into the file.
            state.saved = state.code.version();
        }
    }
}

/// Finds the notes behind `#`. One for a whole language does the same with more parts.
struct Notes(usize);

impl iced::advanced::text::Highlighter for Notes {
    type Settings = ();
    type Highlight = ();
    type Iterator<'a> = std::option::IntoIter<(std::ops::Range<usize>, ())>;

    fn new((): &()) -> Self {
        Self(0)
    }

    fn update(&mut self, (): &()) {}

    fn change_line(&mut self, line: usize) {
        self.0 = line;
    }

    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        self.0 += 1;
        line.find('#').map(|at| (at..line.len(), ())).into_iter()
    }

    fn current_line(&self) -> usize {
        self.0
    }
}

fn colour((): &(), theme: &Theme) -> Format<Font> {
    let colors = Colors::of(theme);
    let grounds = [Role::Surface, Role::Selection].map(|role| colors.get(role));
    Format {
        color: Some(colors.get(Role::Success).readable(&grounds, TEXT).into()),
        font: None,
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<State, Message> {
    let text = "# How often to water, in days\n[beans]\nevery = 2\nlitres = 12 # in summer\n\n[leeks]\nevery = 3\n";
    let mut code = Code::new(text);
    code.go_to(3);
    let state = State {
        saved: code.version(),
        code,
    };
    let update = |state: &mut State, message| {
        update(state, message);
        Task::none()
    };
    Rig::new(state, |state| framed(view(state)), update, (420.0, 200.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("code", open);
}

#[test]
fn it_knows_whether_something_is_to_be_saved() {
    let mut rig = open();
    rig.named(Named::Tab);
    rig.write("a");
    assert_ne!(rig.app.code.version(), rig.app.saved);
    rig.carry_out(vec![Message::Save]);
    assert_eq!(rig.app.code.version(), rig.app.saved);
    rig.app.code.act(Action::Undo);
    assert_ne!(rig.app.code.version(), rig.app.saved);
    rig.app.code.act(Action::Redo);
    assert_eq!(rig.app.code.version(), rig.app.saved);
}
