//! Tabs with two fonts of different width. This stands alone, because a new font makes every other test
//! of the same process measure its texts again.
#![cfg(feature = "pdf")]

use iced_core::{Font, Length, Size};
use iced_graphics::text::{cosmic_text::fontdb::Source, font_system};
use iced_runtime::Task;
use rcubes::access::{self, Role};
use rcubes::focus::Window;
use rcubes::look;
use rcubes::tabs::{Tab, Tabs};
use rcubes::text::Cut;
use rcubes_test::{Element, Rig};

const TITLE: &str = "Unread messages";

/// The font of the tests under another name, and all its letters twice as wide.
fn wide_font() -> Font {
    let mut system = font_system().write().expect("the fonts");
    let fonts = system.raw().db();
    let faces = fonts.faces();
    let mut data = faces
        .filter(|face| face.families[0].0 == "Fira Sans")
        .find_map(|face| match &face.source {
            Source::Binary(data) => Some(data.as_ref().as_ref().to_vec()),
            _ => None,
        })
        .expect("Fira Sans");
    drop(system);
    let utf16 = |name: &str| name.bytes().flat_map(|byte| [0, byte]).collect::<Vec<u8>>();
    for (old, new) in [
        (utf16("Fira Sans"), utf16("Wide Sans")),
        (b"Fira Sans".to_vec(), b"Wide Sans".to_vec()),
    ] {
        while let Some(at) = data.windows(old.len()).position(|part| part == old) {
            data[at..at + new.len()].copy_from_slice(&new);
        }
    }
    // Its table `head` says how many units an em has.
    let head = data
        .windows(4)
        .position(|part| part == b"head")
        .expect("head");
    let table = <[u8; 4]>::try_from(&data[head + 8..head + 12]).expect("four bytes");
    let units = usize::try_from(u32::from_be_bytes(table)).expect("a place") + 18;
    let em = u16::from_be_bytes([data[units], data[units + 1]]) / 2;
    data[units..units + 2].copy_from_slice(&em.to_be_bytes());
    rcubes_test::load_font(data.leak());
    Font::with_name("Wide Sans")
}

/// Nothing to see: the test is about the width.
fn lines() -> look::TabsStyle {
    look::TabsStyle {
        line: iced_core::Color::TRANSPARENT,
        place: iced_core::Color::TRANSPARENT,
    }
}

struct App {
    look: look::Tabs,
    chosen: usize,
}

fn view(app: &App) -> Element<'_, usize> {
    let tabs = vec![Tab::new(0, TITLE), Tab::new(1, "Sent")];
    let tabs = Tabs::new("Folders", tabs, app.chosen, |tab| tab);
    Window::new(tabs.look(app.look.clone()).width(Length::Fill)).into()
}

fn update(app: &mut App, tab: usize) -> Task<usize> {
    app.chosen = tab;
    Task::none()
}

/// How large the tab with the long title is.
fn size(look: look::Tabs, chosen: usize) -> Size {
    let mut rig = Rig::new(App { look, chosen }, view, update, (900.0, 200.0));
    let tabs = rig.result(access::tree()).unwrap_or_default();
    let tab = tabs
        .iter()
        .find(|node| node.info.role == Role::Tab && node.info.label == TITLE);
    tab.expect("the tab").bounds.size()
}

fn width(look: look::Tabs, chosen: usize) -> f32 {
    size(look, chosen).width
}

#[test]
fn a_steady_tab_has_room_for_the_wider_of_its_two_fonts() {
    rcubes_test::load_font(rcubes::icon::FONT);
    let usual = || {
        let look = look::Tabs::new(|_, _| look::TabStyle::default(), |_| lines());
        look.widest(600.0, Cut::End)
    };
    let narrow = Font::with_name("Fira Sans");
    // The first test window takes the fonts of this machine away.
    let least = width(usual().font(narrow), 1);
    let wide = wide_font();
    let most = width(usual().font(wide), 1);
    assert!(most > least + 50.0, "{most} and {least}");
    for look in [
        usual().font(wide).chosen_font(narrow).steady(),
        usual().font(narrow).chosen_font(wide).steady(),
    ] {
        for chosen in [0, 1] {
            let width = width(look.clone(), chosen);
            assert!(
                (width - most).abs() < 0.1,
                "{width} for {most}, {chosen} is chosen"
            );
        }
    }
    // In one of the fonts the title needs a second line.
    let lines = || usual().widest(150.0, Cut::Lines(2));
    let low = size(lines().font(narrow), 1).height;
    let high = size(lines().font(wide), 1).height;
    assert!(high > low + 10.0, "{high} and {low}");
    for look in [
        lines().font(wide).chosen_font(narrow).steady(),
        lines().font(narrow).chosen_font(wide).steady(),
    ] {
        for chosen in [0, 1] {
            let height = size(look.clone(), chosen).height;
            assert!((height - high).abs() < 0.1, "{height} for {high}");
        }
    }
}
