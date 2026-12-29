use iced::widget::column;
use rcubes::Element;
use rcubes::shortcut::{Chord, Shortcut};
use rcubes::theme::space;

const COMMANDS: [&str; 2] = ["Search", "New letter"];

#[derive(Debug, Clone)]
enum Message {
    Record(usize),
    Pressed(Chord),
    Cancel,
    Remove(usize),
}

#[derive(Default)]
struct Shortcuts {
    /// The one of each command.
    chords: [Option<Chord>; 2],
    /// The command whose next shortcut is recorded.
    records: Option<usize>,
    problem: Option<String>,
}

/// With signs on a Mac, in words elsewhere. The function gives the names of the keys in the language of
/// the program. This one speaks English.
fn shown(chord: &Chord) -> String {
    chord.shown(|_key| None)
}

impl Shortcuts {
    /// The program gives the `shown` above. A test gives one that is the same on every system.
    fn view(&self, shown: fn(&Chord) -> String) -> Element<'_, Message> {
        let field = |(command, title): (usize, &&'static str)| {
            let keys = self.chords[command].as_ref().map(shown);
            let records = self.records == Some(command);
            Shortcut::new(
                *title,
                keys.unwrap_or_default(),
                Some(Message::Record(command)),
                Message::Pressed,
                Message::Cancel,
            )
            .recording(records, "Press the keys")
            .problem(self.problem.as_ref().filter(|_| records))
            .clear("Remove", Message::Remove(command))
            .into()
        };
        let fields = COMMANDS.iter().enumerate().map(field);
        column(fields).spacing(space::MEDIUM).into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Record(command) => (self.records, self.problem) = (Some(command), None),
            Message::Cancel => (self.records, self.problem) = (None, None),
            Message::Remove(command) => self.chords[command] = None,
            Message::Pressed(chord) => {
                let Some(command) = self.records else {
                    return;
                };
                let has = |other: &Option<Chord>| other.as_ref() == Some(&chord);
                match self.chords.iter().position(has) {
                    // It is taken: say by which command, and go on.
                    Some(other) if other != command => {
                        self.problem = Some(format!("“{}” has it already.", COMMANDS[other]));
                    }
                    _ => {
                        self.chords[command] = Some(chord);
                        (self.records, self.problem) = (None, None);
                    }
                }
            }
        }
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<Shortcuts, Message> {
    let read = |chord: &str| chord.parse().ok();
    let shortcuts = Shortcuts {
        chords: [read("Ctrl+F"), read("Ctrl+Shift+N")],
        ..Shortcuts::default()
    };
    let update = |shortcuts: &mut Shortcuts, message| {
        shortcuts.update(message);
        Task::none()
    };
    Rig::new(
        shortcuts,
        |shortcuts| framed(shortcuts.view(|chord| chord.words(|_key| None))),
        update,
        (300.0, 172.0),
    )
}

fn letter(rig: &mut Rig<Shortcuts, Message>, letter: &str) {
    rig.press(Key::Character(letter.into()), Modifiers::CTRL);
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("shortcut", open);
    shoot.take("shortcut-recording", || {
        let mut rig = open();
        rig.app.records = Some(1);
        rig.frame();
        letter(&mut rig, "f");
        rig
    });
}

#[test]
fn a_mac_shows_signs_and_the_others_words() {
    let chord = "Ctrl+Shift+N".parse().expect("a chord");
    let mac = cfg!(any(target_os = "macos", rcubes_as_mac));
    assert_eq!(shown(&chord), if mac { "⇧⌘N" } else { "Ctrl+Shift+N" });
}

#[test]
fn a_shortcut_is_recorded_and_a_taken_one_is_named() {
    let mut rig = open();
    let nothing = Modifiers::empty();
    for key in [Named::Tab, Named::Tab, Named::Tab, Named::Enter] {
        rig.press(Key::Named(key), nothing);
    }
    assert_eq!(rig.app.records, Some(1), "two stops for each field");
    letter(&mut rig, "f");
    assert_eq!(
        rig.app.problem.as_deref(),
        Some("“Search” has it already.")
    );
    letter(&mut rig, "g");
    assert_eq!(rig.app.chords[1], "Ctrl+G".parse().ok());
    rig.named(Named::Enter);
    rig.named(Named::Escape);
    assert_eq!(rig.app.chords[1], "Ctrl+G".parse().ok());
    assert_eq!(rig.app.records, None);
}
