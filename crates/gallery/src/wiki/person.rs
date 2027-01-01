use iced::Center;
use iced::widget::{column, row, text};
use rcubes::Element;
use rcubes::image::Handle;
use rcubes::person::{person, photo};
use rcubes::theme::space;

struct Contact {
    name: &'static str,
    /// Made once, when the picture was read.
    picture: Option<Handle>,
}

fn view(contacts: &[Contact]) -> Element<'_, Message> {
    let rows = contacts.iter().map(|contact| {
        // The name stands beside it, so a screen reader need not say it twice.
        let face = person(contact.name).size(40.0).beside_name();
        row![face.picture(contact.picture.clone()), text(contact.name)]
            .spacing(space::MEDIUM)
            .align_y(Center)
            .into()
    });
    column(rows).spacing(space::SMALL).into()
}

/// The dots of a file that the program has read, each red, green, blue and how opaque it is.
fn read(width: u32, height: u32, dots: &[u8]) -> Option<Handle> {
    // Twice as large as it is shown, for windows at 200 percent.
    photo(width, height, dots, 80)
}

// Below: only for the picture and the test.

use iced::Task;
use iced::widget::Row;
use rcubes_test::Rig;

use super::{Shoot, framed};

type Message = ();

/// A sunset, which is no one.
fn sunset() -> Option<Handle> {
    let dot = |x: u32, y: u32| {
        let far = (f64::from(x) - 90.0).hypot(f64::from(y) - 70.0);
        // fixed-colour: they are the picture
        match (far < 26.0, y < 78) {
            (true, true) => [255, 226, 140, 255],
            (_, true) => [232, 140 + (y as u8 / 2), 110, 255],
            _ => [60, 70, 120, 255],
        }
    };
    let dots: Vec<_> = (0..120)
        .flat_map(|y| (0..180).flat_map(move |x| dot(x, y)))
        .collect();
    read(180, 120, &dots)
}

fn page(contacts: &[Contact; 4]) -> Element<'_, Message> {
    framed(view(contacts))
}

fn open() -> Rig<[Contact; 4], Message> {
    let names = ["Mia Example", "Ben van Sample", "Анна Пример", "?"];
    let mut contacts = names.map(|name| Contact {
        name,
        picture: None,
    });
    contacts[1].picture = sunset();
    Rig::new(contacts, page, |_, ()| Task::none(), (260.0, 220.0))
}

/// The colours that names get, and the sizes.
fn many() -> Rig<(), Message> {
const NAMES: [&str; 12] = [
        "Ed Yew", "Ada Oak", "Hal Fig", "Bo Pine", "Gus Bay", "Di Elm", "Ina Lime", "Cy Ash", "Flo Fir", "Jo Plum",
        "Анна Пример", "Émile Zoé",
    ];
    let view = |(): &()| {
        let faces = |names: &[&'static str], size| {
            let faces = names.iter().map(|name| person(*name).size(size).into());
            Row::with_children(faces).spacing(space::SMALL)
        };
        let all = column![
            faces(&NAMES[..6], 40.0),
            faces(&NAMES[6..], 40.0),
            row![
                person("Mia Example").size(24.0),
                person("Mia Example").size(32.0),
                person("Mia Example").size(64.0),
                person("").size(64.0),
            ]
            .spacing(space::SMALL)
            .align_y(Center),
        ];
        framed(all.spacing(space::SMALL))
    };
    Rig::new((), view, |(), ()| Task::none(), (320.0, 200.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("person", open);
    shoot.all_looks("person-colours", many);
}

#[test]
fn a_picture_takes_the_place_of_the_letters() {
    let mut rig = open();
    let texts: Vec<_> = rig.texts().into_iter().map(|(text, _)| text).collect();
    assert!(texts.contains(&"ME".to_owned()), "{texts:?}");
    assert!(texts.contains(&"АП".to_owned()));
    assert!(!texts.contains(&"BS".to_owned()));
}
