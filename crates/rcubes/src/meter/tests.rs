use iced_core::Theme;
use iced_core::keyboard::key::Named;
use iced_runtime::Task;
use iced_widget::{container, row};
use rcubes_test::{Element, Rig};

use super::{Level, meter};
use crate::access::{self, Role as Kind};
use crate::focus::Window;
use crate::input::slider;
use crate::theme::{Colors, Rgb, Role};

struct App {
    levels: Vec<Level>,
    resets: usize,
    upright: bool,
}

fn at(now: f32, peak: f32, over: bool) -> Level {
    Level { now, peak, over }
}

fn rig(levels: Vec<Level>, upright: bool) -> Rig<App, ()> {
    let view = |app: &App| -> Element<'_, ()> {
        let marks = [(6.0, "+6"), (-48.0, "-48"), (0.0, "0")];
        let bars = meter("Main", app.levels.iter().copied())
            .words("loud")
            .marks(marks)
            .on_reset(());
        let bars = if app.upright {
            bars.upright(216)
        } else {
            bars.width(216)
        };
        let fader = slider("Gain", 0.0, -48.0..=6.0, "")
            .marks([(6.0, "+6"), (-48.0, "-48"), (0.0, "zero")])
            .upright(216)
            .bare();
        Window::new(container(row![bars, fader].spacing(8)).padding(8)).into()
    };
    let update = |app: &mut App, ()| {
        app.resets += 1;
        for level in &mut app.levels {
            level.over = false;
        }
        Task::none()
    };
    let app = App {
        levels,
        resets: 0,
        upright,
    };
    Rig::new(app, view, update, (320.0, 240.0))
}

/// The colours along the middle of the first bar, from the low end.
fn along(rig: &mut Rig<App, ()>, upright: bool) -> Vec<Rgb> {
    let (size, dots) = rig.picture(&Theme::Dark, 1.0);
    (0..216)
        .map(|way| {
            let (x, y) = if upright {
                (12, 8 + 215 - way)
            } else {
                (8 + way, 12)
            };
            let at = (y * size.width as usize + x) * 4;
            Rgb([dots[at], dots[at + 1], dots[at + 2]])
        })
        .collect()
}

#[test]
fn the_bar_has_three_parts_with_gaps() {
    for upright in [true, false] {
        let mut rig = rig(vec![at(3.0, 5.0, false)], upright);
        let colors = Colors::of(&Theme::Dark);
        let ground = colors.get(Role::Surface);
        let line = along(&mut rig, upright);
        // One decibel is 200 / 54 points, after 8 points at the end.
        let of = |value: f32| line[(8.0 + (value + 48.0) * 200.0 / 54.0) as usize];
        let shades = [Role::Success, Role::Warning, Role::Danger]
            .map(|role| colors.get(role).readable(&[ground], 3.0));
        assert_eq!([of(-20.0), of(-6.0), of(1.5)], shades, "upright: {upright}");
        assert_eq!(of(4.0), ground, "nothing above the level");
        let gaps = |value: f32| {
            let limit = (8.0 + (value + 48.0) * 200.0 / 54.0).round() as usize;
            line[limit - 1] == ground
        };
        assert!(gaps(-12.0) && gaps(0.0), "upright: {upright}");
        assert_eq!(line[213], ground, "the lamp is out");
    }
}

#[test]
fn what_is_no_number_and_silence_show_nothing() {
    for value in [f32::NAN, f32::NEG_INFINITY, -48.0, -90.0] {
        let mut rig = rig(vec![at(value, value, false)], false);
        let ground = Colors::of(&Theme::Dark).get(Role::Surface);
        let line = along(&mut rig, false);
        assert!(line[2..200].iter().all(|color| *color == ground), "{value}");
    }
    let mut rig = rig(vec![at(f32::INFINITY, 99.0, true)], false);
    assert_ne!(along(&mut rig, false)[213], along(&mut rig, false)[209]);
}

#[test]
fn a_lamp_is_put_out_by_click_and_key() {
    let mut rig = rig(vec![at(0.0, 0.0, false), at(0.0, 0.0, true)], true);
    let node = rig.result(access::tree()).expect("nodes").swap_remove(0);
    assert_eq!((node.info.role, &*node.info.label), (Kind::Button, "Main"));
    assert_eq!(node.info.state.value.as_deref(), Some("loud"));
    rig.click(node.bounds.center());
    assert_eq!(rig.app.resets, 1);
    rig.click(node.bounds.center());
    assert_eq!(rig.app.resets, 1, "nothing to put out");
    rig.app.levels[0].over = true;
    rig.frame();
    rig.named(Named::Tab);
    rig.named(Named::Space);
    assert_eq!(rig.app.resets, 2);
}

#[test]
fn it_has_the_marks_of_a_slider_beside_it() {
    let mut rig = rig(vec![Level::SILENT; 2], true);
    let texts = rig.texts();
    let of = |words: &str| {
        let mut found = texts.iter().filter(|(text, _)| text == words);
        found.next().expect("a mark").1.y
    };
    assert_eq!(of("0"), of("zero"));
}

#[test]
fn at_rest_nothing_is_painted() {
    let mut rig = rig(vec![at(-3.0, 0.0, true)], true);
    assert_eq!(rig.restless(), None);
}

#[test]
fn in_steps_it_is_a_line_of_lamps() {
    let view = |_: &()| -> Element<'_, ()> {
        let bar = meter("Main", [at(-20.0, f32::NEG_INFINITY, false)]);
        container(bar.steps(4.0).width(216)).into()
    };
    let mut rig = Rig::new((), view, |(), ()| Task::none(), (216.0, 40.0));
    let (size, dots) = rig.picture(&Theme::Dark, 1.0);
    let along: Vec<_> = (0..200)
        .map(|x| {
            let at = (4 * size.width as usize + x) * 4;
            Rgb([dots[at], dots[at + 1], dots[at + 2]])
        })
        .collect();
    let ground = Colors::of(&Theme::Dark).get(Role::Surface);
    // Four points and a gap, whatever is lit.
    for (x, color) in along.iter().enumerate().skip(1) {
        assert_eq!(*color == ground, x % 5 == 4, "{x}");
    }
    let lit = along.iter().filter(|color| **color == along[1]).count();
    // Half of the way, -20 of -48 to +6.
    assert!((80..=100).contains(&lit), "{lit}");
    let kinds: std::collections::BTreeSet<_> = along.iter().map(|color| color.0).collect();
    assert_eq!(kinds.len(), 5, "lit, three faint ones and the gap");
}

#[test]
fn a_program_has_its_own_colours_and_leaves_the_lamp_out() {
    const OWN: [Rgb; 3] = [
        Rgb([90, 200, 250]),
        Rgb([250, 120, 220]),
        Rgb([250, 250, 250]),
    ];
    let view = |_: &()| -> Element<'_, ()> {
        let bar = meter("Main", [at(6.0, f32::NEG_INFINITY, true)]);
        container(bar.colors(OWN).no_lamp().width(216)).into()
    };
    let mut rig = Rig::new((), view, |(), ()| Task::none(), (216.0, 40.0));
    let ground = {
        let (_, dots) = rig.picture(&Theme::Dark, 1.0);
        Rgb([
            dots[30 * 216 * 4],
            dots[30 * 216 * 4 + 1],
            dots[30 * 216 * 4 + 2],
        ])
    };
    let (_, dots) = rig.picture(&Theme::Dark, 1.0);
    let of = |x: usize| {
        let at = (4 * 216 + x) * 4;
        Rgb([dots[at], dots[at + 1], dots[at + 2]])
    };
    assert_eq!([of(60), of(160), of(200)], OWN);
    assert_eq!([of(209), of(213)], [ground; 2], "neither a bar nor a lamp");
}
