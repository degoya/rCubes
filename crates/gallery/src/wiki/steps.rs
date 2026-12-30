use rcubes::Element;
use rcubes::input::{self, field};
use rcubes::layout::{Step, steps, wizard};

#[derive(Default)]
struct Album {
    step: usize,
    name: String,
    sorted: bool,
    made: bool,
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    To(usize),
    Name(String),
    Sorted(bool),
    Make,
    Cancel,
}

const NAMES: [&str; 3] = ["Name", "Options", "Check"];

fn view(album: &Album) -> Element<'_, Message> {
    let all = NAMES.into_iter().enumerate().map(|(at, name)| {
        // Only what is done leads back, so each step can have its message.
        let step = Step::new(name).on_press(Message::To(at));
        if at < album.step {
            step.done("done")
        } else {
            step
        }
    });
    let place = format!("Step {} of {}", album.step + 1, NAMES.len());
    let all = steps("New album", all, album.step, place);

    let (heading, page): (_, Element<'_, Message>) = match album.step {
        0 => {
            let name = field("Name of the album", &album.name).on_input(Message::Name);
            ("What is it called?", name.into())
        }
        1 => {
            let sorted = input::checkbox(
                "Sort the pictures by day",
                album.sorted,
                Some(Message::Sorted(!album.sorted)),
            );
            ("How shall it look?", sorted.into())
        }
        _ => ("Is this right?", album.name.as_str().into()),
    };
    let missing = album.name.is_empty().then(|| "Enter a name.".to_owned());

    let back = album.step.checked_sub(1).map(Message::To);
    let shown = wizard(all, page)
        .heading(heading)
        .missing(missing)
        .back("Back", back)
        .cancel("Cancel", Message::Cancel)
        .height(Some(150.0));
    if album.step + 1 < NAMES.len() {
        let next = Message::To(album.step + 1);
        shown.next("Next", Some(next)).into()
    } else {
        shown.finish("Make the album", Some(Message::Make)).into()
    }
}

fn update(album: &mut Album, message: Message) {
    match message {
        Message::To(step) => album.step = step,
        Message::Name(name) => album.name = name,
        Message::Sorted(sorted) => album.sorted = sorted,
        Message::Make => album.made = true,
        Message::Cancel => *album = Album::default(),
    }
}

/// Steps alone, one of them with a fault.
fn order<'a>() -> Element<'a, Message> {
    let all = [
        Step::new("Address").done("done"),
        Step::new("Payment").fault("The card has expired"),
        Step::new("Delivery"),
        Step::new("Confirm"),
    ];
    steps("Order", all, 2, "Step 3 of 4").into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes::access;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(step: usize, name: &str, size: (f32, f32)) -> Rig<Album, Message> {
    let album = Album {
        step,
        name: name.to_owned(),
        ..Album::default()
    };
    let update = |album: &mut Album, message| {
        update(album, message);
        Task::none()
    };
    Rig::new(album, |album| framed(view(album)), update, size)
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("wizard", || open(1, "Summer", (520.0, 270.0)));
    shoot.take("wizard-missing", || open(0, "", (520.0, 270.0)));
    shoot.take("wizard-narrow", || open(1, "Summer", (300.0, 270.0)));
    shoot.all_looks("steps", || {
        let update = |(): &mut (), _| Task::none();
        Rig::new((), |()| framed(order()), update, (560.0, 60.0))
    });
}

fn focused(rig: &mut Rig<Album, Message>) -> Vec<String> {
    let all = rig.result(access::tree()).unwrap_or_default();
    let focused = all.into_iter().filter(|node| node.focused);
    focused.map(|node| node.info.label).collect()
}

#[test]
fn it_goes_on_with_a_name_and_keeps_it() {
    let mut rig = open(0, "", (520.0, 270.0));
    let next = rig.find("Next");
    rig.click(next);
    assert_eq!(rig.app.step, 0, "the name is missing");
    rig.named(Named::Tab);
    while focused(&mut rig) != ["Name of the album"] {
        rig.named(Named::Tab);
    }
    rig.write("Summer");
    rig.click(next);
    assert_eq!(rig.app.step, 1);
    assert_eq!(focused(&mut rig), ["Sort the pictures by day"]);
    std::thread::sleep(std::time::Duration::from_millis(450));
    let first = rig.find("Name");
    rig.click(first);
    assert_eq!((rig.app.step, rig.app.name.as_str()), (0, "Summer"));
    assert_eq!(focused(&mut rig), ["Name of the album"]);
}

#[test]
fn enter_on_the_last_page_makes_it() {
    let mut rig = open(1, "Summer", (520.0, 270.0));
    let next = rig.find("Next");
    rig.click(next);
    assert_eq!(focused(&mut rig), ["Is this right?"]);
    rig.named(Named::Enter);
    assert!(rig.app.made);
}
