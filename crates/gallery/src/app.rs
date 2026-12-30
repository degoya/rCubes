//! The window of the gallery: one page per part of the library, in every look and language.

use iced::widget::{Column, button, column, container, pick_list, row, scrollable};
use iced::{Element, Fill, Length, Task, Theme, window};
use rcubes::access::Role;
use rcubes::focus::{Stop, Window, neighbours};
use rcubes::layout::over;
use rcubes::theme::{Colors, Design, space};

use crate::pages::{self, Page};

pub const LOOKS: [(&str, Colors); 4] = [
    ("Light", Colors::LIGHT),
    ("Dark", Colors::DARK),
    ("High contrast", Colors::HIGH_CONTRAST),
    ("High contrast, light", Colors::HIGH_CONTRAST_LIGHT),
];
/// The looks of the library, then its designs.
fn looks() -> impl Iterator<Item = (String, Colors)> {
    let designs = Design::ALL.iter().map(|design| {
        let kind = if design.dark { "dark" } else { "light" };
        (format!("{}, {kind}", design.name), design.colors)
    });
    let looks = LOOKS.map(|(name, colors)| (name.to_owned(), colors));
    looks.into_iter().chain(designs)
}

pub const LANGUAGES: [&str; 4] = ["English", "Deutsch", "Français", "Español"];

const LOOK: Texts = ["Look", "Aussehen", "Apparence", "Apariencia"];
const LANGUAGE: Texts = ["Language", "Sprache", "Langue", "Idioma"];

/// One text in the order of `LANGUAGES`.
pub type Texts = [&'static str; 4];

#[derive(Default)]
pub struct App {
    pub look: usize,
    pub language: usize,
    pub page: Page,
    pub pages: pages::State,
}

#[derive(Debug, Clone)]
pub enum Message {
    Look(usize),
    Language(usize),
    Page(Page),
    In(pages::Message),
}

impl App {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Look(look) => self.look = look,
            Message::Language(language) => self.language = language,
            Message::Page(page) => self.page = page,
            Message::In(message) => return self.pages.update(message).map(Message::In),
        }
        Task::none()
    }

    pub fn theme(&self) -> Theme {
        let (name, colors) = self.colors();
        colors.theme(name)
    }

    /// The chosen look with its name.
    pub fn colors(&self) -> (String, Colors) {
        let chosen = looks().nth(self.look);
        chosen.unwrap_or_else(|| ("Light".to_owned(), Colors::LIGHT))
    }

    /// The text in the chosen language.
    pub fn say(&self, texts: Texts) -> &'static str {
        texts[self.language]
    }

    pub fn view(&self) -> Element<'_, Message> {
        let pages = Page::ALL.map(|page| {
            let style = if page == self.page {
                button::primary
            } else {
                button::text
            };
            let name = self.say(page.name());
            let shown = button(name)
                .width(Fill)
                .style(style)
                .on_press(Message::Page(page));
            Stop::button(shown, name, Some(Message::Page(page)))
                .role(Role::Tab)
                .checked(page == self.page)
                .into()
        });
        let names: Vec<_> = looks().map(|(name, _)| name).collect();
        let count = names.len();
        let look = pick_list(names, Some(self.colors().0), |name| {
            Message::Look(looks().position(|(other, _)| other == name).unwrap_or(0))
        });
        let language = pick_list(LANGUAGES, Some(LANGUAGES[self.language]), |name| {
            let at = LANGUAGES.iter().position(|other| *other == name);
            Message::Language(at.unwrap_or(0))
        });
        let choices = column![
            choice(
                look.width(Fill),
                self.say(LOOK),
                (self.look, count),
                Message::Look
            ),
            choice(
                language.width(Fill),
                self.say(LANGUAGE),
                (self.language, LANGUAGES.len()),
                Message::Language
            ),
        ]
        .spacing(space::SMALL);
        let side = column![choices, Column::with_children(pages)].spacing(space::HUGE);
        let page = container(self.page.view(self).map(Message::In)).padding(space::HUGE);
        let window = row![
            // At 200 percent a window is lower than the list of pages.
            scrollable(container(side).padding(space::LARGE)).width(Length::Fixed(220.0)),
            scrollable(page).width(Fill).height(Fill),
        ];
        let open = self.page.over(self).map(|open| open.map(Message::In));
        Window::new(over(window, open)).into()
    }
}

/// One of so many, for the arrows.
fn choice<'a>(
    list: impl Into<Element<'a, Message>>,
    label: &str,
    (chosen, count): (usize, usize),
    choose: fn(usize) -> Message,
) -> Stop<'a, Message> {
    let all: Vec<_> = (0..count).collect();
    let (before, after) = neighbours(&all, Some(&chosen));
    let [before, after] = [before, after].map(|at| at.copied().map(choose));
    Stop::choice(list, label, before, after)
}

pub fn run() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("rCubes")
        .theme(App::theme)
        .font(rcubes::icon::FONT)
        .window(window::Settings {
            icon: crate::brand::window_icon(),
            ..window::Settings::default()
        })
        .run()
}
