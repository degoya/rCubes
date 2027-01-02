//! The choice with a search that opens at an element of the program.

use iced_widget::{column, container, text};

use super::*;
use crate::float::Combo;

struct App {
    options: Vec<&'static str>,
    chosen: &'static str,
    sent: usize,
    width: Option<f32>,
}

fn view(app: &App) -> Element<'_, &'static str> {
    let tile = container(text("1  Sun")).width(120).height(40);
    let mut combo = Combo::new("Pad 1", &app.options, Some(app.chosen), |name| name)
        .placeholder("Search")
        .empty("Nothing found")
        .groups(|name| match *name {
            "Empty" => String::new(),
            _ => "Sky".to_owned(),
        })
        .at(tile);
    if let Some(width) = app.width {
        combo = combo.width(width);
    }
    let page = column![plain("First", "First"), combo, plain("Last", "Last")];
    Window::new(page.spacing(10).padding(10)).into()
}

fn rig() -> Rig<App, &'static str> {
    load_icons();
    let app = App {
        options: vec!["Empty", "Moon", "Stars", "Sun"],
        chosen: "Sun",
        sent: 0,
        width: None,
    };
    let update = |app: &mut App, name| {
        app.chosen = name;
        app.sent += 1;
        Task::none()
    };
    Rig::new(app, view, update, (400.0, 400.0))
}

fn at_tile() -> Rig<App, &'static str> {
    let mut rig = rig();
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Pad 1");
    rig
}

fn entries(rig: &mut Rig<App, &'static str>) -> Vec<String> {
    rig.frame();
    let entries = of_role(rig, Role::ListItem);
    entries.into_iter().map(|node| node.info.label).collect()
}

fn lit(rig: &mut Rig<App, &'static str>) -> Option<String> {
    rig.frame();
    let mut entries = of_role(rig, Role::ListItem).into_iter();
    entries
        .find(|node| node.focused)
        .map(|node| node.info.label)
}

fn tile(rig: &mut Rig<App, &'static str>) -> access::Node {
    node(rig, "Pad 1")
}

#[test]
fn the_element_is_a_choice_that_says_what_it_holds() {
    let mut rig = at_tile();
    let tile = tile(&mut rig);
    assert_eq!(tile.info.role, Role::Select);
    assert_eq!(tile.info.state.value.as_deref(), Some("Sun"));
    assert_eq!(tile.info.state.expanded, Some(false));
    assert!(entries(&mut rig).is_empty());
}

#[test]
fn keys_open_it_on_the_chosen_one_and_enter_takes() {
    for key in [Named::Enter, Named::Space, Named::F4, Named::ArrowDown] {
        let mut rig = at_tile();
        rig.named(key);
        assert_eq!(entries(&mut rig).len(), 4, "{key:?}");
        assert_eq!(lit(&mut rig).as_deref(), Some("Sun"), "{key:?}");
        rig.write("st");
        assert_eq!(entries(&mut rig), ["Stars"]);
        rig.named(Named::Enter);
        assert!(entries(&mut rig).is_empty());
        assert_eq!((rig.app.chosen, rig.app.sent), ("Stars", 1));
        assert_eq!(focused(&mut rig), "Pad 1");
    }
}

#[test]
fn a_click_opens_it_and_a_click_takes() {
    let mut rig = rig();
    let at = rig.find("1  Sun");
    rig.click(at);
    assert_eq!(entries(&mut rig).len(), 4);
    let heading = rig.texts().iter().any(|(words, _)| words == "Sky");
    assert!(heading, "the groups are there");
    let at = rig.find("Moon");
    rig.click(at);
    assert!(entries(&mut rig).is_empty());
    assert_eq!((rig.app.chosen, rig.app.sent), ("Moon", 1));
}

#[test]
fn escape_and_a_click_beside_leave_everything() {
    let mut rig = at_tile();
    rig.named(Named::Enter);
    rig.write("st");
    assert_eq!(entries(&mut rig), ["Stars"]);
    rig.named(Named::Escape);
    assert!(entries(&mut rig).is_empty(), "one Escape is enough");
    assert_eq!((focused(&mut rig).as_str(), rig.app.sent), ("Pad 1", 0));
    rig.named(Named::Enter);
    assert_eq!(entries(&mut rig).len(), 4, "nothing is typed any more");
    rig.click(Point::new(390.0, 390.0));
    assert!(entries(&mut rig).is_empty());
    assert!(!rig.texts().iter().any(|(words, _)| words == "Search"));
    assert_eq!(rig.app.sent, 0);
}

#[test]
fn where_nothing_is_found_escape_closes_it_too() {
    let mut rig = at_tile();
    rig.named(Named::Enter);
    rig.write("xyz");
    assert!(
        rig.texts()
            .iter()
            .any(|(words, _)| words == "Nothing found")
    );
    rig.named(Named::Escape);
    rig.frame();
    assert_eq!(focused(&mut rig), "Pad 1");
    assert!(
        !rig.texts()
            .iter()
            .any(|(words, _)| words == "Nothing found")
    );
}

#[test]
fn tab_goes_on_from_the_element() {
    let mut rig = at_tile();
    rig.named(Named::Enter);
    assert_eq!(entries(&mut rig).len(), 4);
    rig.named(Named::Tab);
    assert!(entries(&mut rig).is_empty());
    assert_eq!((focused(&mut rig).as_str(), rig.app.sent), ("Last", 0));
}

#[test]
fn a_key_that_is_held_since_it_opened_takes_nothing() {
    let mut rig = at_tile();
    for repeat in [false, true, true, true] {
        let key = Key::Named(Named::Enter);
        rig.send(Event::Keyboard(keyboard::Event::KeyPressed {
            modified_key: key.clone(),
            key,
            physical_key: Physical::Unidentified(NativeCode::Unidentified),
            location: Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat,
        }));
        rig.frame();
    }
    assert_eq!(rig.app.sent, 0);
    assert_eq!(entries(&mut rig).len(), 4);
}

#[test]
fn the_field_is_as_wide_as_the_element_or_wider() {
    let mut rig = at_tile();
    for (width, wide) in [(None, 120.0), (Some(60.0), 120.0), (Some(300.0), 300.0)] {
        rig.app.width = width;
        rig.named(Named::Enter);
        rig.frame();
        let all = of_role(&mut rig, Role::Select);
        let field = all.last().expect("the field").bounds;
        assert!((field.width - wide).abs() < 0.5, "{field:?}");
        let tile = all[0].bounds;
        assert!(field.y >= tile.y + tile.height, "below the element");
        rig.named(Named::Escape);
        rig.frame();
    }
}

#[test]
fn without_options_it_opens_nothing() {
    let mut rig = rig();
    rig.app.options.clear();
    rig.frame();
    let at = rig.find("1  Sun");
    rig.click(at);
    rig.frame();
    assert!(!rig.texts().iter().any(|(words, _)| words == "Search"));
    assert!(tile(&mut rig).info.state.disabled);
}

#[test]
fn at_the_lower_edge_the_field_stays_whole() {
    let mut rig = at_tile();
    rig.resize((400.0, 130.0));
    rig.named(Named::Enter);
    rig.frame();
    let all = of_role(&mut rig, Role::Select);
    let (tile, field) = (all[0].bounds, all.last().expect("the field").bounds);
    assert!(field.height > 20.0, "{field:?}");
    assert!(
        field.y >= 0.0 && field.y + field.height <= 130.0,
        "{field:?}"
    );
    assert!(field.intersection(&tile).is_none(), "{field:?} {tile:?}");
}
