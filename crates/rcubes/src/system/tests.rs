//! Without asking the system of this machine: what it would say is made up here.

use mundy::{AccentColor, Contrast, Interest, Preferences, ReducedMotion, Srgba};

use super::{Asks, Settings, changes};
use crate::theme::{Colors, Design, Rgb, Role, TEXT};

fn told(change: impl FnOnce(&mut Preferences)) -> Settings {
    let mut told = Preferences::default();
    change(&mut told);
    Settings::of(&told)
}

#[test]
fn less_motion_is_told() {
    assert!(!told(|_| {}).less_motion);
    assert!(told(|told| told.reduced_motion = ReducedMotion::Reduce).less_motion);
}

#[test]
fn high_contrast_is_told() {
    for (contrast, high) in [
        (Contrast::NoPreference, false),
        (Contrast::Less, false),
        (Contrast::More, true),
    ] {
        let told = told(|told| told.contrast = contrast);
        assert_eq!(told.high_contrast, high, "{contrast:?}");
    }
}

#[test]
fn the_accent_is_told() {
    assert_eq!(told(|_| {}).accent, None);
    let orange = Srgba::from_u8_array([233, 84, 32, 255]);
    let told = told(|told| told.accent_color = AccentColor(Some(orange)));
    assert_eq!(told.accent, Some(Rgb([233, 84, 32])));
}

/// A portal without an accent says so with numbers that no colour has.
#[test]
fn numbers_that_no_colour_has_are_no_accent() {
    for wrong in [-1.0, 1.1, f64::NAN, f64::INFINITY] {
        for at in 0..3 {
            let mut parts = [0.5; 3];
            parts[at] = wrong;
            let [red, green, blue] = parts;
            let color = Srgba {
                red,
                green,
                blue,
                alpha: 1.0,
            };
            let told = told(|told| told.accent_color = AccentColor(Some(color)));
            assert_eq!(told.accent, None, "{wrong} at {at}");
        }
    }
}

#[test]
fn each_is_asked_for_alone() {
    let all = [
        Interest::ReducedMotion,
        Interest::Contrast,
        Interest::AccentColor,
    ];
    for (at, asks) in [
        Asks {
            motion: true,
            ..Asks::NONE
        },
        Asks {
            contrast: true,
            ..Asks::NONE
        },
        Asks {
            accent: true,
            ..Asks::NONE
        },
    ]
    .into_iter()
    .enumerate()
    {
        let asked = all.map(|one| asks.interest().is(one));
        assert_eq!(asked, [at == 0, at == 1, at == 2]);
        assert_eq!(changes(asks).units(), 1);
    }
    assert!(all.iter().all(|one| Asks::ALL.interest().is(*one)));
    assert_eq!(
        changes(Asks::NONE).units(),
        0,
        "nothing listens for nothing"
    );
}

#[test]
fn high_contrast_takes_the_place_of_the_chosen_colours() {
    let settings = Settings {
        high_contrast: true,
        accent: Some(Rgb([255, 0, 0])),
        ..Settings::default()
    };
    assert_eq!(settings.colors(Colors::LIGHT), Colors::HIGH_CONTRAST_LIGHT);
    assert_eq!(settings.colors(Colors::DARK), Colors::HIGH_CONTRAST);
    for design in Design::ALL {
        let high = [Colors::HIGH_CONTRAST_LIGHT, Colors::HIGH_CONTRAST][usize::from(design.dark)];
        assert_eq!(settings.colors(design.colors), high, "{}", design.id);
    }
}

#[test]
fn a_program_in_high_contrast_stays_as_it_is() {
    for high_contrast in [false, true] {
        let settings = Settings {
            high_contrast,
            accent: Some(Rgb([255, 0, 0])),
            ..Settings::default()
        };
        for colors in [Colors::HIGH_CONTRAST, Colors::HIGH_CONTRAST_LIGHT] {
            assert_eq!(settings.colors(colors), colors);
        }
    }
}

#[test]
fn the_accent_reaches_the_colours() {
    let nothing = Settings::default();
    assert_eq!(nothing.colors(Colors::DARK), Colors::DARK);
    let settings = Settings {
        accent: Some(Rgb([200, 0, 0])),
        ..nothing
    };
    let colors = settings.colors(Colors::LIGHT);
    assert_eq!(colors.get(Role::Accent), Rgb([200, 0, 0]));
    assert!(
        colors
            .get(Role::Accent)
            .on()
            .contrast(colors.get(Role::Accent))
            >= TEXT
    );
}

/// Cargo builds no optional package that no feature asks for, and without `default` nothing asks by itself.
#[test]
fn who_does_not_ask_for_the_feature_gets_no_package() {
    let manifest = include_str!("../../Cargo.toml").replace("\r\n", "\n");
    let part = |name: &str| {
        let start = manifest.find(&format!("\n[{name}]\n")).expect("a part");
        let rest = &manifest[start + 1..];
        rest[..rest.find("\n[").unwrap_or(rest.len())].to_owned()
    };
    assert!(part("dependencies").contains("\nmundy = { workspace = true, optional = true }"));
    let features = part("features");
    assert!(!features.contains("\ndefault"));
    let ask = features.lines().filter(|line| line.contains("mundy"));
    assert_eq!(ask.collect::<Vec<_>>(), [r#"system = ["dep:mundy"]"#]);
}
