//! A theme as a file that several programs read and write.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::{Map, Value};

use super::{Colors, Rgb, Role, TEXT};

/// The largest file that is read and written.
pub const MOST_BYTES: usize = 64 * 1024;
/// The longest name, in characters.
pub const MOST_NAME: usize = 64;

/// What the files say they are. Older programs take no other word.
const FORMAT: &str = "rcommander-theme";
const VERSION: u64 = 1;
const KEYS: [&str; 6] = ["format", "version", "name", "dark", "accent", "tokens"];

/// Why a file is not taken, or not written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Fault {
    /// It is larger than [`MOST_BYTES`].
    TooLarge,
    /// It is something else than a theme, or a part is missing.
    NoTheme,
    /// It has a part that no theme of this version has.
    UnknownPart,
    /// It is of another version.
    Version,
    /// A colour that the program knows is not `#rrggbb`.
    Color,
}

impl fmt::Display for Fault {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::TooLarge => "the file is larger than 64 KiB",
            Self::NoTheme => "the file is no theme",
            Self::UnknownPart => "the file has a part that a theme does not have",
            Self::Version => "the theme is of another version",
            Self::Color => "a colour of the theme is not #rrggbb",
        })
    }
}

impl std::error::Error for Fault {}

/// A theme with a name and with colours that have names, such as `window` or `syntax.string`.
///
/// A colour that the program does not know stays in it and is written again, so a theme can go through
/// several programs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    name: String,
    /// Light text on dark ground.
    pub dark: bool,
    /// None is the accent of the system.
    pub accent: Option<Rgb>,
    /// As in the file. What the program knows has been checked.
    tokens: BTreeMap<String, String>,
}

impl Saved {
    /// A theme without a colour of its own. None when nothing is left of the name, see [`Saved::rename`].
    pub fn new(name: &str, dark: bool) -> Option<Self> {
        Some(Self {
            name: clean(name)?,
            dark,
            accent: None,
            tokens: BTreeMap::new(),
        })
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Gives it another name, without control characters and with at most [`MOST_NAME`] characters. When
    /// nothing is left of it, the old one stays and this is false.
    pub fn rename(&mut self, name: &str) -> bool {
        let name = clean(name);
        let is_name = name.is_some();
        self.name = name.unwrap_or_else(|| std::mem::take(&mut self.name));
        is_name
    }

    /// The colour with this name, if the theme sets it.
    pub fn get(&self, token: &str) -> Option<Rgb> {
        color(self.tokens.get(token)?)
    }

    /// Sets a colour, or takes it out.
    pub fn set(&mut self, token: &str, color: Option<Rgb>) {
        match color {
            Some(color) => self.tokens.insert(token.to_owned(), color.to_string()),
            None => self.tokens.remove(token),
        };
    }

    /// The names of all that it sets, also of what the program does not know.
    pub fn tokens(&self) -> impl Iterator<Item = &str> {
        self.tokens.keys().map(String::as_str)
    }

    /// Reads a file, which may come from anywhere. `knows` says which colours the program has: these must be
    /// colours, and the others are only kept.
    ///
    /// # Errors
    ///
    /// The file is too large or not a theme. Nothing of it is used then.
    pub fn read(bytes: &[u8], knows: impl Fn(&str) -> bool) -> Result<Self, Fault> {
        if bytes.len() > MOST_BYTES {
            return Err(Fault::TooLarge);
        }
        let file: Value = serde_json::from_slice(bytes).map_err(|_| Fault::NoTheme)?;
        let file = file.as_object().ok_or(Fault::NoTheme)?;
        if file.keys().any(|key| !KEYS.contains(&key.as_str())) {
            return Err(Fault::UnknownPart);
        }
        let words = |key| file.get(key).and_then(Value::as_str);
        if words("format") != Some(FORMAT) {
            return Err(Fault::NoTheme);
        }
        if file.get("version").and_then(Value::as_u64) != Some(VERSION) {
            return Err(Fault::Version);
        }
        let name = words("name").and_then(clean).ok_or(Fault::NoTheme)?;
        let dark = file.get("dark").and_then(Value::as_bool);
        let dark = dark.ok_or(Fault::NoTheme)?;
        let accent = match file.get("accent") {
            None => None,
            Some(accent) => match accent.as_str().ok_or(Fault::Color)?.trim() {
                "" => None,
                word if word.eq_ignore_ascii_case("system") => None,
                word => Some(color(word).ok_or(Fault::Color)?),
            },
        };
        let mut tokens = BTreeMap::new();
        if let Some(all) = file.get("tokens") {
            for (token, value) in all.as_object().ok_or(Fault::NoTheme)? {
                let value = value.as_str().ok_or(Fault::Color)?;
                let value = match color(value) {
                    Some(color) => color.to_string(),
                    None if knows(token) => return Err(Fault::Color),
                    None => value.to_owned(),
                };
                tokens.insert(token.clone(), value);
            }
        }
        Ok(Self {
            name,
            dark,
            accent,
            tokens,
        })
    }

    /// The file. The same theme gives the same bytes.
    ///
    /// # Errors
    ///
    /// It has so many colours that no program would read it again.
    pub fn write(&self) -> Result<Vec<u8>, Fault> {
        let accent = self.accent.map(|accent| accent.to_string());
        let accent = accent.unwrap_or_else(|| "system".to_owned());
        let tokens = self.tokens.iter();
        let tokens: Map<_, _> = tokens
            .map(|(token, value)| (token.clone(), Value::from(value.as_str())))
            .collect();
        // One after the other, because a map of the package sorts its keys.
        let parts = [
            ("format", Value::from(FORMAT)),
            ("version", Value::from(VERSION)),
            ("name", Value::from(self.name.as_str())),
            ("dark", Value::from(self.dark)),
            ("accent", Value::from(accent)),
            ("tokens", Value::from(tokens)),
        ];
        let close = parts.clone();
        let close = close.map(|(key, value)| format!("\"{key}\":{value}"));
        let parts = parts.map(|(key, value)| {
            // Each line of what is inside moves in by one step. A line end in a text is written as a sign.
            let value = format!("{value:#}").replace('\n', "\n  ");
            format!("  \"{key}\": {value}")
        });
        let mut file = format!("{{\n{}\n}}\n", parts.join(",\n")).into_bytes();
        if file.len() > MOST_BYTES {
            // One that was read without them had no spaces, either.
            file = format!("{{{}}}", close.join(",")).into_bytes();
        }
        if file.len() > MOST_BYTES {
            return Err(Fault::TooLarge);
        }
        Ok(file)
    }
}

/// Where a colour comes from that a theme does not set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Missing {
    /// One colour for light themes and one for dark ones.
    Fixed {
        /// On light ground.
        light: Rgb,
        /// On dark ground.
        dark: Rgb,
    },
    /// What the library has for this, in its light or its dark colours.
    Role(Role),
    /// The same as another colour of the theme.
    Like(&'static str),
    /// The accent.
    Accent,
}

/// A colour that a program has in its themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    /// Its name in the file, such as `syntax.string`.
    pub token: &'static str,
    /// What it is when a theme does not set it.
    pub missing: Missing,
    /// What it has to be read on. A missing colour is moved until it can be read there, and [`Filled::weak`]
    /// measures it. Where the grounds contradict each other, it is the best there is.
    pub on: &'static [&'static str],
}

/// A colour that is hard to read on one of its grounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Faint {
    /// The colour.
    pub token: &'static str,
    /// Where it is hard to read.
    pub ground: &'static str,
    /// From 1 to 21; [`TEXT`] is wanted.
    pub contrast: f32,
}

/// All colours of a program, from a theme and from the rules for what it lacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filled {
    slots: &'static [Slot],
    colors: Vec<Rgb>,
}

impl Filled {
    /// A colour of the program, none if it has no slot with this name.
    pub fn get(&self, token: &str) -> Option<Rgb> {
        // The colours are fewer while they are being filled in.
        let mut all = self.slots.iter().zip(&self.colors);
        all.find(|(slot, _)| slot.token == token)
            .map(|(_, color)| *color)
    }

    /// Every colour that is hard to read, in the order of the slots.
    pub fn weak(&self) -> Vec<Faint> {
        let all = self.slots.iter().zip(&self.colors);
        let pairs = all.flat_map(|(slot, color)| slot.on.iter().map(move |on| (slot, color, on)));
        pairs
            .filter_map(|(slot, color, ground)| {
                let contrast = color.contrast(self.get(ground)?);
                (contrast < TEXT).then_some(Faint {
                    token: slot.token,
                    ground,
                    contrast,
                })
            })
            .collect()
    }
}

impl Saved {
    /// All colours of a program. `system` is the accent for a theme without one of its own.
    ///
    /// What a slot names, as its ground or as the colour it is like, has to stand before it. Another name is no
    /// ground, and a colour like it is the accent.
    pub fn fill(&self, slots: &'static [Slot], system: Rgb) -> Filled {
        let accent = self.accent.unwrap_or(system);
        let mut filled = Filled {
            slots,
            colors: Vec::with_capacity(slots.len()),
        };
        for slot in slots {
            let color = self.get(slot.token).unwrap_or_else(|| {
                let color = match slot.missing {
                    Missing::Fixed { light, dark } => {
                        if self.dark {
                            dark
                        } else {
                            light
                        }
                    }
                    Missing::Role(Role::Accent) => accent,
                    Missing::Role(role) if self.dark => Colors::DARK.get(role),
                    Missing::Role(role) => Colors::LIGHT.get(role),
                    Missing::Like(token) => filled.get(token).unwrap_or(accent),
                    Missing::Accent => accent,
                };
                let grounds = slot.on.iter().filter_map(|on| filled.get(on));
                let grounds: Vec<_> = grounds.collect();
                if grounds.is_empty() {
                    color
                } else {
                    clear(color, &grounds)
                }
            });
            filled.colors.push(color);
        }
        filled
    }
}

/// The nearest shade that can be read on all grounds. Where these contradict each other, such as black and white,
/// it is the shade that is best on the worst of them.
fn clear(color: Rgb, grounds: &[Rgb]) -> Rgb {
    let worst = |color: Rgb| {
        let contrasts = grounds.iter().map(|ground| color.contrast(*ground));
        contrasts.fold(f32::INFINITY, f32::min)
    };
    let near = color.readable(grounds, TEXT);
    if worst(near) >= TEXT {
        return near;
    }
    // fixed-colour: both ends of every shade
    let ends = [Rgb([0; 3]), Rgb([255; 3])];
    let shades = (0..=100).flat_map(|percent| ends.map(|end| color.mix(end, percent)));
    let best = shades.max_by(|one, two| worst(*one).total_cmp(&worst(*two)));
    best.unwrap_or(near)
}

/// A colour as the files have it.
fn color(text: &str) -> Option<Rgb> {
    text.trim().parse().ok()
}

/// The name as a theme keeps it, if anything is left.
fn clean(name: &str) -> Option<String> {
    let kept: String = name.chars().filter(|sign| !sign.is_control()).collect();
    let short: String = kept.trim().chars().take(MOST_NAME).collect();
    let name = short.trim_end();
    (!name.is_empty()).then(|| name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r##"{
  "format": "rcommander-theme",
  "version": 1,
  "name": "Evening",
  "dark": true,
  "accent": "#8ab4f8",
  "tokens": {
    "deck.a": "#ff8800",
    "syntax.string": "#81c995",
    "window": "#1b1d21"
  }
}
"##;

    fn read(file: &str) -> Result<Saved, Fault> {
        Saved::read(file.as_bytes(), |token| token == "window")
    }

    #[test]
    fn a_file_is_written_as_it_was_read() {
        let theme = read(FILE).unwrap();
        assert_eq!((theme.name(), theme.dark), ("Evening", true));
        assert_eq!(theme.accent, "#8ab4f8".parse().ok());
        assert_eq!(theme.get("window"), "#1b1d21".parse().ok());
        assert_eq!(theme.get("text"), None);
        let written = String::from_utf8(theme.write().unwrap()).unwrap();
        assert_eq!(written, FILE, "with what the program does not know");
    }

    #[test]
    fn what_may_be_missing_is_the_accent_and_the_colours() {
        let least = r#"{"format":"rcommander-theme","version":1,"name":"A","dark":false}"#;
        let theme = read(least).unwrap();
        assert_eq!(theme, Saved::new("A", false).unwrap());
        assert_eq!(
            read(&String::from_utf8(theme.write().unwrap()).unwrap()),
            Ok(theme)
        );
    }

    #[test]
    fn every_reason_to_refuse_a_file() {
        let with = |old: &str, new: &str| {
            assert!(FILE.contains(old), "{old}");
            read(&FILE.replace(old, new)).unwrap_err()
        };
        assert_eq!(read("no"), Err(Fault::NoTheme));
        assert_eq!(read("[]"), Err(Fault::NoTheme));
        assert_eq!(Saved::read(&[0xff], |_| true), Err(Fault::NoTheme));
        assert_eq!(with("rcommander-theme", "other"), Fault::NoTheme);
        assert_eq!(with("\"version\": 1", "\"version\": 2"), Fault::Version);
        assert_eq!(with("\"Evening\"", "\" \\n \""), Fault::NoTheme);
        assert_eq!(with("true", "1"), Fault::NoTheme);
        assert_eq!(with("#8ab4f8", "blue"), Fault::Color);
        assert_eq!(with("#1b1d21", "#1b1d2"), Fault::Color);
        assert_eq!(with("\"#81c995\"", "7"), Fault::Color);
        assert_eq!(
            with("\"dark\"", "\"more\": 1, \"dark\""),
            Fault::UnknownPart
        );
        let large = format!("{FILE}{}", " ".repeat(MOST_BYTES));
        assert_eq!(read(&large), Err(Fault::TooLarge));
    }

    #[test]
    fn what_another_program_wrote_stays_even_if_it_is_no_colour() {
        let theme = read(&FILE.replace("#ff8800", "glow\\n2")).unwrap();
        assert_eq!(theme.get("deck.a"), None);
        assert!(theme.tokens().any(|token| token == "deck.a"));
        let again = Saved::read(&theme.write().unwrap(), |_| false).unwrap();
        assert_eq!(again, theme);
    }

    #[test]
    fn no_file_is_written_that_nobody_reads() {
        let mut theme = Saved::new("Many", true).unwrap();
        for number in 0..4_000 {
            theme.set(&format!("own.{number}"), Some(Rgb([1, 2, 3])));
        }
        assert_eq!(theme.write(), Err(Fault::TooLarge));
    }

    #[test]
    fn a_name_is_short_and_has_no_control_characters() {
        let mut theme = Saved::new("  Day\u{7}\n ", false).unwrap();
        assert_eq!(theme.name(), "Day");
        assert!(!theme.rename(" \t "));
        assert_eq!(theme.name(), "Day", "the old one stays");
        assert!(theme.rename(&"ä".repeat(80)));
        assert_eq!(theme.name().chars().count(), MOST_NAME);
        assert_eq!(Saved::new("", false), None);
    }

    #[test]
    fn a_colour_is_set_and_taken_out() {
        let mut theme = Saved::new("Day", false).unwrap();
        theme.set("window", Some(Rgb([255, 0, 16])));
        assert_eq!(theme.get("window"), Some(Rgb([255, 0, 16])));
        theme.set("window", None);
        assert_eq!(theme.tokens().count(), 0);
    }

    const SLOTS: &[Slot] = &[
        Slot {
            token: "window",
            missing: Missing::Fixed {
                light: Rgb([250; 3]),
                dark: Rgb([27; 3]),
            },
            on: &[],
        },
        Slot {
            token: "wave.low",
            missing: Missing::Accent,
            on: &["window"],
        },
        Slot {
            token: "wave.high",
            missing: Missing::Like("wave.low"),
            on: &[],
        },
    ];

    #[test]
    fn what_a_theme_lacks_comes_from_the_rules() {
        let system = Rgb([30, 30, 60]);
        let mut theme = Saved::new("Night", true).unwrap();
        let all = theme.fill(SLOTS, system);
        assert_eq!(all.get("window"), Some(Rgb([27; 3])));
        let low = all.get("wave.low").unwrap();
        assert!(low.contrast(Rgb([27; 3])) >= TEXT, "moved until it is read");
        assert_eq!(all.get("wave.high"), Some(low));
        assert_eq!(all.get("other"), None);
        assert_eq!(all.weak(), []);

        theme.dark = false;
        let all = theme.fill(SLOTS, system);
        assert_eq!(all.get("wave.low"), Some(system), "it can be read already");
        theme.accent = Some(Rgb([90, 0, 0]));
        let all = theme.fill(SLOTS, system);
        assert_eq!(all.get("wave.high"), theme.accent);
    }

    #[test]
    fn grounds_that_contradict_each_other_leave_the_best_there_is() {
        const ON: &[Slot] = &[
            Slot {
                token: "window",
                missing: Missing::Role(Role::Background),
                on: &[],
            },
            Slot {
                token: "chosen",
                missing: Missing::Role(Role::Selection),
                on: &[],
            },
            Slot {
                token: "text",
                missing: Missing::Role(Role::Text),
                on: &["window", "chosen"],
            },
        ];
        let mut theme = Saved::new("Night", true).unwrap();
        theme.set("chosen", Some(Rgb([255; 3])));
        let all = theme.fill(ON, Rgb([0; 3]));
        let text = all.get("text").unwrap();
        let least = ["window", "chosen"].map(|on| text.contrast(all.get(on).unwrap()));
        assert!(least.iter().all(|contrast| *contrast > 3.5), "{least:?}");
        assert_eq!(all.weak().len(), 2, "and it is said");
    }

    #[test]
    fn what_was_read_can_be_written() {
        let tokens: Vec<_> = (0..3_600)
            .map(|at| format!(r##""t{at}":"#000000""##))
            .collect();
        let tokens = tokens.join(",");
        let file = format!(
            r#"{{"format":"rcommander-theme","version":1,"name":"Many","dark":true,"tokens":{{{tokens}}}}}"#
        );
        let theme = read(&file).unwrap();
        let again = Saved::read(&theme.write().unwrap(), |_| true);
        assert_eq!(again, Ok(theme));
    }

    #[test]
    fn a_role_has_the_colour_of_the_library() {
        const ROLES: &[Slot] = &[Slot {
            token: "card",
            missing: Missing::Role(Role::Surface),
            on: &[],
        }];
        let mut theme = Saved::new("Day", false).unwrap();
        for (dark, colors) in [(false, Colors::LIGHT), (true, Colors::DARK)] {
            theme.dark = dark;
            let all = theme.fill(ROLES, Rgb([0; 3]));
            assert_eq!(all.get("card"), Some(colors.get(Role::Surface)));
        }
    }

    #[test]
    fn what_a_theme_sets_stays_and_is_only_measured() {
        let mut theme = Saved::new("Fog", false).unwrap();
        theme.set("wave.low", Some(Rgb([200; 3])));
        let all = theme.fill(SLOTS, Rgb([0; 3]));
        assert_eq!(all.get("wave.low"), Some(Rgb([200; 3])));
        let weak = all.weak();
        assert_eq!(weak.len(), 1);
        assert_eq!((weak[0].token, weak[0].ground), ("wave.low", "window"));
        assert!(weak[0].contrast < 2.0);
    }
}
