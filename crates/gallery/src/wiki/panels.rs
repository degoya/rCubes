use iced::Point;
use iced::widget::{column, container, scrollable, text};
use rcubes::Element;
use rcubes::focus::Window;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::panels::{Panel, PanelEvent, Panels, Place, Places, Words};
use rcubes::theme::space;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tool {
    Pens,
    Facts,
}

struct App {
    places: Places<Tool>,
    stored: Vec<Place<Tool>>,
    pen: &'static str,
}

#[derive(Debug, Clone)]
enum Message {
    Panel(PanelEvent<Tool>),
    Pen(&'static str),
    Open(Tool),
}

impl App {
    fn new() -> Self {
        let mut places = Places::new();
        places.open(Place::new(Tool::Pens, Point::new(24.0, 60.0)));
        places.open(Place::new(Tool::Facts, Point::new(260.0, 32.0)).size(220.0, 150.0));
        Self {
            stored: places.all(),
            pen: "Thin",
            places,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let words = Words {
            grip: "The arrows move it, with Shift they change its size".into(),
            fold: "Fold".into(),
            unfold: "Unfold".into(),
            close: "Close".into(),
        };
        let page = container(input::button("Show the pens", Some(Message::Open(Tool::Pens))));
        let page = page.padding(space::MEDIUM).width(iced::Fill).height(iced::Fill);
        let panels = Panels::new(page, &self.places, words, panel, Message::Panel);
        Window::new(panels.snap(8.0)).into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Panel(event) => {
                if self.places.follow(&event) {
                    self.stored = self.places.all();
                }
            }
            Message::Open(tool) => self.places.open(Place::new(tool, Point::new(24.0, 60.0))),
            Message::Pen(pen) => self.pen = pen,
        }
    }
}

fn panel<'a>(tool: &Tool) -> Panel<'a, Message> {
    match tool {
        Tool::Pens => {
            let pen = |name| input::button(name, Some(Message::Pen(name)));
            let pens = column![pen("Thin"), pen("Thick")].spacing(space::SMALL);
            Panel::new("Pens", pens).icon(Icon::Edit)
        }
        Tool::Facts => {
            let facts = text("A garden with twelve beds, seen from above. North is at the top.");
            Panel::new("Facts", scrollable(facts)).sizable(140.0, 90.0)
        }
    }
}

/// When the program starts again.
fn restored(stored: &[Place<Tool>]) -> Places<Tool> {
    Places::of(stored.iter().copied())
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use iced::{Task, mouse::Button};
use rcubes_test::Rig;

use super::Shoot;

type Tested = Rig<App, Message>;

fn open() -> Tested {
    let update = |app: &mut App, message| {
        app.update(message);
        Task::none()
    };
    // no-label: a function
    Rig::new(App::new(), App::view, update, (520.0, 240.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("floating-panels", open);
    shoot.take("floating-panels-folded", || {
        let mut rig = open();
        rig.app.update(Message::Panel(PanelEvent::Folded(Tool::Facts, true)));
        rig.frame();
        for _ in 0..2 {
            rig.named(Named::Tab);
        }
        rig
    });
}

#[test]
fn a_panel_is_dragged_stored_and_opened_again() {
    let mut rig = open();
    let head = rig.find("Pens");
    rig.hold(head, Button::Left);
    rig.point(Point::new(head.x + 40.0, head.y + 20.0));
    rig.let_go(Button::Left);
    let again = restored(&rig.app.stored);
    let at = |places: &Places<Tool>| places.get(&Tool::Pens).map(|place| place.at);
    assert_eq!(at(&again), Some(Point::new(64.0, 80.0)));
    rig.app.update(Message::Panel(PanelEvent::Closed(Tool::Pens)));
    rig.frame();
    assert_eq!(rig.app.stored.len(), 1);
    let show = rig.find("Show the pens");
    rig.click(show);
    let thick = rig.find("Thick");
    rig.click(thick);
    assert_eq!(rig.app.pen, "Thick");
    assert_eq!(at(&rig.app.places), Some(Point::new(24.0, 60.0)));
}
