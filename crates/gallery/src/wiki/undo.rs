use iced::Fill;
use iced::widget::{Column, column, text};
use rcubes::Element;
use rcubes::command::{Command, Shortcuts};
use rcubes::focus::Window;
use rcubes::icon::Icon;
use rcubes::input::field;
use rcubes::menu_bar::{MenuBar, State, Title};
use rcubes::shortcut::Chord;
use rcubes::theme::space;
use rcubes::toolbar::toolbar;
use rcubes::undo::History;

#[derive(Debug, Clone)]
enum Message {
    Delete,
    Typed(String),
    Undo,
    Redo,
    Save,
    Menus(State),
}

/// What was changed, with what is needed for the way back.
enum Step {
    Deleted(usize, String),
    /// The other name: before undo the old one, after it the new one.
    Renamed(usize, String),
}

struct App {
    rows: Vec<String>,
    history: History<Step>,
    menus: State,
}

/// With signs on a Mac, in words elsewhere.
fn shown(chord: &Chord) -> String {
    chord.shown(|_key| None)
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            // Two can come at once, before the view has disabled the command. One row stays.
            Message::Delete if self.rows.len() > 1 => {
                if let Some(row) = self.rows.pop() {
                    let step = Step::Deleted(self.rows.len(), row);
                    self.history.add("delete", step);
                }
            }
            Message::Delete => {}
            // The field changes the first row. All letters are one step.
            Message::Typed(name) => {
                let before = std::mem::replace(&mut self.rows[0], name);
                let step = Step::Renamed(0, before);
                self.history.join("rename", step, |last, step| match last {
                    // The first of them knows the old name, so the new one goes.
                    Step::Renamed(0, _) => Ok(()),
                    _ => Err(step),
                });
            }
            Message::Undo => match self.history.undo() {
                Some(Step::Deleted(at, row)) => self.rows.insert(*at, row.clone()),
                Some(Step::Renamed(at, name)) => std::mem::swap(&mut self.rows[*at], name),
                None => {}
            },
            Message::Redo => match self.history.redo() {
                Some(Step::Deleted(at, _)) => drop(self.rows.remove(*at)),
                Some(Step::Renamed(at, name)) => std::mem::swap(&mut self.rows[*at], name),
                None => {}
            },
            // Here the program writes its file.
            Message::Save => self.history.mark_saved(),
            Message::Menus(state) => self.menus = state,
        }
    }

    fn commands(&self, shown: fn(&Chord) -> String) -> [Command<Message>; 4] {
        let keys = |keys: &str| keys.parse().ok();
        let history = &self.history;
        [
            Command::new("&Undo", history.can_undo().then_some(Message::Undo))
                .says(history.undo_label("Undo", |name| format!("Undo {name}")))
                .icon(Icon::Undo)
                .shortcut(keys("Ctrl+Z"), shown)
                .repeats(),
            Command::new("&Redo", history.can_redo().then_some(Message::Redo))
                .says(history.redo_label("Redo", |name| format!("Redo {name}")))
                .icon(Icon::Redo)
                .shortcut(keys("Ctrl+Y"), shown)
                .also(keys("Ctrl+Shift+Z"))
                .repeats(),
            // One row stays, for the field.
            Command::new("&Delete", (self.rows.len() > 1).then_some(Message::Delete))
                .icon(Icon::Delete)
                .shortcut(keys("Delete"), shown),
            Command::new("&Save", history.is_changed().then_some(Message::Save))
                .icon(Icon::Save)
                .shortcut(keys("Ctrl+S"), shown),
        ]
    }

    /// The program gives the `shown` above. A test gives one that is the same on every system.
    fn view(&self, shown: fn(&Chord) -> String) -> Element<'_, Message> {
        let all = self.commands(shown);
        let entries = all.iter().map(|command| command.entry().into()).collect();
        let edit = vec![Title::new("&Edit", entries)];
        let rows = self.rows.iter().map(|row| text(row).into());
        let page = column![
            MenuBar::new("Menus", edit, self.menus, Message::Menus),
            toolbar("Tools", "More tools", all.iter().map(Command::tool)),
            field("First row", &self.rows[0])
                .id("first-row")
                .on_input(Message::Typed),
            Column::with_children(rows).spacing(space::TINY),
        ];
        let page = page.spacing(space::MEDIUM).width(Fill).height(Fill);
        Shortcuts::new(Window::new(page), &all).into()
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::{Key, Modifiers, key::Named};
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
        rows: ["Milk", "Bread", "Apples"].map(str::to_owned).into(),
        history: History::new(),
        menus: State::default(),
    };
    Rig::new(app, in_words, update, (300.0, 230.0))
}

fn ctrl(rig: &mut Rig<App, Message>, key: &str) {
    rig.press(Key::Character(key.into()), Modifiers::COMMAND);
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("undo", || {
        let mut rig = open();
        rig.named(Named::Delete);
        rig.named(Named::Delete);
        ctrl(&mut rig, "z");
        let edit = rig.find("Edit");
        rig.click(edit);
        rig
    });
}

#[test]
fn steps_go_back_and_the_saved_one_is_known() {
    let mut rig = open();
    rig.named(Named::Delete);
    ctrl(&mut rig, "s");
    assert!(!rig.app.history.is_changed());
    rig.named(Named::Delete);
    assert_eq!(rig.app.rows, ["Milk"]);
    ctrl(&mut rig, "z");
    assert_eq!(rig.app.rows, ["Milk", "Bread"]);
    assert!(!rig.app.history.is_changed());
    ctrl(&mut rig, "z");
    assert_eq!(rig.app.rows, ["Milk", "Bread", "Apples"]);
    ctrl(&mut rig, "y");
    ctrl(&mut rig, "y");
    assert_eq!(rig.app.rows, ["Milk"]);
}

#[test]
fn a_field_takes_back_its_letters_and_the_program_the_name() {
    let mut rig = open();
    // The bar of tools is one stop, and all of it but "Delete" is disabled.
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::End);
    rig.write("y x");
    assert_eq!(rig.app.rows[0], "Milky x");
    ctrl(&mut rig, "z");
    assert_eq!(rig.app.rows[0], "Milky ", "the last word, by the field");
    let names: Vec<_> = rig.app.history.undo_names().collect();
    assert_eq!(names, ["rename"], "one step for the program");
    // The menu asks the program, also while the field has the keyboard.
    let edit = rig.find("Edit");
    rig.click(edit);
    let undo = rig.find("Undo rename");
    rig.click(undo);
    assert_eq!(rig.app.rows[0], "Milk");
    // Nothing is left in the field, and it keeps the key all the same.
    ctrl(&mut rig, "y");
    assert_eq!(rig.app.rows[0], "Milk");
    assert!(!shown(&"Ctrl+Z".parse().expect("a chord")).is_empty());
}

#[test]
fn two_at_once_leave_one_row() {
    let mut rig = open();
    rig.app.rows.truncate(2);
    rig.frame();
    let delete = || {
        let key = Key::Named(Named::Delete);
        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::Delete),
            location: iced::keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat: false,
        })
    };
    rig.together(&[delete(), delete()]);
    assert_eq!(rig.app.rows, ["Milk"]);
}
