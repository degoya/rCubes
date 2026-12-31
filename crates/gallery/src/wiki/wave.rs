use iced::widget::column;
use rcubes::Element;
use rcubes::theme::{Rgb, space};
use rcubes::wave::{self, Beats, Hold, Mark, Part, Peaks, Pin, Span};

struct Song {
    peaks: Peaks,
    /// The second that plays. The sound says it for each picture.
    at: f64,
    view: f64,
    held: bool,
    marks: Vec<Mark>,
}

#[derive(Debug, Clone)]
enum Message {
    Hold(Hold),
    View(f64),
    GoTo(f64),
    Jump(usize),
}

fn view(song: &Song) -> Element<'_, Message> {
    let beats = Beats::Even {
        first: 0.0,
        long: 0.5,
        bar: 4,
    };
    let round = Span {
        from: 32.0,
        to: 34.0,
        on: true,
    };
    let near = wave::running("Sound", &song.peaks, song.at)
        .view(song.view)
        .beats(beats)
        .marks(song.marks.clone())
        .span(Some(round))
        .on_hold(Message::Hold)
        .on_view(2.0..=32.0, Message::View)
        .on_mark(Message::Jump);
    let all = wave::whole("Place in the song", &song.peaks, song.at)
        .words(format!("Second {:.0}", song.at))
        .marks(song.marks.clone())
        .on_seek(Message::GoTo);
    column![near, all].spacing(space::SMALL).into()
}

/// Loops that are stored, one of them held just now, and the place where the sound goes on after it.
fn stored(song: &Song) -> Element<'_, Message> {
    let part = |from, to, color, held| Part { from, to, color, held };
    let parts = song.marks.windows(2).enumerate().map(|(at, two)| {
        part(two[0].at, two[0].at + 2.0, two[0].color, at == 0)
    });
    let pins = song.marks.iter().map(|mark| Pin {
        at: mark.at,
        color: mark.color,
        above: false,
    });
    wave::running("Sound", &song.peaks, song.at)
        .mixed()
        .parts(parts)
        .pins(pins)
        .also_at(Some(song.at + 1.5))
        .on_hand(|_grip, hold| Message::Hold(hold))
        .into()
}

fn update(song: &mut Song, message: Message) {
    match message {
        // The sound stops as long as it is held.
        Message::Hold(Hold::Start) => song.held = true,
        Message::Hold(Hold::By(seconds)) => song.at += seconds,
        Message::Hold(Hold::End) => song.held = false,
        Message::View(seconds) => song.view = seconds,
        Message::GoTo(second) => song.at = second,
        Message::Jump(mark) => song.at = song.marks[mark].at,
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use iced::mouse::Button;
use rcubes_test::Rig;

use super::{Shoot, framed};
use crate::pages::mixer::invented;

fn open() -> Rig<Song, Message> {
    rig(|song| framed(view(song)), 160.0)
}

fn rig(view: fn(&Song) -> Element<'_, Message>, height: f32) -> Rig<Song, Message> {
    let mark = |at, color, words: &str| Mark {
        at,
        color,
        words: words.into(),
    };
    let song = Song {
        peaks: invented(90),
        at: 31.2,
        view: 8.0,
        held: false,
        marks: vec![
            mark(28.0, Rgb([200, 90, 20]), "Verse"), // fixed-colour: a mark has its own
            mark(34.0, Rgb([20, 140, 110]), "2"), // fixed-colour: a mark has its own
            mark(60.0, Rgb([90, 60, 200]), "3"), // fixed-colour: a mark has its own
        ],
    };
    let update = |song: &mut Song, message| {
        update(song, message);
        Task::none()
    };
    Rig::new(song, view, update, (640.0, height))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("wave", open);
    shoot.take("wave-parts", || rig(|song| framed(stored(song)), 128.0));
}

#[test]
fn it_is_held_moved_and_sent_elsewhere() {
    let mut rig = open();
    let near = iced::Point::new(500.0, 70.0);
    rig.hold(near, Button::Left);
    assert!(rig.app.held);
    rig.point(near - iced::Vector::new(100.0, 0.0));
    assert!(rig.app.at > 31.2);
    rig.let_go(Button::Left);
    assert!(!rig.app.held);
    rig.named(Named::Tab);
    rig.named(Named::Home);
    assert_eq!(rig.app.at, 0.0);
}
