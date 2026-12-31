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

use std::rc::Rc;

use rcubes::list::{Naming, Rename};
use rcubes::tree::{Draft, Spot};

/// Folders with files in them, that are moved and added.
struct Files {
    /// Each is followed by what is in it.
    all: Vec<Entry>,
    open: BTreeSet<u32>,
    chosen: Chosen<u32>,
    /// The folder that gets a new one, and its name so far.
    new: Option<(u32, String)>,
}

struct Entry {
    id: u32,
    name: String,
    depth: usize,
    is_folder: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Tree(Event<u32>),
    /// A button or a menu.
    NewFolder,
    Name(Naming),
}

impl Files {
    fn shown(&self) -> Vec<&Entry> {
        let is_open = |row: usize| self.open.contains(&self.all[row].id);
        let rows = open_rows(self.all.len(), |row| self.all[row].depth, is_open);
        rows.into_iter().map(|row| &self.all[row]).collect()
    }

    fn view(&self) -> Element<'_, Message> {
        let shown: Rc<[&Entry]> = self.shown().into();
        let entry = move |row: usize| shown[row];
        let keys = Keys::new(self.shown().len(), {
            let entry = entry.clone();
            move |row| entry(row).id
        });
        let (level, name) = (entry.clone(), entry.clone());
        let level = move |row| Level {
            depth: level(row).depth,
            open: level(row).is_folder.then(|| self.open.contains(&level(row).id)),
        };
        let may = |_: &[u32], spot: &Spot<u32>| {
            let into = spot.parent.and_then(|id| self.all.iter().find(|one| one.id == id));
            into.is_none_or(|into| into.is_folder)
        };
        let name = move |row| name(row).name.clone();
        let row = move |row| text(&entry(row).name).into();
        Tree::new("Files", keys, &self.chosen, level, name, row)
            .on_event(Message::Tree)
            .sortable(may)
            .draft(self.draft())
            .into()
    }

    /// The new folder is the first one in its parent.
    fn draft(&self) -> Option<Draft<'_, Message>> {
        let (parent, name) = self.new.as_ref()?;
        let shown = self.shown();
        let at = shown.iter().position(|entry| entry.id == *parent)?;
        let is_taken = self.all.iter().any(|entry| entry.name == *name);
        let field = Rename::new((), "Name of the new folder", name, Message::Name)
            .error(is_taken.then_some("There is one of this name."));
        Some(Draft::new(at + 1, shown[at].depth + 1, field))
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Tree(event) => {
                let ids: Vec<u32> = self.shown().iter().map(|entry| entry.id).collect();
                self.chosen.follow(&event, Arrows::Choose, &Keys::from(&ids[..]));
                match event {
                    Event::Turn { key, open: true } => _ = self.open.insert(key),
                    Event::Turn { key, open: false } => _ = self.open.remove(&key),
                    Event::Nest { keys, spot } => {
                        let all = &mut self.all;
                        spot.bring(all, &keys, |entry| entry.id, |entry| &mut entry.depth);
                    }
                    _ => {}
                }
            }
            Message::NewFolder => {
                let chosen = self.chosen.cursor();
                let mut folders = self.all.iter().filter(|entry| entry.is_folder);
                if let Some(folder) = folders.find(|entry| Some(&entry.id) == chosen) {
                    self.open.insert(folder.id);
                    self.new = Some((folder.id, String::new()));
                }
            }
            Message::Name(Naming::Typed(name)) => {
                if let Some((_, typed)) = &mut self.new {
                    *typed = name;
                }
            }
            Message::Name(Naming::Take) => self.add(),
            Message::Name(_) => self.new = None,
        }
    }

    fn add(&mut self) {
        let Some((parent, name)) = self.new.take() else {
            return;
        };
        let is_taken = self.all.iter().any(|entry| entry.name == name);
        if is_taken || name.is_empty() {
            // The field stays.
            self.new = Some((parent, name));
            return;
        }
        let id = self.all.iter().map(|entry| entry.id).max().unwrap_or(0) + 1;
        if let Some(at) = self.all.iter().position(|entry| entry.id == parent) {
            let depth = self.all[at].depth + 1;
            let folder = Entry { id, name, depth, is_folder: true };
            self.all.insert(at + 1, folder);
            self.chosen = Chosen::one(id);
        }
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use iced::mouse::Button;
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
    shoot.take("tree-moving", || {
        let mut rig = files();
        drag_mast(&mut rig, "Boat");
        rig
    });
    shoot.take("tree-new", || {
        let mut rig = files();
        rig.app.chosen = Chosen::one(1);
        rig.app.update(Message::NewFolder);
        rig.app.update(Message::Name(Naming::Typed("Boat".into())));
        // The words below the field come when it has been drawn once.
        for _ in 0..3 {
            rig.frame();
        }
        rig
    });
}

fn files() -> Rig<Files, Message> {
    let entry = |id, depth, name: &str, is_folder| Entry {
        id,
        name: name.into(),
        depth,
        is_folder,
    };
    let files = Files {
        all: vec![
            entry(1, 0, "Projects", true),
            entry(2, 1, "Boat", true),
            entry(3, 2, "Sails", false),
            entry(4, 1, "Costs", false),
            entry(5, 0, "Harbour", true),
            entry(6, 0, "Mast", false),
        ],
        open: [1, 2].into(),
        chosen: Chosen::one(6),
        new: None,
    };
    let update = |files: &mut Files, message| {
        files.update(message);
        Task::none()
    };
    Rig::new(files, |files| framed(files.view()), update, (300.0, 240.0))
}

/// Holds "Mast" over the row with this name.
fn drag_mast(rig: &mut Rig<Files, Message>, to: &str) {
    let from = rig.find("Mast");
    rig.hold(from, Button::Left);
    let to = rig.find(to);
    rig.point(to);
}

#[test]
fn a_file_goes_into_a_folder_and_a_folder_is_added() {
    let mut rig = files();
    drag_mast(&mut rig, "Boat");
    rig.let_go(Button::Left);
    let names = |rig: &Rig<Files, Message>| -> Vec<(String, usize)> {
        let all = rig.app.all.iter();
        all.map(|entry| (entry.name.clone(), entry.depth)).collect()
    };
    assert_eq!(names(&rig)[3], ("Mast".into(), 2));
    rig.app.chosen = Chosen::one(5);
    rig.app.update(Message::NewFolder);
    rig.frame();
    rig.frame();
    rig.write("Boat");
    rig.named(Named::Enter);
    assert!(rig.app.new.is_some(), "there is one of this name");
    rig.write("s");
    rig.named(Named::Enter);
    assert_eq!(names(&rig)[6], ("Boats".into(), 1));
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
