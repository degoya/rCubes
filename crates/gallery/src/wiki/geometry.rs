use iced::{Size, Subscription, Task, window};
use rcubes::geometry::{self, Action, Geometry, Keeper};

/// A window of the first start, and the smallest one that is of any use.
const FIRST: Size = Size::new(1100.0, 700.0);
const SMALLEST: Size = Size::new(640.0, 400.0);

struct App {
    keeper: Keeper,
    /// Your own way to save, such as a file of settings.
    saved: String,
}

#[derive(Debug, Clone)]
enum Message {
    Window(geometry::Event),
}

/// What was saved, or the first start when that says nothing.
fn geometry(saved: &str) -> Geometry {
    let geometry = saved.parse().unwrap_or(Geometry::new(FIRST));
    geometry.at_least(SMALLEST)
}

/// For `iced::application(..).window(..)`.
fn window_settings(saved: &str) -> window::Settings {
    window::Settings {
        min_size: Some(SMALLEST),
        ..geometry(saved).settings()
    }
}

impl App {
    fn new(saved: String) -> Self {
        let keeper = Keeper::new(geometry(&saved));
        Self { keeper, saved }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Window(event) => match self.keeper.update(event) {
                Action::None => Task::none(),
                Action::Run(task) => task.map(Message::Window),
                Action::Save(geometry) => {
                    self.saved = geometry.to_string();
                    Task::none()
                }
                // A later version may have more.
                _ => Task::none(),
            },
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        geometry::events().map(Message::Window)
    }
}

// Below: only for the test. A window that is not there has no picture.

use super::Shoot;

pub fn pictures(_: &mut Shoot) {}

/// What the subscription makes of a window that moves.
#[cfg(test)]
fn moved(window: window::Id) -> geometry::Event {
    use iced::advanced::subscription::{Event, into_recipes};
    use iced::futures::{StreamExt, executor::block_on, stream};

    let moves = window::Event::Moved(iced::Point::ORIGIN);
    let told = Event::Interaction {
        window,
        event: iced::Event::Window(moves),
        status: iced::event::Status::Ignored,
    };
    let recipe = into_recipes(geometry::events()).pop().expect("it listens");
    let mut events = recipe.stream(stream::iter([told]).boxed());
    block_on(events.next()).expect("an event")
}

#[test]
fn it_opens_as_it_was_saved() {
    let app = App::new("900 500 40 30 maximized".to_owned());
    let settings = window_settings(&app.saved);
    assert_eq!(settings.size, Size::new(900.0, 500.0));
    assert!(settings.maximized);
    assert_eq!(app.keeper.geometry().to_string(), app.saved);
    assert_eq!(app.subscription().units(), 1);
    // A first start, and a file that somebody has spoilt.
    for saved in ["", "wide"] {
        assert_eq!(window_settings(saved).size, FIRST);
    }
    assert_eq!(window_settings("10 10").size, SMALLEST);
}

#[test]
fn a_window_that_moves_gives_the_program_a_task() {
    let (mut app, window) = (App::new(String::new()), window::Id::unique());
    let task = app.update(Message::Window(moved(window)));
    assert_eq!(task.units(), 1);
    let task = app.update(Message::Window(moved(window)));
    assert_eq!(task.units(), 0, "it is already waiting for the rest");
}
