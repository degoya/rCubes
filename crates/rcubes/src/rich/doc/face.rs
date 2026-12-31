//! The fonts a text may name: a list that every computer knows or replaces, and what the program
//! adds to it. A font of another name, in pasted text, is not kept. The names are static, so a
//! format stays small and iced gets what it wants.

use std::sync::OnceLock;

/// The known fonts' names, as HTML writes them.
pub const FACES: [&str; 12] = [
    "Aptos",
    "Arial",
    "Calibri",
    "Cambria",
    "Consolas",
    "Courier New",
    "Georgia",
    "Segoe UI",
    "Tahoma",
    "Times New Roman",
    "Trebuchet MS",
    "Verdana",
];

static MORE: OnceLock<Vec<&'static str>> = OnceLock::new();

/// Fonts that a text may name besides [`FACES`], such as those installed here. Say it once, before
/// the first text is read; later calls change nothing.
pub fn offer(names: impl IntoIterator<Item = &'static str>) {
    let plain = |name: &&str| {
        let known = |one: char| one.is_alphanumeric() || matches!(one, ' ' | '-');
        !name.is_empty() && name.len() <= 64 && name.chars().all(known)
    };
    _ = MORE.set(names.into_iter().filter(plain).collect());
}

/// One of [`FACES`], or one from [`offer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Face(&'static str);

/// What stands in a font's name whose letters have feet.
const SERIFS: [&str; 10] = [
    "cambria",
    "century schoolbook",
    "constantia",
    "garamond",
    "georgia",
    "palatino",
    "roman",
    "serif",
    "sitka",
    "times",
];

/// What stands in the name of a font whose letters are equally wide.
const EVEN: [&str; 6] = [
    "code",
    "consol",
    "courier",
    "mono",
    "terminal",
    "typewriter",
];

impl Face {
    /// The font called `name`, case ignored.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        let known = FACES
            .iter()
            .find(|face| face.eq_ignore_ascii_case(name.trim()));
        let more = || MORE.get().into_iter().flatten();
        let more = || more().find(|face| face.eq_ignore_ascii_case(name.trim()));
        known.or_else(more).copied().map(Self)
    }

    /// The name of the font.
    #[must_use]
    pub fn name(self) -> &'static str {
        self.0
    }

    /// What stands in for it where it is not installed.
    #[must_use]
    pub fn family(self) -> &'static str {
        let name = self.0.to_lowercase();
        let has = |parts: &[&str]| parts.iter().any(|part| name.contains(part));
        if has(&EVEN) {
            "monospace"
        } else if has(&SERIFS) && !name.contains("sans") {
            "serif"
        } else {
            "sans-serif"
        }
    }
}
