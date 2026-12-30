use iced::Task;
use iced::widget::column;
use rcubes::Element;
use rcubes::image::{Handle, View, viewer};
use rcubes::input::zoom;

struct App {
    /// The program has opened the file and made this of it.
    photo: Handle,
    view: View,
}

#[derive(Debug, Clone)]
enum Message {
    Seen(View),
}

fn view(app: &App) -> Element<'_, Message> {
    let seen = app.view;
    let ways = [
        seen.can_farther().then(|| Message::Seen(seen.farther())),
        seen.can_nearer().then(|| Message::Seen(seen.nearer())),
    ];
    let percent = format!("{} %", seen.percent());
    let zoom = zoom(percent, ["Smaller", "Larger"], ways).fit(
        "Fit",
        seen.fit,
        Some(Message::Seen(seen.fitted())),
    );
    let photo = viewer("Hills in the evening", app.photo.clone(), seen, Message::Seen);
    column![photo, zoom].spacing(8).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    let Message::Seen(view) = message;
    app.view = view;
    Task::none()
}

// Below: only for the pictures and the test.

use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};
use crate::pages::seen::hills;

fn open() -> Rig<App, Message> {
    let app = App {
        photo: hills(),
        view: View::default(),
    };
    let mut rig = Rig::new(app, |app| framed(view(app)), update, (360.0, 280.0));
    rig.frame();
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("picture", open);
    shoot.take("picture-larger", || {
        let mut rig = open();
        rig.named(Named::Tab);
        for _ in 0..4 {
            rig.write("+");
        }
        rig
    });
}

#[test]
fn plus_and_f_change_its_size() {
    let mut rig = open();
    let fitted = rig.app.view.scale;
    assert!(rig.app.view.fit && fitted < 1.0);
    rig.named(Named::Tab);
    rig.write("+");
    assert!(!rig.app.view.fit && rig.app.view.scale > fitted);
    rig.write("f");
    assert!(rig.app.view.fit);
}
