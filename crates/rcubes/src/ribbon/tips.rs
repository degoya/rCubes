//! The letters that lead through a ribbon after Alt.

/// Which letters show after Alt.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Letters {
    /// None.
    #[default]
    Off,
    /// Those of the tabs, of what stands beside them and of the quick access bars.
    Tabs,
    /// Those of the commands of the tab, and what was typed of one so far.
    Commands(String),
}

/// What a letter leads to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hit {
    /// Nothing begins like this.
    None,
    /// More letters have to follow.
    Partly,
    /// The one with this number.
    Whole(usize),
}

impl Letters {
    pub(super) fn on(&self) -> bool {
        *self != Self::Off
    }

    /// Alt alone and F10.
    pub(super) fn toggled(&self) -> Self {
        if self.on() { Self::Off } else { Self::Tabs }
    }

    /// Escape: first what was typed is forgotten, then the tabs have their letters again.
    pub(super) fn back(&self) -> Self {
        match self {
            Self::Commands(typed) if !typed.is_empty() => Self::Commands(String::new()),
            Self::Commands(_) => Self::Tabs,
            Self::Tabs | Self::Off => Self::Off,
        }
    }

    /// Whether the letters of a tab show, or else those of a command.
    pub(super) fn shows(&self, letters: &str, of_tab: bool) -> bool {
        match self {
            Self::Off => false,
            Self::Tabs => of_tab && !letters.is_empty(),
            Self::Commands(typed) => !of_tab && !letters.is_empty() && letters.starts_with(typed),
        }
    }
}

/// Finds what was typed among all letters. What is complete counts at once.
pub(super) fn find<'a>(typed: &str, all: impl Iterator<Item = &'a str> + Clone) -> Hit {
    if typed.is_empty() {
        return Hit::None;
    }
    if let Some(at) = all.clone().position(|letters| letters == typed) {
        return Hit::Whole(at);
    }
    let mut all = all;
    if all.any(|letters| letters.starts_with(typed)) {
        Hit::Partly
    } else {
        Hit::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABS: [&str; 3] = ["F", "H", "S"];
    const COMMANDS: [&str; 5] = ["N", "RP", "RA", "D", ""];

    fn commands(typed: &str) -> Letters {
        Letters::Commands(typed.to_owned())
    }

    #[test]
    fn a_letter_finds_a_tab_or_nothing() {
        let find = |typed| find(typed, TABS.into_iter());
        assert_eq!(find("H"), Hit::Whole(1));
        assert_eq!(find("X"), Hit::None);
        assert_eq!(find(""), Hit::None);
    }

    #[test]
    fn two_letters_find_a_command() {
        let find = |typed| find(typed, COMMANDS.into_iter());
        assert_eq!(find("N"), Hit::Whole(0));
        assert_eq!(find("R"), Hit::Partly);
        assert_eq!(find("RA"), Hit::Whole(2));
        assert_eq!(find("RZ"), Hit::None);
    }

    #[test]
    fn only_those_show_that_can_still_come() {
        assert!(Letters::Tabs.shows("H", true) && !Letters::Tabs.shows("RP", false));
        assert!(commands("").shows("RP", false) && !commands("").shows("H", true));
        assert!(commands("R").shows("RP", false) && commands("R").shows("RA", false));
        assert!(!commands("R").shows("D", false) && !commands("").shows("", false));
        assert!(!Letters::Off.shows("H", true));
    }

    #[test]
    fn escape_steps_back_and_a_second_alt_hides() {
        let mut tips = commands("R");
        for wanted in [commands(""), Letters::Tabs, Letters::Off, Letters::Off] {
            tips = tips.back();
            assert_eq!(tips, wanted);
        }
        assert_eq!(tips.toggled(), Letters::Tabs);
        assert_eq!(tips.toggled().toggled(), Letters::Off);
        assert_eq!(commands("R").toggled(), Letters::Off);
    }
}
