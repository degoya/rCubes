use iced::widget::{column, row};
use iced::{Subscription, Theme};
use rcubes::Element;
use rcubes::focus::Marked;
use rcubes::input::{self, Kind, switch};
use rcubes::notice::{Amount, Progress, spinner};
use rcubes::system::{self, Asks, Settings};
use rcubes::theme::{Colors, space};

struct App {
    /// What the program asks the system for. Each can be switched off, and the program saves that.
    asks: Asks,
    /// What the system has said.
    settings: Settings,
}

#[derive(Debug, Clone)]
enum Message {
    System(Settings),
    Accent(bool),
    Cancel,
}

impl App {
    /// The first picture has the right colours already.
    fn new() -> Self {
        let asks = Asks::ALL;
        Self {
            asks,
            settings: system::now(asks),
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::System(settings) => self.settings = settings,
            // The subscription begins anew and tells what is set.
            Message::Accent(accent) => self.asks.accent = accent,
            Message::Cancel => {}
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        system::changes(self.asks).map(Message::System)
    }

    /// For `.theme(…)` of the application, with the colours that somebody has chosen in the program.
    fn theme(&self) -> Theme {
        self.settings.colors(Colors::LIGHT).theme("Light")
    }

    fn view(&self) -> Element<'_, Message> {
        let still = self.settings.less_motion;
        let cancel = input::button("Cancel", Some(Message::Cancel)).kind(Kind::Main);
        column![
            switch(
                Marked::parse("Use the &accent colour of the system"),
                self.asks.accent,
                Some(Message::Accent(!self.asks.accent)),
            ),
            Progress::<Message>::new("Counting the pictures", Amount::Unknown).still(still),
            row![spinner("Looking for more").still(still), cancel]
                .spacing(space::LARGE)
                .align_y(iced::Center),
        ]
        .spacing(space::MEDIUM)
        .into()
    }
}

// Below: only for the picture and the test. They never ask the system of the machine.

use iced::Task;
use iced::window::RedrawRequest;
use rcubes::theme::Rgb;
use rcubes_test::Rig;

use super::{Shoot, framed};

/// What the system says, with all that is not named here as usual.
fn told(less_motion: bool, high_contrast: bool, accent: Option<Rgb>) -> Settings {
    let mut settings = Settings::default();
    settings.less_motion = less_motion;
    settings.high_contrast = high_contrast;
    settings.accent = accent;
    settings
}

fn open(settings: Settings) -> Rig<App, Message> {
    let app = App {
        asks: Asks::ALL,
        settings,
    };
    let update = |app: &mut App, message| {
        app.update(message);
        Task::none()
    };
    Rig::new(app, |app| framed(app.view()), update, (340.0, 150.0))
}

pub fn pictures(shoot: &mut Shoot) {
    for (name, settings) in [
        (
            "system-accent",
            // fixed-colour: an orange that somebody has set in the system
            told(true, false, Some(Rgb([233, 84, 32]))),
        ),
        ("system-contrast", told(true, true, None)),
    ] {
        for (ground, colors) in [("light", Colors::LIGHT), ("dark", Colors::DARK)] {
            let theme = settings.colors(colors).theme(ground);
            shoot.one(format!("{name}-{ground}"), &theme, open(settings));
        }
    }
}

#[test]
fn less_motion_stops_all_of_it() {
    let usual = Settings::default();
    assert_ne!(open(usual).frame(), RedrawRequest::Wait);
    let still = told(true, false, None);
    assert_eq!(open(still).frame(), RedrawRequest::Wait);
}

#[test]
fn the_program_follows_what_it_is_told_and_what_it_asks_for() {
    let mut app = open(Settings::default()).app;
    let before = app.theme();
    app.update(Message::System(told(false, true, None)));
    assert_ne!(app.theme(), before);
    assert_eq!(app.subscription().units(), 1);
    app.asks = Asks::NONE;
    app.asks.accent = true;
    app.update(Message::Accent(false));
    assert_eq!(app.subscription().units(), 0);
    // `new` asks the real system, so it is only named here.
    let _: fn() -> App = App::new;
}
