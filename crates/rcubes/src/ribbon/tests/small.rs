//! A window with a ribbon and nothing else, for the tests of its parts.

use iced_runtime::Task;
use iced_widget::{Space, column};
use rcubes_test::{Element, Rig};

use super::{Message, Page};
use crate::focus::Window;
use crate::ribbon::{Ribbon, State};

pub struct Small {
    pub state: State<Page>,
    pub log: Vec<&'static str>,
    pub text: String,
}

pub type SmallRig = Rig<Small, Message>;

fn update(app: &mut Small, message: Message) -> Task<Message> {
    match message {
        Message::Ribbon(event) => app.state.update(event),
        Message::Do(what) => app.log.push(what),
        Message::Typed(text) => app.text = text,
        // A key that nobody took, see `unused`.
        Message::Grid => app.log.push("unused"),
        Message::Panel => {}
    }
    Task::none()
}

/// The view of a small window. The ribbon stands at the upper left corner.
pub fn below(ribbon: Ribbon<'_, Page, Message>) -> Element<'_, Message> {
    Window::new(column![ribbon, Space::new().height(100)]).into()
}

pub fn open(width: f32, view: fn(&Small) -> Element<'_, Message>) -> SmallRig {
    rcubes_test::load_font(crate::icon::FONT);
    let app = Small {
        state: State::new(Page::Home),
        log: Vec::new(),
        text: String::new(),
    };
    Rig::new(app, view, update, (width, 500.0))
}

pub fn labels(rig: &mut SmallRig) -> Vec<String> {
    let nodes = rig.result(crate::access::tree()).unwrap_or_default();
    nodes.into_iter().map(|node| node.info.label).collect()
}

/// Clicks the one with this label and this number among those.
pub fn click(rig: &mut SmallRig, label: &str, number: usize) {
    let nodes = rig.result(crate::access::tree()).unwrap_or_default();
    let mut found = nodes.iter().filter(|node| node.info.label == label);
    let node = found.nth(number);
    let node = node.unwrap_or_else(|| panic!("no {label} {number}: {nodes:?}"));
    let at = node.bounds.center();
    rig.click(at);
}
