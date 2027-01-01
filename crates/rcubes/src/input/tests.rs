use iced_core::keyboard::{Key, key::Named};
use iced_core::widget::operation::{Outcome, black_box, focusable::focus};
use iced_core::widget::{Id, Operation};
use iced_core::{Color, Length, Point, Rectangle, Theme};
use iced_runtime::Task;
use iced_widget::{button::Status, column, container, row, text_input};
use rcubes_test::{Element, Rig};

use super::{Check, Kind, button, checkbox, field, icon_button, radio, switch};
use crate::access::{self, Node, Role};
use crate::focus::{HELD, Marked, Window};
use crate::icon::Icon;
use crate::look;
use crate::theme::{Colors, Density};

mod area;
mod color;
mod edits;
mod fader;
mod hold;
#[cfg(feature = "knob")]
mod knob;
mod leave;
mod number;
mod pressed;
mod range;
mod search;
mod slider;
mod stars;
mod words;
mod zoom;

#[derive(Default)]
struct App {
    pressed: Vec<&'static str>,
    name: String,
    error: Option<&'static str>,
    parts: [bool; 2],
    size: Option<u32>,
    on: bool,
    disabled: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Press(&'static str),
    Name(String),
    Clear,
    All,
    Size(u32),
    On(bool),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Press(what) => app.pressed.push(what),
        Message::Name(name) => app.name = name,
        Message::Clear => {
            app.name.clear();
            return iced_runtime::widget::operation::focus("name");
        }
        Message::All => {
            let on = app.parts != [true; 2];
            app.parts = [on; 2];
        }
        Message::Size(size) => app.size = Some(size),
        Message::On(on) => app.on = on,
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let marked = Marked::parse;
    let may = |message| (!app.disabled).then_some(message);
    let mut name = field(marked("&Name"), &app.name)
        .id("name")
        .placeholder("Mia")
        .help("As on the card")
        .error(app.error)
        .unit("GB")
        .clear("Empty the name", Message::Clear)
        .on_submit(Message::Press("submit"));
    let mut size = radio(marked("Si&ze"), [(1, "Small"), (2, "Large")], app.size);
    if !app.disabled {
        name = name.on_input(Message::Name);
        size = size.on_choose(Message::Size);
    }
    let all = match app.parts {
        [true, true] => Check::On,
        [false, false] => Check::Off,
        _ => Check::Mixed,
    };
    Window::new(
        column![
            button(marked("&Save"), may(Message::Press("save"))).kind(Kind::Main),
            icon_button(Icon::Add, "Add", may(Message::Press("add"))),
            name,
            checkbox(marked("&All parts"), all, may(Message::All)),
            size,
            switch(marked("&Fast"), app.on, may(Message::On(!app.on))),
        ]
        .spacing(12)
        .padding(8),
    )
    .into()
}

fn rig(app: App) -> Rig<App, Message> {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new(app, view, update, (400.0, 500.0))
}

fn nodes<App, Message: Send + 'static>(rig: &mut Rig<App, Message>) -> Vec<Node> {
    let mut tree = access::tree();
    rig.operate(&mut black_box(&mut tree));
    match tree.finish() {
        Outcome::Some(nodes) => nodes,
        _ => Vec::new(),
    }
}

fn node(rig: &mut Rig<App, Message>, label: &str) -> Node {
    let mut nodes = nodes(rig).into_iter();
    let found = nodes.find(|node| node.info.label == label);
    found.unwrap_or_else(|| panic!("no {label}"))
}

fn focused(rig: &mut Rig<App, Message>) -> Option<String> {
    let mut nodes = nodes(rig).into_iter().filter(|node| node.focused);
    nodes.next().map(|node| node.info.label)
}

fn letter<App, Message: Send + 'static>(rig: &mut Rig<App, Message>, letter: &str) {
    rig.press(Key::Character(letter.into()), HELD);
}

#[test]
fn everything_says_what_it_is() {
    let mut rig = rig(App {
        parts: [true, false],
        size: Some(2),
        on: true,
        name: "Mia".to_owned(),
        error: Some("Too short"),
        ..App::default()
    });
    let roles: Vec<_> = nodes(&mut rig)
        .into_iter()
        .map(|node| (node.info.role, node.info.label))
        .collect();
    let wanted = [
        (Role::Button, "Save"),
        (Role::Button, "Add"),
        (Role::Field, "Name"),
        (Role::Button, "Empty the name"),
        (Role::Checkbox, "All parts"),
        (Role::Radio, "Size"),
        (Role::Switch, "Fast"),
    ];
    assert_eq!(roles, wanted.map(|(role, label)| (role, label.to_owned())));

    let name = node(&mut rig, "Name").info;
    assert_eq!(name.state.value.as_deref(), Some("Mia"));
    assert!(name.state.invalid);
    let description = name.description.expect("the words around the field");
    assert_eq!(description, "GB\nToo short\nAs on the card");
    let parts = node(&mut rig, "All parts").info.state;
    assert_eq!((parts.checked, parts.mixed), (Some(false), true));
    let size = node(&mut rig, "Size").info.state;
    assert_eq!(size.value.as_deref(), Some("Large"));
    assert_eq!(node(&mut rig, "Fast").info.state.checked, Some(true));
}

#[test]
fn what_is_disabled_says_so_and_does_nothing() {
    let mut rig = rig(App {
        disabled: true,
        name: "Mia".to_owned(),
        ..App::default()
    });
    let all = nodes(&mut rig);
    assert_eq!(all.len(), 6, "nothing to empty: {all:?}");
    for node in all {
        assert!(node.info.state.disabled, "{node:?}");
        rig.click(node.bounds.center());
    }
    for text in ["All parts", "Small", "Fast"] {
        let at = rig.find(text);
        rig.click(at);
    }
    for key in ["s", "n", "a", "z", "f"] {
        letter(&mut rig, key);
    }
    rig.named(Named::Tab);
    rig.named(Named::Space);
    assert_eq!(focused(&mut rig), None);
    assert!(rig.app.pressed.is_empty() && !rig.app.on && rig.app.size.is_none());
    assert_eq!(rig.app.parts, [false; 2]);
}

#[test]
fn a_click_on_the_words_counts() {
    let mut rig = rig(App::default());
    for text in ["Save", "All parts", "Large", "Fast"] {
        let at = rig.find(text);
        rig.click(at);
    }
    assert_eq!(rig.app.pressed, ["save"]);
    assert_eq!((rig.app.parts, rig.app.size), ([true; 2], Some(2)));
    assert!(rig.app.on);
}

#[test]
fn the_keys_of_windows() {
    let mut rig = rig(App::default());
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig.named(Named::Tab);
    rig.named(Named::Space);
    assert_eq!(rig.app.pressed, ["save", "add"]);
    rig.named(Named::Tab);
    rig.write("Mia");
    rig.named(Named::Enter);
    assert_eq!((&*rig.app.name, rig.app.pressed[2]), ("Mia", "submit"));

    letter(&mut rig, "a");
    assert_eq!(rig.app.parts, [true; 2]);
    rig.named(Named::Space);
    assert_eq!(rig.app.parts, [false; 2]);

    letter(&mut rig, "z");
    assert_eq!(
        (focused(&mut rig).as_deref(), rig.app.size),
        (Some("Size"), None)
    );
    rig.named(Named::Space);
    assert_eq!(rig.app.size, Some(1), "nothing was chosen before");
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.size, Some(2));
    rig.named(Named::Space);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.size, Some(2));
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.size, Some(1));

    letter(&mut rig, "f");
    assert!(rig.app.on);
    rig.named(Named::Space);
    assert!(!rig.app.on);
}

#[test]
fn a_field_is_emptied_and_keeps_the_focus() {
    let mut rig = rig(App::default());
    letter(&mut rig, "n");
    for by_mouse in [true, false] {
        rig.write("Mia");
        if by_mouse {
            let at = node(&mut rig, "Empty the name").bounds.center();
            rig.click(at);
        } else {
            rig.named(Named::Tab);
            assert_eq!(focused(&mut rig).as_deref(), Some("Empty the name"));
            rig.named(Named::Space);
        }
        assert_eq!(rig.app.name, "");
        assert_eq!(focused(&mut rig).as_deref(), Some("Name"));
        let all = nodes(&mut rig);
        assert!(all.iter().all(|node| node.info.label != "Empty the name"));
    }
}

/// An error that comes while somebody types must not cost the focus.
#[test]
fn an_error_leaves_the_focus() {
    let mut rig = rig(App::default());
    letter(&mut rig, "n");
    rig.app.error = Some("Too short");
    rig.write("M");
    assert_eq!(rig.app.name, "M");
    assert!(rig.texts().iter().any(|(text, _)| text == "Too short"));
    rig.app.error = None;
    rig.write("i");
    assert_eq!(rig.app.name, "Mi");
}

#[test]
fn a_password_is_not_told() {
    fn view((): &()) -> Element<'_, ()> {
        let password = field("Password", "hunter2").secret().id("secret");
        password.on_input(|_| ()).into()
    }
    let mut rig = Rig::new((), view, |(), ()| Task::none(), (300.0, 100.0));
    let _: Option<()> = rig.result(focus(Id::new("secret")));
    let nodes = nodes(&mut rig);
    assert!(nodes[0].focused);
    assert_eq!(nodes[0].info.state.value, None);
}

/// Two boxes in a window 200 wide: one as wide as the window, one without words.
fn boxes(own: bool) -> Rig<u32, ()> {
    fn row(own: bool, words: &'static str) -> super::Tick<()> {
        let tick = checkbox(words, false, Some(()));
        if own {
            tick.look(look::Tick::checkbox(iced_widget::checkbox::primary))
        } else {
            tick
        }
    }
    fn with<const OWN: bool>(_: &u32) -> Element<'_, ()> {
        column![
            row(OWN, "Jazz").width(Length::Fill),
            row(OWN, "").name("Choose Blues"),
            row(OWN, "").name("Choose all").width(Length::Fill),
        ]
        .into()
    }
    let view = if own { with::<true> } else { with::<false> };
    let update = |clicks: &mut u32, ()| {
        *clicks += 1;
        Task::none()
    };
    Rig::new(0, view, update, (200.0, 200.0))
}

#[test]
fn a_box_without_words_has_a_name_all_the_same() {
    for own in [false, true] {
        let mut rig = boxes(own);
        let names = nodes(&mut rig).into_iter().map(|node| node.info.label);
        let names: Vec<_> = names.collect();
        assert_eq!(names, ["Jazz", "Choose Blues", "Choose all"], "{own}");
    }
}

#[test]
fn a_box_as_wide_as_its_row_takes_a_click_everywhere() {
    for own in [false, true] {
        let mut rig = boxes(own);
        let places: Vec<_> = nodes(&mut rig).iter().map(|node| node.bounds).collect();
        assert!(places[1].width < 40.0, "{own}: {places:?}");
        for (at, clicks) in [(0, 1), (2, 2)] {
            assert!((places[at].width - 200.0).abs() < 0.01, "{own}: {places:?}");
            rig.click(Point::new(190.0, places[at].center_y()));
            assert_eq!(rig.app, clicks, "{own}");
        }
    }
}

/// The other states of a wide one: a switch, a box that is partly on, one that is disabled and one
/// whose letter is in its words while its name says more.
#[test]
fn a_wide_one_acts_as_a_narrow_one_in_every_state() {
    fn with<const OWN: bool>(_: &Vec<u32>) -> Element<'_, u32> {
        let ticks = [
            switch("", true, Some(0)).name("Fast"),
            checkbox("", Check::Mixed, Some(1)).name("All"),
            checkbox("Blues", true, None),
            checkbox(Marked::parse("&Jazz"), false, Some(3)).name("Choose Jazz"),
        ];
        let ticks = ticks.map(|tick| {
            let look = if tick.is_switch {
                look::Tick::switch(iced_widget::toggler::default)
            } else {
                look::Tick::checkbox(iced_widget::checkbox::primary)
            };
            let tick = tick.width(Length::Fill);
            if OWN { tick.look(look) } else { tick }.into()
        });
        Window::new(column(ticks)).into()
    }
    for view in [with::<false>, with::<true>] {
        let update = |clicked: &mut Vec<u32>, which| {
            clicked.push(which);
            Task::none()
        };
        let mut rig = Rig::new(Vec::new(), view, update, (200.0, 200.0));
        let nodes = nodes(&mut rig);
        let labels: Vec<_> = nodes.iter().map(|node| &node.info.label[..]).collect();
        assert_eq!(labels, ["Fast", "All", "Blues", "Choose Jazz"]);
        assert!(nodes[1].info.state.mixed && nodes[2].info.state.disabled);
        for node in &nodes {
            assert!((node.bounds.width - 200.0).abs() < 0.01);
            rig.click(Point::new(190.0, node.bounds.center_y()));
        }
        assert_eq!(rig.app, [0, 1, 3]);
        rig.press(Key::Character("j".into()), HELD);
        assert_eq!(rig.app, [0, 1, 3, 3]);
    }
}

#[test]
fn a_wide_box_in_a_row_switches_and_leaves_the_row_alone() {
    use crate::list::{Chosen, Keys, List};
    #[derive(Debug, Clone, PartialEq)]
    enum Did {
        Tick,
        Row,
    }
    #[derive(Default)]
    struct App(Chosen<u64>, Vec<Did>);
    fn view(app: &App) -> Element<'_, Did> {
        let row = |_| {
            let tick = checkbox("", false, Some(Did::Tick)).name("Choose Jazz");
            row![tick.width(100), "Jazz"].into()
        };
        List::new(
            "Songs",
            Keys::from(&[7][..]),
            &app.0,
            |_| "Jazz".to_owned(),
            row,
        )
        .on_event(|_| Did::Row)
        .into()
    }
    let update = |app: &mut App, did| {
        app.1.push(did);
        Task::none()
    };
    let mut rig = Rig::new(App::default(), view, update, (200.0, 100.0));
    let nodes = nodes(&mut rig);
    let tick = nodes.iter().find(|node| node.info.role == Role::Checkbox);
    let place = tick.expect("the box").bounds;
    rig.click(Point::new(place.x + 90.0, place.center_y()));
    assert_eq!(rig.app.1, [Did::Tick]);
    rig.click(Point::new(place.x + 120.0, place.center_y()));
    assert!(rig.app.1.contains(&Did::Row));
}

/// Places of what presses, in a window of this width.
fn places(density: Density, width: f32, words: &'static str) -> Vec<Rectangle> {
    struct Look(Density, &'static str);
    fn view(Look(density, words): &Look) -> Element<'_, ()> {
        let density = *density;
        column![
            button(*words, Some(())).density(density),
            button(*words, None).density(density).icon(Icon::Save),
            icon_button(Icon::Add, "Add", Some(())).density(density),
            field("Name", "").density(density).on_input(|_| ()),
            field("Name", "").density(density),
            checkbox(*words, true, Some(())).density(density),
            switch(*words, true, None).density(density),
        ]
        .into()
    }
    let app = Look(density, words);
    let mut rig = Rig::new(app, view, |_, ()| Task::none(), (width, 900.0));
    assert_eq!(rig.misfits(&Theme::Light), [""; 0]);
    let nodes = nodes(&mut rig);
    nodes.into_iter().map(|node| node.bounds).collect()
}

#[test]
fn all_are_as_high_as_the_density_says() {
    for density in Density::ALL {
        for place in places(density, 400.0, "Save") {
            assert!((place.height - density.control()).abs() < 0.01, "{place:?}");
            assert!(place.width >= 24.0);
        }
    }
}

#[test]
fn long_words_take_more_lines() {
    let words = "Accept all of the changes in the folder";
    for place in places(Density::Normal, 150.0, words) {
        assert!(place.width <= 150.0);
    }
    assert!(places(Density::Normal, 150.0, words)[0].height > 50.0);
}

/// One word that is longer than the button breaks instead of leaving it.
#[test]
fn a_word_that_is_too_long_breaks() {
    fn view((): &()) -> Element<'_, ()> {
        container(button("Donaudampfschifffahrt", Some(())))
            .width(100)
            .into()
    }
    let mut rig = Rig::new((), view, |(), ()| Task::none(), (300.0, 200.0));
    let place = nodes(&mut rig)[0].bounds;
    assert!(place.width <= 100.0 && place.height > 40.0, "{place:?}");
}

/// The dots of a picture, as light or dark only.
fn shades(app: App, theme: &Theme, area: Option<Rectangle>) -> Vec<u8> {
    let mut rig = rig(app);
    let (size, dots) = rig.picture(theme, 1.0);
    let area = area.unwrap_or(Rectangle::with_size(iced_core::Size::new(400.0, 500.0)));
    let light = |dot: &[u8]| {
        let [red, green, blue] = [dot[0], dot[1], dot[2]].map(u32::from);
        u8::try_from((red * 2126 + green * 7152 + blue * 722) / 10000).unwrap_or(u8::MAX)
    };
    let rows = dots.chunks(4).enumerate();
    let mut found = Vec::new();
    for (at, dot) in rows {
        let at = u32::try_from(at).expect("a small picture");
        #[expect(clippy::cast_precision_loss, reason = "a small picture")]
        let place = Point::new((at % size.width) as f32, (at / size.width) as f32);
        if area.contains(place) {
            found.push(light(dot));
        }
    }
    found
}

/// A disabled button has gaps in its edge, which nobody needs colours for.
#[test]
fn disabled_is_seen_without_colours() {
    for colors in Colors::ALL {
        let theme = colors.theme("any");
        let place = node(&mut rig(App::default()), "Save").bounds;
        let edge = Rectangle {
            x: place.x + 6.0,
            width: place.width - 12.0,
            height: 1.0,
            ..place
        };
        let changes = |disabled| {
            let app = App {
                disabled,
                ..App::default()
            };
            let shades = shades(app, &theme, Some(edge));
            let far = |pair: &&[u8]| pair[0].abs_diff(pair[1]) > 20;
            shades.windows(2).filter(far).count()
        };
        assert_eq!(changes(false), 0, "a whole edge");
        assert!(changes(true) > 8, "a dotted one");
    }
}

#[test]
fn every_state_can_be_read() {
    let text = 4.5;
    let line = 3.0;
    for colors in Colors::ALL {
        let ground = Color::from(colors.get(crate::theme::Role::Background));
        let states = [
            Status::Active,
            Status::Hovered,
            Status::Pressed,
            Status::Disabled,
        ];
        for kind in [Kind::Main, Kind::Secondary, Kind::Quiet, Kind::Danger] {
            for status in states {
                let style = super::button::style(&colors, kind, status);
                let behind = match style.background {
                    Some(iced_core::Background::Color(fill)) => fill,
                    _ => ground,
                };
                let contrast = style.text_color.relative_contrast(behind);
                assert!(contrast >= text, "{kind:?} {status:?}: {contrast}");
            }
        }
        for wrong in [false, true] {
            for status in [
                text_input::Status::Active,
                text_input::Status::Hovered,
                text_input::Status::Focused { is_hovered: false },
                text_input::Status::Disabled,
            ] {
                let style = super::field::style(&colors, wrong, status);
                let iced_core::Background::Color(fill) = style.background else {
                    panic!("a plain ground");
                };
                for (what, color, behind, wanted) in [
                    ("value", style.value, fill, text),
                    ("placeholder", style.placeholder, fill, text),
                    ("selected", style.value, style.selection, text),
                    ("edge", style.border.color, fill, line),
                    ("edge", style.border.color, ground, line),
                ] {
                    let contrast = color.relative_contrast(behind);
                    assert!(contrast >= wanted, "{what} {status:?}: {contrast}");
                }
            }
        }
    }
}

/// A word is marked with a double click, and before the button comes up the text gets shorter.
#[test]
fn a_text_that_gets_shorter_under_the_pointer_is_no_trouble() {
    // iced takes the time of the machine for a double click. When that is busy the two may be too far
    // from each other, and then they mark nothing. So it is done again until they were surely near.
    let marked = || {
        for _ in 0..1000 {
            let mut rig = rig(App {
                name: "a letter".into(),
                ..App::default()
            });
            let at = Point::new(50.0, 126.0);
            let begin = std::time::Instant::now();
            rig.click(at);
            rig.hold(at, iced_core::mouse::Button::Left);
            if begin.elapsed() < std::time::Duration::from_millis(300) {
                return (rig, at);
            }
        }
        panic!("the machine is too slow for a double click");
    };
    let (mut rig, at) = marked();
    rig.write("b");
    rig.point(at + iced_core::Vector::new(2.0, 0.0));
    assert_eq!(rig.app.name, "a b");
    // What is written next goes behind it, because nothing is marked.
    rig.write("c");
    assert_eq!(rig.app.name, "a bc");
    // The program does it.
    let (mut rig, at) = marked();
    rig.app.name.clear();
    rig.point(at + iced_core::Vector::new(2.0, 0.0));
    rig.write("c");
    assert_eq!(rig.app.name, "c");
}

#[test]
fn a_field_takes_a_text_that_is_made_just_now() {
    fn view((count, name): &(u32, String)) -> Element<'_, u32> {
        let numbers = super::Numbers::new(super::Separators::ENGLISH);
        column![
            field("Songs", format!("{count} songs")).on_input(|_| 1),
            super::number("Count", count.to_string(), numbers).on_input(|_| 2),
            super::search("Search", format!("{count}"), "Empty").on_input(|_| 3),
            // And one that it lends, as before.
            field("Name", name).on_input(|_| 4),
        ]
        .into()
    }
    let mut rig = Rig::new(
        (7, "Mia".to_owned()),
        view,
        |_, _| Task::none(),
        (300.0, 400.0),
    );
    let told = rig.result(access::tree()).unwrap_or_default();
    let values: Vec<_> = told
        .iter()
        .filter_map(|node| node.info.state.value.clone())
        .collect();
    assert_eq!(values, ["7 songs", "7", "7", "Mia"]);
}
