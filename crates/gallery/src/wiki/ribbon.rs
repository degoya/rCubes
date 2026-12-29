use rcubes::Element;
use rcubes::float::Entry;
use rcubes::icon::Icon;
use rcubes::ribbon::{self, Command, Group, Quick, Ribbon, Tab, Words};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Start,
    View,
    Own,
}

#[derive(Debug, Clone)]
enum Message {
    /// Something in the ribbon itself, such as another tab or an open menu.
    Ribbon(ribbon::Event<Page>),
    Run(&'static str),
    ShowNames(bool),
}

struct Photos {
    ribbon: ribbon::State<Page>,
    own: Own,
    names: bool,
    done: Vec<&'static str>,
}

/// The name of a command, which is also its message here.
fn command(name: &'static str, icon: Icon) -> Command<'static, Message> {
    Command::new(name, name, icon, Some(Message::Run(name)))
}

impl Photos {
    fn new() -> Self {
        Self {
            ribbon: ribbon::State::new(Page::Start),
            own: Own {
                title: "My tools".to_owned(),
                groups: vec![("Every day".to_owned(), vec!["Share", "Print"])],
            },
            names: true,
            done: Vec::new(),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let tabs = vec![
            Tab::new(Page::Start, "Start").letters("S"),
            Tab::new(Page::View, "View").letters("V"),
            own_tab(&self.own),
        ];
        let groups = match self.ribbon.tab() {
            Page::Start => start(),
            Page::Own => own_groups(&self.own),
            Page::View => vec![
                Group::new("Show").stack([Command::new(
                    "names",
                    "Names",
                    Icon::Show,
                    Some(Message::ShowNames(!self.names)),
                )
                .check(self.names)
                .letters("N")]),
            ],
        };
        let words = Words::new("Commands")
            .all_tabs("All tabs")
            .more("More commands")
            .fold("Hide the commands")
            .unfold("Show the commands");
        Ribbon::new(words, &self.ribbon, tabs, groups, Message::Ribbon)
            .quick(quick())
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Ribbon(event) => self.ribbon.update(event),
            Message::Run(name) => self.done.push(name),
            Message::ShowNames(names) => self.names = names,
        }
    }
}

fn start() -> Vec<Group<'static, Message>> {
    // With a message and a menu it has two parts.
    let import = command("Import", Icon::Import).menu("Import from", || {
        ["Camera", "Folder"]
            .map(|from| Entry::new(from, Some(Message::Run(from))).into())
            .into()
    });
    vec![
        Group::new("New")
            .large(command("New album", Icon::FolderAdd).letters("N"))
            .large(import.letters("I")),
        // The first to lose their words.
        Group::new("Edit").quiet([
            command("Cut", Icon::Cut).letters("X").hint("Cut (Ctrl+X)"),
            command("Copy", Icon::Copy)
                .letters("C")
                .hint("Copy (Ctrl+C)"),
            // Without a message it is disabled.
            Command::new("Undo", "Undo", Icon::Undo, None).letters("U"),
        ]),
        Group::new("Give away")
            .large(command("Share", Icon::Share).letters("A"))
            .large(command("Print", Icon::Print).letters("P"))
            .large(command("Export", Icon::Export).letters("E"))
            .launcher(command("Settings of the printer", Icon::Settings).letters("O")),
    ]
}

/// A tab that somebody put together. The program keeps and saves it.
struct Own {
    title: String,
    /// The name of each group, and the commands in it.
    groups: Vec<(String, Vec<&'static str>)>,
}

fn own_tab(own: &Own) -> Tab<Page> {
    // Its name can be long, so it is cut before the others have no room.
    Tab::new(Page::Own, own.title.clone())
        .letters("O")
        .shrinks()
}

fn own_groups(own: &Own) -> Vec<Group<'static, Message>> {
    let of = |(name, commands): &(String, Vec<&'static str>)| {
        let commands = commands.iter().map(|name| command(name, Icon::Confirm));
        Group::new(name.clone()).stack(commands)
    };
    own.groups.iter().map(of).collect()
}

/// The same commands in sight on every tab.
fn quick() -> Quick<'static, Message> {
    let undo = command("Undo", Icon::Undo).letters("1");
    let print = command("Print", Icon::Print).letters("2");
    Quick::above("Quick access", [undo, print])
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(width: f32, height: f32) -> Rig<Photos, Message> {
    let update = |photos: &mut Photos, message| {
        photos.update(message);
        Task::none()
    };
    Rig::new(
        Photos::new(),
        |photos| framed(photos.view()),
        update,
        (width, height),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("ribbon", || open(560.0, 240.0));
    shoot.take("ribbon-narrow", || {
        let mut rig = open(280.0, 370.0);
        let more = rig.result(rcubes::access::tree()).unwrap_or_default();
        let more = more.iter().find(|node| node.info.label == "More commands");
        rig.click(more.expect("something has no room").bounds.center());
        rig
    });
    shoot.take("ribbon-letters", || {
        let mut rig = open(560.0, 240.0);
        rig.named(Named::F10);
        rig.write("s");
        rig
    });
}

#[test]
fn the_keyboard_reaches_a_command_in_two_ways() {
    let mut rig = open(560.0, 240.0);
    rig.named(Named::F10);
    rig.write("sc");
    assert_eq!(rig.app.done, ["Copy"]);
    // The bar, the tabs, the band.
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(rig.app.done, ["Copy", "New album"]);
    rig.named(Named::F10);
    rig.write("vn");
    assert!(!rig.app.names);
}

#[test]
fn an_own_tab_has_its_groups() {
    let mut rig = open(560.0, 240.0);
    rig.named(Named::F10);
    rig.write("o");
    rig.frame();
    let all = rig.texts();
    for words in ["My tools", "Every day", "Share", "Print"] {
        assert!(all.iter().any(|(text, _)| text == words), "{words}");
    }
    rig.named(Named::F10);
    rig.write("1");
    assert_eq!(rig.app.done, ["Undo"]);
}
