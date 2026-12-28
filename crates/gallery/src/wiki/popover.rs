use iced::widget::column;
use rcubes::Element;
use rcubes::float::Popover;
use rcubes::input;
use rcubes::theme::space;

#[derive(Default)]
struct App {
    open: bool,
    hidden: bool,
    preview: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Open,
    Close,
    Hidden(bool),
    Preview(bool),
}

fn update(app: &mut App, message: Message) {
    match message {
        Message::Open => app.open = true,
        Message::Close => app.open = false,
        Message::Hidden(on) => app.hidden = on,
        Message::Preview(on) => app.preview = on,
    }
}

fn view(app: &App) -> Element<'_, Message> {
    let options = input::button("Options", Some(Message::Open));
    let panel = app.open.then(|| {
        let (hidden, preview) = (!app.hidden, !app.preview);
        column![
            input::checkbox("Hidden files", app.hidden, Some(Message::Hidden(hidden))),
            input::switch("Preview", app.preview, Some(Message::Preview(preview))),
        ]
        .spacing(space::SMALL)
        .into()
    });
    let options = options.stop().expanded(app.open);
    Popover::new(options, "Options of the list", panel, Message::Close).into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<App, Message> {
    let update = |app: &mut App, message| {
        update(app, message);
        Task::none()
    };
    let mut rig = Rig::new(App::default(), |app| framed(view(app)), update, (200.0, 144.0));
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("popover", || {
        let mut rig = open();
        rig.named(Named::Space);
        rig
    });
}

#[test]
fn the_focus_goes_inside_and_comes_back() {
    let mut rig = open();
    rig.named(Named::Space);
    rig.named(Named::Tab);
    rig.named(Named::Space);
    assert!(rig.app.hidden && rig.app.preview && rig.app.open);
    rig.named(Named::Escape);
    assert!(!rig.app.open);
    rig.named(Named::Enter);
    assert!(rig.app.open, "the button has the focus again");
}

#[test]
fn a_click_on_its_button_closes_it() {
    let mut rig = open();
    let button = rig.find("Options");
    rig.click(button);
    assert!(!rig.app.open);
    rig.click(button);
    assert!(rig.app.open);
}
