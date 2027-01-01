//! The width, the foot, the headings and the ground under the pointer of a menu.

use iced_core::Color;
use iced_widget::column;

use super::*;
use crate::look;

// fixed-colour: to find it in the picture
const RED: Color = Color::from_rgb8(255, 0, 0);
// fixed-colour: to find it in the picture
const BLUE: Color = Color::from_rgb8(0, 0, 255);

struct App {
    wide: bool,
    foot: &'static str,
    many: usize,
    look: look::Menu,
    closed: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            wide: false,
            foot: "",
            many: 3,
            look: style(),
            closed: false,
        }
    }
}

fn style() -> look::Menu {
    look::Menu::new(|theme| look::MenuStyle {
        lit: BLUE,
        ..look::MenuStyle::of(theme)
    })
}

fn view(app: &App) -> Element<'_, bool> {
    let entry = |at: usize| Entry::new(format!("Entry {at}"), Some(false)).into();
    let mut items = vec![
        Item::Heading("Fonts".to_owned()),
        Entry::submenu("More", vec![entry(100)]).into(),
    ];
    items.extend((0..app.many).map(entry));
    let control = space().width(300).height(20);
    let menu = Menu::new(control, "Font", (!app.closed).then_some(items), true);
    let menu = if app.wide { menu.as_wide() } else { menu };
    let menu = menu.foot(app.foot).foot_icon(crate::icon::Icon::Info);
    Window::new(column![menu.look(app.look.clone()), space().height(200)]).into()
}

fn rig(app: App) -> Rig<App, bool> {
    load_icons();
    let update = |app: &mut App, closes| {
        app.closed |= closes;
        Task::none()
    };
    let mut rig = Rig::new(app, view, update, (700.0, 260.0));
    rig.frame();
    rig
}

fn menu(rig: &mut Rig<App, bool>) -> Rectangle {
    of_role(rig, Role::Menu)[0].bounds
}

#[test]
fn it_can_be_as_wide_as_its_control() {
    let mut narrow = rig(App::default());
    assert!(menu(&mut narrow).width < 299.0);
    let mut wide = rig(App {
        wide: true,
        ..App::default()
    });
    assert!((menu(&mut wide).width - 300.0).abs() < 0.01);
    wide.named(Named::ArrowRight);
    let menus = of_role(&mut wide, Role::Menu);
    assert!(
        menus.len() == 2 && menus[1].bounds.width < 299.0,
        "{menus:?}"
    );
}

#[test]
fn the_foot_stays_below_the_entries() {
    let words = "A sign: not on every computer";
    let mut rig = rig(App {
        foot: words,
        many: 40,
        ..App::default()
    });
    let place = |rig: &mut Rig<App, bool>| {
        let texts = rig.texts().into_iter();
        let mut texts = texts.filter(|(text, _)| text == words);
        texts.next().expect("the foot").1
    };
    let before = place(&mut rig);
    let menu = menu(&mut rig);
    assert!(before.is_within(&menu) && before.y + before.height > menu.y + menu.height - 6.0);
    assert_eq!(
        of_role(&mut rig, Role::Menu)[0].info.description.as_deref(),
        Some(words)
    );
    rig.named(Named::End);
    assert_eq!(place(&mut rig), before);
    let last = node(&mut rig, "Entry 39").bounds;
    assert!(
        last.y + last.height <= before.y + 0.01,
        "above it: {last:?}"
    );
    // A click there chooses nothing, and the menu stays.
    rig.click(before.center());
    assert!(!rig.app.closed);
}

#[test]
fn a_foot_makes_the_menu_wide_enough_for_it() {
    let mut plain = rig(App::default());
    let mut footed = rig(App {
        foot: "Entries with a sign are not on every computer",
        ..App::default()
    });
    let (plain, footed) = (menu(&mut plain), menu(&mut footed));
    assert!(footed.width > plain.width + 50.0);
    assert!(footed.height > plain.height + 20.0);
    let mut own = rig(App {
        foot: "Words",
        look: style().foot(50.0, 11),
        ..App::default()
    });
    assert!((menu(&mut own).height - plain.height - 50.0).abs() < 0.01);
}

#[test]
fn headings_have_a_height_of_their_own() {
    let first = |look: look::Menu| {
        let mut rig = rig(App {
            look,
            ..App::default()
        });
        let top = menu(&mut rig).y;
        let entry = node(&mut rig, "More").bounds;
        (entry.y - top, entry.height)
    };
    let (usual, row) = first(style());
    let (low, same) = first(style().heading_height(row - 6.0));
    assert!((usual - low - 6.0).abs() < 0.01 && (row - same).abs() < 0.01);
    let (large, _) = first(
        style()
            .heading_height(10.0)
            .heading(30, iced_core::Font::DEFAULT),
    );
    assert!(large >= 39.0, "larger words are not cut: {large}");
}

#[test]
fn the_entry_under_the_pointer_can_have_a_ground_of_its_own() {
    let mut rig = rig(App {
        look: style().hovered(|_| RED),
        ..App::default()
    });
    let color = |rig: &mut Rig<App, bool>, label: &str| {
        let place = node(rig, label).bounds;
        let (size, dots) = rig.picture(&Theme::Light, 1.0);
        let at = (place.y as usize + 4) * size.width as usize + place.x as usize + 30;
        dots.as_chunks::<4>().0[at]
    };
    let at = node(&mut rig, "Entry 1").bounds.center();
    rig.point(at);
    assert_eq!(color(&mut rig, "Entry 1"), RED.into_rgba8());
    rig.named(Named::ArrowDown);
    assert_eq!(
        color(&mut rig, "Entry 2"),
        BLUE.into_rgba8(),
        "the keyboard"
    );
}

/// The entries matter more than the words about them.
#[test]
fn a_low_window_shows_an_entry_in_place_of_the_foot() {
    let words = "A sign: not on every computer";
    let mut rig = rig(App {
        foot: words,
        many: 40,
        ..App::default()
    });
    let mut seen = [false; 2];
    for height in 30..160_u8 {
        rig.resize((700.0, f32::from(height)));
        rig.frame();
        let menu = menu(&mut rig);
        let mut texts = rig.texts().into_iter();
        let foot = texts
            .find(|(text, _)| text == words)
            .map(|(_, place)| place);
        let told = of_role(&mut rig, Role::Menu)[0].info.description.clone();
        assert_eq!(told.is_some(), foot.is_some(), "{height}");
        seen[usize::from(foot.is_some())] = true;
        if let Some(foot) = foot {
            let row = node(&mut rig, "More").bounds.height;
            assert!(foot.is_within(&menu), "{height}: {foot:?} in {menu:?}");
            assert!(foot.y - menu.y >= row, "{height}: {foot:?} in {menu:?}");
        }
    }
    assert_eq!(seen, [true; 2]);
}
