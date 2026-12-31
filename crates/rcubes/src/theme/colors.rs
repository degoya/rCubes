//! Colours by role. A theme gives ten of them, the others are calculated.
//!
//! fixed-colour: this is where the theme gets its colours from

use std::fmt;
use std::str::FromStr;

/// WCAG AA asks for this contrast between text and its ground.
pub const TEXT: f32 = 4.5;
/// WCAG AA asks for this contrast between the edge of a control and its ground.
pub const EDGE: f32 = 3.0;

/// A colour without transparency: red, green and blue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgb(pub [u8; 3]);

const BLACK: Rgb = Rgb([0; 3]);
const WHITE: Rgb = Rgb([255; 3]);

impl fmt::Display for Rgb {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [red, green, blue] = self.0;
        write!(out, "#{red:02x}{green:02x}{blue:02x}")
    }
}

impl FromStr for Rgb {
    type Err = ();

    /// `#rrggbb` and nothing else.
    fn from_str(text: &str) -> Result<Self, ()> {
        let digits = text.strip_prefix('#').ok_or(())?;
        if digits.len() != 6 || !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return Err(());
        }
        let number = u32::from_str_radix(digits, 16).map_err(|_| ())?;
        let [_, red, green, blue] = number.to_be_bytes();
        Ok(Self([red, green, blue]))
    }
}

impl Rgb {
    fn luminance(self) -> f32 {
        let [red, green, blue] = self.0.map(|part| {
            let part = f32::from(part) / 255.0;
            if part <= 0.04045 {
                part / 12.92
            } else {
                ((part + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * red + 0.7152 * green + 0.0722 * blue
    }

    /// From 1 (the same) to 21 (black and white).
    pub fn contrast(self, other: Self) -> f32 {
        let (one, two) = (self.luminance(), other.luminance());
        (one.max(two) + 0.05) / (one.min(two) + 0.05)
    }

    /// Whether light text is easier to read on it.
    pub fn is_dark(self) -> bool {
        self.on() == WHITE
    }

    pub(crate) fn mix(self, other: Self, percent: u16) -> Self {
        let mut mixed = self.0;
        for (part, target) in mixed.iter_mut().zip(other.0) {
            let sum = u16::from(*part) * (100 - percent) + u16::from(target) * percent;
            // At most 255, because it lies between the two.
            *part = u8::try_from((sum + 50) / 100).unwrap_or(u8::MAX);
        }
        Self(mixed)
    }

    /// Black or white, whichever is easier to read on this colour. One of them always is.
    pub fn on(self) -> Self {
        if self.contrast(WHITE) >= self.contrast(BLACK) {
            WHITE
        } else {
            BLACK
        }
    }

    /// The same colour under the pointer. What is written `on` it stays readable.
    pub fn hover(self) -> Self {
        let on = self.on();
        let away = if on == WHITE { BLACK } else { WHITE };
        let shades = [20, 40, 60].map(|percent| self.mix(away, percent));
        let seen = shades
            .into_iter()
            .find(|shade| self.contrast(*shade) >= 1.1);
        // Nearly black or white already, so there is only the other way, with room enough.
        seen.unwrap_or(self.mix(on, 20))
    }

    /// The nearest shade with enough contrast to every ground, or the best there is.
    pub fn readable(self, grounds: &[Self], wanted: f32) -> Self {
        let worst = |color: Self| {
            let contrasts = grounds.iter().map(|ground| color.contrast(*ground));
            contrasts.fold(f32::INFINITY, f32::min)
        };
        let shades = (0..=100).flat_map(|percent| [BLACK, WHITE].map(|to| self.mix(to, percent)));
        let found = shades.into_iter().find(|shade| worst(*shade) >= wanted);
        found.unwrap_or(if worst(WHITE) >= worst(BLACK) {
            WHITE
        } else {
            BLACK
        })
    }
}

/// What a colour is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// The window itself.
    Background,
    /// Cards, fields and second buttons.
    Surface,
    /// What is written on the grounds.
    Text,
    /// Explanations and hints in empty fields.
    TextMuted,
    /// Lines that only separate. The edge of a field is `Colors::field_border`.
    Border,
    /// The main button, and what is switched on.
    Accent,
    /// The ground of what is marked.
    Selection,
    /// It worked.
    Success,
    /// It needs a look.
    Warning,
    /// It failed, or it deletes something.
    Danger,
}

impl Role {
    /// All of them, in the order of [`Colors::new`].
    pub const ALL: [Self; 10] = [
        Self::Background,
        Self::Surface,
        Self::Text,
        Self::TextMuted,
        Self::Border,
        Self::Accent,
        Self::Selection,
        Self::Success,
        Self::Warning,
        Self::Danger,
    ];

    /// The name in a theme file and in a web page.
    pub fn name(self) -> &'static str {
        match self {
            Self::Background => "background",
            Self::Surface => "surface",
            Self::Text => "text",
            Self::TextMuted => "text-muted",
            Self::Border => "border",
            Self::Accent => "accent",
            Self::Selection => "selection",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }
}

/// A text that is hard to read on one of its grounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weak {
    /// The text.
    pub role: Role,
    /// Where it is hard to read.
    pub ground: Role,
    /// From 1 to 21; `TEXT` is wanted.
    pub contrast: f32,
    /// The nearest colour for the text that is readable on all its grounds.
    pub better: Rgb,
}

/// One colour for each role, in the order of `Role::ALL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colors([Rgb; 10]);

const fn rgb(number: u32) -> Rgb {
    let [_, red, green, blue] = number.to_be_bytes();
    Rgb([red, green, blue])
}

impl Colors {
    /// Dark text on light ground.
    pub const LIGHT: Self = Self::new([
        0xfa_fafb, 0xeb_ecf1, 0x1c_1e22, 0x56_5b66, 0xd0_d3db, 0x1f_5fbf, 0xd3_e1f8, 0x1b_7038,
        0x7d_5200, 0xb3_261e,
    ]);
    /// Light text on dark ground.
    pub const DARK: Self = Self::new([
        0x1b_1d21, 0x2b_2e35, 0xe8_eaed, 0xb0_b5bf, 0x42_4751, 0x8a_b4f8, 0x2f_4468, 0x81_c995,
        0xfd_d663, 0xf6_aea9,
    ]);
    /// For people who see little, on dark ground. Every text has at least 7 to 1, every line 3 to 1.
    pub const HIGH_CONTRAST: Self = Self::new([
        0x00_0000, 0x12_1212, 0xff_ffff, 0xe0_e0e0, 0xff_ffff, 0xff_e24d, 0x00_3f8a, 0x7d_f0a0,
        0xff_d166, 0xff_b3ad,
    ]);
    /// The same on light ground.
    pub const HIGH_CONTRAST_LIGHT: Self = Self::new([
        0xff_ffff, 0xf2_f2f2, 0x00_0000, 0x2b_2b2b, 0x00_0000, 0x00_3a94, 0xb8_dbff, 0x00_4f1c,
        0x5a_3700, 0x8f_0010,
    ]);
    /// All that come with the library.
    pub const ALL: [Self; 4] = [
        Self::LIGHT,
        Self::DARK,
        Self::HIGH_CONTRAST,
        Self::HIGH_CONTRAST_LIGHT,
    ];

    /// From numbers like `0x1c_1e22`, in the order of `Role::ALL`.
    pub const fn new(numbers: [u32; 10]) -> Self {
        let mut colors = [BLACK; 10];
        let mut at = 0;
        while at < colors.len() {
            colors[at] = rgb(numbers[at]);
            at += 1;
        }
        Self(colors)
    }

    /// The colour of a role.
    pub fn get(&self, role: Role) -> Rgb {
        self.0[role as usize]
    }

    /// Gives a role another colour. Ask `weak` afterwards.
    pub fn set(&mut self, role: Role, color: Rgb) {
        self.0[role as usize] = color;
    }

    /// The accent as the colour of a text.
    pub fn accent_text(&self) -> Rgb {
        let grounds = [Role::Background, Role::Surface].map(|role| self.get(role));
        self.get(Role::Accent).readable(&grounds, TEXT)
    }

    /// The same colours with another accent, such as the one of the system, and with what is marked in its shade.
    ///
    /// The accent is moved until it stands out from the grounds, and what is marked stays as light as it was.
    /// So no text gets hard to read.
    #[must_use]
    pub fn with_accent(mut self, accent: Rgb) -> Self {
        let [background, surface, marked, text, muted] = [
            Role::Background,
            Role::Surface,
            Role::Selection,
            Role::Text,
            Role::TextMuted,
        ]
        .map(|role| self.get(role));
        let accent = accent.readable(&[background, surface], EDGE);
        self.set(Role::Accent, accent);
        let off = |shade: &Rgb| (shade.luminance() - marked.luminance()).abs();
        let shades = (0..=100).flat_map(|percent| [BLACK, WHITE].map(|to| accent.mix(to, percent)));
        let shade = shades
            .filter(|shade| [text, muted].iter().all(|on| on.contrast(*shade) >= TEXT))
            .min_by(|one, two| off(one).total_cmp(&off(two)));
        // None where a program has a text that cannot be read there already.
        self.set(Role::Selection, shade.unwrap_or(marked));
        self
    }

    /// The edge of a field or another control: `Border`, moved until it can be seen.
    pub fn field_border(&self) -> Rgb {
        let grounds = [Role::Background, Role::Surface].map(|role| self.get(role));
        self.get(Role::Border).readable(&grounds, EDGE)
    }

    /// Every text that is hard to read. The colours of the library have none.
    pub fn weak(&self) -> Vec<Weak> {
        let mut weak = Vec::new();
        for role in [
            Role::Text,
            Role::TextMuted,
            Role::Success,
            Role::Warning,
            Role::Danger,
        ] {
            let grounds: &[Role] = if matches!(role, Role::Text | Role::TextMuted) {
                &[Role::Background, Role::Surface, Role::Selection]
            } else {
                &[Role::Background, Role::Surface]
            };
            let colors: Vec<_> = grounds.iter().map(|ground| self.get(*ground)).collect();
            let better = self.get(role).readable(&colors, TEXT);
            for ground in grounds {
                let contrast = self.get(role).contrast(self.get(*ground));
                if contrast < TEXT {
                    weak.push(Weak {
                        role,
                        ground: *ground,
                        contrast,
                        better,
                    });
                }
            }
        }
        weak
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_as_text() {
        let color: Rgb = "#1F5fbf".parse().unwrap();
        assert_eq!(
            (color, color.to_string()),
            (Rgb([31, 95, 191]), "#1f5fbf".to_owned())
        );
        for wrong in [
            "", "#", "1f5fbf", "#1f5fb", "#1f5fbff", "#+f5fbf", "#1f5fbg", "#äöü", "red",
        ] {
            assert_eq!(wrong.parse::<Rgb>(), Err(()), "{wrong}");
        }
    }

    #[test]
    fn contrast_as_wcag_counts_it() {
        assert!((BLACK.contrast(WHITE) - 21.0).abs() < 0.01);
        assert!((WHITE.contrast(rgb(0x76_7676)) - 4.54).abs() < 0.01);
        assert!((BLACK.contrast(BLACK) - 1.0).abs() < 0.01);
    }

    #[test]
    fn the_colours_of_the_library_are_readable() {
        for colors in Colors::ALL {
            assert_eq!(colors.weak(), []);
        }
    }

    #[test]
    fn high_contrast_is_higher() {
        for colors in [Colors::HIGH_CONTRAST, Colors::HIGH_CONTRAST_LIGHT] {
            for ground in [Role::Background, Role::Surface] {
                let ground = colors.get(ground);
                for role in [
                    Role::Text,
                    Role::TextMuted,
                    Role::Accent,
                    Role::Success,
                    Role::Warning,
                    Role::Danger,
                ] {
                    assert!(colors.get(role).contrast(ground) >= 7.0, "{role:?}");
                }
                assert!(colors.get(Role::Border).contrast(ground) >= EDGE);
            }
            assert!(colors.get(Role::Text).contrast(colors.get(Role::Selection)) >= 7.0);
        }
    }

    /// Whatever a theme says, the calculated colours can be read.
    #[test]
    fn calculated_colours_are_always_readable() {
        let steps = [0, 51, 102, 119, 153, 204, 255];
        let all = steps.into_iter().flat_map(|red| {
            let rest = steps.into_iter();
            rest.flat_map(move |green| steps.map(|blue| Rgb([red, green, blue])))
        });
        for color in all {
            assert!(color.contrast(color.on()) >= TEXT, "{color}");
            assert!(color.hover().contrast(color.on()) >= TEXT, "{color}");
            assert_ne!(color.hover(), color);
            for ground in [Colors::LIGHT, Colors::DARK] {
                let mut colors = ground;
                colors.set(Role::Accent, color);
                colors.set(Role::Border, color);
                for ground in [Role::Background, Role::Surface] {
                    let ground = colors.get(ground);
                    assert!(colors.accent_text().contrast(ground) >= TEXT, "{color}");
                    assert!(colors.field_border().contrast(ground) >= EDGE, "{color}");
                }
            }
        }
    }

    /// Whatever somebody has set in the system, in every design.
    #[test]
    fn another_accent_leaves_everything_readable() {
        let designs = crate::theme::Design::ALL.iter().map(|design| design.colors);
        for chosen in [Colors::LIGHT, Colors::DARK].into_iter().chain(designs) {
            let grounds = [Role::Background, Role::Surface];
            let apart = |colors: &Colors| {
                let marked = colors.get(Role::Selection);
                grounds.map(|ground| marked.contrast(colors.get(ground)))
            };
            for number in [
                0x00_0000, 0xff_ffff, 0x80_8080, 0xff_ff00, 0x00_00ff, 0xe9_5420, 0x00_78d4,
                0xff_66cc,
            ] {
                let colors = chosen.with_accent(rgb(number));
                assert_eq!(colors.weak(), [], "{number:06x} in {chosen:?}");
                for ground in grounds {
                    let seen = colors.get(Role::Accent).contrast(colors.get(ground));
                    assert!(seen >= EDGE, "{number:06x} in {chosen:?}");
                }
                for (was, is) in apart(&chosen).into_iter().zip(apart(&colors)) {
                    assert!(is >= was * 0.95, "{number:06x}: {was} and {is}");
                }
            }
        }
    }

    #[test]
    fn an_accent_that_can_be_seen_stays_as_it_is() {
        let colors = Colors::LIGHT.with_accent(rgb(0xc8_0000));
        assert_eq!(colors.get(Role::Accent), rgb(0xc8_0000));
        let [red, green, blue] = colors.get(Role::Selection).0;
        assert!(red > green && green == blue, "a pale red");
        for role in Role::ALL {
            if !matches!(role, Role::Accent | Role::Selection) {
                assert_eq!(colors.get(role), Colors::LIGHT.get(role));
            }
        }
    }

    #[test]
    fn a_weak_text_comes_with_a_better_colour() {
        let mut colors = Colors::LIGHT;
        colors.set(Role::TextMuted, rgb(0xaa_aaaa));
        let weak = colors.weak();
        let grounds: Vec<_> = weak.iter().map(|weak| weak.ground).collect();
        assert_eq!(grounds, [Role::Background, Role::Surface, Role::Selection]);
        colors.set(Role::TextMuted, weak[0].better);
        assert_eq!(colors.weak(), []);
    }
}
