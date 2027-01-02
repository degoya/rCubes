//! From the roles to the theme of iced and back.

use std::cell::Cell;

use iced_core::theme::Palette;
use iced_core::theme::palette::{Extended, Pair};
use iced_core::{Color, Theme};

use super::{Colors, Rgb, Role, TEXT};

impl From<Rgb> for Color {
    fn from(rgb: Rgb) -> Self {
        let [red, green, blue] = rgb.0;
        Self::from_rgb8(red, green, blue)
    }
}

pub(crate) fn rgb(color: Color) -> Rgb {
    let [red, green, blue, _] = color.into_rgba8();
    // fixed-colour: the one that the theme of iced has
    Rgb([red, green, blue])
}

impl Colors {
    /// The theme of iced for these colours. The name shows up in lists of themes.
    pub fn theme(self, name: impl Into<String>) -> Theme {
        let of = |role| Color::from(self.get(role));
        let palette = Palette {
            background: of(Role::Background),
            text: of(Role::Text),
            primary: self.accent_text().into(),
            success: of(Role::Success),
            warning: of(Role::Warning),
            danger: of(Role::Danger),
        };
        Theme::custom_with_fn(name.into(), palette, move |palette| shades(palette, &self))
    }

    /// The roles of a theme. For one that [`Colors::theme`] made they are exactly its colours,
    /// for another one the nearest that iced has. Secondary text that
    /// is too pale to be read gets a shade near it that can be. Where iced guessed all shades from a palette, so do
    /// the text and the colour of what is chosen.
    pub fn of(theme: &Theme) -> Self {
        thread_local! {
            // Everything that is drawn asks, nearly always for the same theme.
            static LAST: Cell<Option<(Palette, Extended, Colors)>> = const { Cell::new(None) };
        }
        let (plain, all) = (theme.palette(), *theme.extended_palette());
        if let Some((_, _, colors)) = LAST.get().filter(|last| (last.0, last.1) == (plain, all)) {
            return colors;
        }
        let colors = Self::made_of(plain, &all);
        LAST.set(Some((plain, all, colors)));
        colors
    }

    fn made_of(plain: Palette, all: &Extended) -> Self {
        let mut colors = Self::LIGHT;
        for (role, color) in [
            (Role::Background, plain.background),
            (Role::Surface, all.background.weak.color),
            (Role::Text, plain.text),
            (Role::TextMuted, all.secondary.base.color),
            (Role::Border, all.background.neutral.color),
            (Role::Accent, all.primary.base.color),
            (Role::Selection, all.primary.weak.color),
            (Role::Success, plain.success),
            (Role::Warning, plain.warning),
            (Role::Danger, plain.danger),
        ] {
            colors.set(role, rgb(seen_on(color, plain.background)));
        }
        let mut grounds = vec![colors.get(Role::Background), colors.get(Role::Surface)];
        // Nobody chose these shades. Those that a program gives its own theme are left alone.
        if *all == Extended::generate(plain) {
            let chosen = seen(&colors);
            colors.set(Role::Selection, chosen);
            let text = colors.get(Role::Text);
            let text = text.readable(&[colors.get(Role::Background), chosen], TEXT);
            colors.set(Role::Text, text);
            grounds.push(chosen);
        }
        // That of most themes of iced is too pale to be read.
        let muted = colors.get(Role::TextMuted).readable(&grounds, TEXT);
        colors.set(Role::TextMuted, muted);
        colors
    }
}

/// What is seen of a colour that lets the ground through.
fn seen_on(color: Color, ground: Color) -> Color {
    let part = |color: f32, ground: f32, share: f32| ground + (color - ground) * share;
    // fixed-colour: mixed of two of the theme
    Color {
        r: part(color.r, ground.r, color.a),
        g: part(color.g, ground.g, color.a),
        b: part(color.b, ground.b, color.a),
        a: 1.0,
    }
}

/// The colour of what is chosen. In most themes of iced it is as light as the text on it, so it comes nearer to
/// the background, as far as it can still be told from there.
fn seen(colors: &Colors) -> Rgb {
    /// So much that secondary text can be read there and still be paler than the text.
    const ROOM: f32 = 1.3 * TEXT;
    /// The least that two grounds need to be two.
    const APART: f32 = 1.1;
    let [text, ground, surface, chosen] =
        [Role::Text, Role::Background, Role::Surface, Role::Selection].map(|role| colors.get(role));
    if text.contrast(chosen) >= TEXT {
        return chosen;
    }
    let apart = |shade: &Rgb| shade.contrast(ground).min(shade.contrast(surface)) >= APART;
    let shades = (0..=100).map(|percent| chosen.mix(ground, percent));
    let shades: Vec<_> = shades.filter(apart).collect();
    let clear = shades.iter().find(|shade| text.contrast(**shade) >= ROOM);
    let best = || {
        let by = |one: &&Rgb, two: &&Rgb| text.contrast(**one).total_cmp(&text.contrast(**two));
        shades.iter().max_by(by)
    };
    clear.or_else(best).copied().unwrap_or(chosen)
}

/// The shades that iced would guess, from the roles instead.
fn shades(palette: Palette, colors: &Colors) -> Extended {
    let on = |ground: Rgb| Pair {
        color: ground.into(),
        text: palette.text,
    };
    let (surface, edge) = (colors.get(Role::Surface), colors.field_border());
    let mut all = Extended::generate(palette);
    all.background.weakest = on(surface);
    all.background.weaker = on(surface);
    all.background.weak = on(surface);
    all.background.neutral = on(colors.get(Role::Border));
    all.background.strong = on(edge);
    all.background.stronger = on(edge);
    all.background.strongest = on(edge);
    all.primary.weak = on(colors.get(Role::Selection));
    // iced also takes this one for hints in empty fields.
    all.secondary.base.color = colors.get(Role::TextMuted).into();
    for (role, base, strong) in [
        (Role::Accent, &mut all.primary.base, &mut all.primary.strong),
        (
            Role::Success,
            &mut all.success.base,
            &mut all.success.strong,
        ),
        (
            Role::Warning,
            &mut all.warning.base,
            &mut all.warning.strong,
        ),
        (Role::Danger, &mut all.danger.base, &mut all.danger.strong),
    ] {
        let ground = colors.get(role);
        let text = ground.on().into();
        *base = Pair {
            color: ground.into(),
            text,
        };
        *strong = Pair {
            color: ground.hover().into(),
            text,
        };
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_roles_come_back_as_they_were() {
        for colors in Colors::ALL {
            assert_eq!(Colors::of(&colors.theme("x")), colors);
        }
    }

    /// `colors.rs` tests the roles, this tests that every pair of iced is made of them.
    #[test]
    fn every_pair_of_iced_is_readable() {
        for colors in Colors::ALL {
            let theme = colors.theme("x");
            let (all, plain) = (theme.extended_palette(), theme.palette());
            assert_eq!(all.is_dark, colors.get(Role::Background).is_dark());
            let (accent, card) = (all.primary, all.background.weak);
            for (name, text, ground, wanted) in [
                ("text", plain.text, plain.background, 4.5),
                ("accent", plain.primary, plain.background, 4.5),
                ("card", card.text, card.color, 4.5),
                ("hint", all.secondary.base.color, card.color, 4.5),
                ("button", accent.base.text, accent.base.color, 4.5),
                ("hover", accent.strong.text, accent.strong.color, 4.5),
                ("chosen", accent.weak.text, accent.weak.color, 4.5),
                ("field", all.background.strong.color, plain.background, 3.0),
            ] {
                let contrast = text.relative_contrast(ground);
                assert!(contrast >= wanted, "{name}: {contrast:.2}");
            }
        }
    }

    /// Those of iced are made for its own controls: the secondary text of most is too pale.
    #[test]
    fn secondary_text_can_be_read_in_every_theme_of_iced() {
        let mut pale = Vec::new();
        for theme in Theme::ALL {
            let colors = Colors::of(theme);
            for ground in [Role::Background, Role::Surface] {
                let contrast = colors.get(Role::TextMuted).contrast(colors.get(ground));
                if contrast < 4.5 {
                    pale.push(format!("{theme}, {ground:?}: {contrast:.2}"));
                }
            }
        }
        assert!(pale.is_empty(), "\n{}", pale.join("\n"));
    }

    /// Text stands on what is chosen, too, and the chosen has to be told from the rest.
    #[test]
    fn what_is_chosen_can_be_read_in_every_theme_of_iced() {
        let mut wrong = Vec::new();
        for theme in Theme::ALL {
            let colors = Colors::of(theme);
            let chosen = colors.get(Role::Selection);
            for role in [Role::Text, Role::TextMuted] {
                let contrast = colors.get(role).contrast(chosen);
                if contrast < 4.5 {
                    wrong.push(format!("{theme}, {role:?}: {contrast:.2}"));
                }
            }
            for ground in [Role::Background, Role::Surface] {
                let apart = chosen.contrast(colors.get(ground));
                // Kanagawa Dragon has it so itself.
                if apart < 1.07 {
                    wrong.push(format!("{theme}, from {ground:?}: {apart:.2}"));
                }
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// A program may mark with a colour that is mostly clear. What counts is what somebody sees.
    #[test]
    fn a_clear_colour_is_the_one_that_is_seen() {
        // fixed-colour: a dark ground with a light accent
        let [ground, accent] = [0x22_272b, 0x60_cdff].map(|number: u32| {
            let [_, red, green, blue] = number.to_be_bytes();
            Color::from_rgb8(red, green, blue)
        });
        let palette = Palette {
            background: ground,
            primary: accent,
            ..Palette::DARK
        };
        let theme = Theme::custom_with_fn("Clear", palette, move |palette| {
            let mut all = Extended::generate(palette);
            all.primary.weak.color = accent.scale_alpha(0.16);
            all
        });
        let colors = Colors::of(&theme);
        // fixed-colour: 16 parts of the accent in 100
        assert_eq!(colors.get(Role::Selection), Rgb([0x2c, 0x42, 0x4d]));
        assert!(colors.get(Role::Text).contrast(colors.get(Role::Selection)) >= TEXT);
    }

    #[test]
    fn what_a_program_gives_for_the_chosen_stays() {
        let palette = Theme::TokyoNight.palette();
        let guessed = Theme::custom("x", palette);
        let given = Theme::custom_with_fn("x", palette, |palette| {
            let mut all = Extended::generate(palette);
            all.background.neutral = all.background.weak;
            all
        });
        let [guessed, given] = [guessed, given].map(|theme| {
            let chosen = Colors::of(&theme).get(Role::Selection);
            chosen == rgb(theme.extended_palette().primary.weak.color)
        });
        assert_eq!((guessed, given), (false, true));
    }
}
