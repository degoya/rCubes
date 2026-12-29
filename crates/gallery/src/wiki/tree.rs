use std::collections::BTreeSet;

use iced::widget::text;
use rcubes::Element;
use rcubes::list::{Arrows, Chosen, Event, Keys};
use rcubes::tree::{Level, Tree, open_rows};

struct Folder {
    name: &'static str,
    /// In how many others it is.
    depth: usize,
}

struct Folders {
    /// Each is followed by what is in it. Their numbers are the keys.
    all: Vec<Folder>,
    open: BTreeSet<usize>,
    chosen: Chosen<usize>,
}

impl Folders {
    /// The folders that are to be seen.
    fn shown(&self) -> Vec<usize> {
        let depth = |folder: usize| self.all[folder].depth;
        open_rows(self.all.len(), depth, |folder| self.open.contains(&folder))
    }

    fn level(&self, folder: usize) -> Level {
        let depth = self.all[folder].depth;
        let next = self.all.get(folder + 1);
        let has_more = next.is_some_and(|next| next.depth > depth);
        Level {
            depth,
            open: has_more.then(|| self.open.contains(&folder)),
        }
    }

    fn view(&self) -> Element<'_, Event<usize>> {
        let shown = self.shown();
        let folder = move |row: usize| shown[row];
        let keys = Keys::new(self.shown().len(), folder.clone());
        let (level, name) = (folder.clone(), folder.clone());
        Tree::new(
            "Folders",
            keys,
            &self.chosen,
            move |row| self.level(level(row)),
            move |row| self.all[name(row)].name.to_owned(),
            move |row| text(self.all[folder(row)].name).into(),
        )
        .on_event(|event| event)
        .into()
    }

    fn update(&mut self, event: &Event<usize>) {
        let shown = self.shown();
        let keys = Keys::from(&shown[..]);
        self.chosen.follow(event, Arrows::Choose, &keys);
        match event {
            Event::Turn { key, open: true } => _ = self.open.insert(*key),
            Event::Turn { key, open: false } => _ = self.open.remove(key),
            _ => {}
        }
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<Folders, Event<usize>> {
    let folder = |depth, name| Folder { name, depth };
    let folders = Folders {
        all: vec![
            folder(0, "Inbox"),
            folder(1, "Receipts"),
            folder(1, "Travel"),
            folder(2, "Lisbon"),
            folder(0, "Drafts"),
            folder(0, "Projects"),
            folder(1, "Boat"),
        ],
        open: [0].into(),
        chosen: Chosen::one(1),
    };
    let update = |folders: &mut Folders, event| {
        folders.update(&event);
        Task::none()
    };
    Rig::new(folders, |folders| framed(folders.view()), update, (300.0, 200.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("tree", || {
        let mut rig = open();
        rig.named(Named::Tab);
        rig
    });
}

#[test]
fn a_folder_opens_and_closes() {
    let mut rig = open();
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowRight);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.chosen, Chosen::one(3), "into Travel");
    rig.named(Named::ArrowLeft);
    rig.named(Named::ArrowLeft);
    assert_eq!(rig.app.open, [0].into());
}
