use iced::Fill;
use iced::widget::{column, container};
use rcubes::Element;
use rcubes::focus::Window;
use rcubes::input::{self, field};
use rcubes::layout::{Buttons, Dialog, dialog, over, question};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Ask(Open),
    Name(String),
    Close,
    Delete,
    Rename,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Open {
    Delete,
    Rename,
}

struct App {
    open: Option<Open>,
    name: String,
}

fn view(app: &App) -> Element<'_, Message> {
    let page = column![
        input::button("Rename the folder", Some(Message::Ask(Open::Rename))),
        input::button("Delete the folder", Some(Message::Ask(Open::Delete))),
    ];
    let page = container(page.spacing(space::SMALL)).padding(space::LARGE);
    let dialog = app.open.map(|open| match open {
        Open::Delete => delete(),
        Open::Rename => rename(&app.name),
    });
    // Always `over`, also without a dialog.
    Window::new(over(page.width(Fill).height(Fill), dialog)).into()
}

fn delete<'a>() -> Dialog<'a, Message> {
    let buttons = Buttons::new()
        .danger("Delete the folder", Some(Message::Delete))
        .cancel("Cancel", Message::Close);
    question("Delete “Letters”?", "Its 12 files cannot be brought back.")
        .buttons(buttons)
        .close("Close", Message::Close)
}

fn rename(name: &str) -> Dialog<'_, Message> {
    let named = (!name.is_empty()).then_some(Message::Rename);
    let mut input = field("New name", name).on_input(Message::Name);
    if named.is_some() {
        input = input.on_submit(Message::Rename);
    }
    let buttons = Buttons::new()
        .accept("Rename", named)
        .cancel("Cancel", Message::Close);
    dialog("Rename the folder", input)
        .buttons(buttons)
        .close("Close", Message::Close)
}

fn update(app: &mut App, message: Message) {
    match message {
        Message::Ask(open) => app.open = Some(open),
        Message::Name(name) => app.name = name,
        // Here the program would also do it.
        Message::Close | Message::Delete | Message::Rename => app.open = None,
    }
}

// Below: only for the picture and the test.

use std::time::Duration;

use iced::keyboard::key::Named;
use iced::{Point, Task};
use rcubes::access;
use rcubes_test::Rig;

use super::Shoot;

struct Seen {
    app: App,
    sent: Vec<Message>,
}

fn shown(open: Option<Open>, height: f32) -> Rig<Seen, Message> {
    let app = App {
        open,
        name: "Letters".into(),
    };
    Rig::new(
        Seen {
            app,
            sent: Vec::new(),
        },
        |seen| view(&seen.app),
        |seen, message| {
            update(&mut seen.app, message.clone());
            seen.sent.push(message);
            Task::none()
        },
        (440.0, height),
    )
}

fn focused(rig: &mut Rig<Seen, Message>) -> String {
    let all = rig.result(access::tree()).unwrap_or_default();
    let focused = all.into_iter().find(|node| node.focused);
    focused.map(|node| node.info.label).unwrap_or_default()
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("dialog", || {
        let mut rig = shown(None, 220.0);
        rig.named(Named::Tab);
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        rig
    });
    shoot.take("dialog-content", || shown(Some(Open::Rename), 260.0));
}

#[test]
fn enter_leaves_everything_as_it_is_and_the_focus_goes_back() {
    let mut rig = shown(None, 220.0);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "Cancel");
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent, [Message::Ask(Open::Delete), Message::Close]);
    assert_eq!(focused(&mut rig), "Delete the folder");
}

#[test]
fn enter_in_the_field_renames_and_escape_does_not() {
    let mut rig = shown(Some(Open::Rename), 260.0);
    assert_eq!(focused(&mut rig), "New name");
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent, [Message::Rename]);
    let mut rig = shown(Some(Open::Rename), 260.0);
    rig.named(Named::Escape);
    assert_eq!(rig.app.sent, [Message::Close]);
}

#[test]
fn a_click_waits_and_one_beside_the_dialog_does_nothing() {
    let mut rig = shown(Some(Open::Delete), 220.0);
    // The dialog reads the real clock.
    std::thread::sleep(Duration::from_millis(450));
    rig.click(Point::new(4.0, 4.0));
    assert!(rig.app.sent.is_empty());
    let cancel = rig.find("Cancel");
    rig.click(cancel);
    assert_eq!(rig.app.sent, [Message::Close]);
}
