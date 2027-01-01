//! What stands in a menu.

use std::hash::{DefaultHasher, Hash, Hasher};

use iced_core::{Color, Font, Pixels};

use crate::focus::{Marked, complete};
use crate::icon::Glyph;
use crate::shortcut::Chord;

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
    pub(crate) label: Marked,
    pub(super) icon: Option<Glyph>,
    more: Option<Box<More>>,
    pub(super) shortcut: String,
    pub(crate) checked: Option<bool>,
    pub(super) stays: bool,
    pub(super) also: Option<char>,
    pub(super) does: Does<Message>,
    /// Whether the program has its submenu open, and what to say when that closes and opens.
    pub(super) expanded: Option<Box<(bool, [Message; 2])>>,
    /// What the keyboard can do with it besides.
    pub(super) keys: Vec<(Chord, Message)>,
    /// Its place in the list that the program gave, which also counts the lines that are left out.
    pub(super) nth: usize,
    /// What the right mouse button does with it.
    pub(super) right: Option<Box<Message>>,
}

/// What few entries have. Beside the entry, so that the others stay small.
#[derive(Debug, Clone, Default)]
pub(super) struct More {
    /// Stands in the place of the icon.
    pub(super) swatch: Option<Color>,
    /// A picture of the program there, by its number.
    pub(super) picture: Option<u64>,
    pub(super) font: Option<(Font, Option<Pixels>)>,
    /// At the right edge.
    pub(super) sign: Option<Glyph>,
    /// Why it is disabled.
    reason: String,
    /// It is no value, though it stands among some.
    pub(super) acts: bool,
    /// A dot says that it is on, not a tick.
    pub(super) dot: bool,
    /// In how many submenus it stands that opened in place.
    pub(super) depth: usize,
    /// How many steps the program moves its words in.
    pub(super) inward: usize,
    /// Paler, behind the words.
    pub(super) detail: String,
    /// It stands where the keys do.
    detail_right: bool,
}

static NOTHING_MORE: More = More {
    swatch: None,
    picture: None,
    font: None,
    sign: None,
    reason: String::new(),
    acts: false,
    dot: false,
    depth: 0,
    inward: 0,
    detail: String::new(),
    detail_right: false,
};

#[derive(Debug, Clone)]
pub(super) enum Does<Message> {
    Nothing,
    Send(Message),
    Open(Vec<Item<Message>>),
    /// Shows the rows of its submenu below itself, or takes them away while they show.
    Fold(bool),
}

impl<Message> Entry<Message> {
    fn with(words: &str, does: Does<Message>) -> Self {
        Self {
            label: Marked::parse(words),
            icon: None,
            more: None,
            shortcut: String::new(),
            checked: None,
            stays: false,
            also: None,
            does,
            expanded: None,
            keys: Vec::new(),
            nth: 0,
            right: None,
        }
    }

    /// Sends the message and closes the menu. Without a message it is disabled. The letter that
    /// chooses it may be marked, `"&Save"`; else the menu finds one that is free.
    pub fn new(label: impl Into<String>, on_press: Option<Message>) -> Self {
        Self::with(&label.into(), on_press.map_or(Does::Nothing, Does::Send))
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
        Self::with(&label.into(), does)
    }

    /// The same for a menu that has its title already.
    pub(crate) fn titled(label: Marked, items: Vec<Item<Message>>) -> Self {
        Self {
            label,
            ..Self::submenu("", items)
        }
    }

    /// The program keeps whether its [submenu](Self::submenu) is open, too: it opens and closes it here, and
    /// hears of it when somebody else does. When the whole menu closes, only the message for that comes.
    #[must_use]
    pub fn expanded(mut self, open: bool, on_change: impl Fn(bool) -> Message) -> Self {
        self.expanded = Some(Box::new((open, [on_change(false), on_change(true)])));
        self
    }

    /// Of a list of values: the label is taken as it is.
    pub(crate) fn value(label: String, chosen: bool, message: Message) -> Self {
        Self {
            label: Marked::from(label),
            checked: Some(chosen),
            ..Self::with("", Does::Send(message))
        }
    }

    /// In the place of a button, whose letter it has.
    pub(crate) fn marked(label: Marked, on_press: Option<Message>) -> Self {
        Self {
            label,
            ..Self::with("", on_press.map_or(Does::Nothing, Does::Send))
        }
    }

    /// The same words and the same letter as a button.
    pub(crate) fn called(mut self, label: Marked) -> Self {
        self.label = label;
        self
    }

    /// Another letter that leads to it, besides the first one of its label.
    pub(crate) fn also(mut self, letter: Option<char>) -> Self {
        self.also = letter;
        self
    }

    /// Stands before the words.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Glyph>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// A spot of this colour where the icon stands, for a colour to choose. Its name is the label: a
    /// colour alone says nothing to whoever cannot see it.
    #[must_use]
    pub fn swatch(mut self, color: Color) -> Self {
        self.add().swatch = Some(color);
        self
    }

    /// The picture with this number where the icon stands, as [`Menu::pictures`](super::Menu::pictures)
    /// makes it. A menu without that shows the icon, if there is one.
    #[must_use]
    pub fn picture(mut self, number: u64) -> Self {
        self.add().picture = Some(number);
        self
    }

    /// Sets the words in a font of their own, as in a list of fonts, and in a size of their own, as
    /// in a list of styles. Without a size they have that of the menu.
    #[must_use]
    pub fn font(mut self, font: Font, size: Option<Pixels>) -> Self {
        self.add().font = Some((font, size));
        self
    }

    /// A sign at the right edge, behind the keys. Whoever cannot see it does not hear of it, so what it
    /// means has to be said in words elsewhere.
    #[must_use]
    pub fn sign(mut self, sign: impl Into<Glyph>) -> Self {
        self.add().sign = Some(sign.into());
        self
    }

    /// More words behind the label, in the paler colour of the keys, such as the folder of a file. They
    /// are shortened first where the menu has no room for both.
    #[must_use]
    pub fn detail(mut self, words: impl Into<String>) -> Self {
        self.add().detail = words.into();
        self
    }

    /// The [detail](Self::detail) stands at the right edge, where the keys do, and stays whole: without room
    /// for both the label is shortened. So keep it short, such as the free space of a drive. The edge has
    /// room for one thing: with keys to show, or a submenu, the detail stays behind the label.
    #[must_use]
    pub fn detail_right(mut self) -> Self {
        self.add().detail_right = true;
        self
    }

    /// Moves the words in by so many steps, for entries below others as in a tree.
    #[must_use]
    pub fn inward(mut self, steps: usize) -> Self {
        self.add().inward = steps;
        self
    }

    /// What a key does while the keyboard is on this entry, such as Delete to take it away. The menu
    /// stays open, also for keys that would close it else. It shows nothing of them, so say in the
    /// program what they are. It is not for the keys that move in the menu or choose, and a menu at a
    /// field leaves all keys to that.
    #[must_use]
    pub fn on_key(mut self, chord: Chord, message: Message) -> Self {
        self.keys.push((chord, message));
        self
    }

    /// What a click with the right mouse button on this entry does, such as opening a menu for the thing
    /// that it stands for. The menu stays open, and the entry is not chosen. Without this the right button
    /// does what it does in the whole menu. Whoever has no mouse needs a way, too:
    /// [`on_key`](Self::on_key) with Shift+F10, for example.
    #[must_use]
    pub fn on_right_click(mut self, message: Message) -> Self {
        self.right = Some(Box::new(message));
        self
    }

    /// Why it is disabled. Stands small below its words, and only while it cannot be used.
    #[must_use]
    pub fn reason(mut self, words: impl Into<String>) -> Self {
        self.add().reason = words.into();
        self
    }

    /// The keys that do the same, in words. The menu only shows them.
    #[must_use]
    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        self.shortcut = keys.into();
        self
    }

    /// Whether it is on, with a tick. For the one of several that holds there is [`chosen`](Self::chosen).
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Whether it is the one of several that holds, such as an order or a size. A dot says so in the place of
    /// the tick, and the others of them have it, too, with `false`. The program turns the others off.
    #[must_use]
    pub fn chosen(mut self, chosen: bool) -> Self {
        self.add().dot = true;
        self.checked(chosen)
    }

    /// Something to do that stands among [values](Self::checked), such as "Other colour...". Its words begin
    /// where theirs do, also when it is the only entry, and a menu with one is no mere list of values: the
    /// keyboard begins on its first entry when none is on.
    #[must_use]
    pub fn acts(mut self) -> Self {
        self.add().acts = true;
        self
    }

    /// The menu stays open after it, for one of several that are turned on and off.
    #[must_use]
    pub fn stays(mut self) -> Self {
        self.stays = true;
        self
    }

    /// To find it again when the program has moved it.
    pub(super) fn who(&self) -> u64 {
        crate::focus::key((&self.label.text, &self.more().detail))
    }

    /// Whether it shows the rows of its submenu below itself.
    pub(crate) fn fold(&self) -> Option<bool> {
        match self.does {
            Does::Fold(open) => Some(open),
            _ => None,
        }
    }

    /// Whether there is a sign at its right edge for the menu that it leads to.
    pub(super) fn leads(&self) -> bool {
        matches!(self.does, Does::Open(_) | Does::Fold(_))
    }

    /// The detail, when it stands at the right edge.
    pub(super) fn at_edge(&self) -> Option<&str> {
        let more = self.more();
        let is_there = more.detail_right && !more.detail.is_empty();
        (is_there && self.shortcut.is_empty() && !self.leads()).then_some(more.detail.as_str())
    }

    fn add(&mut self) -> &mut More {
        self.more.get_or_insert_default()
    }

    pub(super) fn more(&self) -> &More {
        self.more.as_deref().unwrap_or(&NOTHING_MORE)
    }

    pub(super) fn is_enabled(&self) -> bool {
        !matches!(self.does, Does::Nothing)
    }

    /// Why it cannot be used, when it says so.
    pub(super) fn hindrance(&self) -> Option<&str> {
        let reason = Some(self.more().reason.as_str());
        reason.filter(|words| !words.is_empty() && !self.is_enabled())
    }

    pub(crate) fn opens(&self) -> Option<&[Item<Message>]> {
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
    /// The same with other messages. `to` hears, too, whether the menu stays open after it.
    pub(crate) fn map<To>(self, to: &impl Fn(Message, bool) -> To) -> Item<To> {
        let entry = match self {
            Self::Heading(words) => return Item::Heading(words),
            Self::Line => return Item::Line,
            Self::Entry(entry) => entry,
        };
        Item::Entry(Entry {
            label: entry.label,
            icon: entry.icon,
            more: entry.more,
            shortcut: entry.shortcut,
            checked: entry.checked,
            stays: entry.stays,
            also: entry.also,
            nth: entry.nth,
            expanded: entry.expanded.map(|told| {
                let (open, says) = *told;
                Box::new((open, says.map(|message| to(message, true))))
            }),
            keys: entry
                .keys
                .into_iter()
                .map(|(chord, message)| (chord, to(message, true)))
                .collect(),
            right: entry.right.map(|message| Box::new(to(*message, true))),
            does: match entry.does {
                Does::Nothing => Does::Nothing,
                Does::Send(message) => Does::Send(to(message, entry.stays)),
                Does::Fold(open) => Does::Fold(open),
                Does::Open(items) => {
                    Does::Open(items.into_iter().map(|item| item.map(to)).collect())
                }
            },
        })
    }

    pub(crate) fn is_usable(&self) -> bool {
        self.entry().is_some()
    }

    /// Its entry, when it can be used.
    pub(crate) fn entry(&self) -> Option<&Entry<Message>> {
        match self {
            Self::Entry(entry) if entry.is_enabled() => Some(entry),
            _ => None,
        }
    }
}

/// Leaves out lines that separate nothing, and gives every entry a letter of its own.
pub(crate) fn finish<Message>(items: Vec<Item<Message>>) -> Vec<Item<Message>> {
    let mut tidy: Vec<Item<Message>> = Vec::with_capacity(items.len());
    for (nth, mut item) in items.into_iter().enumerate() {
        if let Item::Entry(entry) = &mut item {
            entry.nth = nth;
        }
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
    let mut labels: Vec<_> = entries.iter_mut().map(|entry| &mut entry.label).collect();
    complete(&mut labels);
    tidy
}

/// The rows of a menu whose submenus open in place, while the one with the number `opened` and those round it
/// are open. Each row has its number: every item counts from the top, also in submenus that are closed. So a
/// row keeps its number, whatever opens.
pub(crate) fn in_place<Message: Clone>(
    items: &[Item<Message>],
    opened: Option<usize>,
) -> (Vec<Item<Message>>, Vec<usize>) {
    /// Adds the rows. `count` is the number of the next one. Says whether `opened` is among them.
    fn add<Message: Clone>(
        items: &[Item<Message>],
        (depth, opened): (usize, Option<usize>),
        count: &mut usize,
        rows: &mut (Vec<Item<Message>>, Vec<usize>),
    ) -> bool {
        let mut is_in = false;
        for item in items {
            let (number, at) = (*count, rows.0.len());
            *count += 1;
            is_in |= opened == Some(number);
            rows.0.push(item.clone());
            rows.1.push(number);
            let Item::Entry(entry) = item else { continue };
            let open = entry.opens().is_some_and(|inside| {
                let open = add(inside, (depth + 1, opened), count, rows);
                open || opened == Some(number)
            });
            if entry.opens().is_some() {
                if !open {
                    rows.0.truncate(at + 1);
                    rows.1.truncate(at + 1);
                }
                is_in |= open;
            }
            let mut entry = entry.clone();
            if let Does::Open(_) = entry.does {
                entry.does = Does::Fold(open);
                entry.expanded = None;
            }
            if depth > 0 {
                entry.add().depth = depth;
            }
            rows.0[at] = Item::Entry(entry);
        }
        is_in
    }
    let mut rows = (Vec::new(), Vec::new());
    add(items, (0, opened), &mut 0, &mut rows);
    rows
}

/// The submenu that a row stands in, of rows that opened [in place](in_place).
pub(crate) fn round<Message>(items: &[Item<Message>], row: usize) -> Option<usize> {
    let depth = |at: usize| match &items[at] {
        Item::Entry(entry) => entry.more().depth,
        _ => 0,
    };
    let less = depth(row).checked_sub(1)?;
    let is_round = |at: &usize| depth(*at) == less && items[*at].entry().is_some_and(Entry::leads);
    (0..row).rev().find(is_round)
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
                    // What the widths and the heights of the rows depend on.
                    let more = entry.more();
                    let font = more
                        .font
                        .map(|(font, size)| (font, size.map(|size| size.0.to_bits())));
                    (font, more.sign.is_some(), more.acts, entry.hindrance()).hash(hasher);
                    (more.depth, more.inward, &more.detail, entry.fold()).hash(hasher);
                    entry.at_edge().is_some().hash(hasher);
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
    use crate::icon::Icon;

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
    fn a_reason_counts_only_while_it_is_disabled() {
        let two = |message| Entry::new("Two", message).reason("Nothing is chosen");
        assert_eq!(two(None).hindrance(), Some("Nothing is chosen"));
        assert_eq!(two(Some(())).hindrance(), None);
        assert_eq!(Entry::<()>::new("Two", None).hindrance(), None);
        let of = |entry: Entry<()>| signature(&[entry.into()]);
        assert_ne!(of(two(None)), of(Entry::new("Two", None)));
        assert_eq!(of(two(Some(()))), of(Entry::new("Two", Some(()))));
    }

    #[test]
    fn another_message_changes_nothing_else() {
        let deep = Entry::new("Deep", Some(1)).icon(Icon::Info);
        let mut all = Entry::submenu("&All", vec![deep.into(), Entry::new("Off", None).into()]);
        all.also = Some('a');
        let all = all
            .icon(Icon::Add)
            .shortcut("Ctrl+A")
            .chosen(true)
            .stays()
            .swatch(iced_core::Color::BLACK)
            .font(iced_core::Font::MONOSPACE, Some(14.into()))
            .sign(Icon::Info)
            .acts()
            .expanded(true, u8::from)
            .reason("Nothing is chosen");
        let item = Item::from(all);
        let before = format!("{item:?}");
        assert_eq!(format!("{:?}", item.map(&|message, _| message)), before);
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
            vec![
                entry("One"),
                Entry::new("Two", Some(()))
                    .font(Font::MONOSPACE, None)
                    .into(),
            ],
            vec![
                entry("One"),
                Entry::new("Two", Some(()))
                    .font(Font::DEFAULT, Some(9.into()))
                    .into(),
            ],
            vec![
                entry("One"),
                Entry::new("Two", Some(())).sign(Icon::Info).into(),
            ],
        ] {
            assert_ne!(base, signature(&other));
        }
    }
}
