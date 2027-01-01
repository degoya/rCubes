//! A key with what is held down with it.

use std::error::Error;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::str::FromStr;

use iced_core::keyboard::key::{Code, Physical};
use iced_core::keyboard::{self, Key, Modifiers};

/// The keys that have a name, as browsers call them. Those of the number block are told from others
/// by where they are.
const NAMED: [&str; 57] = [
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "ArrowUp",
    "Backspace",
    "ContextMenu",
    "Delete",
    "End",
    "Enter",
    "Escape",
    "F1",
    "F2",
    "F3",
    "F4",
    "F5",
    "F6",
    "F7",
    "F8",
    "F9",
    "F10",
    "F11",
    "F12",
    "F13",
    "F14",
    "F15",
    "F16",
    "F17",
    "F18",
    "F19",
    "F20",
    "F21",
    "F22",
    "F23",
    "F24",
    "Home",
    "Insert",
    "NumAdd",
    "NumDivide",
    "NumMultiply",
    "NumSubtract",
    "PageDown",
    "PageUp",
    "Pause",
    "Plus",
    "PrintScreen",
    "ScrollLock",
    "Space",
    "Tab",
    "BrowserBack",
    "BrowserForward",
    "BrowserHome",
    "BrowserRefresh",
    "BrowserSearch",
    "MediaPlayPause",
    "MediaStop",
    "MediaTrackNext",
    "MediaTrackPrevious",
];

/// The signs of a Mac, which are the same in every language.
const SIGNS: [(&str, &str); 14] = [
    ("Plus", "+"),
    ("Enter", "\u{21a9}"),
    ("Escape", "\u{238b}"),
    ("Backspace", "\u{232b}"),
    ("Delete", "\u{2326}"),
    ("Tab", "\u{21e5}"),
    ("ArrowUp", "\u{2191}"),
    ("ArrowDown", "\u{2193}"),
    ("ArrowLeft", "\u{2190}"),
    ("ArrowRight", "\u{2192}"),
    ("PageUp", "\u{21de}"),
    ("PageDown", "\u{21df}"),
    ("Home", "\u{2196}"),
    ("End", "\u{2198}"),
];

/// A key with what is held down with it, written `Tab`, `Ctrl+PageUp` or `Ctrl+Shift+F`. That text
/// is the same on every computer and in every language, so a program stores it.
///
/// Two chords are the same when their key and what is held are.
#[derive(Debug, Clone)]
pub struct Chord {
    key: String,
    /// Ctrl, on a Mac also Cmd.
    pub ctrl: bool,
    /// Shift.
    pub shift: bool,
    /// Alt, on a Mac Option.
    pub alt: bool,
    place: Option<Code>,
}

/// A text that names no chord.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotAChord(
    /// The text.
    pub String,
);

impl fmt::Display for NotAChord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} is no shortcut", self.0)
    }
}

impl Error for NotAChord {}

fn is_one(key: &str) -> bool {
    key.chars().count() == 1
}

/// The capital of a key with one character. It stays small when its capital is of two letters or
/// belongs to another key, and nobody could read it back.
fn capital(key: &str) -> String {
    let capital = key.to_uppercase();
    let is_its_own = is_one(&capital) && capital.to_lowercase() == key;
    if is_its_own { capital } else { key.to_owned() }
}

/// How a chord writes a key: one character in lower case, a name, or the place of a key that has no
/// character, as in `[Quote]`.
fn written(key: &str) -> Option<String> {
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(one), None) if !one.is_whitespace() && !one.is_control() && one != '+' => {
            let small: String = one.to_lowercase().collect();
            Some(if is_one(&small) { small } else { one.into() })
        }
        _ => {
            let place = key.strip_prefix('[').and_then(|key| key.strip_suffix(']'));
            let is_place = place.is_some_and(|place| {
                !place.is_empty() && place.chars().all(|one| one.is_ascii_alphanumeric())
            });
            (is_place || NAMED.contains(&key)).then(|| key.to_owned())
        }
    }
}

impl Chord {
    /// The key alone: one character in lower case, or a name such as `Enter`, `F5` or `ArrowUp`.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Where the key is, when it was pressed and not read. For programs whose shortcuts stay at
    /// their place when the keyboard has another language: the text of a chord has the character and
    /// not the place, so store this one, too.
    pub fn place(&self) -> Option<Code> {
        self.place
    }

    /// Nothing is held down with the key.
    pub fn is_plain(&self) -> bool {
        !(self.ctrl || self.shift || self.alt)
    }

    /// What was pressed. `None` for something that is no shortcut: Shift alone, a key that is held
    /// for long, or one with the Windows key, which belongs to the system. On a Mac Cmd is Ctrl.
    ///
    /// A few keys count by their place and not by what is printed on them: the one beside Enter is
    /// always `\`, and the four of the number block are `NumAdd`, `NumSubtract`, `NumMultiply` and
    /// `NumDivide`.
    pub fn of(event: &keyboard::Event) -> Option<Self> {
        Self::with(event, crate::MAC)
    }

    /// The same, and whether the Windows key or Cmd counts as Ctrl.
    pub fn with(event: &keyboard::Event, logo_is_ctrl: bool) -> Option<Self> {
        let keyboard::Event::KeyPressed {
            key,
            modified_key,
            physical_key,
            modifiers,
            repeat: false,
            ..
        } = &*crate::focus::keypad::pressed(event)
        else {
            return None;
        };
        if modifiers.logo() && !logo_is_ctrl {
            return None;
        }
        let place = match physical_key {
            Physical::Code(code) => Some(*code),
            Physical::Unidentified(_) => None,
        };
        let ctrl = modifiers.control() || modifiers.logo();
        let key_name = match (key, place) {
            (_, Some(Code::Backslash)) => "\\".to_owned(),
            (_, Some(Code::NumpadAdd)) => "NumAdd".to_owned(),
            (_, Some(Code::NumpadSubtract)) => "NumSubtract".to_owned(),
            (_, Some(Code::NumpadMultiply)) => "NumMultiply".to_owned(),
            (_, Some(Code::NumpadDivide)) => "NumDivide".to_owned(),
            (Key::Named(named), _) => format!("{named:?}"),
            (Key::Character(text), _) if text.as_str() == "+" => "Plus".to_owned(),
            (Key::Character(text), _) => text.to_string(),
            // A dead key has no character, but a place. Alone it begins a letter with an accent.
            (Key::Unidentified, Some(place)) if ctrl || modifiers.alt() => format!("[{place:?}]"),
            _ => return None,
        };
        let mut chord = Self {
            key: written(&key_name)?,
            ctrl,
            shift: modifiers.contains(Modifiers::SHIFT),
            alt: modifiers.alt(),
            place,
        };
        // With AltGr no modifier is told, and the key means nothing when it writes nothing. With Shift
        // it may begin an accent, as the 6 of some keyboards does.
        let one = matches!(key, Key::Character(text)
            if text.chars().count() == 1 && text.chars().all(char::is_alphanumeric));
        let alone = !(chord.ctrl || chord.shift || chord.alt);
        if one && *modified_key == Key::Unidentified && alone {
            (chord.ctrl, chord.alt) = (true, true);
        }
        Some(chord)
    }

    /// The key as a person knows it, when it has no better name.
    fn plain_name(&self) -> String {
        match &*self.key {
            "Plus" => "+".to_owned(),
            key if is_one(key) => capital(key),
            key => key.to_owned(),
        }
    }

    /// In words, with `+` between them. `name` gives those of the language of the program, for
    /// `Ctrl`, `Shift`, `Alt` and each key that has a name, and `None` where the English one is right:
    /// `Strg+Umschalt+Entf`.
    pub fn words(&self, name: impl Fn(&str) -> Option<String>) -> String {
        let say = |word: &str| name(word).unwrap_or_else(|| word.to_owned());
        let mut words = String::new();
        for (held, word) in [
            (self.ctrl, "Ctrl"),
            (self.shift, "Shift"),
            (self.alt, "Alt"),
        ] {
            if held {
                words.push_str(&say(word));
                words.push('+');
            }
        }
        words + &name(&self.key).unwrap_or_else(|| self.plain_name())
    }

    /// As a Mac shows it: signs in the order of its menus, with nothing between them. Ctrl is Cmd
    /// there when `cmd` is true, else Control. `name` is asked for the few keys without a sign, such
    /// as `Space`.
    pub fn signs(&self, cmd: bool, name: impl Fn(&str) -> Option<String>) -> String {
        let mut signs = String::new();
        for (held, sign) in [
            (self.ctrl && !cmd, '\u{2303}'),
            (self.alt, '\u{2325}'),
            (self.shift, '\u{21e7}'),
            (self.ctrl && cmd, '\u{2318}'),
        ] {
            if held {
                signs.push(sign);
            }
        }
        let sign = SIGNS.iter().find(|(key, _)| *key == self.key);
        match sign {
            Some((_, sign)) => signs + sign,
            None => signs + &name(&self.key).unwrap_or_else(|| self.plain_name()),
        }
    }

    /// With signs on a Mac, in words elsewhere.
    pub fn shown(&self, name: impl Fn(&str) -> Option<String>) -> String {
        if crate::MAC {
            self.signs(true, name)
        } else {
            self.words(name)
        }
    }

    fn same(&self) -> (&str, bool, bool, bool) {
        (&self.key, self.ctrl, self.shift, self.alt)
    }
}

impl PartialEq for Chord {
    fn eq(&self, other: &Self) -> bool {
        self.same() == other.same()
    }
}

impl Eq for Chord {}

impl Hash for Chord {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.same().hash(state);
    }
}

impl FromStr for Chord {
    type Err = NotAChord;

    fn from_str(text: &str) -> Result<Self, NotAChord> {
        let wrong = || NotAChord(text.to_owned());
        let (held, key) = text.rsplit_once('+').unwrap_or(("", text));
        let mut chord = Self {
            key: written(key).ok_or_else(wrong)?,
            ctrl: false,
            shift: false,
            alt: false,
            place: None,
        };
        for held in held.split('+').filter(|part| !part.is_empty()) {
            match held.to_ascii_lowercase().as_str() {
                "ctrl" => chord.ctrl = true,
                "shift" => chord.shift = true,
                "alt" => chord.alt = true,
                _ => return Err(wrong()),
            }
        }
        Ok(chord)
    }
}

/// As a program stores it.
impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (held, name) in [
            (self.ctrl, "Ctrl+"),
            (self.shift, "Shift+"),
            (self.alt, "Alt+"),
        ] {
            if held {
                f.write_str(name)?;
            }
        }
        if is_one(&self.key) {
            f.write_str(&capital(&self.key))
        } else {
            f.write_str(&self.key)
        }
    }
}
