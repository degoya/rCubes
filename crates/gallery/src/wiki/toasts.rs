use std::time::Instant;

use iced::widget::{column, container, stack};
use iced::{Fill, Task};
use rcubes::Element;
use rcubes::focus::{Marked, Window};
use rcubes::input;
use rcubes::notice::{Event, Toast, Toasts};
use rcubes::theme::{Density, space};

#[derive(Debug, Clone)]
enum Message {
    Delete,
    Toast(Event),
}

struct App {
    letters: Vec<&'static str>,
    toasts: Toasts<&'static str>,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Delete => {
            if let Some(letter) = app.letters.pop() {
                let toast = Toast::new(format!("“{letter}” was deleted."))
                    .action(Marked::parse("&Undo"), letter);
                app.toasts.push(toast, Instant::now());
            }
        }
        // The letter comes back only when “Undo” was pressed.
        Message::Toast(event) => {
            let undone = app.toasts.update(event, Instant::now());
            app.letters.extend(undone);
        }
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let delete = input::button("Delete the last letter", Some(Message::Delete));
    let page = column![delete, iced::widget::text(app.letters.join(", "))];
    let page = container(page.spacing(space::SMALL)).padding(space::LARGE);
    let toast = app.toasts.view("Close", Density::Normal, Message::Toast);
    Window::new(stack![page.width(Fill).height(Fill), toast]).into()
}

// Below: only for the picture and the test.

use std::time::Duration;

use iced::keyboard::{Key, key::Named};
use rcubes::layout::{over, question};
use rcubes::notice::STANDS;
use rcubes_test::Rig;

use super::{LETTER, Shoot};

const LETTERS: [&str; 3] = ["To Mia", "Invoice", "Holiday"];

const SIZE: (f32, f32) = (440.0, 180.0);

fn app() -> App {
    App {
        letters: LETTERS.to_vec(),
        toasts: Toasts::default(),
    }
}

fn open() -> Rig<App, Message> {
    let mut rig = Rig::new(app(), view, update, SIZE);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("toasts", open);
}

#[test]
fn undo_brings_the_letter_back() {
    let mut rig = open();
    assert_eq!(rig.app.letters, LETTERS[..2]);
    rig.press(Key::Character("u".into()), LETTER);
    assert_eq!(rig.app.letters, LETTERS);
    assert_eq!(rig.app.toasts.shown(), None);
}

#[test]
fn it_goes_by_itself() {
    let mut rig = open();
    assert_eq!(rig.app.toasts.shown(), Some("“Holiday” was deleted."));
    rig.now = Instant::now() + STANDS;
    rig.frame();
    assert_eq!(rig.app.toasts.shown(), None);
    assert_eq!(rig.app.letters, LETTERS[..2]);
}

/// The page names this limit.
#[test]
fn under_a_dialog_nothing_reaches_it_and_its_time_runs_on() {
    fn under(app: &App) -> Element<'_, Message> {
        let asks = app.letters.len() == 2;
        let ask = asks.then(|| question("Empty the bin?", "It is full."));
        let page = container("Here is the page.").width(Fill).height(Fill);
        let toast = app.toasts.view("Close", Density::Normal, Message::Toast);
        Window::new(over(stack![page, toast], ask)).into()
    }
    let mut rig = Rig::new(app(), under, update, SIZE);
    rig.carry_out(vec![Message::Delete]);
    rig.frame();
    // A dialog takes no click for 0.4 seconds.
    std::thread::sleep(Duration::from_millis(450));
    let undo = rig.find("Undo");
    rig.click(undo);
    rig.press(Key::Character("u".into()), LETTER);
    for _ in 0..4 {
        rig.named(Named::Tab);
        rig.named(Named::Enter);
    }
    assert_eq!(rig.app.letters, LETTERS[..2]);
    assert!(rig.app.toasts.shown().is_some());
    rig.now = Instant::now() + STANDS;
    rig.frame();
    assert_eq!(rig.app.toasts.shown(), None);
}
