use iced::widget::column;
use rcubes::Element;
use rcubes::notice::{Amount, ring, spinner};
use rcubes::theme::space;

struct Work {
    /// Nobody knows how long it takes.
    loading: bool,
    /// How many of a hundred pictures are saved.
    saved: u8,
    /// Somebody wants no motion.
    still: bool,
}

fn view(work: &Work) -> Element<'_, ()> {
    let amount = match work.saved {
        100 => Amount::Done,
        saved => Amount::Part(f32::from(saved) / 100.0),
    };
    let saving = ring("Saving the pictures", amount).words(format!("{} %", work.saved));
    let loading = work
        .loading
        .then(|| spinner("Looking for pictures").still(work.still));
    column![saving].push(loading).spacing(space::MEDIUM).into()
}

// Below: only for the picture and the test.

use std::time::Duration;

use iced::Task;
use iced::window::RedrawRequest;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(saved: u8, loading: bool, still: bool) -> Rig<Work, ()> {
    let work = Work {
        loading,
        saved,
        still,
    };
    let height = if loading { 86.0 } else { 53.0 };
    let mut rig = Rig::new(
        work,
        |work| framed(view(work)),
        |_, ()| Task::none(),
        (260.0, height),
    );
    // So that the arc is not at its beginning.
    rig.frame();
    rig.now += Duration::from_millis(300);
    rig.frame();
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("spinner", || open(40, true, false));
    shoot.take("spinner-still", || open(40, true, true));
    shoot.take("ring-done", || open(100, false, false));
}

#[test]
fn only_the_spinner_moves() {
    assert_ne!(open(40, true, false).frame(), RedrawRequest::Wait);
    assert_eq!(open(40, true, true).frame(), RedrawRequest::Wait);
    assert_eq!(open(40, false, false).frame(), RedrawRequest::Wait);
}
