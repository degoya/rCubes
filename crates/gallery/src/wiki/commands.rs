use iced::Fill;
use iced::widget::column;
use rcubes::Element;
use rcubes::command::{Command, Shortcuts};
use rcubes::focus::Window;
use rcubes::icon::Icon;
use rcubes::input::Kind;
use rcubes::menu_bar::{MenuBar, State, Title};
use rcubes::shortcut::Chord;
use rcubes::theme::space;
use rcubes::toolbar::toolbar;

#[derive(Debug, Clone)]
enum Message {
    New,
    Save,
    SmallRows,
    Menus(State),
}

#[derive(Default)]
struct App {
    changed: bool,
    small: bool,
    menus: State,
}

/// With signs on a Mac, in words elsewhere.
fn shown(chord: &Chord) -> String {
    chord.shown(|_key| None)
}

impl App {
    /// What the program can do. Everything about a command stands here and nowhere else.
    fn commands(&self, shown: fn(&Chord) -> String) -> [Command<Message>; 3] {
        let keys = |keys: &str| keys.parse().ok();
        [
            Command::new("&New", Some(Message::New))
                .icon(Icon::Add)
                .shortcut(keys("Ctrl+N"), shown),
            Command::new("&Save", self.changed.then_some(Message::Save))
                .icon(Icon::Save)
                .shortcut(keys("Ctrl+S"), shown)
                .reason("Nothing has changed"),
            Command::new("Small &rows", Some(Message::SmallRows))
                .shortcut(keys("F6"), shown)
                .on(self.small),
        ]
    }

    /// The program gives the `shown` above. A test gives one that is the same on every system.
    fn view(&self, shown: fn(&Chord) -> String) -> Element<'_, Message> {
        let all = self.commands(shown);
        let [new, save, small] = &all;
        let titles = vec![
            Title::new("&File", vec![new.entry().into(), save.entry().into()]),
            Title::new("&View", vec![small.entry().into()]),
        ];
        let page = column![
            MenuBar::new("Menus", titles, self.menus, Message::Menus),
            toolbar("Tools", "More tools", [new.tool(), save.tool(), small.tool()]),
            save.button().kind(Kind::Main),
        ];
        let page = page.spacing(space::MEDIUM).width(Fill).height(Fill);
        // Round everything, so that it hears a key last.
        Shortcuts::new(Window::new(page), &all).into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::New => self.changed = true,
            Message::Save => self.changed = false,
            Message::SmallRows => self.small = !self.small,
            Message::Menus(state) => self.menus = state,
        }
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::{Key, Modifiers, key::Named};
use rcubes::access::{self, Role};
use rcubes_test::Rig;

use super::Shoot;

/// The same on every system.
fn in_words(app: &App) -> Element<'_, Message> {
    app.view(|chord| chord.words(|_key| None))
}

fn open() -> Rig<App, Message> {
    let update = |app: &mut App, message| {
        app.update(message);
        Task::none()
    };
    let app = App {
        small: true,
        ..App::default()
    };
    Rig::new(app, in_words, update, (300.0, 150.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("commands", || {
        let mut rig = open();
        let file = rig.find("File");
        rig.click(file);
        rig
    });
}

#[test]
fn the_keys_work_as_long_as_the_command_does() {
    let mut rig = open();
    let press = |rig: &mut Rig<App, Message>, key: &str| {
        rig.press(Key::Character(key.into()), Modifiers::CTRL);
    };
    press(&mut rig, "n");
    assert!(rig.app.changed);
    press(&mut rig, "s");
    assert!(!rig.app.changed);
    rig.named(Named::F6);
    assert!(!rig.app.small);
}

#[test]
fn the_button_and_the_tool_know_it_too() {
    let mut rig = open();
    for changed in [false, true] {
        rig.app.changed = changed;
        rig.frame();
        let nodes = rig.result(access::tree()).expect("the controls");
        let is_save =
            |node: &&access::Node| node.info.role == Role::Button && node.info.label == "Save";
        let saves: Vec<_> = nodes.iter().filter(is_save).collect();
        assert_eq!(saves.len(), 2);
        assert!(saves.iter().all(|node| node.info.state.disabled != changed));
    }
    assert!(!shown(&"F6".parse().expect("a chord")).is_empty());
}
