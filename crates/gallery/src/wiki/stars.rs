use rcubes::Element;
use rcubes::input;
use rcubes::theme::Rgb;

struct Song {
    stars: f64,
    /// What all listeners gave.
    average: f64,
}

#[derive(Debug, Clone)]
enum Message {
    /// 0 when somebody takes the stars back.
    Rated(f64),
}

fn view(song: &Song) -> Element<'_, Message> {
    input::stars("Rating", song.stars, format!("{} of 5", song.stars))
        .halves()
        .on_change(Message::Rated)
        .into()
}

fn update(song: &mut Song, message: Message) {
    match message {
        Message::Rated(stars) => song.stars = stars,
    }
}

/// Only shown, in another colour, and small enough for a list.
fn average(song: &Song) -> Element<'_, Message> {
    // fixed-colour: gold, as many programs show stars
    let gold = Rgb([0xf2, 0xb0, 0x1e]);
    input::stars("Average", song.average, format!("{} of 5", song.average))
        .size(16.0)
        .tint(gold)
        .read_only()
        .into()
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use iced::{Point, Task};
use rcubes::access;
use rcubes_test::Rig;

use super::{Shoot, framed};

const SONG: Song = Song {
    stars: 3.5,
    average: 4.3,
};

fn rig(view: fn(&Song) -> Element<'_, Message>, size: (f32, f32)) -> Rig<Song, Message> {
    let update = |song: &mut Song, message| {
        update(song, message);
        Task::none()
    };
    Rig::new(SONG, view, update, size)
}

fn open() -> Rig<Song, Message> {
    rig(|song| framed(view(song)), (260.0, 88.0))
}

fn disabled(song: &Song) -> Element<'_, Message> {
    input::stars("Rating", song.stars, "3.5 of 5").into()
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("stars", || {
        let mut rig = open();
        rig.named(Named::Tab);
        rig
    });
    shoot.take("stars-average", || rig(|song| framed(average(song)), (260.0, 80.0)));
    shoot.take("stars-disabled", || rig(|song| framed(disabled(song)), (260.0, 88.0)));
}

#[test]
fn a_press_gives_a_half_and_another_one_takes_all_back() {
    let mut rig = open();
    let place = rig.result(access::tree()).expect("the stars")[0].bounds;
    // The left half of the second star.
    let half = Point::new(place.x + place.width * 0.25, place.center_y());
    rig.click(half);
    assert_eq!(rig.app.stars, 1.5);
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.stars, 2.0);
    rig.named(Named::Delete);
    assert_eq!(rig.app.stars, 0.0);
}
