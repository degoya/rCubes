use iced::widget::{column, text};
use rcubes::Element;
use rcubes::dock::{Areas, Edge, Grid, GridEvent, Part, To};
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::tabs::Tab;
use rcubes::theme::space;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Files,
    Notes,
    Preview,
}

#[derive(Debug, Clone)]
enum Message {
    Grid(GridEvent<Page>),
    Open,
}

struct Window {
    areas: Areas<Page>,
    /// What would be in the settings of the program.
    stored: Option<Part<Page>>,
}

impl Window {
    /// The files at the left, and beside them the preview with the notes as a second tab.
    fn new() -> Self {
        let mut areas = Areas::new(Page::Files);
        areas.put(Page::Preview, &To::Beside(Page::Files, Edge::Right));
        areas.put(Page::Notes, &To::Tab(Page::Preview, 1));
        Self {
            areas,
            stored: None,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let tab = |page: &Page| match page {
            Page::Files => Tab::new(*page, "Files").icon(Icon::Folder),
            Page::Notes => Tab::new(*page, "Notes").icon(Icon::Edit),
            Page::Preview => Tab::new(*page, "Preview").icon(Icon::Picture),
        };
        let page = |page: &Page| match page {
            Page::Files => text("Letters, pictures").into(),
            Page::Notes => {
                let open = input::button("Show the preview", Some(Message::Open));
                column!["Call the garden shop.", open]
                    .spacing(space::SMALL)
                    .into()
            }
            Page::Preview => text("A picture").into(),
        };
        Grid::new("Areas", &self.areas, tab, page, Message::Grid)
            .tabbed()
            .close("Close")
            .enlarge("Enlarge")
            .more("All tabs")
            .least(140.0, 80.0)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Grid(event) => {
                if self.areas.follow(&event) {
                    self.stored = self.areas.part().cloned();
                }
            }
            Message::Open => self.areas.open(Page::Preview),
        }
    }
}

/// When the program starts again.
fn restored(stored: Option<Part<Page>>) -> Areas<Page> {
    stored.map(Areas::of).unwrap_or_default()
}

// Below: only for the picture and the test.

use iced::keyboard::{Key, Modifiers, key::Named};
use iced::{Point, Task, mouse::Button};
use rcubes_test::Rig;

use super::{Shoot, framed};

type Tested = Rig<Window, Message>;

fn open() -> Tested {
    let update = |window: &mut Window, message| {
        window.update(message);
        Task::none()
    };
    fn view(window: &Window) -> rcubes::Element<'_, Message> {
        framed(window.view())
    }
    // no-label: a function
    Rig::new(Window::new(), view, update, (560.0, 260.0))
}

/// The notes over the lower part of the files.
fn drag(rig: &mut Tested) {
    let from = rig.find("Notes");
    rig.hold(from, Button::Left);
    rig.point(Point::new(from.x + 10.0, from.y));
    rig.point(Point::new(150.0, 215.0));
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("grid", open);
    shoot.take("grid-drag", || {
        let mut rig = open();
        drag(&mut rig);
        rig
    });
    shoot.take("grid-divided", || {
        let mut rig = open();
        drag(&mut rig);
        rig.let_go(Button::Left);
        // Beside everything, so that nothing looks different under the pointer.
        rig.point(Point::new(1.0, 1.0));
        rig
    });
}

#[test]
fn the_notes_are_dragged_below_the_files_and_stored() {
    let mut rig = open();
    drag(&mut rig);
    assert!(rig.app.stored.is_none());
    rig.let_go(Button::Left);
    rig.find("Call the garden shop.");
    rig.find("A picture");
    let again = restored(rig.app.stored.clone());
    assert_eq!(again.part(), rig.app.areas.part());
    assert_eq!(rig.app.areas.active(), Some(&Page::Notes));
    assert!(restored(None).is_empty());
}

#[test]
fn the_keyboard_moves_a_page_and_a_button_opens_one() {
    let mut rig = open();
    rig.named(Named::Tab);
    rig.press(
        Key::Named(Named::ArrowRight),
        Modifiers::COMMAND | Modifiers::SHIFT,
    );
    // The files are the last tab there, and the only area has the window.
    assert_eq!(rig.app.areas.shown(), [&Page::Files]);
    rig.app.areas.close(&Page::Preview);
    rig.app.areas.choose(&Page::Notes);
    rig.frame();
    let button = rig.find("Show the preview");
    rig.click(button);
    assert_eq!(rig.app.areas.shown(), [&Page::Preview]);
}
