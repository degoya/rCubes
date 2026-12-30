//! Smaller and larger.

use iced_core::keyboard::key::Named;
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use crate::access::{self, Node, Role};
use crate::focus::Window;
use crate::input::zoom;
use crate::status::status_bar;

struct App {
    percent: u16,
    fit: bool,
    in_bar: bool,
}

#[derive(Debug, Clone)]
enum Message {
    To(u16),
    Fit,
}

fn view(app: &App) -> Element<'_, Message> {
    let to = |is_end: bool, percent| (!is_end).then_some(Message::To(percent));
    let ways = [
        to(app.percent <= 50, app.percent - 50),
        to(app.percent >= 200, app.percent + 50),
    ];
    let zoom = zoom(format!("{} %", app.percent), ["Smaller", "Larger"], ways).fit(
        "Fit",
        app.fit,
        Some(Message::Fit),
    );
    if app.in_bar {
        let bar = status_bar("Status", "Ready").part(zoom);
        return Window::new(bar).into();
    }
    Window::new(zoom).into()
}

fn rig(in_bar: bool) -> Rig<App, Message> {
    rcubes_test::load_font(crate::icon::FONT);
    let app = App {
        percent: 100,
        fit: false,
        in_bar,
    };
    let update = |app: &mut App, message| {
        match message {
            Message::To(percent) => app.percent = percent,
            Message::Fit => app.fit = !app.fit,
        }
        Task::none()
    };
    Rig::new(app, view, update, (400.0, 60.0))
}

fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(access::tree()).expect("the controls")
}

fn focused(rig: &mut Rig<App, Message>) -> String {
    let nodes = nodes(rig).into_iter();
    let mut nodes = nodes.filter(|node| node.focused);
    nodes.next().map(|node| node.info.label).unwrap_or_default()
}

#[test]
fn it_goes_in_steps_and_is_grey_at_its_ends() {
    let mut rig = rig(false);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Smaller");
    rig.named(Named::Enter);
    assert_eq!(rig.app.percent, 50);
    let ends = |rig: &mut Rig<App, Message>| {
        let nodes = nodes(rig);
        ["Smaller", "Larger"].map(|name| {
            let node = nodes.iter().find(|node| node.info.label == name);
            node.expect("a button").info.state.disabled
        })
    };
    assert_eq!(ends(&mut rig), [true, false]);
    rig.app.percent = 200;
    rig.frame();
    assert_eq!(ends(&mut rig), [false, true]);
    let group = nodes(&mut rig).into_iter();
    let mut group = group.filter(|node| node.info.role == Role::Group);
    assert_eq!(group.next().expect("a group").info.label, "200 %");
}

#[test]
fn the_button_for_all_of_it_stays_pressed() {
    let mut rig = rig(false);
    let fit = nodes(&mut rig)
        .into_iter()
        .find(|node| node.info.label == "Fit");
    let place = fit.expect("a button").bounds;
    assert!(place.width >= 24.0 && place.height >= 24.0);
    rig.click(place.center());
    let fit = nodes(&mut rig)
        .into_iter()
        .find(|node| node.info.label == "Fit");
    assert_eq!(fit.expect("a button").info.state.checked, Some(true));
}

#[test]
fn nothing_moves_away_below_the_pointer() {
    let mut rig = rig(false);
    let larger = |rig: &mut Rig<App, Message>| {
        let mut nodes = nodes(rig).into_iter();
        nodes
            .find(|node| node.info.label == "Larger")
            .expect("a button")
            .bounds
    };
    let before = larger(&mut rig);
    rig.app.percent = 50;
    rig.frame();
    assert_eq!(larger(&mut rig), before);
}

#[test]
fn in_a_status_bar_the_arrows_lead_through_it() {
    let mut rig = rig(true);
    rig.named(Named::Tab);
    let mut seen = vec![focused(&mut rig)];
    for _ in 0..2 {
        rig.named(Named::ArrowRight);
        seen.push(focused(&mut rig));
    }
    assert_eq!(seen, ["Smaller", "Larger", "Fit"]);
}
