use iced::widget::{center, column, text};
use rcubes::Element;
use rcubes::focus::Marked;
use rcubes::notice::{Pane, blank, spinner};
use rcubes::theme::space;

enum Mails {
    Loading,
    Here(Vec<String>),
    Failed(String),
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Load,
    Write,
}

fn view(mails: &Mails) -> Element<'_, Message> {
    match mails {
        Mails::Loading => Pane::loading("Loading the mails").into(),
        Mails::Failed(reason) => Pane::failed("The mails could not be loaded.")
            .reason(reason)
            .button(Marked::parse("&Try again"), Message::Load)
            .into(),
        Mails::Here(mails) if mails.is_empty() => Pane::empty("No mail yet.")
            .button(Marked::parse("&Write one"), Message::Write)
            .into(),
        Mails::Here(mails) => column(mails.iter().map(|mail| text(mail).into())).into(),
    }
}

/// Grey places that stand as the content will: a picture above its title.
fn album<'a>() -> Element<'a, Message> {
    let page = column![blank(160, 100), blank(120, 12)].spacing(space::SMALL);
    Pane::loading("Loading the album")
        .placeholder(page.padding(space::LARGE))
        .into()
}

/// A spinner with its words. The program knows who wants no motion.
fn search<'a>(still: bool) -> Element<'a, Message> {
    let turns = spinner("Searching the network").still(still);
    Pane::loading("Searching the network")
        .placeholder(center(turns))
        .into()
}

// Below: only for the picture and the test.

use std::time::Duration;

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

type View = fn(&App) -> Element<'_, Message>;

struct App {
    mails: Mails,
    sent: Vec<Message>,
}

fn shown(mails: Mails, view: View) -> Rig<App, Message> {
    let app = App {
        mails,
        sent: Vec::new(),
    };
    let update = |app: &mut App, message| {
        app.sent.push(message);
        Task::none()
    };
    let mut rig = Rig::new(app, view, update, (320.0, 220.0));
    rig.now += Duration::from_millis(300);
    rig.frame();
    rig
}

fn failed() -> Mails {
    Mails::Failed("The server does not answer.".to_owned())
}

pub fn pictures(shoot: &mut Shoot) {
    let all: View = |app| framed(view(&app.mails));
    shoot.all_looks("pane-loading", || shown(Mails::Loading, all));
    shoot.all_looks("pane-failed", || shown(failed(), all));
    shoot.take("pane-empty", || shown(Mails::Here(Vec::new()), all));
    shoot.take("pane-album", || shown(Mails::Loading, |_| framed(album())));
    shoot.take("pane-spinner", || {
        shown(Mails::Loading, |_| framed(search(true)))
    });
}

#[test]
fn the_keyboard_tries_again() {
    let mut rig = shown(failed(), |app| framed(view(&app.mails)));
    rig.find("The server does not answer.");
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig.app.mails = Mails::Here(Vec::new());
    rig.frame();
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent, [Message::Load, Message::Write]);
    rig.app.mails = Mails::Here(vec!["A letter".to_owned()]);
    rig.frame();
    rig.find("A letter");
}

#[test]
fn only_a_spinner_that_may_moves() {
    for (still, view) in [
        (true, (|app| framed(view(&app.mails))) as View),
        (true, |_| framed(album())),
        (true, |_| framed(search(true))),
        (false, |_| framed(search(false))),
    ] {
        let mut rig = shown(Mails::Loading, view);
        assert_eq!(rig.restless().is_none(), still);
    }
}
