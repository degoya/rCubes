use iced::Fill;
use iced::widget::{column, container};
use rcubes::Element;
use rcubes::focus::Window;
use rcubes::input;
use rcubes::layout::over;
use rcubes::palette::{Entry, Event, Finder, Outcome, Palette};
use rcubes::theme::space;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Command {
    Open,
    Save,
    SaveAll,
    Undo,
    Zoom,
}

#[derive(Debug, Clone)]
enum Message {
    Open,
    Palette(Event),
}

#[derive(Default)]
struct App {
    /// There only while the palette is open.
    palette: Option<Finder<Command>>,
    /// What was used, the last one first.
    last: Vec<Command>,
}

impl App {
    fn commands(&self) -> Finder<Command> {
        let entry = |name, command| Entry::new(name, Some(command));
        let entries = vec![
            entry("Open", Command::Open).group("File").keys("Ctrl+O"),
            entry("Save", Command::Save).group("File").keys("Ctrl+S"),
            entry("Save all", Command::SaveAll).group("File"),
            entry("Undo", Command::Undo).group("Edit").keys("Ctrl+Z"),
            // Nothing to bring back now, so it is disabled.
            Entry::new("Redo", None).group("Edit").keys("Ctrl+Y"),
            entry("Zoom in", Command::Zoom)
                .group("View")
                .keywords("larger magnify"),
        ];
        Finder::new(entries).recent(&self.last)
    }

    fn view(&self) -> Element<'_, Message> {
        let page = column![input::button("All commands", Some(Message::Open))];
        let page = container(page).padding(space::LARGE);
        let palette = self.palette.as_ref().map(|finder| {
            Palette::new("Commands", finder, Message::Palette)
                .placeholder("Search for a command")
                .empty("Nothing found")
                .parts("Used last", "All commands")
                .more(|left| format!("{left} more"))
        });
        // Always `over`, also without a palette.
        Window::new(over(page.width(Fill).height(Fill), palette)).into()
    }

    fn update(&mut self, message: Message) {
        let event = match message {
            Message::Open => {
                self.palette = Some(self.commands());
                return;
            }
            Message::Palette(event) => event,
        };
        let Some(finder) = &mut self.palette else {
            return;
        };
        match finder.update(event) {
            Outcome::Stay => {}
            Outcome::Close => self.palette = None,
            Outcome::Run(command) => {
                self.palette = None;
                self.last.retain(|other| *other != command);
                self.last.insert(0, command);
                // Here the program would also do it.
            }
        }
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::Shoot;

fn open(last: Vec<Command>, height: f32) -> Rig<App, Message> {
    let app = App {
        last,
        ..App::default()
    };
    let update = |app: &mut App, message| {
        app.update(message);
        Task::none()
    };
    let mut rig = Rig::new(app, App::view, update, (520.0, height));
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("palette", || {
        let mut rig = open(Vec::new(), 250.0);
        rig.write("sa");
        rig
    });
    shoot.take("palette-last", || open(vec![Command::Zoom], 400.0));
}

#[test]
fn it_opens_finds_and_runs_without_the_mouse() {
    let mut rig = open(Vec::new(), 400.0);
    rig.write("all f");
    rig.named(Named::Enter);
    assert!(rig.app.palette.is_none());
    assert_eq!(rig.app.last, [Command::SaveAll]);
    // The focus is back on the button.
    rig.named(Named::Enter);
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(rig.app.last, [Command::Open, Command::SaveAll]);
}

#[test]
fn words_that_do_not_show_find_it_and_a_disabled_one_does_nothing() {
    let mut rig = open(Vec::new(), 400.0);
    rig.write("magni");
    rig.named(Named::Enter);
    assert_eq!(rig.app.last, [Command::Zoom]);
    rig.named(Named::Enter);
    rig.write("redo");
    rig.named(Named::Enter);
    assert!(rig.app.palette.is_some());
    rig.named(Named::Escape);
    assert!(rig.app.palette.is_none());
}
