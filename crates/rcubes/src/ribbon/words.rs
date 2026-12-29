//! The texts of a ribbon.

/// The texts of a ribbon that belong to none of its commands, in the language of the program. A button
/// whose text is not given has that of the tabs, so give all of them.
#[derive(Debug, Clone)]
pub struct Words {
    pub(super) tabs: String,
    pub(super) all_tabs: String,
    pub(super) more: String,
    pub(super) fold: String,
    pub(super) unfold: String,
    pub(super) show: String,
    pub(super) hide: String,
    pub(super) up: String,
    pub(super) down: String,
    pub(super) alt: String,
}

impl Words {
    /// What the tabs are for, such as "Commands".
    pub fn new(tabs: impl Into<String>) -> Self {
        let tabs = tabs.into();
        Self {
            all_tabs: tabs.clone(),
            more: tabs.clone(),
            fold: tabs.clone(),
            unfold: tabs.clone(),
            show: tabs.clone(),
            hide: tabs.clone(),
            up: tabs.clone(),
            down: tabs.clone(),
            alt: String::new(),
            tabs,
        }
    }

    /// The button of the list of all tabs, where they have no room, such as "All tabs".
    #[must_use]
    pub fn all_tabs(mut self, words: impl Into<String>) -> Self {
        self.all_tabs = words.into();
        self
    }

    /// The button of the list of the commands without room, such as "More commands".
    #[must_use]
    pub fn more(mut self, words: impl Into<String>) -> Self {
        self.more = words.into();
        self
    }

    /// The button that folds the ribbon to its tabs, such as "Hide the commands".
    #[must_use]
    pub fn fold(mut self, words: impl Into<String>) -> Self {
        self.fold = words.into();
        self
    }

    /// The button that unfolds it, such as "Show the commands".
    #[must_use]
    pub fn unfold(mut self, words: impl Into<String>) -> Self {
        self.unfold = words.into();
        self
    }

    /// The thin line that brings a ribbon back that is [away](super::Display::Away), such as "Show the
    /// commands".
    #[must_use]
    pub fn show(mut self, words: impl Into<String>) -> Self {
        self.show = words.into();
        self
    }

    /// The button that puts it away again, such as "Hide the commands".
    #[must_use]
    pub fn hide(mut self, words: impl Into<String>) -> Self {
        self.hide = words.into();
        self
    }

    /// The buttons that scroll the list of a [`Group::gallery`](super::Group::gallery), such as "Rows
    /// above" and "Rows below".
    #[must_use]
    pub fn scroll(mut self, up: impl Into<String>, down: impl Into<String>) -> Self {
        (self.up, self.down) = (up.into(), down.into());
        self
    }

    /// What the key is called that shows the letters, such as "Alt". With it whoever cannot see the
    /// ribbon hears the letters of a command, else not.
    #[must_use]
    pub fn alt(mut self, words: impl Into<String>) -> Self {
        self.alt = words.into();
        self
    }
}
