use std::fmt;

use iced::Theme;
use iced::widget::{column, row};
use rcubes::Element;
use rcubes::float::Select;
use rcubes::focus::{Label, Marked};
use rcubes::input::{self, Kind, switch};
use rcubes::text::{muted, note};
use rcubes::theme::{Colors, Design, space};

struct App {
    /// What the program saves.
    design: String,
}

#[derive(Debug, Clone)]
enum Message {
    Design(Entry),
    Nothing,
}

/// One row of the list. Light and dark are words of your program, in its language.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Entry(&'static Design);

impl fmt::Display for Entry {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = if self.0.dark { "dark" } else { "light" };
        write!(out, "{}, {kind}", self.0.name)
    }
}

/// For `.theme(…)` of the application.
fn theme(app: &App) -> Theme {
    // Another version may have saved one that this one does not know.
    let colors = Design::find(&app.design).map_or(Colors::LIGHT, |design| design.colors);
    colors.theme(app.design.clone())
}

fn view(app: &App) -> Element<'_, Message> {
    let label = Marked::parse("&Design");
    let entries: Vec<_> = Design::ALL.iter().map(Entry).collect();
    let chosen = Design::find(&app.design).map(Entry);
    column![
        column![
            Label::new(label.clone()),
            Select::new(label, entries, chosen, Message::Design),
        ]
        .spacing(space::TINY),
        note("Every block takes its colours from it.", 16).style(muted),
        switch("Show the preview", true, Some(Message::Nothing)),
        row![
            input::button("Open", Some(Message::Nothing)).kind(Kind::Main),
            input::button("Copy", Some(Message::Nothing)),
        ]
        .spacing(space::SMALL),
    ]
    .spacing(space::MEDIUM)
    .into()
}

fn update(app: &mut App, message: Message) {
    if let Message::Design(Entry(design)) = message {
        design.id.clone_into(&mut app.design);
    }
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use iced::widget::{Column, Row, container, text};
use iced::{Color, Fill, Task};
use rcubes::theme::{RADIUS, Rgb, Role};
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(design: &str, height: f32) -> Rig<App, Message> {
    let app = App {
        design: design.to_owned(),
    };
    let update = |app: &mut App, message| {
        update(app, message);
        Task::none()
    };
    Rig::new(app, |app| framed(view(app)), update, (300.0, height))
}

fn patch<'a>(words: &'a str, ground: Rgb, color: Rgb) -> Element<'a, ()> {
    container(text(words).size(12).color(Color::from(color)))
        .padding([2, 6])
        .width(Fill)
        .style(move |_| container::background(Color::from(ground)))
        .into()
}

/// A design in its own colours, whatever the theme is.
fn card(design: &'static Design) -> Element<'static, ()> {
    let color = |role| design.colors.get(role);
    let (ground, surface) = (color(Role::Background), color(Role::Surface));
    let on = |ground| {
        move |role: Role, words| patch(words, ground, design.colors.get(role))
    };
    let accent = color(Role::Accent);
    let field = column![
        on(surface)(Role::Text, "Text"),
        on(surface)(Role::TextMuted, "Muted"),
        on(color(Role::Selection))(Role::Text, "Chosen"),
        patch("Accent", accent, accent.on()),
        patch("Link", surface, design.colors.accent_text()),
        on(surface)(Role::Success, "Success"),
        on(surface)(Role::Warning, "Warning"),
        on(surface)(Role::Danger, "Danger"),
    ];
    let title = text(Entry(design).to_string()).size(13);
    let title = title.color(Color::from(color(Role::Text)));
    container(column![title, field].spacing(space::SMALL))
        .padding(space::SMALL)
        .width(Fill)
        .style(move |_| {
            let edge = iced::border::rounded(RADIUS)
                .width(1)
                .color(color(Role::Border));
            container::background(Color::from(ground)).border(edge)
        })
        .into()
}

fn all((): &()) -> Element<'_, ()> {
    let lines = Design::ALL.chunks(4).map(|designs| {
        let cards = designs.iter().map(card);
        Row::with_children(cards).spacing(space::MEDIUM).into()
    });
    framed(Column::with_children(lines).spacing(space::MEDIUM))
}

pub fn pictures(shoot: &mut Shoot) {
    let sheet = Rig::new((), all, |(), ()| Task::none(), (820.0, 1488.0));
    shoot.one("designs".into(), &Colors::LIGHT.theme("Light"), sheet);
    let mut chosen = open("nord-dark", 330.0);
    let colors = theme(&chosen.app);
    chosen.named(Named::Tab);
    chosen.named(Named::Enter);
    shoot.one("designs-list".into(), &colors, chosen);
}

#[test]
fn a_design_is_chosen_and_saved_by_its_id() {
    let mut rig = open("nord-dark", 400.0);
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.design, "gruvbox-light");
    let light = Design::find("gruvbox-light").unwrap();
    assert_eq!(Colors::of(&theme(&rig.app)), light.colors);
}

#[test]
fn an_unknown_design_gives_the_light_colours() {
    let mut rig = open("of-a-later-version", 400.0);
    assert_eq!(Colors::of(&theme(&rig.app)), Colors::LIGHT);
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.design, "solarized-light");
}
