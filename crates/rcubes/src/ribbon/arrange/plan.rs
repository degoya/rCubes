//! What an arrangement consists of.

/// How much somebody can make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Limits {
    /// Own tabs, usually 10.
    pub tabs: usize,
    /// Own groups in one tab, usually 8.
    pub groups: usize,
    /// Commands in an own group, usually 12.
    pub commands: usize,
    /// Commands in the quick access bar, usually 16.
    pub quick: usize,
    /// Characters of a name, usually 30.
    pub name: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            tabs: 10,
            groups: 8,
            commands: 12,
            quick: 16,
            name: 30,
        }
    }
}

/// A group of a tab.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct GroupPlan {
    /// The program's key, the same in every version. Of an own group the arrangement chose it.
    pub key: String,
    /// Whether it shows.
    pub shown: bool,
    /// The name that somebody gave it. One of the program has its own without.
    pub name: Option<String>,
    /// Somebody made it. Only such a one can go and has [`commands`](Self::commands).
    pub own: bool,
    /// It always shows, and nobody can move it, see [`fixed`](Self::fixed()).
    pub fixed: bool,
    /// The names of its commands in their order.
    pub commands: Vec<String>,
}

impl GroupPlan {
    /// One of the program that shows.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            shown: true,
            name: None,
            own: false,
            fixed: false,
            commands: Vec::new(),
        }
    }

    /// One that always shows and that nobody can move. Only the first ones and the last ones can be fixed,
    /// so that nothing ever stands before or behind them; one between others is not.
    #[must_use]
    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }
}

/// A tab with its groups in their order.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TabPlan {
    /// The program's key, the same in every version. Of an own tab the arrangement chose it.
    pub key: String,
    /// Whether it shows.
    pub shown: bool,
    /// The name that somebody gave it. One of the program has its own without.
    pub name: Option<String>,
    /// Somebody made it. Only such a one can go.
    pub own: bool,
    /// It always shows, and nobody can move it, see [`fixed`](Self::fixed()).
    pub fixed: bool,
    /// Its groups.
    pub groups: Vec<GroupPlan>,
}

impl TabPlan {
    /// One of the program that shows, with its groups.
    pub fn new(key: impl Into<String>, groups: impl IntoIterator<Item = GroupPlan>) -> Self {
        Self {
            key: key.into(),
            shown: true,
            name: None,
            own: false,
            fixed: false,
            groups: groups.into_iter().collect(),
        }
    }

    /// One that always shows and that nobody can move. Only the first ones and the last ones can be fixed,
    /// so that nothing ever stands before or behind them; one between others is not.
    #[must_use]
    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }

    /// What stands on the tab: the name that somebody gave it, else that of the program. `usual` gives the
    /// latter for a key and none for one that the program does not know. There is a title then only for an
    /// own tab, whose key no program knows.
    pub fn title<Name: Into<String>>(
        &self,
        usual: impl FnOnce(&str) -> Option<Name>,
    ) -> Option<String> {
        if self.own {
            return Some(self.name.clone().unwrap_or_default());
        }
        let usual = usual(&self.key)?;
        Some(self.name.clone().unwrap_or_else(|| usual.into()))
    }
}

/// The quick access bar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct QuickPlan {
    /// Whether it shows.
    pub shown: bool,
    /// It stands below the band, not above the tabs.
    pub below: bool,
    /// The names of its commands in their order.
    pub commands: Vec<String>,
}

impl QuickPlan {
    /// One with these commands above the tabs that does not show.
    pub fn new<Name: Into<String>>(commands: impl IntoIterator<Item = Name>) -> Self {
        Self {
            commands: commands.into_iter().map(Into::into).collect(),
            ..Self::default()
        }
    }
}

/// What of an [`Arrangement`](super::Arrangement) is meant, by the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Part<'k> {
    /// A tab.
    Tab(&'k str),
    /// A group of a tab.
    Group(&'k str, &'k str),
}

/// What [`Arrangement::reset`](super::Arrangement::reset) would take away.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Changed {
    /// The names of the own tabs, and of the own groups in tabs of the program.
    pub own: Vec<String>,
    /// Something of the program is hidden, has another name or stands elsewhere.
    pub arranged: bool,
    /// The quick access bar is another one.
    pub quick: bool,
}

impl Changed {
    /// Whether there is anything to take away.
    pub fn is_any(&self) -> bool {
        self.arranged || self.quick || !self.own.is_empty()
    }
}
