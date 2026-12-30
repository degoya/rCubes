use iced::advanced::graphics::text::font_system;
use iced::font::Font;
use rcubes::Element;
use rcubes::input::{self, Numbers, Separators};
use rcubes::pick::{self, Face};

struct Letter {
    /// Read once, when the program starts.
    fonts: Vec<Face>,
    font: String,
    size: String,
}

#[derive(Debug, Clone)]
enum Message {
    Font(Face),
    Size(String),
}

/// The fonts of the system. This takes a moment, so a program does it in a thread.
fn families() -> Vec<String> {
    let mut system = font_system().write().expect("the fonts");
    let faces = system.raw().db().faces();
    let mut families: Vec<String> = faces
        .filter_map(|face| Some(face.families.first()?.0.clone()))
        // Hidden ones, and those for writing downwards.
        .filter(|name| !name.starts_with(['.', '@']))
        .collect();
    families.sort_by_cached_key(|name| (name.to_lowercase(), name.clone()));
    families.dedup();
    families
}

/// All families, in the order of the list. iced wants names that live as long as the program, so they
/// are read once and never again.
fn faces(families: Vec<String>) -> Vec<Face> {
    let face = |name: String| {
        let name: &'static str = name.leak();
        Face::new(name, Font::with_name(name))
    };
    families.into_iter().map(face).collect()
}

/// The size to draw with: what was typed, held to its range.
fn points(size: &str) -> f64 {
    let typed = Numbers::new(Separators::ENGLISH).read(size);
    typed.map_or(12.0, |points| points.clamp(6.0, 72.0))
}

fn view(letter: &Letter) -> Element<'_, Message> {
    let numbers = Numbers::new(Separators::ENGLISH).between(6.0..=72.0);
    pick::font("Font", &letter.fonts, &letter.font, Message::Font)
        .placeholder("Search for a font")
        .empty("Nothing found")
        .missing("not installed")
        .size(input::number("Size", &letter.size, numbers).on_input(Message::Size))
        .sample("Portez ce vieux whisky", points(&letter.size) as f32)
        .into()
}

fn update(letter: &mut Letter, message: Message) {
    match message {
        Message::Font(face) => letter.font = face.name().to_owned(),
        Message::Size(size) => letter.size = size,
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::font::Style;
use iced::keyboard::key::Named;
use rcubes::access;
use rcubes_test::Rig;

use super::{Shoot, framed};

/// The pictures have one font and that of the icons. iced slants it itself.
fn open(font: &str, height: f32) -> Rig<Letter, Message> {
    let mut fonts = faces(vec!["Fira Sans".to_owned()]);
    let slanted = Font {
        style: Style::Italic,
        ..Font::with_name("Fira Sans")
    };
    fonts.push(Face::new("Fira Sans Italic", slanted));
    let icons = Font::with_name("App Icons");
    fonts.push(Face::new("App Icons", icons).symbols());
    let letter = Letter {
        fonts,
        font: font.to_owned(),
        size: "24".to_owned(),
    };
    let update = |letter: &mut Letter, message| {
        update(letter, message);
        Task::none()
    };
    Rig::new(letter, |letter| framed(view(letter)), update, (360.0, height))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("font", || {
        let mut rig = open("Fira Sans Italic", 188.0);
        rig.named(Named::Tab);
        rig.named(Named::F4);
        rig
    });
    shoot.take("font-missing", || open("Gill Sans", 188.0));
}

#[test]
fn a_font_is_found_by_typing() {
    let mut rig = open("Gill Sans", 200.0);
    let fields = rig.result(access::tree()).expect("the choice");
    let value = fields[0].info.state.value.as_deref();
    assert_eq!(value, Some("Gill Sans (not installed)"));
    rig.named(Named::Tab);
    rig.write("ital");
    rig.named(Named::Enter);
    assert_eq!(rig.app.font, "Fira Sans Italic");
    rig.named(Named::Tab);
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.size, "25");
}

#[test]
fn the_system_says_which_fonts_there_are() {
    // The rig takes away those of the machine.
    open("", 200.0);
    let families = families();
    assert!(families.contains(&"Fira Sans".to_owned()));
    assert!(families.is_sorted_by_key(|name| name.to_lowercase()));
}

#[test]
fn the_sample_takes_the_typed_size_within_its_range() {
    for (typed, wanted) in [
        ("16", 16.0),
        (" 9 ", 9.0),
        ("3", 6.0),
        ("90", 72.0),
        ("big", 12.0),
        ("", 12.0),
    ] {
        assert_eq!(points(typed), wanted, "{typed}");
    }
}
