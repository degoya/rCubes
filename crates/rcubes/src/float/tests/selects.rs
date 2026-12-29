use iced_widget::column;

use super::*;

const SIZES: [&str; 5] = ["Small", "Medium", "Large", "Larger", "Huge"];

pub(super) struct App {
    chosen: Option<&'static str>,
    sent: usize,
    many: bool,
    enabled: bool,
}

fn view(app: &App) -> Element<'_, String> {
    let options: Vec<String> = if app.many {
        (0..100).map(|at| format!("Row {at}")).collect()
    } else {
        SIZES.map(str::to_owned).to_vec()
    };
    let chosen = app.chosen.map(str::to_owned);
    let select = Select::new("Size", options, chosen, |size| size)
        .placeholder("None")
        .width(150)
        .enabled(app.enabled);
    let page = column![
        space().height(100),
        plain("First", "First".to_owned()),
        select,
        space().height(900)
    ];
    Window::new(scrollable(page.spacing(10).padding(10))).into()
}

fn rig(chosen: Option<&'static str>) -> Rig<App, String> {
    load_icons();
    let app = App {
        chosen,
        sent: 0,
        many: false,
        enabled: true,
    };
    let update = |app: &mut App, size: String| {
        app.chosen = SIZES.into_iter().find(|one| *one == size);
        app.sent += 1;
        Task::none()
    };
    let mut rig = Rig::new(app, view, update, (300.0, 500.0));
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Size");
    rig
}

fn is_open(rig: &mut Rig<App, String>) -> bool {
    let told = node(rig, "Size").info.state.expanded;
    let open = !of_role(rig, Role::List).is_empty();
    assert_eq!(told, Some(open));
    open
}

#[test]
fn it_begins_on_the_chosen_value() {
    let mut rig = rig(Some("Large"));
    assert_eq!(
        node(&mut rig, "Size").info.state.value.as_deref(),
        Some("Large")
    );
    assert!(!is_open(&mut rig));
    rig.named(Named::Enter);
    assert!(is_open(&mut rig));
    assert_eq!(focused(&mut rig), "Large");
    assert_eq!(node(&mut rig, "Large").info.state.checked, Some(true));
    rig.named(Named::ArrowUp);
    assert_eq!(focused(&mut rig), "Medium");
    assert_eq!(rig.app.sent, 0, "only looking");
    rig.named(Named::Enter);
    assert_eq!((rig.app.chosen, rig.app.sent), (Some("Medium"), 1));
    assert!(!is_open(&mut rig));
    assert_eq!(focused(&mut rig), "Size");
}

#[test]
fn every_way_opens_it_and_escape_changes_nothing() {
    let mut rig = rig(Some("Large"));
    let alt = Modifiers::ALT;
    for (key, modifiers) in [
        (Named::Enter, Modifiers::empty()),
        (Named::Space, Modifiers::empty()),
        (Named::F4, Modifiers::empty()),
        (Named::ArrowDown, alt),
        (Named::ArrowUp, alt),
    ] {
        rig.press(Key::Named(key), modifiers);
        assert!(is_open(&mut rig), "{key:?}");
        rig.named(Named::ArrowDown);
        rig.named(Named::Escape);
        assert!(!is_open(&mut rig));
    }
    assert_eq!((rig.app.chosen, rig.app.sent), (Some("Large"), 0));
}

#[test]
fn closed_the_arrows_choose() {
    let mut rig = rig(Some("Small"));
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.chosen, Some("Medium"));
    rig.named(Named::ArrowUp);
    rig.named(Named::ArrowUp);
    assert_eq!((rig.app.chosen, rig.app.sent), (Some("Small"), 2));
    assert!(!is_open(&mut rig));
}

#[test]
fn a_letter_only_leads_there() {
    let mut rig = rig(None);
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "Small", "nothing is chosen");
    for found in ["Large", "Larger", "Large"] {
        typed(&mut rig, "l", Modifiers::empty());
        assert_eq!(focused(&mut rig), found);
    }
    assert!(is_open(&mut rig) && rig.app.sent == 0);
}

#[test]
fn the_mouse_opens_it_and_chooses() {
    let mut rig = rig(Some("Large"));
    let at = rig.find("Large");
    rig.click(at);
    assert!(is_open(&mut rig));
    rig.click(at);
    assert!(!is_open(&mut rig), "a second click closes it");
    rig.click(at);
    let huge = rig.find("Huge");
    rig.click(huge);
    assert_eq!((rig.app.chosen, rig.app.sent), (Some("Huge"), 1));
    // The chosen one again: closed, and nobody hears of it.
    rig.click(at);
    let place = node(&mut rig, "Huge").bounds;
    rig.click(place.center());
    assert!(!is_open(&mut rig) && rig.app.sent == 1);
    assert_eq!(rig.restless(), None);
}

#[test]
fn a_long_list_scrolls_and_is_as_wide_as_its_field() {
    let mut rig = rig(None);
    rig.app.many = true;
    rig.frame();
    rig.named(Named::Enter);
    let field = node(&mut rig, "Size").bounds;
    let list = of_role(&mut rig, Role::List)[0].bounds;
    assert!(list.width >= field.width && list.x == field.x);
    assert!(list.height < 400.0, "{list:?}");
    rig.named(Named::End);
    assert!(node(&mut rig, "Row 99").bounds.is_within(&list));
}

#[test]
fn in_a_scrolled_page_it_stands_at_its_field() {
    let mut rig = rig(Some("Small"));
    rig.wheel(Point::new(100.0, 300.0), -1.0);
    let field = node(&mut rig, "Size").bounds;
    assert!(field.y < 120.0, "it is scrolled: {field:?}");
    rig.named(Named::Enter);
    let list = of_role(&mut rig, Role::List)[0].bounds;
    assert!(
        (list.y - field.y - field.height - 4.0).abs() < 0.1,
        "{list:?} {field:?}"
    );
}

#[test]
fn a_disabled_one_does_not_open() {
    let mut rig = rig(Some("Small"));
    rig.named(Named::Enter);
    rig.app.enabled = false;
    rig.frame();
    assert!(of_role(&mut rig, Role::List).is_empty(), "it closes");
    let at = rig.find("Small");
    rig.click(at);
    rig.named(Named::Enter);
    assert!(!is_open(&mut rig));
    assert!(node(&mut rig, "Size").info.state.disabled);
}

#[test]
fn a_finger_scrolls_the_list_and_chooses_nothing() {
    let mut rig = rig(None);
    rig.app.many = true;
    rig.named(Named::Enter);
    let from = rig.find("Row 5");
    touch(&mut rig, from);
    slide(&mut rig, Point::new(from.x, from.y - 90.0));
    lift(&mut rig, Point::new(from.x, from.y - 90.0));
    assert!(is_open(&mut rig));
    assert_eq!(rig.app.sent, 0);
    assert!((node(&mut rig, "Row 5").bounds.center_y() - from.y + 90.0).abs() < 1.0);
}

/// With the list of `rcubes` and with that of iced.
#[test]
fn it_tells_when_its_list_opens_and_closes() {
    #[derive(Default)]
    struct Told {
        own: bool,
        heard: Vec<&'static str>,
    }
    fn view(app: &Told) -> Element<'_, &'static str> {
        let select = Select::new("Size", SIZES, Some("Large"), |size| size)
            .on_open("open")
            .on_close("close");
        let list = iced_widget::overlay::menu::default;
        let look = crate::look::Select::new(iced_widget::pick_list::default, list);
        let select = if app.own { select.look(look) } else { select };
        Window::new(container(select).padding(10)).into()
    }
    load_icons();
    for own in [false, true] {
        let update = |app: &mut Told, message| {
            app.heard.push(message);
            Task::none()
        };
        let app = Told {
            own,
            ..Told::default()
        };
        let mut rig = Rig::new(app, view, update, (300.0, 400.0));
        let field = Point::new(100.0, 25.0);
        rig.click(field);
        rig.frame();
        assert_eq!(rig.app.heard, ["open"], "{own}");
        rig.click(Point::new(290.0, 390.0));
        rig.frame();
        assert_eq!(rig.app.heard, ["open", "close"], "{own}");
        rig.click(field);
        rig.frame();
        rig.click(Point::new(100.0, 60.0));
        rig.frame();
        rig.frame();
        rig.app.heard.sort_unstable();
        // That of iced says nothing more after a choice.
        let wanted: &[_] = if own {
            &["Small", "close", "open", "open"]
        } else {
            &["Small", "close", "close", "open", "open"]
        };
        assert_eq!(rig.app.heard, wanted, "{own}");
        assert_eq!(rig.restless(), None);
    }
}

pub(super) fn opened() -> Rig<App, String> {
    let mut rig = rig(Some("Large"));
    rig.named(Named::F4);
    assert!(is_open(&mut rig));
    rig
}

/// Alt with the arrow opens the list, and may be down a little too long.
#[test]
fn the_keys_that_opened_a_select_do_not_go_on_in_the_list() {
    let mut rig = rig(Some("Small"));
    let down = |repeat| {
        let key = Key::Named(Named::ArrowDown);
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: Physical::Unidentified(NativeCode::Unidentified),
            location: Location::Standard,
            modifiers: Modifiers::ALT,
            text: None,
            repeat,
        })
    };
    rig.send(down(false));
    for _ in 0..3 {
        rig.send(down(true));
    }
    assert!(is_open(&mut rig));
    rig.named(Named::Enter);
    assert_eq!((rig.app.chosen, rig.app.sent), (Some("Small"), 0));
}
