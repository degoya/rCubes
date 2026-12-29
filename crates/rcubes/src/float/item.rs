//! What stands in a menu.

use std::hash::{DefaultHasher, Hash, Hasher};

use crate::focus::{Marked, assign};
use crate::icon::Glyph;

/// One row of a menu.
#[derive(Debug, Clone)]
pub enum Item<Message> {
    /// Something to choose.
    Entry(Entry<Message>),
    /// Words above the entries that follow.
    Heading(String),
    /// Separates two parts. One at the edge of a menu or beside another one is left out.
    Line,
}

/// Something to choose in a menu.
#[derive(Debug, Clone)]
pub struct Entry<Message> {
    pub(super) words: String,
    pub(super) label: Marked,
    pub(super) icon: Option<Glyph>,
    pub(super) shortcut: String,
    pub(super) checked: Option<bool>,
    pub(super) does: Does<Message>,
}

#[derive(Debug, Clone)]
pub(super) enum Does<Message> {
    Nothing,
    Send(Message),
    Open(Vec<Item<Message>>),
}

impl<Message> Entry<Message> {
    fn with(words: String, does: Does<Message>) -> Self {
        Self {
            label: Marked::parse(&words),
            words,
            icon: None,
            shortcut: String::new(),
            checked: None,
            does,
        }
    }

    /// Sends the message and closes the menu. Without a message it is disabled. The letter that
    /// chooses it may be marked, `"&Save"`; else the menu finds one that is free.
    pub fn new(label: impl Into<String>, on_press: Option<Message>) -> Self {
        Self::with(label.into(), on_press.map_or(Does::Nothing, Does::Send))
    }

    /// Opens another menu beside this one. Without anything in it, it is disabled.
    pub fn submenu(label: impl Into<String>, items: Vec<Item<Message>>) -> Self {
        let items = finish(items);
        let any = items.iter().any(|item| item.entry().is_some());
        let does = if any {
            Does::Open(items)
        } else {
            Does::Nothing
        };
        Self::with(label.into(), does)
    }

    /// Of a list of values: the label is taken as it is.
    pub(crate) fn value(label: String, chosen: bool, message: Message) -> Self {
        Self {
            words: String::new(),
            label: Marked::from(label),
            icon: None,
            shortcut: String::new(),
            checked: Some(chosen),
            does: Does::Send(message),
        }
    }

    /// Stands before the words.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Glyph>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The keys that do the same, in words. The menu only shows them.
    #[must_use]
    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        self.shortcut = keys.into();
        self
    }

    /// Whether it is on or chosen.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub(super) fn is_enabled(&self) -> bool {
        !matches!(self.does, Does::Nothing)
    }

    pub(super) fn opens(&self) -> Option<&[Item<Message>]> {
        match &self.does {
            Does::Open(items) => Some(items),
            _ => None,
        }
    }
}

impl<Message> From<Entry<Message>> for Item<Message> {
    fn from(entry: Entry<Message>) -> Self {
        Self::Entry(entry)
    }
}

impl<Message> Item<Message> {
    /// Its entry, when it can be used.
    pub(super) fn entry(&self) -> Option<&Entry<Message>> {
        match self {
            Self::Entry(entry) if entry.is_enabled() => Some(entry),
            _ => None,
        }
    }
}

/// Leaves out lines that separate nothing, and gives every entry a letter of its own.
pub(super) fn finish<Message>(items: Vec<Item<Message>>) -> Vec<Item<Message>> {
    let mut tidy: Vec<Item<Message>> = Vec::with_capacity(items.len());
    for item in items {
        let nothing_before = matches!(tidy.last(), None | Some(Item::Line));
        if !(matches!(item, Item::Line) && nothing_before) {
            tidy.push(item);
        }
    }
    tidy.pop_if(|last| matches!(last, Item::Line));
    let mut entries: Vec<_> = tidy
        .iter_mut()
        .filter_map(|item| match item {
            Item::Entry(entry) => Some(entry),
            _ => None,
        })
        .collect();
    let words: Vec<_> = entries.iter().map(|entry| entry.words.as_str()).collect();
    let labels = assign(&words);
    for (entry, label) in entries.iter_mut().zip(labels) {
        entry.label = label;
    }
    tidy
}

/// Changes when a row comes, goes, moves or is another one.
pub(super) fn signature<Message>(items: &[Item<Message>]) -> u64 {
    fn add<Message>(items: &[Item<Message>], hasher: &mut DefaultHasher) {
        items.len().hash(hasher);
        for item in items {
            std::mem::discriminant(item).hash(hasher);
            match item {
                Item::Entry(entry) => {
                    (&entry.label.text, &entry.shortcut, entry.is_enabled()).hash(hasher);
                    if let Some(items) = entry.opens() {
                        add(items, hasher);
                    }
                }
                Item::Heading(words) => words.hash(hasher),
                Item::Line => {}
            }
        }
    }
    let mut hasher = DefaultHasher::new();
    add(items, &mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(label: &str) -> Item<()> {
        Entry::new(label, Some(())).into()
    }

    #[test]
    fn lines_stand_only_between_two_parts() {
        let items = finish(vec![
            Item::Line,
            entry("Open"),
            Item::Line,
            Item::Line,
            entry("Close"),
            Item::Line,
        ]);
        let lines: Vec<_> = items
            .iter()
            .map(|item| matches!(item, Item::Line))
            .collect();
        assert_eq!(lines, [false, true, false]);
        assert!(finish(vec![Item::<()>::Line]).is_empty());
    }

    #[test]
    fn every_entry_has_a_letter_of_its_own() {
        let items = finish(vec![
            entry("Save"),
            Item::Line,
            entry("&Send"),
            entry("Set"),
        ]);
        let letters: Vec<_> = items
            .iter()
            .filter_map(Item::entry)
            .map(|entry| entry.label.letter)
            .collect();
        assert_eq!(letters, [Some('a'), Some('s'), Some('e')]);
    }

    #[test]
    fn a_submenu_without_anything_to_choose_is_disabled() {
        assert!(!Entry::<()>::submenu("Recent", vec![Item::Heading("None".into())]).is_enabled());
        assert!(Entry::submenu("Recent", vec![entry("One")]).is_enabled());
    }

    #[test]
    fn the_signature_sees_every_other_row() {
        let base = signature(&[entry("One"), entry("Two")]);
        assert_eq!(base, signature(&[entry("One"), entry("Two")]));
        let disabled = Entry::new("Two", None).into();
        for other in [
            vec![entry("Two"), entry("One")],
            vec![entry("One")],
            vec![entry("One"), disabled],
            vec![entry("One"), Entry::submenu("Two", vec![entry("X")]).into()],
        ] {
            assert_ne!(base, signature(&other));
        }
    }
}
