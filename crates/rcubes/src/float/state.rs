//! What an open menu keeps while the view is built anew.

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::time::Instant;
use iced_core::touch::Finger;
use iced_core::{Event, Pixels, Point, Rectangle, Size, input_method, window};

use super::item::signature;
use super::keys::{leads_to, next};
use super::place::Side;
use super::{Entry, Item};

/// One of the menus that are open beside each other.
#[derive(Debug, Default)]
pub(crate) struct Level {
    /// The row that the keyboard or the pointer is on.
    pub cursor: Option<usize>,
    /// The row that a program with the keyboard has lit.
    pub lit: Option<usize>,
    /// The lit row, with how many there are and which entry it is, to know whether it is another one.
    pub stands: Option<(usize, usize, Option<u64>)>,
    /// The row that comes into sight at first, while none has the cursor.
    pub near: Option<usize>,
    /// The entry whose submenu is open, which is the next level.
    pub open: Option<usize>,
    /// How far the rows are scrolled.
    pub offset: f32,
    /// The row of the cursor has to come into sight.
    pub fresh: bool,
    /// How wide the words and the keys of each row are, once they are measured.
    pub widths: Vec<(f32, f32)>,
    /// How much room the reasons of disabled entries want.
    pub wish: f32,
    /// How much room there was for the reasons when they were broken into lines, and how high each is,
    /// with its row.
    pub reasons: Option<(f32, Vec<(usize, f32)>)>,
    /// The entry that is on already and on which the keyboard began, until it leaves it.
    pub kept: Option<usize>,
}

impl Level {
    fn at(cursor: Option<usize>) -> Self {
        Self {
            cursor,
            fresh: true,
            ..Self::default()
        }
    }

    /// How much higher a row is for its reason.
    pub fn reason(&self, row: usize) -> f32 {
        let all = self.reasons.as_ref().map_or(&[][..], |(_, all)| all);
        let found = all.binary_search_by_key(&row, |(row, _)| *row);
        found.map_or(0.0, |at| all[at].1)
    }

    /// The words are others now, or their size.
    pub fn forget(&mut self) {
        self.widths.clear();
        self.reasons = None;
    }
}

/// An entry that the pointer rests on, with its level and since when.
pub(super) type Rest = (usize, usize, Option<Instant>);

/// A finger that is down on the content and has not moved.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Hold {
    pub finger: Finger,
    /// Where it went down, in the window.
    pub from: Point,
    /// The same place as the content sees it, which may be scrolled.
    pub at: Point,
    pub since: Option<Instant>,
}

/// A finger that is down on an open menu.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Drag {
    pub finger: Finger,
    pub level: usize,
    pub last: Point,
    /// It has moved so far that it scrolls and chooses nothing.
    pub scrolls: bool,
}

/// Where a menu stands whose entries change while somebody types.
#[derive(Debug, Clone, Copy)]
pub(super) struct Stood {
    pub window: Size,
    pub width: f32,
    pub side: Side,
}

/// The key that closed something. Until it is let go it does nothing more, or the control behind
/// would hear of it as well.
#[derive(Debug, Default)]
pub(crate) struct ClosedBy(Option<Key>);

impl ClosedBy {
    /// It closes with this event.
    pub fn note(&mut self, event: &Event) {
        self.0 = match event {
            // Tab is meant to go on.
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. })
                if *key != Key::Named(Named::Tab) =>
            {
                Some(key.clone())
            }
            _ => None,
        };
    }

    /// Notes a key that goes down in what is open, because the program may close it for that.
    pub fn follow(&mut self, event: &Event) {
        self.swallows(event);
        if matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. })) {
            self.note(event);
        }
    }

    /// Whether it is that key, still held.
    pub fn swallows(&mut self, event: &Event) -> bool {
        if *event == Event::Window(window::Event::Unfocused) {
            // Its end does not arrive then.
            self.0 = None;
        }
        let Event::Keyboard(
            keyboard::Event::KeyPressed { key, .. } | keyboard::Event::KeyReleased { key, .. },
        ) = event
        else {
            return false;
        };
        let repeat = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed { repeat: true, .. })
        );
        let is_held = self.0.as_ref() == Some(key);
        if is_held && !repeat {
            self.0 = None;
        }
        is_held && repeat
    }
}

#[derive(Debug, Default)]
pub(crate) struct State {
    /// The entry that did something with a key of its own, until the program has answered.
    pub keyed: Option<u64>,
    pub open: bool,
    /// The last thing that went down was a button or a finger and no key.
    pub pointer: bool,
    /// Where a right click or a key opened it, seen from the corner of the content.
    pub anchor: Option<Rectangle>,
    pub levels: Vec<Level>,
    pub rest: Option<Rest>,
    /// Where a button went down: the level and the entry.
    pub pressed: Option<(usize, usize)>,
    /// Where the right button went down, when the entry has something for it.
    pub right: Option<(usize, usize)>,
    pub drag: Option<Drag>,
    pub hold: Option<Hold>,
    /// The finger that holds the scroll bar, or the pointer, and where on its thumb.
    pub grip: Option<(Option<Finger>, f32)>,
    pub over_bar: bool,
    pub closed: ClosedBy,
    /// What stands in the field above, and whether it was typed since the last arrow.
    typed: Option<String>,
    pub by_typing: bool,
    /// A key went on to the field above and the field has not had it yet, so the rows may be those of
    /// an older text.
    pub behind: bool,
    /// Letters go to the program, which searches with them.
    pub seeks: bool,
    /// Something is typed, or on its way to the program.
    pub going: bool,
    /// What an input method has not finished yet.
    pub preedit: Option<input_method::Preedit>,
    pub(super) stood: Option<Stood>,
    /// The entries when the program last said what is typed.
    sought: u64,
    /// It asks a question, since then.
    pub asked: Option<Instant>,
    /// The row where it was when it closed last, and whether that was with a choice.
    pub left: Option<usize>,
    pub chose: bool,
    /// The key that is down, in the menu or before it opens.
    pub down: ClosedBy,
    /// The key that was down when the menu opened or began anew. While it is held it only moves.
    pub turned: ClosedBy,
    /// With another number the menu begins anew.
    pub page: usize,
    /// The entries whose submenus the program wants to be open, one for each level.
    wanted: Vec<usize>,
    /// The keyboard begins on the entry that is on.
    pub at_ticked: bool,
    /// The rows that a program with the keyboard has lit, one in each level. `None` when it says nothing
    /// about them.
    pub lit: Option<Vec<usize>>,
    /// The way goes on into the submenu of the last of them, where nothing can be chosen.
    pub blank: bool,
    /// The way as the program last said it.
    said: Vec<usize>,
    /// Where the pointer was when the program last heard of it.
    told: Option<Vec<usize>>,
    /// The program has lit the row with a key, so it has the ring.
    pub ring: bool,
    /// A lit row that was out of sight comes into the middle.
    pub middle: bool,
    /// The window is too low for the foot.
    pub low: bool,
    /// Alt is held.
    pub held: bool,
    /// The row of a submenu that somebody opened or closed in place. Whoever has the menu does it.
    pub folds: Option<usize>,
    /// The size of the letters that the widths belong to.
    pub size: Pixels,
    signature: u64,
}

impl State {
    /// Opens it. With `start` the cursor begins there, else on the first entry, but only for the
    /// keyboard.
    pub fn begin<M>(&mut self, items: &[Item<M>], start: Option<usize>) {
        let level = start.map_or_else(|| self.level(items), |start| Level::at(Some(start)));
        *self = Self {
            open: true,
            pointer: self.pointer,
            anchor: self.anchor,
            at_ticked: self.at_ticked,
            left: self.left,
            levels: vec![level],
            signature: signature(items),
            ..Self::default()
        };
    }

    /// It stands below a field with these words: the cursor begins on the value that is chosen, or nowhere.
    pub fn below<M>(&mut self, items: &[Item<M>], typed: &str) {
        let is_chosen = |item: &Item<M>| {
            let entry = item.entry();
            entry.is_some_and(|entry| entry.checked == Some(true))
        };
        self.levels[0].cursor = items.iter().position(is_chosen);
        self.levels[0].fresh = true;
        self.typed = Some(typed.to_owned());
    }

    /// Something else stands in the field now, and leads to its entry.
    pub fn types<M>(&mut self, items: &[Item<M>], typed: &str) {
        if self.typed.as_deref() == Some(typed) {
            return;
        }
        self.typed = Some(typed.to_owned());
        self.by_typing = true;
        self.leave(0);
        self.levels[0].cursor = leads_to(items, typed);
        self.levels[0].fresh = true;
    }

    /// The program searches with these words. When they are others the keyboard goes to the first entry that
    /// can be chosen, and again when the entries for them come later, or without words to where it begins.
    pub fn seek<M>(&mut self, items: &[Item<M>], typed: &str) {
        let others = std::mem::replace(&mut self.sought, self.signature) != self.signature;
        let before = self.typed.replace(typed.to_owned()).unwrap_or_default();
        (self.seeks, self.going, self.behind) = (true, !typed.is_empty(), false);
        let late = others && self.by_typing && !self.pointer && self.levels.len() == 1;
        if before == typed && !late {
            return;
        }
        let on = |item: &Item<M>| item.entry().is_some_and(|it| it.checked == Some(true));
        let on = items
            .iter()
            .position(on)
            .filter(|_| self.at_ticked && typed.is_empty());
        self.typing();
        self.levels[0].cursor = on.or_else(|| next(items, None, false));
        self.levels[0].fresh = true;
    }

    /// Somebody types, so the keyboard leads and is in the first menu.
    pub fn typing(&mut self) {
        self.leave(0);
        self.levels[0].kept = None;
        (self.by_typing, self.pointer) = (true, false);
    }

    /// What the program says that is typed.
    pub fn typed(&self) -> &str {
        self.typed.as_deref().unwrap_or_default()
    }

    /// Shows the page of this number. Another one than before begins anew, and it says so.
    pub fn turn<M>(&mut self, page: usize, items: &[Item<M>]) -> bool {
        if self.open && self.page == page {
            self.follow(items);
            self.lead(items);
            return false;
        }
        let turned = std::mem::take(&mut self.down);
        self.begin(items, None);
        (self.page, self.turned) = (page, turned);
        self.lead(items);
        true
    }

    /// Opens and closes the submenus that the program keeps, when it wants others than before.
    fn lead<M>(&mut self, items: &[Item<M>]) {
        let wanted = wanted(items);
        if wanted == self.wanted {
            return;
        }
        for (at, row) in wanted.iter().enumerate() {
            let inside =
                rows(items, &self.levels, at).and_then(|items| items[*row].entry()?.opens());
            if let Some(inside) = inside
                && self.levels[at].open != Some(*row)
            {
                self.enter(at, *row, inside);
            }
        }
        let at = wanted.len();
        let open = self.levels.get(at).and_then(|level| level.open);
        let entry = open.and_then(|row| rows(items, &self.levels, at)?.get(row)?.entry());
        if entry.is_some_and(|entry| entry.expanded.is_some()) {
            self.leave(at);
        }
        self.wanted = wanted;
    }

    /// How a menu with these entries begins.
    fn level<M>(&self, items: &[Item<M>]) -> Level {
        if self.pointer {
            return Level::at(None);
        }
        let first = || next(items, None, false);
        if !self.at_ticked {
            return Level::at(first());
        }
        let on = |item: &Item<M>| {
            item.entry()
                .is_some_and(|entry| entry.checked == Some(true))
        };
        let kept = items.iter().position(on);
        // Of values none of which is on, the first one is not to be chosen by accident.
        let mut usable = items.iter().filter_map(Item::entry);
        let values =
            usable.all(|entry| entry.checked.is_some() && !entry.stays && !entry.more().acts);
        Level {
            kept,
            ..Level::at(kept.or_else(|| first().filter(|_| !values)))
        }
    }

    /// Lights the rows on the way that the program says, one in each level, and opens the submenus on it.
    /// When it is the same way as before nothing moves, unless the entries are `others` now. With `follows`
    /// the program hears of the pointer, so only one row of a level is lit.
    pub fn light<M>(&mut self, items: &[Item<M>], way: &[usize], follows: bool, others: bool) {
        // No key comes here.
        self.pointer = true;
        let (rows, blank) = along(items, way);
        let is_new = self.lit.as_ref() != Some(&rows) || self.blank != blank;
        if !is_new && !others {
            return;
        }
        let goes = self.said != way;
        let by_pointer = !blank && self.told.as_ref() == Some(&rows);
        let last = (rows.len() + usize::from(blank)).saturating_sub(1);
        if !by_pointer {
            if is_new {
                self.told = None;
                self.rest = None;
            }
            for (at, row) in rows.iter().enumerate().take(last) {
                let inside = self::rows(items, &self.levels, at)
                    .and_then(|items| items.get(*row)?.entry()?.opens());
                if let Some(inside) = inside
                    && self.levels[at].open != Some(*row)
                {
                    // The pointer is where it was.
                    let pointed = self.levels[at].cursor;
                    self.enter(at, *row, inside);
                    self.levels[at].cursor = pointed;
                }
            }
            if is_new && self.levels.len() > last + 1 {
                self.leave(last);
            }
            if follows && is_new {
                for level in &mut self.levels {
                    level.cursor = None;
                }
            }
        }
        for (at, row) in rows.iter().enumerate() {
            let Some(all) = self::rows(items, &self.levels, at) else {
                break;
            };
            let who = all.get(*row).and_then(Item::entry).map(Entry::who);
            let stands = Some((*row, all.len(), who));
            let level = &mut self.levels[at];
            let is_other = std::mem::replace(&mut level.stands, stands) != stands;
            // Where the keyboard goes back to an entry it comes into sight again. What only looks another
            // way stays where somebody scrolled it.
            level.fresh |= !by_pointer && (is_other || goes && at == last);
        }
        for (at, level) in self.levels.iter_mut().enumerate() {
            level.lit = rows.get(at).copied();
        }
        self.ring = !by_pointer;
        self.lit = Some(rows);
        self.blank = blank;
        way.clone_into(&mut self.said);
    }

    /// Whether the program has the keyboard on this row, and not only on the way through it.
    pub fn ends(&self, at: usize, row: usize) -> bool {
        let lit = self.lit.as_ref().filter(|_| !self.blank);
        lit.is_some_and(|lit| at + 1 == lit.len() && self.levels[at].lit == Some(row))
    }

    /// The program lights nothing any more.
    pub fn unlit(&mut self) {
        if self.lit.take().is_some() {
            self.blank = false;
            for level in &mut self.levels {
                level.lit = None;
            }
        }
    }

    /// The rows that the pointer is on, when the program has to hear of them.
    pub fn pointed(&mut self) -> Option<Vec<usize>> {
        let rows: Vec<_> = self.levels.iter().map_while(|level| level.cursor).collect();
        if self.told.as_ref() == Some(&rows) {
            return None;
        }
        self.told = Some(rows.clone());
        if self.lit.as_ref() == Some(&rows) && !self.blank {
            self.ring = false;
            return None;
        }
        Some(rows)
    }

    /// Changes with the entries.
    pub fn signature(&self) -> u64 {
        self.signature
    }

    pub fn close(&mut self) {
        *self = Self {
            pointer: self.pointer,
            // The view is also built anew while a finger rests.
            hold: self.hold,
            anchor: self.anchor,
            at_ticked: self.at_ticked,
            left: self.levels.first().map_or(self.left, |level| level.cursor),
            chose: self.chose,
            closed: std::mem::take(&mut self.closed),
            ..Self::default()
        };
    }

    /// The view was built anew with these items. When they are others than before, a click that
    /// is under way counts for nothing: another entry may lie under the pointer now.
    pub fn follow<M>(&mut self, items: &[Item<M>]) {
        let now = signature(items);
        if now == self.signature {
            return;
        }
        self.signature = now;
        self.pressed = None;
        self.right = None;
        self.rest = None;
        let last = self.levels.len().saturating_sub(1);
        for at in 0..self.levels.len() {
            let Some(items) = rows(items, &self.levels, at) else {
                self.levels.truncate(at);
                break;
            };
            let level = &mut self.levels[at];
            let usable = |at: &usize| items.get(*at).and_then(Item::entry).is_some();
            level.cursor = match (level.cursor, self.keyed.take_if(|_| at == last)) {
                (Some(from), Some(who)) => found(items, from, who),
                (cursor, _) => cursor.filter(usable),
            };
            level.forget();
        }
        // The last one that is left has nothing open beside it.
        if let Some(last) = self.levels.last_mut() {
            last.open = None;
        }
    }

    /// Opens the submenu of an entry, in the place of what was open there.
    pub fn enter<M>(&mut self, at: usize, entry: usize, items: &[Item<M>]) {
        self.leave(at);
        let level = self.level(items);
        self.levels[at].cursor = Some(entry);
        self.levels[at].open = Some(entry);
        self.levels.push(level);
    }

    /// Closes everything beside this level.
    pub fn leave(&mut self, at: usize) {
        self.levels.truncate(at + 1);
        self.levels[at].open = None;
        self.pressed = None;
        self.right = None;
        self.rest = None;
    }
}

/// Where the keyboard goes on after a key of the entry that was at `from`: with it, wherever it is now,
/// or, when it is gone, on the one in its place or else the last one before.
fn found<M>(items: &[Item<M>], from: usize, who: u64) -> Option<usize> {
    let entries = || {
        let entries = items.iter().enumerate();
        entries.filter_map(|(at, item)| Some((at, item.entry()?)))
    };
    let same = entries().filter(|(_, entry)| entry.who() == who);
    let same = same.min_by_key(|(at, _)| at.abs_diff(from));
    let next = || entries().find(|(at, _)| *at >= from);
    let last = || entries().last();
    same.or_else(next).or_else(last).map(|(at, _)| at)
}

/// The entries whose submenus the program has open, one inside the other.
fn wanted<M>(mut items: &[Item<M>]) -> Vec<usize> {
    let mut path = Vec::new();
    loop {
        let mut entries = items.iter().map(Item::entry);
        let is_open = |entry: &Entry<M>| entry.expanded.as_ref().is_some_and(|told| told.0);
        let found = entries
            .position(|entry| entry.is_some_and(|entry| is_open(entry) && entry.opens().is_some()));
        let Some(row) = found else { return path };
        items = items[row].entry().and_then(Entry::opens).unwrap_or(&[]);
        path.push(row);
    }
}

/// The rows on a way that the program says with the places in its own lists. It ends where nothing can be
/// chosen, and then it also says whether that is in the submenu of the last row.
fn along<M>(mut items: &[Item<M>], way: &[usize]) -> (Vec<usize>, bool) {
    let mut rows = Vec::new();
    for (at, nth) in way.iter().enumerate() {
        let found = items.iter().enumerate().find_map(|(row, item)| {
            let entry = item.entry().filter(|entry| entry.nth == *nth)?;
            Some((row, entry))
        });
        let Some((row, entry)) = found else { break };
        if at + 1 < way.len() {
            let Some(inside) = entry.opens() else { break };
            items = inside;
        }
        rows.push(row);
    }
    let blank = !rows.is_empty() && rows.len() < way.len();
    (rows, blank)
}

/// The same way as the program says it.
pub(super) fn way<M>(mut items: &[Item<M>], rows: &[usize]) -> Vec<usize> {
    let mut way = Vec::new();
    for row in rows {
        let Some(entry) = items.get(*row).and_then(Item::entry) else {
            break;
        };
        way.push(entry.nth);
        items = entry.opens().unwrap_or(&[]);
    }
    way
}

/// The rows of a level.
pub(super) fn rows<'a, M>(
    items: &'a [Item<M>],
    levels: &[Level],
    at: usize,
) -> Option<&'a [Item<M>]> {
    levels[..at].iter().try_fold(items, |items, level| {
        items.get(level.open?)?.entry().and_then(Entry::opens)
    })
}
