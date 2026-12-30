//! From the roles to the theme of iced and back.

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

fn rgb(color: Color) -> Rgb {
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
    /// for another one the nearest that iced has. Secondary text that is too pale to be read on the
    /// background and on surfaces gets the nearest shade that can be.
    pub fn of(theme: &Theme) -> Self {
        let (plain, all) = (theme.palette(), theme.extended_palette());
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
            colors.set(role, rgb(color));
        }
        // That of most themes of iced is too pale to be read.
        let grounds = [Role::Background, Role::Surface].map(|role| colors.get(role));
        let muted = colors.get(Role::TextMuted).readable(&grounds, TEXT);
        colors.set(Role::TextMuted, muted);
        colors
    }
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
}
