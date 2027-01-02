use iced::widget::{column, container, scrollable};
use rcubes::float::Select;
use rcubes::focus::Label;
use rcubes::icon::Icon;
use rcubes::input::{self, switch};
use rcubes::layout::{Entry, Group, Settings, card, columns, lines};
use rcubes::notice::{Kind, note};
use rcubes::tabs::{Tab, Tabs};
use rcubes::theme::space;
use rcubes::{Element, look};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Area {
    Look,
    Keys,
}

#[derive(Debug, Clone)]
enum Message {
    Area(Area),
    Look(&'static str),
    Stripes(bool),
    Sound(bool),
    Snap(bool),
    Open(bool),
    /// The program listens to the device, or stops that.
    Listen(bool),
}

struct App {
    area: Area,
    look: &'static str,
    stripes: bool,
    sound: bool,
    snap: bool,
    open: bool,
    listens: bool,
}

fn look_page(app: &App) -> Element<'_, Message> {
    let look = Select::new("Colours", ["Light", "Dark"], Some(app.look), Message::Look);
    let stripes = switch("Stripes", app.stripes, Some(Message::Stripes(!app.stripes)));
    let sound = switch("Sounds", app.sound, Some(Message::Sound(!app.sound)));
    Settings::new([
        Group::new("Window", [Entry::select(look), Entry::tick(stripes)]).icon(Icon::Theme),
        Group::new(
            "Messages",
            [Entry::tick(sound).about("When a letter comes in.")],
        )
        .icon(Icon::Notification),
    ])
    .cards(320.0)
    .into()
}

fn view(app: &App) -> Element<'_, Message> {
    let areas = vec![
        Tab::new(Area::Look, "Look").icon(Icon::Theme),
        Tab::new(Area::Keys, "Keys").icon(Icon::Keyboard),
    ];
    let areas = Tabs::new("Areas", areas, app.area, Message::Area)
        .more("All areas")
        .look(look::Tabs::areas());
    let page = match app.area {
        Area::Look => look_page(app),
        Area::Keys => keys_page(app),
    };
    let page = scrollable(container(page).padding(space::MEDIUM));
    column![areas, page].into()
}

fn keys_page(app: &App) -> Element<'_, Message> {
    let assign = input::button("Assign", Some(Message::Listen(true)));
    let play = Entry::button("Play", assign).waits(
        app.listens,
        "Press a button of the device",
        "Cancel",
        Message::Listen(false),
    );
    let stop = Entry::content("Stop", Label::new("Button 4".into()));
    let hint = note(Kind::Info, "Hint", "What the button did before is forgotten.");
    let device = card(column![lines([play, stop]), hint].spacing(space::SMALL)).title("Device");

    let snap = switch("Grid", app.snap, Some(Message::Snap(!app.snap)));
    let grid = card("The lines are 8 dots apart.")
        .title("Grid")
        .icon(Icon::Table)
        .head(snap.bare())
        .folds(app.open, Message::Open(!app.open));
    columns([device, grid], 320.0).into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes::access::{self, Role};
use rcubes::focus::Window;
use rcubes_test::Rig;

use super::Shoot;

fn open(area: Area, listens: bool, width: f32, height: f32) -> Rig<App, Message> {
    let app = App {
        area,
        look: "Light",
        stripes: true,
        sound: false,
        snap: true,
        open: true,
        listens,
    };
    let update = |app: &mut App, message| {
        match message {
            Message::Area(area) => app.area = area,
            Message::Look(look) => app.look = look,
            Message::Stripes(on) => app.stripes = on,
            Message::Sound(on) => app.sound = on,
            Message::Snap(on) => app.snap = on,
            Message::Open(open) => app.open = open,
            Message::Listen(on) => app.listens = on,
        }
        Task::none()
    };
    Rig::new(
        app,
        |app| Window::new(view(app)).into(),
        update,
        (width, height),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("settings-cards", || open(Area::Look, false, 720.0, 260.0));
    shoot.take("settings-cards-narrow", || {
        open(Area::Look, false, 340.0, 360.0)
    });
    shoot.take("settings-cards-waits", || {
        open(Area::Keys, true, 720.0, 320.0)
    });
}

#[test]
fn escape_ends_the_waiting_wherever_the_keyboard_is() {
    let mut rig = open(Area::Keys, true, 720.0, 260.0);
    rig.named(Named::Escape);
    assert!(!rig.app.listens);
}

#[test]
fn the_title_folds_the_card_and_the_switch_does_not() {
    let mut rig = open(Area::Keys, false, 720.0, 260.0);
    let grid = rig.find("Grid");
    rig.click(grid);
    assert!(!rig.app.open);
    let all = rig.result(access::tree()).unwrap_or_default();
    let snap = all.iter().find(|node| node.info.role == Role::Switch);
    let snap = snap.expect("the switch stays").bounds.center();
    rig.click(snap);
    assert!(!rig.app.snap && !rig.app.open);
}
