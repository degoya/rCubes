use rcubes::Element;
use rcubes::input::zoom;
use rcubes::status::status_bar;

/// What can be chosen, in percent.
const STEPS: [u16; 6] = [50, 75, 100, 125, 150, 200];

#[derive(Debug, Clone)]
enum Message {
    Zoom(u16),
}

fn view(percent: &u16) -> Element<'_, Message> {
    let smaller = STEPS.iter().rev().find(|step| *step < percent);
    let larger = STEPS.iter().find(|step| *step > percent);
    // At an end there is nothing to send, and the button is disabled.
    let ways = [smaller, larger].map(|step| step.map(|step| Message::Zoom(*step)));
    let zoom = zoom(format!("{percent} %"), ["Smaller", "Larger"], ways);
    status_bar("Status", "Page 1 of 3").part(zoom).into()
}

// Below: only for the pictures and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(percent: u16) -> Rig<u16, Message> {
    let update = |percent: &mut u16, Message::Zoom(to): Message| {
        *percent = to;
        Task::none()
    };
    Rig::new(percent, |percent| framed(view(percent)), update, (420.0, 72.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("zoom", || open(125));
    shoot.take("zoom-end", || open(200));
}

#[test]
fn it_goes_from_step_to_step() {
    let mut rig = open(125);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(rig.app, 100);
    rig.named(Named::ArrowRight);
    for _ in 0..9 {
        rig.named(Named::Enter);
    }
    assert_eq!(rig.app, 200);
}
