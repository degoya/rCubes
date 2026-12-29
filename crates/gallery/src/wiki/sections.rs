use rcubes::Element;
use rcubes::icon::Icon;
use rcubes::layout::beneath;
use rcubes::list::Chosen;
use rcubes::sections::{Event, Part, Row, Section, Sections};

#[derive(Debug, Clone)]
enum Message {
    Bar(Event<&'static str, u32>),
    Eject(u32),
}

struct Place {
    id: u32,
    name: &'static str,
    free: Option<&'static str>,
}

struct Group {
    title: &'static str,
    open: bool,
    places: Vec<Place>,
}

struct Sidebar {
    groups: Vec<Group>,
    /// Where the user is.
    here: u32,
    /// Where the keyboard is.
    cursor: Chosen<Part<&'static str, u32>>,
}

impl Sidebar {
    fn row(&self, place: &Place) -> Row<u32, Message> {
        let row = Row::new(place.id, place.name)
            .icon(Icon::Folder)
            .current(place.id == self.here);
        match place.free {
            Some(free) => row
                .note(free)
                .button(Icon::Close, "Eject", Some(Message::Eject(place.id))),
            None => row,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let sections = self.groups.iter().map(|group| {
            let rows = group.places.iter().map(|place| self.row(place));
            Section::new(group.title, group.title, rows.collect()).open(group.open)
        });
        Sections::new("Places", sections, &self.cursor)
            .movable()
            .on_event(Message::Bar)
            .empty("No places yet")
            .into()
    }

    fn update(&mut self, message: Message) {
        let event = match message {
            Message::Bar(event) => event,
            Message::Eject(id) => {
                for group in &mut self.groups {
                    group.places.retain(|place| place.id != id);
                }
                return;
            }
        };
        self.cursor = Chosen::one(event.part());
        match event {
            Event::Open { key, .. } => self.here = key,
            Event::Fold { section, open } => {
                let group = self.groups.iter_mut().find(|group| group.title == section);
                if let Some(group) = group {
                    group.open = open;
                }
            }
            Event::Move { section, place } => {
                place.bring(&mut self.groups, &[section], |group| group.title);
            }
            _ => {}
        }
    }
}

/// What is known about a file, below the file itself. The titles are the keys.
fn inspector<'a>(
    preview: Element<'a, Event<&'static str, String>>,
    closed: &[&str],
    cursor: &'a Chosen<Part<&'static str, String>>,
) -> Element<'a, Event<&'static str, String>> {
    let facts = [
        ("General", vec![
            Row::fact("Name", "pond in the garden in spring.png"),
            Row::fact("Size", "2.2 MiB (2,310,556 bytes)"),
        ]),
        ("Rights", vec![Row::fact("Owner", "anna")]),
    ];
    let sections = facts
        .map(|(title, rows)| Section::new(title, title, rows).open(!closed.contains(&title)));
    let facts = Sections::facts("Facts", sections, cursor).on_event(|event| event);
    beneath(preview, Some(facts.into()))
}

// Below: only for the picture and the test.

use iced::keyboard::Modifiers;
use iced::keyboard::key::{Key, Named};
use iced::mouse::Button;
use iced::widget::{container, text};
use iced::{Fill, Task};
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<Sidebar, Message> {
    let place = |id, name, free| Place { id, name, free };
    let group = |title, open, places| Group {
        title,
        open,
        places,
    };
    let bar = Sidebar {
        groups: vec![
            group(
                "Favourites",
                true,
                vec![place(1, "Music", None), place(2, "Pictures", None)],
            ),
            group("Devices", true, vec![place(3, "Camera", Some("12 GB free"))]),
            group("Servers", false, vec![place(4, "Archive", None)]),
        ],
        here: 2,
        cursor: Chosen::default(),
    };
    let update = |bar: &mut Sidebar, message| {
        bar.update(message);
        Task::none()
    };
    Rig::new(bar, |bar| framed(bar.view()), update, (300.0, 240.0))
}

fn held() -> Rig<Sidebar, Message> {
    let mut rig = open();
    let (from, to) = (rig.find("Favourites"), rig.find("Devices"));
    rig.hold(from, Button::Left);
    rig.now += std::time::Duration::from_millis(400);
    rig.frame();
    rig.point(to);
    rig
}

struct File {
    closed: Vec<&'static str>,
    cursor: Chosen<Part<&'static str, String>>,
}

fn view(file: &File) -> Element<'_, Event<&'static str, String>> {
    let preview = container(text("The picture")).center(Fill);
    framed(inspector(preview.into(), &file.closed, &file.cursor))
}

fn file() -> Rig<File, Event<&'static str, String>> {
    let update = |file: &mut File, event| {
        if let Event::Fold { section, open } = event {
            file.closed.retain(|one| *one != section);
            if !open {
                file.closed.push(section);
            }
        }
        Task::none()
    };
    let file = File {
        closed: Vec::new(),
        cursor: Chosen::default(),
    };
    Rig::new(file, view, update, (380.0, 440.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("sections", || {
        let mut rig = open();
        rig.named(Named::Tab);
        rig.named(Named::ArrowDown);
        rig
    });
    shoot.take("sections-moving", held);
    shoot.take("sections-facts", file);
}

#[test]
fn a_section_folds_moves_and_goes_with_its_last_place() {
    let mut rig = held();
    rig.let_go(Button::Left);
    let titles = |rig: &Rig<Sidebar, Message>| {
        let groups = rig.app.groups.iter();
        groups.map(|group| group.title).collect::<Vec<_>>()
    };
    assert_eq!(titles(&rig), ["Devices", "Favourites", "Servers"]);
    rig.named(Named::Tab);
    rig.press(Key::Named(Named::ArrowUp), Modifiers::ALT);
    assert_eq!(titles(&rig), ["Favourites", "Devices", "Servers"]);
    let servers = rig.find("Servers");
    rig.click(servers);
    let archive = rig.find("Archive");
    rig.click(archive);
    assert_eq!(rig.app.here, 4);
    let camera = rig.find("Camera");
    rig.click(camera);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(!rig.texts().iter().any(|(text, _)| text == "Devices"));
}

#[test]
fn facts_fold() {
    let mut rig = file();
    let rights = rig.find("Rights");
    rig.click(rights);
    assert_eq!(rig.app.closed, ["Rights"]);
}
