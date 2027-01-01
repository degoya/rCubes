use iced::Task;
use iced::widget::column;
use rcubes::Element;
use rcubes::branch::{Branch, BranchField, Branches, Event, Outcome};
use rcubes::theme::space;

struct App {
    folder: Branches<u32>,
    subjects: Branches<u32>,
}

#[derive(Debug, Clone)]
enum Message {
    Folder(Event<u32>),
    Subjects(Event<u32>),
    /// What is in a folder is there.
    Loaded(u32, Vec<Branch<u32>>),
}

/// The folders in the order of the tree, each with how deep it stands.
fn folders() -> Branches<u32> {
    Branches::new([
        Branch::new(1, "House", 0),
        Branch::new(2, "Kitchen", 1),
        Branch::new(3, "Pantry", 2).keywords("food"),
        Branch::new(4, "Cellar", 1),
        Branch::new(5, "Garden", 0),
        Branch::new(6, "Shed", 1),
        // What is in it is asked for when somebody opens it.
        Branch::new(7, "Archive", 0).later(),
    ])
}

fn subjects() -> Branches<u32> {
    Branches::new([
        // Only what is in it can be chosen.
        Branch::new(1, "Nature", 0).only_opens(),
        Branch::new(2, "Birds", 1),
        Branch::new(3, "Trees", 1),
        Branch::new(4, "Technology", 0).only_opens(),
        Branch::new(5, "Bridges", 1),
    ])
    .several()
}

fn view(app: &App) -> Element<'_, Message> {
    let clear = "Clear the search";
    let folder = BranchField::new("Folder", clear, &app.folder, Message::Folder)
        .placeholder("No folder")
        .search("Search")
        .empty("Nothing found")
        .loading("loading");
    let subjects = BranchField::new("Subjects", clear, &app.subjects, Message::Subjects)
        .placeholder("No subject")
        .search("Search")
        .empty("Nothing found");
    column![folder, subjects].spacing(space::SMALL).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Folder(event) => {
            if let Some(Outcome::Wants(folder)) = app.folder.update(event) {
                return Task::perform(load(), move |found| Message::Loaded(folder, found));
            }
        }
        Message::Loaded(folder, found) => app.folder.fill(&folder, found),
        Message::Subjects(event) => {
            app.subjects.update(event);
        }
    }
    Task::none()
}

/// Your program reads them from where they are.
async fn load() -> Vec<Branch<u32>> {
    vec![Branch::new(8, "Last year", 0), Branch::new(9, "Before", 0)]
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(subjects_too: bool) -> Rig<App, Message> {
    let subjects = if subjects_too {
        subjects().chosen([2, 5])
    } else {
        subjects()
    };
    let app = App {
        folder: folders().chosen([3]),
        subjects,
    };
    Rig::new(app, |app| framed(view(app)), update, (300.0, 380.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("branch", || {
        let mut rig = open(true);
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        rig
    });
    shoot.take("branch-search", || {
        let mut rig = open(true);
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        rig.write("house cel");
        rig
    });
    shoot.take("branch-several", || {
        let mut rig = open(true);
        rig.named(Named::Tab);
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        rig
    });
}

#[test]
fn a_folder_is_found_and_one_that_loads_later_too() {
    let mut rig = open(false);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig.write("shed");
    rig.named(Named::Enter);
    assert_eq!(rig.app.folder.picked().collect::<Vec<_>>(), [&6]);
    rig.named(Named::Enter);
    for key in [Named::End, Named::ArrowRight, Named::ArrowRight, Named::Enter] {
        rig.named(key);
    }
    let picked: Vec<_> = rig.app.folder.picked().collect();
    assert_eq!(picked, [&8]);
    assert_eq!(rig.app.folder.way(&8), ["Archive", "Last year"]);
}

#[test]
fn several_subjects_are_ticked() {
    let mut rig = open(false);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    for word in ["bird", "bridge"] {
        rig.write(word);
        rig.named(Named::Enter);
        rig.named(Named::Escape);
    }
    assert_eq!(rig.app.subjects.picked().collect::<Vec<_>>(), [&2, &5]);
}
