use rcubes::Element;
use rcubes::tabs::{Tab, Tabs};

#[derive(Debug, Clone)]
enum Message {
    Show(u32),
    Close(u32),
    Move(u32, usize),
}

struct Letters {
    /// The number of each letter, which stays, and its title.
    open: Vec<(u32, String)>,
    shown: u32,
}

impl Letters {
    fn view(&self) -> Element<'_, Message> {
        let tab = |(number, title): &(u32, String)| Tab::new(*number, title);
        let tabs = self.open.iter().map(tab).collect();
        Tabs::new("Open letters", tabs, self.shown, Message::Show)
            .on_close("Close", Message::Close)
            .on_move(Message::Move)
            .more("All open letters")
            .into()
    }

    fn update(&mut self, message: Message) {
        let at = |open: &[(u32, String)], letter| open.iter().position(|(one, _)| *one == letter);
        match message {
            Message::Show(letter) => self.shown = letter,
            Message::Close(letter) => {
                let Some(from) = at(&self.open, letter) else {
                    return;
                };
                self.open.remove(from);
                // The next one takes its place, or the last one.
                let next = self.open.get(from).or(self.open.last());
                if let Some((next, _)) = next.filter(|_| self.shown == letter) {
                    self.shown = *next;
                }
            }
            Message::Move(letter, to) => {
                if let Some(from) = at(&self.open, letter) {
                    let letter = self.open.remove(from);
                    self.open.insert(to, letter);
                }
            }
        }
    }
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use iced::{Point, Task, mouse::Button};
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(width: f32, height: f32) -> Rig<Letters, Message> {
    let titles = ["Harbour", "Invitation", "Rent", "Garden", "Thanks"];
    let letters = Letters {
        open: (1..).zip(titles.map(String::from)).collect(),
        shown: 2,
    };
    let update = |letters: &mut Letters, message| {
        letters.update(message);
        Task::none()
    };
    Rig::new(
        letters,
        |letters| framed(letters.view()),
        update,
        (width, height),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("tabs", || {
        let mut rig = open(580.0, 64.0);
        rig.named(Named::Tab);
        rig
    });
    shoot.take("tabs-more", || {
        let mut rig = open(360.0, 220.0);
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        rig
    });
    shoot.take("tabs-move", || {
        let mut rig = open(580.0, 64.0);
        let (from, to) = (rig.find("Harbour"), rig.find("Rent"));
        rig.hold(from, Button::Left);
        rig.point(Point::new(to.x + 24.0, to.y));
        rig
    });
}

fn order(rig: &Rig<Letters, Message>) -> Vec<u32> {
    rig.app.open.iter().map(|(number, _)| *number).collect()
}

#[test]
fn a_tab_is_dragged_and_closed() {
    let mut rig = open(700.0, 100.0);
    let (from, to) = (rig.find("Harbour"), rig.find("Thanks"));
    rig.hold(from, Button::Left);
    rig.point(Point::new(to.x + 30.0, to.y));
    rig.let_go(Button::Left);
    assert_eq!(order(&rig), [2, 3, 4, 5, 1]);
    rig.named(Named::Tab);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::COMMAND);
    assert_eq!(order(&rig), [3, 2, 4, 5, 1]);
    rig.named(Named::Delete);
    assert_eq!((order(&rig), rig.app.shown), (vec![3, 4, 5, 1], 4));
}

#[test]
fn the_list_leads_to_a_tab_without_room() {
    let mut rig = open(360.0, 220.0);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig.named(Named::End);
    rig.named(Named::Enter);
    assert_eq!(rig.app.shown, 5);
}
