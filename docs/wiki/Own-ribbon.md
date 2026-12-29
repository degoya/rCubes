# Own ribbon

A page on which people arrange a [ribbon](Ribbon.md) themselves: they hide, move and rename tabs and groups, make their own and fill them with the commands of your program, and do the same with the quick access bar. A picture above shows the ribbon as it is with that.

| Light | Dark |
| --- | --- |
| ![A picture of the ribbon, below it a list of its tabs and groups with buttons](pictures/own-ribbon-light.png) | ![The same in dark colours](pictures/own-ribbon-dark.png) |
| ![An own tab with the group “Often”, below it the two commands in it and a field to find another one](pictures/own-ribbon-group-light.png) | ![The same in dark colours](pictures/own-ribbon-group-dark.png) |

It belongs to the feature `ribbon`. There are two parts: the `Arrangement` knows what somebody made of the ribbon and makes tabs, groups and the bar of it, and the `Arranger` is the page. You can also use the arrangement alone, with a page of your own.

```rust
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
```

`State::update` changes the arrangement and gives a `Task` that leads the keyboard. Return it from your own `update`. The arrangement after it is the one to save.

## Save and load

The library has no format for a file. `all.tabs()` and `all.quick()` give everything, and all their fields are public. This program writes a line for each part:

```rust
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
```

`Arrangement::saved` takes whatever a file holds. A tab, a group or a command that another version of your program knows stays in it, and is there again when that version runs. Own tabs, groups and commands above the limits are cut when they are loaded, and so are fields of your file that your program does not read. Write the file only when the arrangement has changed, as the example does.

## Words

All of them come from your program, also what a screen reader says.

```rust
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
```

## The arrangement

| Call | What it does |
| --- | --- |
| `Arrangement::new(tabs, quick)` | The ribbon as your program brings it: a `TabPlan` for each tab with a `GroupPlan` for each group, by their keys, and a `QuickPlan` with the names of the commands in the bar |
| `.limited(Limits)` | How much somebody can make. Usual are 10 own tabs, 8 own groups in a tab, 12 commands in a group, 16 in the bar and 30 characters in a name. |
| `.offering(names)` | The commands that somebody can choose, by their names. Without it any name is taken. |
| `.saved(tabs, quick)` | What somebody made earlier. Call it last. |
| `TabPlan::fixed()`, `GroupPlan::fixed()` | It always shows and cannot be moved |
| `make_tabs(taken, make)`, `make_groups(tab, group, command)`, `make_quick(command)` | The parts for `Ribbon::new` and `Quick`. `make` gives a tab for each plan, also for an own one, and none for a key that your program does not know. `plan.title(usual)` is the title for it: the name that somebody gave, or that of your program. `taken` are the letters of what stands beside the tabs. |
| `twice(tab, group, command)` | The commands that `make_groups` leaves out, because their menu is in the tab already |
| `chosen(key)` | This tab, or the nearest one that shows. Ask it after each change and give the answer to `ribbon::State::replace`. |
| `allow_own(false)` | Nobody can make anything of their own now. What there is stays saved. |
| `changed()` | A `Changed`: what a reset would take away |
| `show`, `move_to`, `rename`, `add_tab`, `add_group`, `remove`, `fill`, `set_quick`, `reset` | The changes, for a page or a menu of your own. They take a `Part`, which is a tab or a group. |

## The page

| Call | What it does |
| --- | --- |
| `Arranger::new(words, &state, &arrangement, name, offers, message)` | The page. `name` gives the name that your program has for a `Part`, and `offers` are the commands to choose from, in the order in which they stand in the list. |
| `Offer::new(name, label)` | A command to choose |
| `.off(words)`, of an `Offer` | It cannot be added now. Where it stands already, the words say why it does not show. |
| `.picture(ribbon)` | The ribbon above the page, with `Ribbon::still`, which takes neither a click nor a key |
| `.twice(list)` | From `Arrangement::twice`, so that the page says why such a command does not show |
| `.no_quick()` | Without the quick access bar |
| `.renames_own()` | Only what somebody made can be renamed |
| `.fills()` | The page takes all its room and scrolls below the picture. Without it, it is as high as it has to be, for a page or a [dialog](Dialog.md) that scrolls by itself. |
| `.density(Density)` | How high the controls are, see [Distances and density](Distances-and-density.md) |
| `.look(look::Arranger)` | The parts in the style of your program, see [Look of your program](Look-of-your-program.md) |
| `State::tab()` | The tab of the chosen row, for the picture |
| `State::close()` | Puts a name or a question away and says whether there was one. Call it when somebody leaves the page. |
| `State::window(id)` | The window it is in, for a program with several |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous list, field or button |
| Arrows, Home, End, a letter | choose a row in a list |
| Alt with an arrow up or down | moves the row, as the buttons do |
| Enter, in the field of a name | takes the name |
| Escape | puts the name or the question away, also when the keyboard is elsewhere on the page. In a dialog the next Escape closes that. |

The keyboard always has a place: a new group leads to the choice of its first command, and after that to the next one. A question begins at the answer that changes nothing. When something is removed, the row before it is chosen.

A row can be dragged with the pointer or with a finger that rests on it first. A group stays in its tab, and a tab takes its groups along.

## Take care

- The keys of tabs, groups and commands are what is saved. Take the same ones in every version and in every language.
- An own group without a command does not show in the ribbon. The page says so.
- One tab always shows, so the last one cannot be hidden.
- A question on the page takes no click in the first moment, because that may have been meant for what stood there before.
- In a low window `.fills()` leaves the picture out, so that the list has room.
