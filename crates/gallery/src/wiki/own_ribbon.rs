use iced::Task;
use iced::widget::column;
use rcubes::Element;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::ribbon::arrange::{Arrangement, GroupPlan, Part, QuickPlan, TabPlan};
use rcubes::ribbon::arranger::{self, Arranger, Offer};
use rcubes::ribbon::{self, Command, Group, Quick, Ribbon, Tab, Words};
use rcubes::theme::space;

#[derive(Debug, Clone)]
enum Message {
    Ribbon(ribbon::Event<String>),
    Run(&'static str),
    /// Somebody arranges the ribbon.
    Arrange(arranger::Event),
    Open(bool),
}

struct Photos {
    ribbon: ribbon::State<String>,
    /// What somebody made of the ribbon.
    all: Arrangement,
    /// The page on which it is arranged.
    page: arranger::State,
    open: bool,
    /// What a program writes into its settings.
    saved: String,
    done: Vec<&'static str>,
}

const COMMANDS: [(&str, Icon); 5] = [
    ("Copy", Icon::Copy),
    ("Paste", Icon::Paste),
    ("Share", Icon::Share),
    ("Print", Icon::Print),
    ("Sort", Icon::Sort),
];

fn command(name: &str) -> Option<Command<'static, Message>> {
    let (name, icon) = COMMANDS.into_iter().find(|(one, _)| *one == name)?;
    Some(Command::new(name, name, icon, Some(Message::Run(name))))
}

/// The groups of the program, by their keys. A key stays the same in every version and language.
fn group(key: &str) -> Option<Group<'static, Message>> {
    let (title, commands): (_, &[&str]) = match key {
        "edit" => ("Edit", &["Copy", "Paste"]),
        "give" => ("Give away", &["Share", "Print"]),
        "order" => ("Order", &["Sort"]),
        _ => return None,
    };
    let commands = commands.iter().filter_map(|name| command(name));
    Some(Group::new(title).stack(commands))
}

/// What the program itself calls a tab or a group.
fn named(part: Part<'_>) -> String {
    let name = match part {
        Part::Tab("start") => "Start",
        Part::Tab("view") => "View",
        Part::Group(_, "edit") => "Edit",
        Part::Group(_, "give") => "Give away",
        Part::Group(_, "order") => "Order",
        _ => "",
    };
    name.to_owned()
}

impl Photos {
    fn new(saved: String) -> Self {
        // The ribbon as the program brings it.
        let tabs = vec![
            TabPlan::new("start", ["edit", "give"].map(GroupPlan::new)),
            TabPlan::new("view", [GroupPlan::new("order")]),
        ];
        let (own, quick) = read(&saved);
        let all = Arrangement::new(tabs, QuickPlan::new(["Print"]))
            .offering(COMMANDS.map(|(name, _)| name))
            .saved(own, quick);
        Self {
            ribbon: ribbon::State::new(all.chosen("start").to_owned()),
            page: arranger::State::new(&all),
            all,
            open: false,
            saved,
            done: Vec::new(),
        }
    }

    /// The ribbon as it is arranged, open at this tab.
    fn band(&self, state: &ribbon::State<String>) -> Ribbon<'_, String, Message> {
        let make = |plan: &TabPlan| {
            // An own tab has its name from the arrangement.
            let title = plan.title(|key| {
                let name = named(Part::Tab(key));
                (!name.is_empty()).then_some(name)
            });
            Some(Tab::new(plan.key.clone(), title?))
        };
        let tabs = self.all.make_tabs("", make);
        let groups = self.all.make_groups(state.tab(), group, command);
        let words = Words::new("Commands").all_tabs("All tabs");
        let band = Ribbon::new(words, state, tabs, groups, Message::Ribbon);
        let bar = self.all.make_quick(command);
        match self.all.quick() {
            quick if !quick.shown => band,
            quick if quick.below => band.quick(Quick::below("Quick access", bar)),
            _ => band.quick(Quick::above("Quick access", bar)),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        if self.open {
            self.arrange()
        } else {
            let arrange = input::button("Arrange", Some(Message::Open(true)));
            column![self.band(&self.ribbon), arrange]
                .spacing(space::MEDIUM)
                .into()
        }
    }

    fn arrange(&self) -> Element<'_, Message> {
        let tab = self.page.tab().unwrap_or_default();
        // The picture shows the tab of the chosen row, or the nearest one while that is hidden.
        let shown = self.all.chosen(tab).to_owned();
        let picture = self.band(&ribbon::State::new(shown)).still();
        let offers = COMMANDS.map(|(name, _)| Offer::new(name, name));
        let page = Arranger::new(
            words(),
            &self.page,
            &self.all,
            named,
            offers.to_vec(),
            Message::Arrange,
        )
        .twice(self.all.twice(tab, group, command))
        .picture(picture)
        .fills();
        let done = input::button("Done", Some(Message::Open(false)));
        column![page, done].spacing(space::MEDIUM).into()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Ribbon(event) => self.ribbon.update(event),
            Message::Run(name) => self.done.push(name),
            Message::Open(open) => {
                // A name that was begun does not wait on the page.
                self.page.close();
                self.open = open;
            }
            Message::Arrange(event) => {
                let before = self.all.clone();
                let task = self.page.update(event, &mut self.all);
                // Only a change is written, so nothing is lost by a look at the page.
                if self.all != before {
                    self.saved = write(&self.all);
                }
                // Its tab may be gone or hidden.
                let tab = self.all.chosen(self.ribbon.tab()).to_owned();
                self.ribbon.replace(tab);
                return task;
            }
        }
        Task::none()
    }
}

/// One line for each tab, group and command: what it is, its key, `s` for shown and `o` for own, and its name.
fn write(all: &Arrangement) -> String {
    let marks = |shown, own| match (shown, own) {
        (true, true) => "so",
        (true, false) => "s",
        (false, true) => "o",
        (false, false) => "",
    };
    let mut lines = Vec::new();
    let mut line = |what: &str, key: &str, marks: &str, name: &Option<String>| {
        let name = name.as_deref().unwrap_or_default();
        lines.push([what, key, marks, name].join("\t"));
    };
    for tab in all.tabs() {
        line("tab", &tab.key, marks(tab.shown, tab.own), &tab.name);
        for group in &tab.groups {
            let marks = marks(group.shown, group.own);
            line("group", &group.key, marks, &group.name);
            for name in &group.commands {
                line("command", name, "", &None);
            }
        }
    }
    let quick = all.quick();
    let place = if quick.below { "below" } else { "above" };
    line("quick", place, marks(quick.shown, false), &None);
    for name in &quick.commands {
        line("in quick", name, "", &None);
    }
    lines.join("\n")
}

/// Whatever stands in the text, the arrangement takes what fits. A later version may write more fields.
fn read(saved: &str) -> (Vec<TabPlan>, Option<QuickPlan>) {
    let (mut tabs, mut quick) = (Vec::<TabPlan>::new(), None::<QuickPlan>);
    for line in saved.lines() {
        let [what, key, marks, name, ..] = line.split('\t').collect::<Vec<_>>()[..] else {
            continue;
        };
        let (shown, own) = (marks.contains('s'), marks.contains('o'));
        let name = (!name.is_empty()).then(|| name.to_owned());
        match (what, tabs.last_mut(), &mut quick) {
            ("tab", ..) => {
                let mut tab = TabPlan::new(key, []);
                (tab.shown, tab.own, tab.name) = (shown, own, name);
                tabs.push(tab);
            }
            ("group", Some(tab), _) => {
                let mut group = GroupPlan::new(key);
                (group.shown, group.own, group.name) = (shown, own, name);
                tab.groups.push(group);
            }
            ("command", Some(tab), _) => {
                if let Some(group) = tab.groups.last_mut() {
                    group.commands.push(key.to_owned());
                }
            }
            ("quick", ..) => {
                let mut bar = QuickPlan::default();
                (bar.shown, bar.below) = (shown, key == "below");
                quick = Some(bar);
            }
            ("in quick", _, Some(bar)) => bar.commands.push(key.to_owned()),
            _ => {}
        }
    }
    (tabs, quick)
}

/// `{}` stands for a name.
fn words() -> arranger::Words {
    let say = str::to_owned;
    arranger::Words {
        preview: say("Preview"),
        reset: say("Reset ribbon and quick access bar"),
        ask_reset: say("Put both back to the standard? This is lost:"),
        goes_own: say("Your own tabs and groups: {}"),
        goes_arranged: say("What you have hidden, moved or renamed"),
        goes_quick: say("Your quick access bar"),
        reset_now: say("Reset"),
        ribbon: say("Ribbon"),
        ribbon_note: say("Choose a tab or a group. One tab always shows."),
        shown: say("shown"),
        hidden: say("hidden"),
        own_shown: say("own, shown"),
        own_hidden: say("own, hidden"),
        show: say("Show"),
        hide: say("Hide"),
        up: say("Move up"),
        down: say("Move down"),
        rename: say("Rename"),
        remove: say("Remove"),
        new_tab: say("New tab"),
        new_group: say("New group"),
        name_tab: say("Name of the new tab"),
        name_group: say("Name of the new group in “{}”"),
        name_new: say("New name"),
        save: say("Save"),
        cancel: say("Cancel"),
        ask_tab: say("Remove the tab “{}” with its groups?"),
        ask_group: say("Remove the group “{}”?"),
        commands: say("Commands in “{}”"),
        commands_none: say("Still empty, so it does not show. Add a command."),
        unknown: say("not known to this version, stays kept"),
        twice: say("not shown: its menu is on this tab already"),
        command: say("Command"),
        find: say("Type to find a command"),
        nothing: say("No command has these words."),
        add: say("Add"),
        quick: say("Quick access bar"),
        quick_shown: say("Show the quick access bar"),
        place: say("Place"),
        above: say("Above the ribbon"),
        below: say("Below the ribbon"),
    }
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(size: (f32, f32), saved: &str) -> Rig<Photos, Message> {
    let mut photos = Photos::new(saved.to_owned());
    photos.open = true;
    Rig::new(photos, |photos| framed(photos.view()), Photos::update, size)
}

fn press(rig: &mut Rig<Photos, Message>, words: &str) {
    let at = rig.find(words);
    rig.click(at);
    rig.frame();
}

/// A tab with a group, made with the pointer and the keyboard.
fn make(rig: &mut Rig<Photos, Message>) {
    press(rig, "New tab");
    rig.write("My day");
    rig.named(Named::Enter);
    press(rig, "New group");
    rig.write("Often");
    rig.named(Named::Enter);
    for name in ["Share", "Sort"] {
        rig.write(name);
        rig.named(Named::Enter);
        press(rig, "Add");
    }
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("own-ribbon", || open((560.0, 640.0), ""));
    shoot.take("own-ribbon-group", || {
        let mut rig = open((560.0, 1000.0), "");
        make(&mut rig);
        rig
    });
}

#[test]
fn what_is_arranged_is_there_after_a_new_start() {
    let mut rig = open((560.0, 1200.0), "");
    make(&mut rig);
    press(&mut rig, "Show the quick access bar");
    let saved = rig.app.saved.clone();
    assert!(saved.contains("so\tMy day") && saved.contains("command\tSort"));
    let new = Photos::new(saved.clone());
    assert_eq!(write(&new.all), saved);
    assert!(new.all.quick().shown);
    // Nonsense does no harm.
    let new = Photos::new("tab\nrubbish\tx\ty\tz".to_owned());
    assert!(!new.all.changed().is_any());
}

#[test]
fn the_ribbon_follows_when_its_tab_is_hidden() {
    let mut rig = open((560.0, 1200.0), "");
    assert_eq!(rig.app.ribbon.tab(), "start");
    press(&mut rig, "Hide");
    assert_eq!(rig.app.ribbon.tab(), "view");
}

#[test]
fn what_a_later_version_wrote_is_read_and_kept_until_something_changes() {
    let mut rig = open((560.0, 1200.0), "");
    make(&mut rig);
    let more: Vec<_> = rig.app.saved.lines().map(|line| format!("{line}\tmore")).collect();
    let more = more.join("\n");
    assert_eq!(write(&Photos::new(more.clone()).all), rig.app.saved);
    let mut rig = open((560.0, 1200.0), &more);
    press(&mut rig, "Often");
    press(&mut rig, "New tab");
    assert_eq!(rig.app.saved, more, "nothing has changed yet");
    press(&mut rig, "Done");
    assert!(!rig.app.open && !rig.app.page.is_open());
}
