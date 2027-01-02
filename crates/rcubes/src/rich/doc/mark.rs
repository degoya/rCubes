//! A mark of the program on a block: that it is the signature, or where an answered text begins. It
//! is a name from a list that the program offers, stands in HTML as the class of the block, and shows
//! nowhere.

use std::sync::OnceLock;

static KNOWN: OnceLock<Vec<&'static str>> = OnceLock::new();

/// The marks that the blocks of a text may have, each by the name of its class in HTML: letters,
/// digits, `-` and `_`. Say it once, before the first text is read; later calls change nothing. Take
/// names that nobody else has, such as `acme-signature`.
pub fn offer(names: impl IntoIterator<Item = &'static str>) {
    let known = |one: char| one.is_ascii_alphanumeric() || matches!(one, '-' | '_');
    let plain = |name: &&str| !name.is_empty() && name.len() <= 64 && name.chars().all(known);
    _ = KNOWN.set(names.into_iter().filter(plain).collect());
}

/// One of the names from [`offer`]. What is pasted has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Mark(&'static str);

impl Mark {
    /// The mark of this name.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        let mut known = KNOWN.get().into_iter().flatten().copied();
        known.find(|one| *one == name).map(Self)
    }

    /// Its name.
    #[must_use]
    pub fn name(self) -> &'static str {
        self.0
    }

    /// The mark among the `classes` of an element.
    #[cfg(feature = "html")]
    pub(crate) fn of(classes: &str) -> Option<Self> {
        classes.split_ascii_whitespace().find_map(Self::named)
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "../mark_tests.rs"]
mod tests;
