use iced::Length;
use iced::widget::{column, container, row, text};
use rcubes::Element;
use rcubes::carry::{Effect, Words};
use rcubes::focus::Window;
use rcubes::icon::Icon;
use rcubes::list::{Arrows, Chosen, Event, Hand, Keys, List, goal};

struct Files {
    files: Vec<&'static str>,
    chosen: Chosen<&'static str>,
    /// What is on its way.
    taken: Vec<&'static str>,
    hand: Option<Hand>,
    done: Vec<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Files(Event<&'static str>),
    Put(Effect),
    Nothing,
}

impl Files {
    fn view(&self) -> Element<'_, Message> {
        let hand = self.hand.as_ref();
        let name = |row: usize| self.files[row].to_owned();
        let row_of = |row: usize| text(self.files[row]).into();
        let keys = Keys::from(&self.files[..]);
        let files = List::new("Files", keys, &self.chosen, name, row_of)
            .on_event(Message::Files)
            .gives(hand);

        let folder = |name| {
            let inside = container(text(name)).padding(16).width(Length::Fill);
            goal(inside, hand, Message::Nothing).name(name)
        };
        let folders = column![
            folder("Pictures").effects([Effect::Copy, Effect::Move], Message::Put),
            folder("Archive").refuses(Some("It can only be read")),
        ];
        let content = row![files, folders.spacing(8)].spacing(16);
        Window::new(container(content).padding(16))
            .drag_words(&Words::default())
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Files(event) => {
                let keys = Keys::from(&self.files[..]);
                self.chosen.follow(&event, Arrows::Choose, &keys);
                match event {
                    Event::Take { keys, hand } => {
                        self.taken = keys;
                        let hand = hand.icon(Icon::File);
                        self.hand = Some(hand.effects([Effect::Copy, Effect::Move]));
                    }
                    Event::LetGo => self.hand = None,
                    _ => {}
                }
            }
            Message::Put(effect) => {
                self.done.push(format!("{effect:?} {}", self.taken.join(", ")));
                self.hand = None;
            }
            Message::Nothing => {}
        }
    }
}

// Below: only for the picture and the test.

use iced::keyboard::{self, Modifiers};
use iced::mouse::Button;
use iced::{Point, Task};
use rcubes_test::Rig;

use super::Shoot;

fn files() -> Rig<Files, Message> {
    let files = Files {
        files: vec!["Harbour.png", "Lake.png", "Letter.odt", "Market.png"],
        chosen: Chosen::default(),
        taken: Vec::new(),
        hand: None,
        done: Vec::new(),
    };
    let update = |files: &mut Files, message| {
        files.update(message);
        Task::none()
    };
    Rig::new(files, Files::view, update, (460.0, 190.0))
}

fn held(onto: &str) -> Rig<Files, Message> {
    let mut rig = files();
    let (from, to) = (rig.find("Lake.png"), rig.find(onto));
    rig.hold(from, Button::Left);
    rig.point(Point::new(to.x - 20.0, to.y));
    rig.frame();
    rig
}

fn shift(rig: &mut Rig<Files, Message>) {
    let moves = if cfg!(target_os = "macos") {
        Modifiers::LOGO
    } else {
        Modifiers::SHIFT
    };
    rig.send(iced::Event::Keyboard(
        keyboard::Event::ModifiersChanged(moves),
    ));
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("dragging", || held("Pictures"));
    shoot.take("dragging-moves", || {
        let mut rig = held("Pictures");
        shift(&mut rig);
        rig
    });
    shoot.take("dragging-refused", || held("Archive"));
}

#[test]
fn the_folder_does_what_the_sign_says() {
    for (moves, done) in [(false, "Copy Lake.png"), (true, "Move Lake.png")] {
        let mut rig = held("Pictures");
        if moves {
            shift(&mut rig);
        }
        rig.let_go(Button::Left);
        assert_eq!(rig.app.done, [done]);
    }
    let mut rig = held("Archive");
    rig.let_go(Button::Left);
    rig.frame();
    assert!(rig.app.done.is_empty() && rig.app.hand.is_none());
}
