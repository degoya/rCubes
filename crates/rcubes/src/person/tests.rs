use iced_core::Point;
use iced_core::widget::Operation;
use iced_core::widget::operation::Outcome;
use iced_runtime::Task;
use rcubes_test::{Element, Rig, load_font};

use super::{color, initials, person};
use crate::access::{self, Node, Role};
use crate::icon::Icon;
use crate::theme::{Colors, Design, Rgb, Role as Color};

fn rig(view: fn(&()) -> Element<'_, ()>, size: (f32, f32)) -> Rig<(), ()> {
    load_font(crate::icon::FONT);
    Rig::new((), view, |(), ()| Task::none(), size)
}

fn nodes<App>(rig: &mut Rig<App, ()>) -> Vec<Node> {
    let mut tree = access::tree();
    rig.operate(&mut iced_core::widget::operation::black_box(&mut tree));
    match tree.finish() {
        Outcome::Some(nodes) => nodes,
        _ => Vec::new(),
    }
}

/// The colour of the dot there.
fn dot<App>(rig: &mut Rig<App, ()>, colors: &Colors, at: Point) -> Rgb {
    let (size, dots) = rig.picture(&colors.theme("any"), 1.0);
    let from = (at.y as usize * size.width as usize + at.x as usize) * 4;
    Rgb([dots[from], dots[from + 1], dots[from + 2]])
}

#[test]
fn a_name_has_the_letters_of_its_first_and_its_last_word() {
    for (name, wanted) in [
        ("Mia Example", "ME"),
        ("mia example", "ME"),
        ("  Mia\t van der  Example ", "ME"),
        ("Mia", "M"),
        ("Example, Mia", "EM"),
        ("Mia Example (Garden Ltd)", "ME"),
        ("(Mia) Example", "ME"),
        ("Mia (Mimi) Example", "ME"),
        ("Mia (Mimi or Mi) van Example [Garden]", "ME"),
        ("Mia [Mimi] <mia@example.org> Example", "ME"),
        ("Mia (Mimi Example", "M"),
        ("Mia (Mimi] Example", "M"),
        ("Mia Example <mia@example.org>", "ME"),
        ("mia@example.org", "M"),
        ("“Mia” O’Example", "MO"),
        ("Team 7", "T7"),
        ("Émile Zoé", "ÉZ"),
        // The same É of two signs.
        ("e\u{301}mile Zoé", "E\u{301}Z"),
        ("Анна Пример", "АП"),
        ("Άννα Ωμέγα", "ΆΩ"),
        ("ßa Ib", "ßI"),
        ("ß", "ß"),
    ] {
        assert_eq!(initials(name), wanted, "{name}");
    }
}

#[test]
fn emoji_are_no_letters() {
    for (name, wanted) in [
        ("🦊 Mia Example 🌻", "ME"),
        ("🦊Mia 🌻Example", "ME"),
        ("Mia 👩‍🚀", "M"),
        ("1️⃣ Mia", "M"),
        ("🦊", ""),
        ("🇩🇪 👩‍👩‍👧", ""),
        ("", ""),
        (" \u{a0} ", ""),
        ("?! …", ""),
    ] {
        assert_eq!(initials(name), wanted, "{name}");
        assert_eq!(color(name).is_none(), wanted.is_empty(), "{name}");
    }
}

#[test]
fn a_script_without_capital_letters_has_one() {
    for (name, wanted) in [
        ("王小明", "王"),
        ("王 小明", "王"),
        ("김민수", "김"),
        ("たなか はな", "た"),
        ("محمد علي", "م"),
        ("דנה כהן", "ד"),
        // With the vowel that belongs to it.
        ("निशा शर्मा", "नि"),
        ("ნინო მაგალითი", "ნ"),
        ("王 Example", "王"),
        ("Mia 王", "M"),
    ] {
        assert_eq!(initials(name), wanted, "{name}");
    }
}

/// These places are fixed for good: another one would give people another colour with a new version.
#[test]
fn a_name_keeps_its_colour() {
    let colors: Vec<_> = ["Mia Example", "Ben Sample", "王小明", "محمد علي"]
        .into_iter()
        .map(|name| color(name).map(|color| color.to_string()))
        .collect();
    assert_eq!(colors, FIXED.map(|color| Some(color.to_owned())));
    assert_eq!(color(" Mia   Example "), color("Mia Example"));
}

const FIXED: [&str; 4] = ["#4f7d1c", "#b85c00", "#5b5bd6", "#c0392b"];

#[test]
fn many_names_have_all_colours() {
    let mut counts = std::collections::BTreeMap::new();
    for nth in 0..1000 {
        let color = color(&format!("Person {nth}")).expect("a name");
        *counts.entry(color.0).or_insert(0) += 1;
    }
    assert_eq!(counts.len(), 10);
    assert!(counts.values().all(|count| *count > 50), "{counts:?}");
}

#[test]
fn the_letters_can_be_read_in_every_look() {
    let designs = Design::ALL.iter().map(|design| design.colors);
    for colors in Colors::ALL.into_iter().chain(designs) {
        let mut grounds = Vec::new();
        for nth in 0..200 {
            let one = person(format!("Person {nth}"));
            let [ground, ink] = one.colors(&colors);
            assert!(ground.contrast(ink) >= 7.0, "{ground} {ink}");
            let window = colors.get(Color::Background);
            assert!(ground.contrast(window) >= 3.0, "{ground} on {window}");
            if !grounds.contains(&ground) {
                grounds.push(ground);
            }
        }
        assert_eq!(grounds.len(), 10, "each colour is still another one");
        let [ground, ink] = person("").colors(&colors);
        assert!(ground.contrast(ink) >= 4.5);
        for tint in [[255, 255, 0], [128; 3], [0; 3], [255; 3]] {
            let [ground, ink] = person("Mia").tint(Rgb(tint)).colors(&colors);
            assert!(ground.contrast(ink) >= 7.0, "{ground} {ink}");
        }
    }
}

#[test]
fn it_is_a_circle_with_letters() {
    let mut rig = rig(|()| person("Mia Example").size(60.0).into(), (100.0, 80.0));
    let texts = rig.texts();
    assert_eq!(texts.len(), 1);
    assert_eq!(texts[0].0, "ME");
    let colors = Colors::LIGHT;
    let [ground, _] = person("Mia Example").colors(&colors);
    let window = colors.get(Color::Background);
    assert_eq!(dot(&mut rig, &colors, Point::new(30.0, 4.0)), ground);
    assert_eq!(dot(&mut rig, &colors, Point::new(3.0, 3.0)), window);
    assert_eq!(dot(&mut rig, &colors, Point::new(56.0, 56.0)), window);
}

/// Arabic and Hebrew run from the right, and iced puts a centred line of them beside its place.
#[test]
fn the_letters_stand_in_the_middle_in_every_script() {
    for name in ["Mia Example", "محمد علي", "דנה כהן", "王小明", "🦊"] {
        let view = |name: &&'static str| -> Element<'_, ()> { person(*name).size(60.0).into() };
        load_font(crate::icon::FONT);
        let mut rig = Rig::new(name, view, |_, ()| Task::none(), (120.0, 60.0));
        let colors = Colors::LIGHT;
        let [ground, _] = person(name).colors(&colors);
        let (size, dots) = rig.picture(&colors.theme("light"), 1.0);
        let dot = |x: u32, y: u32| {
            let from = ((y * size.width + x) * 4) as usize;
            Rgb([dots[from], dots[from + 1], dots[from + 2]])
        };
        let inside = |x: u32| {
            (18..42)
                .filter(|y| dot(x, *y).contrast(ground) > 2.0)
                .count()
        };
        let left: usize = (6..30).map(inside).sum();
        let right: usize = (30..54).map(inside).sum();
        assert!(left > 5 && right > 5, "{name}: {left} and {right}");
        let window = colors.get(Color::Background);
        assert!(
            (61..120).all(|x| (0..60).all(|y| dot(x, y) == window)),
            "{name}"
        );
    }
}

#[test]
fn it_is_told_as_a_picture_of_somebody() {
    let mut alone = rig(|()| person(" Mia Example ").into(), (100.0, 80.0));
    let nodes_alone = nodes(&mut alone);
    assert_eq!(nodes_alone.len(), 1);
    let node = &nodes_alone[0];
    assert_eq!(
        (node.info.role, &*node.info.label),
        (Role::Image, "Mia Example")
    );
    assert_eq!(node.bounds.size(), (32.0, 32.0).into());
    let mut beside = rig(
        |()| person("Mia Example").beside_name().into(),
        (100.0, 80.0),
    );
    assert!(nodes(&mut beside).is_empty());
    let mut nobody = rig(|()| person(" ").into(), (100.0, 80.0));
    assert!(nodes(&mut nobody).is_empty());
    assert_eq!(nobody.texts()[0].0, Icon::User.glyph().to_string());
}

#[test]
fn in_a_narrow_room_it_stays_a_circle() {
    let mut rig = rig(|()| person("Wim Wam").size(80.0).into(), (30.0, 200.0));
    let node = nodes(&mut rig).swap_remove(0);
    assert_eq!(node.bounds.size(), (30.0, 30.0).into());
    let faults = rig.misfits(&Colors::LIGHT.theme("light"));
    assert_eq!(faults, Vec::<String>::new());
}

#[cfg(feature = "image")]
mod pictures {
    use iced_core::image::Handle;

    use super::super::photo;
    use super::*;

    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];

    /// Red with a blue square in the middle.
    fn wide() -> Vec<u8> {
        let line = |_| (0..120).flat_map(|x| if (40..80).contains(&x) { BLUE } else { RED });
        (0..40).flat_map(line).collect()
    }

    fn shown(picture: Option<Handle>) -> Rig<Option<Handle>, ()> {
        let view = |picture: &Option<Handle>| -> Element<'_, ()> {
            let one = person("Mia Example").size(40.0);
            one.picture(picture.clone()).into()
        };
        let mut rig = Rig::new(picture, view, |_, ()| Task::none(), (60.0, 40.0));
        rig.frame();
        rig
    }

    #[test]
    fn the_middle_of_a_picture_shows_without_letters() {
        for picture in [
            photo(120, 40, &wide(), 40).expect("a picture"),
            Handle::from_rgba(120, 40, wide()),
        ] {
            let mut rig = shown(Some(picture));
            assert!(rig.texts().is_empty(), "no letters over it");
            for at in [(20.0, 20.0), (2.0, 20.0), (37.0, 20.0), (20.0, 2.0)] {
                let seen = dot(&mut rig, &Colors::LIGHT, at.into());
                assert_eq!(seen, Rgb([0, 0, 255]), "{at:?}");
            }
            // Nothing of the rest beside it.
            let window = Colors::LIGHT.get(Color::Background);
            assert_eq!(
                dot(&mut rig, &Colors::LIGHT, Point::new(45.0, 20.0)),
                window
            );
            let label = nodes(&mut rig).swap_remove(0).info.label;
            assert_eq!(label, "Mia Example");
        }
    }

    #[test]
    fn a_photo_is_round() {
        let picture = photo(120, 40, &wide(), 40).expect("a picture");
        let mut rig = shown(Some(picture));
        let window = Colors::LIGHT.get(Color::Background);
        for corner in [(1.0, 1.0), (38.0, 1.0), (1.0, 38.0), (38.0, 38.0)] {
            assert_eq!(dot(&mut rig, &Colors::LIGHT, corner.into()), window);
        }
    }

    #[test]
    fn without_a_picture_the_letters_stand_there() {
        let broken = Handle::from_bytes(vec![1, 2, 3]);
        for picture in [None, Some(broken)] {
            let mut rig = shown(picture);
            assert_eq!(rig.texts()[0].0, "ME");
        }
    }

    #[test]
    fn a_photo_is_made_smaller_and_never_larger() {
        let dots = |handle: Option<Handle>| match handle {
            Some(Handle::Rgba {
                width,
                height,
                pixels,
                ..
            }) => (width, height, pixels),
            _ => panic!("no dots"),
        };
        let (width, height, pixels) = dots(photo(120, 40, &wide(), 10));
        assert_eq!((width, height, pixels.len()), (10, 10, 400));
        assert_eq!(pixels[(5 * 10 + 5) * 4..][..4], BLUE);
        assert_eq!(pixels[3], 0, "nothing in the corner");
        assert_eq!(dots(photo(120, 40, &wide(), 500)).0, 40);
        // Black and white dots by turns become grey, and what cannot be seen gives no colour.
        let turns = [[0, 0, 0, 255], [255, 255, 255, 255]].concat().repeat(32);
        let (_, _, grey) = dots(photo(8, 8, &turns, 4));
        assert_eq!(grey[(4 + 1) * 4..][..4], [127, 127, 127, 255]);
        let hidden = [[255, 0, 0, 0], BLUE].concat().repeat(32);
        let (_, _, blue) = dots(photo(8, 8, &hidden, 4));
        assert_eq!(blue[(4 + 1) * 4..][..4], [0, 0, 255, 128]);
        assert!(photo(8, 8, &turns[1..], 4).is_none());
        assert!(photo(0, 8, &[], 4).is_none());
        assert!(photo(8, 8, &turns, 0).is_none());
        assert!(photo(u32::MAX, u32::MAX, &turns, 4).is_none());
    }
}
