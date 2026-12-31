use iced::{Fill, Size, Subscription, Task, window};
use rcubes::focus::Window;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::look;
use rcubes::title::{TitleEvent, Words, title_bar, window_frame};
use rcubes::{Element, theme::space};

#[derive(Debug, Clone)]
enum Message {
    Title(TitleEvent),
    Resized(window::Id),
    Maximized(bool),
    Search(String),
}

#[derive(Default)]
struct App {
    maximized: bool,
    search: String,
}

/// For `iced::application(..).window(..)`: a window without the frame of the system.
fn window_settings() -> window::Settings {
    window::Settings {
        size: Size::new(900.0, 600.0),
        // A Mac keeps its three buttons, and the page goes up to the top below them.
        decorations: cfg!(target_os = "macos"),
        #[cfg(target_vendor = "apple")]
        platform_specific: window::settings::PlatformSpecific {
            title_hidden: true,
            titlebar_transparent: true,
            fullsize_content_view: true,
        },
        ..window::Settings::default()
    }
}

impl App {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Title(event) => {
                return window::latest().and_then(move |id| match event {
                    TitleEvent::Drag => window::drag(id),
                    TitleEvent::Menu => window::show_system_menu(id),
                    TitleEvent::Minimize => window::minimize(id, true),
                    TitleEvent::Maximize => window::toggle_maximize(id),
                    TitleEvent::Close => window::close(id),
                    TitleEvent::Resize(edge) => window::drag_resize(id, edge),
                    _ => Task::none(),
                });
            }
            Message::Resized(id) => return window::is_maximized(id).map(Message::Maximized),
            Message::Maximized(maximized) => self.maximized = maximized,
            Message::Search(search) => self.search = search,
        }
        Task::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        window::resize_events().map(|(id, _)| Message::Resized(id))
    }

    fn view(&self) -> Element<'_, Message> {
        let words = Words {
            bar: "Window".into(),
            minimize: "Minimize".into(),
            maximize: "Maximize".into(),
            restore: "Restore".into(),
            close: "Close".into(),
        };
        let search = input::search("Search", &self.search, "Empty the search")
            .placeholder("Search")
            .on_input(Message::Search)
            .look(look::Field::in_bar());
        let bar = title_bar("Garden", words, Message::Title)
            .icon(Icon::Folder)
            .middle(iced::widget::container(search).width(200))
            .maximized(self.maximized);
        let page = iced::widget::container("Twelve beds, three of them empty.");
        let window = iced::widget::column![bar, page.padding(space::LARGE).height(Fill)];
        let window = window_frame(window, Message::Title).maximized(self.maximized);
        Window::new(window).into()
    }
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::Shoot;

fn open(maximized: bool) -> Rig<App, Message> {
    let app = App {
        maximized,
        ..App::default()
    };
    // no-label: a function
    Rig::new(app, App::view, App::update, (600.0, 150.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("title-bar", || open(false));
    shoot.take("title-bar-inactive", || {
        let mut rig = open(false);
        rig.send(iced::Event::Window(window::Event::Unfocused));
        rig
    });
    shoot.take("title-bar-maximized", || open(true));
}

#[test]
fn the_field_takes_words_and_the_window_has_no_frame() {
    let mut rig = open(false);
    rig.named(Named::Tab);
    rig.write("bed");
    assert_eq!(rig.app.search, "bed");
    let settings = window_settings();
    assert_eq!(settings.decorations, cfg!(target_os = "macos"));
    let _ = rig.app.subscription();
    let _ = rig.app.update(Message::Resized(window::Id::unique()));
    let _ = rig.app.update(Message::Maximized(true));
    assert!(rig.app.maximized);
}
