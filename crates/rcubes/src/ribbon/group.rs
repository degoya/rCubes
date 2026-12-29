//! The groups of a tab, and the tabs.

use super::command::Command;
use super::fit::{Item, ROWS};

/// The first step takes one letter. Longer ones would lead nowhere, so they do not show either.
pub(super) fn one_letter(letters: String) -> String {
    let is_one = letters.chars().count() == 1;
    if is_one { letters } else { String::new() }
}

/// A tab of a ribbon.
#[derive(Debug, Clone)]
pub struct Tab<T> {
    pub(super) key: T,
    pub(super) title: String,
    pub(super) letters: String,
    /// Its title may be cut.
    pub(super) shrinks: bool,
}

impl<T> Tab<T> {
    /// The key tells it from the others.
    pub fn new(key: T, title: impl Into<String>) -> Self {
        Self {
            key,
            title: title.into(),
            letters: String::new(),
            shrinks: false,
        }
    }

    /// Its title may be cut off where the tabs have no room, for one that the user named. The longest
    /// is cut first, and a hint has the whole of it.
    #[must_use]
    pub fn shrinks(mut self) -> Self {
        self.shrinks = true;
        self
    }

    /// The letter that chooses it after Alt. With more than one it has none.
    #[must_use]
    pub fn letters(mut self, letters: impl Into<String>) -> Self {
        self.letters = one_letter(letters.into().to_uppercase());
        self
    }
}

/// Commands that belong together, with their name below them. What stands in it is added from left to
/// right. A command that the program does not have is simply left out; a group without any does not
/// show.
#[derive(Clone)]
pub struct Group<'a, Message> {
    pub(super) label: String,
    pub(super) commands: Vec<Command<'a, Message>>,
    pub(super) items: Vec<Item>,
    pub(super) launcher: Option<usize>,
}

impl<'a, Message> Group<'a, Message> {
    /// Without a command yet.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            commands: Vec::new(),
            items: Vec::new(),
            launcher: None,
        }
    }

    fn add(&mut self, commands: impl IntoIterator<Item = Command<'a, Message>>) -> Vec<usize> {
        let first = self.commands.len();
        self.commands.extend(commands);
        (first..self.commands.len()).collect()
    }

    /// A large command. In a narrow ribbon up to three of them stand below each other as small ones.
    #[must_use]
    pub fn large(mut self, command: Command<'a, Message>) -> Self {
        let added = self.add([command]);
        self.items.extend(added.into_iter().map(Item::One));
        self
    }

    /// Small commands below each other, three to a column.
    #[must_use]
    pub fn stack(mut self, commands: impl IntoIterator<Item = Command<'a, Message>>) -> Self {
        let added = self.add(commands);
        let columns = added.chunks(ROWS).map(|three| Item::Stack(three.to_vec()));
        self.items.extend(columns);
        self
    }

    /// The same for commands that everybody knows by their icon, such as cut and copy. They are the
    /// first to lose their words.
    #[must_use]
    pub fn quiet(mut self, commands: impl IntoIterator<Item = Command<'a, Message>>) -> Self {
        let added = self.add(commands);
        let columns = added.chunks(ROWS).map(|three| Item::Quiet(three.to_vec()));
        self.items.extend(columns);
        self
    }

    /// Up to three rows of small commands, most of them [icons alone](Command::alone) or
    /// [fields](Command::field).
    #[must_use]
    pub fn rows<Row>(mut self, rows: impl IntoIterator<Item = Row>) -> Self
    where
        Row: IntoIterator<Item = Command<'a, Message>>,
    {
        let rows: Vec<_> = rows.into_iter().map(|row| self.add(row)).collect();
        self.items
            .extend(rows.chunks(ROWS).map(|three| Item::Rows(three.to_vec())));
        self
    }

    /// A list of any length in the band, such as steps that the user made: three rows in sight, buttons to
    /// scroll, and below them `all`, which opens the whole list. `all` has a menu or a panel for that;
    /// without one it opens a menu of the rows, if there are any. A narrow ribbon shows only `all`, first as a large command
    /// and then as a small one.
    ///
    /// A row shows its icon and its label. Without a message it is disabled.
    #[must_use]
    pub fn gallery(
        mut self,
        all: Command<'a, Message>,
        rows: impl IntoIterator<Item = Command<'a, Message>>,
    ) -> Self
    where
        Message: Clone + 'a,
    {
        // Letters that nobody sees must not act.
        let rows = rows.into_iter().map(|row| Command {
            in_list: true,
            ..row.letters("")
        });
        let rows: Vec<_> = rows.collect();
        let all = super::gallery::opened(all, &rows);
        let all = self.add([all])[0];
        let rows = self.add(rows);
        self.items.push(Item::Gallery { all, rows });
        self
    }

    /// A small button in the corner that opens everything there is about the group, such as a dialog.
    /// It does not show in [one row](super::Ribbon::one_row), where only its letters lead to it.
    #[must_use]
    pub fn launcher(mut self, command: Command<'a, Message>) -> Self {
        self.launcher = self.add([command.in_one()]).pop();
        self
    }
}
