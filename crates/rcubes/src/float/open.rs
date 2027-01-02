//! An open menu with its submenus, above everything else.

mod draw;
mod reason;

use std::borrow::Cow;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::text::{self, LineHeight, Shaping};
use iced_core::time::Instant;
use iced_core::widget::{Operation, Tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Overlay, Pixels, Point, Rectangle, Shell, Size, Theme, Vector,
    layout, mouse, renderer, touch, window,
};
use iced_widget::scrollable;

use super::item::{Does, round};
use super::keys::{Below, Step, below_field, ends, next, step};
use super::menu::Field;
use super::paint::Set;
use super::place::{self, GAP, Side, beside};
use super::state::{Drag, State, Stood, rows, way};
use super::{Entry, Item, REACH, is_press, paint, seek};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::focus::{PAUSE, pressed};
use crate::icon::{Glyph, Pictures};
use crate::list::{Extent, Hit};
use crate::look::{self, Bar, BarStatus, ICED_NOTCH, Letters, Paint};
use crate::search::Query;
use crate::shortcut::{Chord, caps};
use crate::text::Size as TextSize;
use crate::theme::space;

/// Opens a submenu. A sign of the text, because the icons have no arrow of this kind.
const ARROW: &str = "\u{203a}";

/// How a menu looks and what it says that it is.
#[derive(Debug, Clone)]
pub(crate) struct Shape<'b> {
    pub label: &'b str,
    pub look: &'b look::Menu,
    /// At least as wide as its control.
    pub wide: bool,
    /// Stays below the rows of the first menu.
    pub foot: Option<&'b Foot>,
    /// Room for this many entries, before it scrolls.
    pub most: Option<f32>,
    /// It stands at a field that keeps the focus and the letters.
    pub typed: Option<Typed<'b>>,
    pub roles: (Role, Role),
    /// The gap to its control and how near it comes to the edge of the window, when they are not the usual.
    pub stands: Option<(f32, f32)>,
    /// Submenus open in place.
    pub in_place: bool,
    /// A click and Space also send the value that is chosen already, because the control may show it
    /// in another way.
    pub again: bool,
}

/// Words that stay below the rows, with a sign before them.
#[derive(Debug, Clone, Default)]
pub(crate) struct Foot {
    pub words: String,
    pub sign: Option<Glyph>,
}

/// How a list goes with the field above it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Typed<'b> {
    /// Between both.
    pub gap: f32,
    /// The list scrolls from this height on.
    pub highest: f32,
    /// It always has that height.
    pub fixed: bool,
    /// As in iced: Tab goes on in the list, else it closes it and goes on in the window, and the
    /// list stands where there is more room.
    pub iced: bool,
    /// A text of one's own counts, so Enter belongs to the field.
    pub own: bool,
    /// What was typed is marked in the rows.
    pub marks: Option<&'b Query>,
    /// Nothing is typed, so Home and End are free for the list.
    pub blank: bool,
    /// All rows have one height. Without headings they do, and thousands are placed at once.
    pub even: bool,
    /// How large the pictures before the words are, where there are any.
    pub picture: Option<Size>,
    /// The bar that the program has, else there is the mark of a menu.
    pub bar: Option<&'b (Bar, Paint<BarStatus, scrollable::Rail>)>,
}

pub(crate) struct Open<'b, Message> {
    /// Where it stands, in the window.
    pub face: Rectangle,
    pub items: &'b [Item<Message>],
    pub state: &'b mut State,
    pub on_close: Option<&'b Message>,
    /// The menu stands at a field that keeps the keyboard.
    pub field: Option<&'b Field<Message>>,
    pub shape: Shape<'b>,
}

/// The level and the row of an entry, and what to say when its submenu closes and opens.
pub(super) type Told<Message> = (usize, usize, [Message; 2]);

/// The room that marks and icons take, so that all words begin at one edge.
fn lead<M>(items: &[Item<M>], icon: f32, picture: f32, ticks: bool) -> f32 {
    let signs = items.iter().map(|item| match item {
        Item::Entry(entry) => {
            let pictured = entry.icon.is_some()
                || entry.more().swatch.is_some()
                || entry.more().picture.is_some();
            let tick = ticks && (entry.checked.is_some() || entry.more().acts);
            (if tick { icon } else { 0.0 }) + if pictured { picture } else { 0.0 }
        }
        _ => 0.0,
    });
    signs.fold(0.0, f32::max)
}

/// Whether a key takes what the field above leads to.
fn takes(event: &Event) -> bool {
    matches!(event, Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(Named::Enter | Named::Tab),
        modifiers,
        repeat: false,
        ..
    }) if modifiers.is_empty())
}

impl<Message: Clone> Open<'_, Message> {
    fn rows(&self, at: usize) -> &[Item<Message>] {
        rows(self.items, &self.state.levels, at).unwrap_or(&[])
    }

    /// The part of a menu in which its rows show.
    fn inner(&self, at: usize, menu: Rectangle) -> Rectangle {
        let inner = menu.shrink(self.shape.look.padding);
        Rectangle {
            height: (inner.height - self.foot(at)).max(0.0),
            ..inner
        }
    }

    /// The words below the rows of a level, while there is room for them.
    fn footed(&self, at: usize) -> Option<&Foot> {
        self.shape.foot.filter(|_| at == 0 && !self.state.low)
    }

    /// Whether the foot would leave less than one row to see. The rows go first then.
    fn is_low(&self, window: Size) -> bool {
        let (_, edge) = self.shape.stands.unwrap_or((GAP, GAP));
        let gap = self.shape.typed.map_or(GAP, |typed| typed.gap);
        let tall = Size::new(0.0, f32::INFINITY);
        let room = place::at_edge(self.face, tall, window, (Side::Below, gap), false, edge).height;
        let rows = room.min(self.shape.look.highest) - 2.0 * self.shape.look.padding - self.foot(0);
        rows < self.line(self.state.size).min(self.top(0, usize::MAX))
    }

    /// How high the foot of a level is.
    fn foot(&self, at: usize) -> f32 {
        if self.footed(at).is_none() {
            return 0.0;
        }
        let look = self.shape.look;
        let words = LineHeight::default().to_absolute(self.foot_size()).0;
        // The line above it lies in it.
        look.foot.0.unwrap_or(look.row).max(words.ceil() + 1.0)
    }

    /// Below the rows, inside of the edge.
    fn foot_place(&self, at: usize, menu: Rectangle) -> Rectangle {
        let inner = self.inner(at, menu);
        Rectangle {
            y: inner.y + inner.height,
            height: self.foot(at),
            ..inner
        }
    }

    fn foot_words(&self, at: usize) -> Option<&str> {
        self.footed(at).map(|foot| foot.words.as_str())
    }

    fn foot_size(&self) -> Pixels {
        let usual = || TextSize::Note.of(self.state.size);
        self.shape.look.foot.1.unwrap_or_else(usual)
    }

    /// The room of the sign in the foot, with the gap behind it.
    fn foot_sign(&self) -> f32 {
        let sign = self.shape.foot.and_then(|foot| foot.sign);
        sign.map_or(0.0, |_| self.icon().0 + self.shape.look.icon.1)
    }

    fn lead(&self, items: &[Item<Message>]) -> f32 {
        let look = self.shape.look;
        let gap = look.icon.1;
        let picture = self.picture(items).width + gap;
        lead(items, self.icon().0 + gap, picture, look.ticks)
    }

    /// How large the pictures before the words of a level are, or the icons in their place.
    fn picture(&self, items: &[Item<Message>]) -> Size {
        let own = self.shape.typed.and_then(|typed| typed.picture);
        let has_any = || {
            (items.iter())
                .any(|item| matches!(item, Item::Entry(one) if one.more().picture.is_some()))
        };
        let own = own.or_else(|| self.shape.look.pictures.filter(|_| has_any()));
        own.unwrap_or_else(|| Size::new(self.icon().0, self.icon().0))
    }

    /// How large ticks and icons are.
    fn icon(&self) -> Pixels {
        self.shape.look.icon.0.unwrap_or(self.state.size)
    }

    /// How the words of a row are set.
    fn set(&self, heading: bool, font: Font) -> Set<Font> {
        let look = self.shape.look;
        let (size, own) = if heading { look.heading } else { (None, None) };
        let font = own.or(look.font).unwrap_or(font);
        (size.unwrap_or(self.state.size), font, look.shaping)
    }

    /// The keys of an entry, or the arrow of one that opens a submenu.
    fn keys<'e>(&self, entry: &'e Entry<Message>, words: Set<Font>) -> (Cow<'e, str>, Set<Font>) {
        if let Some(open) = entry.fold() {
            let look = self.shape.look;
            let sign = if open { look.folds.1 } else { look.folds.0 };
            let set = (self.icon(), sign.font, look.shaping);
            return (sign.code.to_string().into(), set);
        }
        if entry.opens().is_some() {
            let look = self.shape.look;
            return match look.deeper {
                Some(sign) => {
                    let set = (self.icon(), sign.font, look.shaping);
                    (sign.code.to_string().into(), set)
                }
                None => (ARROW.into(), words),
            };
        }
        if let Some(detail) = entry.at_edge() {
            return (detail.into(), words);
        }
        let look = self.shape.look;
        let own = if look.drawn_keys {
            TextSize::Note.of(words.0)
        } else {
            words.0
        };
        let size = look.keys_text.unwrap_or(own);
        (entry.shortcut.as_str().into(), (size, words.1, words.2))
    }

    /// How the words of an entry are set, which may have a font and a size of their own.
    fn own(entry: &Entry<Message>, words: Set<Font>) -> Set<Font> {
        match entry.more().font {
            // A sign that the font does not have comes from another one then.
            Some((font, size)) => (size.unwrap_or(words.0), font, Shaping::Advanced),
            None => words,
        }
    }

    /// How wide the keys of an entry and its sign are, with the gap between both.
    fn behind<R: text::Renderer<Font = Font>>(
        &self,
        entry: &Entry<Message>,
        words: Set<Font>,
    ) -> f32 {
        let (keys, set) = self.keys(entry, words);
        let keys = if self.shape.look.drawn_keys && !entry.leads() && entry.at_edge().is_none() {
            caps::width::<R>(&keys, set)
        } else {
            paint::width::<R>(&keys, set)
        };
        if entry.more().sign.is_none() {
            return keys;
        }
        let gap = if keys > 0.0 {
            self.shape.look.icon.1
        } else {
            0.0
        };
        keys + gap + self.icon().0
    }

    /// How far the words of an entry are moved in that stands in a submenu which opened in place.
    fn indent<R: text::Renderer<Font = Font>>(entry: &Entry<Message>, words: Set<Font>) -> f32 {
        paint::width::<R>(
            &"\u{2003}".repeat(entry.more().depth + entry.more().inward),
            words,
        )
    }

    /// How wide the paler words behind an entry are, with the gap before them.
    fn detail<R: text::Renderer<Font = Font>>(
        &self,
        entry: &Entry<Message>,
        words: Set<Font>,
    ) -> f32 {
        match &*entry.more().detail {
            "" => 0.0,
            _ if entry.at_edge().is_some() => 0.0,
            detail => self.shape.look.icon.1 + paint::width::<R>(detail, words),
        }
    }

    /// What a key does with the entry that the keyboard is on, when the program has given it one.
    fn own_key(&self, event: &Event) -> Option<(u64, Message)> {
        let Event::Keyboard(event) = event else {
            return None;
        };
        let last = self.state.levels.len() - 1;
        let row = self.state.levels[last].cursor?;
        let entry = self.rows(last).get(row)?.entry()?;
        if entry.keys.is_empty() {
            return None;
        }
        let chord = Chord::of(event)?;
        // Not by its place on the keyboard: a program writes the chord as a text.
        let same = |own: &Chord| {
            (own.key(), own.ctrl, own.shift, own.alt)
                == (chord.key(), chord.ctrl, chord.shift, chord.alt)
        };
        let mut keys = entry.keys.iter();
        let found = keys.find(|(own, _)| same(own));
        found.map(|(_, message)| (entry.who(), message.clone()))
    }

    /// What the right button does with an entry.
    fn right(&self, at: usize, row: usize) -> Option<&Message> {
        self.rows(at).get(row)?.entry()?.right.as_deref()
    }

    /// How high a row with words of this size is.
    fn line(&self, size: Pixels) -> f32 {
        let words = LineHeight::default().to_absolute(size).0;
        self.shape.look.row.max(words.ceil())
    }

    /// The same with room for its picture, which does not touch the one of the next row.
    fn pictured(&self, size: Pixels, entry: Option<&Entry<Message>>) -> f32 {
        let own = self.shape.typed.and_then(|typed| typed.picture);
        let has_one = entry.is_some_and(|entry| entry.more().picture.is_some());
        let own = own.or(self.shape.look.pictures.filter(|_| has_one));
        let picture = own.map_or(0.0, |own| own.height + space::TINY);
        self.line(size).max(picture)
    }

    /// How high a row of a level is.
    fn height(&self, at: usize, row: usize, item: &Item<Message>) -> f32 {
        match item {
            Item::Line => self.shape.look.line.0,
            Item::Heading(_) => match self.shape.look.heading_height {
                Some(height) => {
                    let size = self.shape.look.heading.0.unwrap_or(self.state.size);
                    height.max(LineHeight::default().to_absolute(size).0.ceil())
                }
                None => self.line(self.state.size),
            },
            Item::Entry(entry) => {
                let size = entry.more().font.and_then(|(_, size)| size);
                self.pictured(size.unwrap_or(self.state.size), Some(entry))
                    + self.state.levels[at].reason(row)
            }
        }
    }

    /// Where a row begins, from the first one.
    fn top(&self, at: usize, row: usize) -> f32 {
        let rows = self.rows(at);
        if self.shape.typed.is_some_and(|typed| typed.even) {
            // Many, and each as high as the first one.
            let one = rows.first().map_or(0.0, |item| self.height(at, 0, item));
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_precision_loss,
                reason = "a window is not that high"
            )]
            return (f64::from(one) * row.min(rows.len()) as f64) as f32;
        }
        let above = rows.iter().enumerate().take(row);
        // Summed up in f32, the rows of a long list would drift from their places.
        #[expect(clippy::cast_possible_truncation, reason = "a window is not that high")]
        let top = above
            .map(|(row, item)| f64::from(self.height(at, row, item)))
            .sum::<f64>() as f32;
        top
    }

    /// The track of the scroll bar and where the list stands, while there is more than fits.
    fn bar(&self, at: usize, menu: Rectangle) -> Option<(Rectangle, Extent)> {
        let (bar, _) = self.shape.typed?.bar?;
        let track = Rectangle {
            x: menu.x + menu.width - bar.right - bar.width,
            y: menu.y + bar.ends,
            width: bar.width,
            height: menu.height - 2.0 * bar.ends,
        };
        let page = f64::from(self.inner(at, menu).height);
        let extent = Extent {
            offset: f64::from(self.state.levels[at].offset),
            page,
            total: page + f64::from(self.farthest(at, menu)),
            step: 0.0,
            least: bar.least,
        };
        extent.scrolls().then_some((track, extent))
    }

    /// What the bar covers of the rows. They go on below it, as in iced.
    fn covered(&self, at: usize, menu: Rectangle) -> f32 {
        let inner = self.inner(at, menu);
        let bar = self.bar(at, menu);
        bar.map_or(0.0, |(track, _)| (inner.x + inner.width - track.x).max(0.0))
    }

    /// All rows with their places in the window, one after the other.
    fn places(&self, at: usize, menu: Rectangle) -> impl Iterator<Item = (usize, Rectangle)> {
        let inner = self.inner(at, menu);
        let first = inner.y - self.state.levels[at].offset;
        let mut above = 0.0_f64;
        self.rows(at).iter().enumerate().map(move |(row, item)| {
            let height = self.height(at, row, item);
            #[expect(clippy::cast_possible_truncation, reason = "a window is not that high")]
            let corner = Point::new(inner.x, first + above as f32);
            above += f64::from(height);
            (row, Rectangle::new(corner, Size::new(inner.width, height)))
        })
    }

    /// The place of a row in the window, also when it is scrolled out of sight.
    fn place(&self, at: usize, menu: Rectangle, row: usize) -> Rectangle {
        let inner = self.inner(at, menu);
        let y = inner.y + self.top(at, row) - self.state.levels[at].offset;
        let item = self.rows(at).get(row);
        let height = item.map_or(0.0, |item| self.height(at, row, item));
        Rectangle::new(Point::new(inner.x, y), Size::new(inner.width, height))
    }

    fn farthest(&self, at: usize, menu: Rectangle) -> f32 {
        (self.top(at, usize::MAX) - self.inner(at, menu).height).max(0.0)
    }

    /// The entry under a point that can be used, and its level. The menu on top counts.
    fn under(&self, layout: Layout<'_>, point: Point) -> Option<(usize, Option<usize>)> {
        let menus: Vec<_> = layout.children().map(|menu| menu.bounds()).collect();
        let at = menus.iter().rposition(|menu| menu.contains(point))?;
        let inside = self.inner(at, menus[at]).contains(point);
        let hit =
            |(_, place): &(usize, Rectangle)| (place.y..place.y + place.height).contains(&point.y);
        let items = self.rows(at);
        let row = self.places(at, menus[at]).filter(|_| inside).find(hit);
        let row = row.map(|(row, _)| row);
        Some((at, row.filter(|row| items[*row].entry().is_some())))
    }

    /// Scrolls until the row of the cursor is in sight.
    fn reveal(&mut self, at: usize, menu: Rectangle) {
        let level = &self.state.levels[at];
        let row = match &self.state.lit {
            Some(_) => level.lit,
            None => level.cursor.or(level.near),
        };
        let Some(row) = row else {
            return;
        };
        let room = self.inner(at, menu).height;
        let top = self.top(at, row);
        let bottom = self.top(at, row + 1);
        // The first entry also shows the heading above it, and in a list with groups each first one does.
        let first = next(self.rows(at), None, false) == Some(row);
        let grouped = self.shape.typed.is_some()
            && row > 0
            && matches!(self.rows(at)[row - 1], Item::Heading(_));
        let top = if first {
            0.0
        } else if grouped {
            self.top(at, row - 1)
        } else {
            top
        };
        let farthest = self.farthest(at, menu);
        let middle = self.state.middle && !first;
        let offset = &mut self.state.levels[at].offset;
        let is_out = top < *offset || bottom > *offset + room;
        let to = if middle && is_out {
            f32::midpoint(top, bottom - room)
        } else {
            offset.max(bottom - room).min(top)
        };
        *offset = to.clamp(0.0, farthest);
    }

    fn close(&mut self, shell: &mut Shell<'_, Message>) {
        self.state.close();
        if let Some(message) = self.on_close {
            shell.publish(message.clone());
        }
        changed(shell);
    }

    /// Whether the arrow to this side leads out of the menus: back from the first one, or on from an entry
    /// that opens nothing.
    pub(crate) fn leads_out(&self, back: bool) -> bool {
        let last = self.state.levels.len() - 1;
        let row = self.state.levels[last].cursor;
        if back {
            return last == 0 && self.fold(row).is_none();
        }
        let entry = row.and_then(|row| self.rows(last).get(row)?.entry());
        entry.is_none_or(|entry| entry.opens().is_none() && entry.fold() != Some(false))
    }

    /// The submenu open in place that this row stands in, or that it opened.
    fn fold(&self, row: Option<usize>) -> Option<usize> {
        let row = row.filter(|_| self.shape.in_place)?;
        let entry = self.items.get(row)?.entry()?;
        if entry.fold() == Some(true) {
            Some(row)
        } else {
            round(self.items, row)
        }
    }

    /// The innermost submenu that is open in place.
    fn innermost(&self) -> Option<usize> {
        let open = |item: &Item<Message>| item.entry().is_some_and(|it| it.fold() == Some(true));
        self.items.iter().rposition(open)
    }

    /// The key may have closed it.
    fn note(&mut self, event: &Event) {
        if !self.state.open {
            self.state.closed.note(event);
        }
    }

    /// An entry was chosen. With `again` it is sent also when it is chosen already.
    fn run(&mut self, at: usize, row: usize, again: bool, shell: &mut Shell<'_, Message>) {
        let Some(entry) = self.rows(at).get(row).and_then(Item::entry) else {
            return;
        };
        match &entry.does {
            Does::Nothing => {}
            Does::Open(_) => {
                self.open(at, row);
                changed(shell);
            }
            Does::Fold(_) => {
                self.state.folds = Some(row);
                changed(shell);
            }
            Does::Send(message) if entry.stays => {
                shell.publish(message.clone());
                shell.request_redraw();
            }
            Does::Send(message) => {
                // The value that is chosen already stays, and nobody hears of it.
                let same = (self.shape.look.ticked_stays || self.shape.roles.0 == Role::List)
                    && entry.checked == Some(true)
                    && !(self.shape.again && again);
                let message = message.clone();
                self.state.chose = true;
                self.close(shell);
                if !same {
                    shell.publish(message);
                }
            }
        }
    }

    /// Opens the submenu of an entry that has one and is not open yet.
    fn open(&mut self, at: usize, row: usize) {
        let levels = &self.state.levels;
        let entry = rows(self.items, levels, at).and_then(|items| items.get(row)?.entry());
        if let Some(items) = entry.and_then(super::Entry::opens)
            && levels[at].open != Some(row)
        {
            self.state.enter(at, row, items);
        }
    }

    fn key(
        &mut self,
        (event, step): (&Event, Step),
        layout: Layout<'_>,
        shell: &mut Shell<'_, Message>,
    ) {
        let at = self.state.levels.len() - 1;
        self.state.rest = None;
        self.state.pointer = false;
        match step {
            Step::Stay(row) => {
                let level = &mut self.state.levels[at];
                level.kept = level.kept.filter(|_| level.cursor == row);
                self.state.by_typing &= level.cursor == row;
                level.cursor = row;
                self.reveal(at, layout.child(at).bounds());
            }
            Step::Run(row) => {
                self.state.levels[at].kept = None;
                self.run(at, row, is_key(event, &[Named::Space]), shell);
            }
            Step::Back if at > 0 => {
                self.state.leave(at - 1);
                changed(shell);
            }
            Step::Back => {
                self.state.folds = self.fold(self.state.levels[at].cursor);
                if self.state.folds.is_some() {
                    changed(shell);
                }
            }
            Step::Close if is_key(event, &[Named::Escape]) && self.innermost().is_some() => {
                self.state.folds = self.innermost();
                changed(shell);
            }
            Step::Close => self.close(shell),
        }
        shell.request_redraw();
    }

    /// The entries whose submenu is open and of which the program wants to hear, with their messages.
    pub(super) fn told(&self) -> Vec<Told<Message>> {
        let levels = self.state.levels.iter().enumerate();
        let told = levels.filter_map(|(at, level)| {
            let row = level.open?;
            let entry = self.rows(at).get(row)?.entry()?;
            let (_, says) = &**entry.expanded.as_ref()?;
            Some((at, row, says.clone()))
        });
        told.collect()
    }

    /// The pointer moved, or the rows below it did.
    fn hover(&mut self, over: (usize, Option<usize>), shell: &mut Shell<'_, Message>) {
        let (at, row) = over;
        let levels = &mut self.state.levels;
        let mut moved = !std::mem::replace(&mut self.state.pointer, true);
        for (level, state) in levels.iter_mut().enumerate() {
            let stays = state.cursor.filter(|_| self.shape.look.lit_stays);
            let lit = match level.cmp(&at) {
                std::cmp::Ordering::Less => state.open,
                std::cmp::Ordering::Equal => row.or(state.open).or(stays),
                std::cmp::Ordering::Greater => None,
            };
            if std::mem::replace(&mut state.cursor, lit) != lit {
                state.kept = None;
                moved = true;
            }
        }
        let open = levels[at].open;
        let waits = row.filter(|row| {
            let opens = |entry: &super::Entry<Message>| entry.opens().is_some();
            let entry = self.rows(at)[*row].entry();
            Some(*row) != open && (open.is_some() || entry.is_some_and(opens))
        });
        let rest = self.state.rest.map(|(at, row, _)| (at, row));
        if rest != waits.map(|row| (at, row)) {
            self.state.rest = waits.map(|row| (at, row, None));
            moved |= waits.is_some();
        }
        if moved {
            shell.request_redraw();
        }
    }

    /// Looks with every frame how long the pointer has rested.
    fn look(&mut self, now: Instant, shell: &mut Shell<'_, Message>) {
        let Some((at, row, since)) = self.state.rest else {
            return;
        };
        let since = since.unwrap_or(now);
        self.state.rest = Some((at, row, Some(since)));
        let rest = self.shape.look.rest;
        if now < since + rest {
            shell.request_redraw_at(since + rest);
            return;
        }
        self.state.leave(at);
        self.open(at, row);
        // This frame is drawn anew, so there is no need for another one.
        shell.invalidate_layout();
    }
}

impl<Message: Clone> Open<'_, Message> {
    /// Scrolls a level by so much, down when it is below 0. Says whether anything moved.
    fn scroll(&mut self, at: usize, menu: Rectangle, by: f32) -> bool {
        let farthest = self.farthest(at, menu);
        let offset = &mut self.state.levels[at].offset;
        let to = (*offset - by).clamp(0.0, farthest);
        let moved = (std::mem::replace(offset, to) - to).abs() > f32::EPSILON;
        if moved {
            // What went down there is somewhere else now.
            self.state.pressed = None;
            self.state.right = None;
        }
        moved
    }

    /// The bar has the pointer. Says whether the event is done with.
    fn grip(
        &mut self,
        event: &Event,
        menu: Rectangle,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let Some((track, extent)) = self.bar(0, menu) else {
            self.state.grip = None;
            return false;
        };
        let over = cursor.is_over(track);
        let held = self.state.grip.map(|(by, _)| by);
        let left = mouse::Button::Left;
        let y = |at: Point| at.y - track.y;
        let place = match event {
            Event::Mouse(mouse::Event::ButtonPressed(button)) if *button == left && over => {
                (cursor.position().map(y), None)
            }
            Event::Touch(touch::Event::FingerPressed { id, position })
                if track.contains(*position) =>
            {
                (Some(y(*position)), Some(*id))
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if std::mem::replace(&mut self.state.over_bar, over) != over {
                    shell.request_redraw();
                }
                if held != Some(None) {
                    // The row that was chosen stays while the pointer goes to the bar.
                    return over;
                }
                (cursor.position().map(y), None)
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) if held == Some(Some(*id)) => {
                (Some(y(*position)), Some(*id))
            }
            Event::Mouse(mouse::Event::ButtonReleased(button))
                if *button == left && held == Some(None) =>
            {
                (None, None)
            }
            Event::Touch(
                touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
            ) if held == Some(Some(*id)) => (None, None),
            // Another finger waits until the bar is free.
            Event::Touch(_) => return held.is_some(),
            _ => return false,
        };
        let (Some(y), by) = place else {
            self.state.grip = None;
            shell.request_redraw();
            return true;
        };
        let (_, on) = *self.state.grip.get_or_insert_with(|| {
            let on = match extent.hit(track.height, y) {
                Hit::Thumb(on) => on,
                // It comes there.
                Hit::Above | Hit::Below => extent.thumb(track.height).1 / 2.0,
            };
            (by, on)
        });
        #[expect(clippy::cast_possible_truncation, reason = "a window is not that high")]
        let to = extent.offset_at(track.height, y - on) as f32;
        self.state.levels[0].offset = to;
        self.state.pressed = None;
        self.state.right = None;
        changed(shell);
        true
    }

    /// A finger moved. The rows of a menu that is too long follow it.
    fn drag(
        &mut self,
        finger: touch::Finger,
        to: Point,
        layout: Layout<'_>,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(mut drag) = self.state.drag.filter(|drag| drag.finger == finger) else {
            return;
        };
        let Some(menu) = layout.children().nth(drag.level) else {
            self.state.drag = None;
            return;
        };
        let menu = menu.bounds();
        if !drag.scrolls
            && (drag.last.distance(to) <= REACH || self.farthest(drag.level, menu) <= 0.0)
        {
            return;
        }
        drag.scrolls = true;
        // Also at the end of the way, where nothing moves any more.
        self.state.pressed = None;
        self.state.right = None;
        if self.scroll(drag.level, menu, to.y - drag.last.y) {
            changed(shell);
        }
        drag.last = to;
        self.state.drag = Some(drag);
    }

    /// Does what an event means for the menus.
    fn hear(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        let last = self.state.levels.len() - 1;
        let turned = self.state.turned.swallows(event);
        self.state.down.follow(event);
        let level = &self.state.levels[last];
        let look = self.shape.look;
        let initials = look.letters == Letters::Never;
        if (self.shape.typed.is_some() || self.field.is_some())
            && is_repeat(event)
            && is_key(event, &[Named::Escape])
        {
            // It closed the menu of the field and is still held.
            shell.capture_event();
            return;
        }
        if let Some(typed) = self.shape.typed {
            let menu = layout.child(last).bounds();
            // Counts are small, and a cast of f32 ends at the limits.
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a small number of rows"
            )]
            let page =
                (self.inner(last, menu).height / self.pictured(self.state.size, None)) as usize;
            let (rows, blank) = (self.rows(last), typed.blank && !typed.own && !typed.iced);
            let step = below_field(rows, level.cursor, event, page, typed.iced);
            let step = step.or_else(|| ends(rows, event).filter(|_| blank).map(Below::Step));
            if self.state.behind && !typed.own && is_key(event, &[Named::Enter]) {
                // Nobody has seen yet what this would take. The next Enter does it.
                shell.capture_event();
                return;
            }
            match step.filter(|_| !(typed.own && is_key(event, &[Named::Enter]))) {
                Some(Below::Step(step)) => {
                    self.state.by_typing = false;
                    self.key((event, step), layout, shell);
                    self.note(event);
                    shell.capture_event();
                    return;
                }
                Some(Below::Leave) => {
                    self.close(shell);
                    return;
                }
                None => {
                    use keyboard::Event::KeyPressed;
                    self.state.behind |= matches!(event, Event::Keyboard(KeyPressed { .. }));
                }
            }
            if is_press(event) && cursor.is_over(self.face) {
                // The caret of the field goes there.
                return;
            }
        } else if let Some(field) = self.field {
            let on = level.cursor;
            let submit = field.on_submit.clone().filter(|_| self.state.by_typing);
            if turned && takes(event) {
                shell.capture_event();
                return;
            }
            if takes(event) && (submit.is_some() || on.is_some()) {
                match (submit, on) {
                    (Some(message), _) => {
                        self.close(shell);
                        shell.publish(message);
                    }
                    (None, Some(row)) => self.run(last, row, false, shell),
                    (None, None) => {}
                }
                self.note(event);
                shell.capture_event();
                return;
            }
            let row = self.line(self.state.size);
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a small number of rows"
            )]
            let page = (self.inner(last, layout.child(last).bounds()).height / row) as usize;
            match below_field(self.rows(last), on, event, page, false) {
                Some(Below::Step(step)) => {
                    self.state.by_typing = false;
                    self.key((event, step), layout, shell);
                    self.note(event);
                    shell.capture_event();
                    return;
                }
                Some(Below::Leave) => {
                    self.close(shell);
                    return;
                }
                None => {}
            }
            if is_press(event) && cursor.is_over(self.face) {
                // The caret of the field goes there, or its arrow closes this.
                return;
            }
        } else if let Some((who, message)) = self.own_key(event).filter(|_| look.keyboard) {
            // Whatever the program does with the entry, the keyboard is led by hand from here.
            self.state.by_typing = false;
            self.state.keyed = Some(who);
            shell.publish(message);
            shell.capture_event();
            return;
        } else if let Some(step) = step(self.rows(last), level.cursor, event, initials)
            && look.keyboard
        {
            // From nowhere the arrows go to what is in sight.
            let near = level.near.filter(|_| {
                level.cursor.is_none()
                    && step != Step::Stay(None)
                    && is_key(event, &[Named::ArrowDown, Named::ArrowUp])
            });
            let step = near.map_or(step, |near| Step::Stay(Some(near)));
            let step = match step {
                // While letters search, an entry has none, also not with Alt.
                _ if self.state.seeks && pressed(event).is_some() => Step::Stay(level.cursor),
                Step::Run(_) | Step::Back | Step::Close if turned => Step::Stay(level.cursor),
                Step::Run(row)
                    if look.ticks && level.kept == Some(row) && is_key(event, &[Named::Enter]) =>
                {
                    Step::Close
                }
                // Nothing is there to choose.
                Step::Stay(None)
                    if self.shape.in_place
                        && is_key(event, &[Named::Enter, Named::Space])
                        && !is_repeat(event) =>
                {
                    Step::Close
                }
                step => step,
            };
            self.key((event, step), layout, shell);
            self.note(event);
            shell.capture_event();
            return;
        }
        if self.shape.typed.is_some() && self.grip(event, layout.child(0).bounds(), cursor, shell) {
            shell.capture_event();
            return;
        }
        let under = |at| self.under(layout, at);
        if is_press(event) {
            let over = cursor.position().and_then(under);
            self.state.right = None;
            if *event == Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
                && let Some((level, Some(row))) = over
                && self.right(level, row).is_some()
            {
                self.state.pressed = None;
                self.state.right = Some((level, row));
                shell.capture_event();
                return;
            }
            let left = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
            let idle = !matches!(over, Some((_, Some(_)))) || *event != left;
            let is_finger = matches!(event, Event::Touch(_));
            let over = over.filter(|_| is_finger || !look.idle_closes || !idle);
            self.state.drag = match (event, over) {
                (Event::Touch(touch::Event::FingerPressed { id, position }), Some((level, _))) => {
                    Some(Drag {
                        finger: *id,
                        level,
                        last: *position,
                        scrolls: false,
                    })
                }
                _ => None,
            };
            match over {
                Some((level, Some(row))) if look.on_press && *event == left => {
                    self.state.pointer = true;
                    self.run(level, row, true, shell);
                }
                Some((level, row)) => self.state.pressed = row.map(|row| (level, row)),
                None => {
                    self.close(shell);
                    let right = mouse::Event::ButtonPressed(mouse::Button::Right);
                    if look.right_passes && *event == Event::Mouse(right) {
                        // It goes on to what lies below, which may open its own menu there.
                        return;
                    }
                }
            }
            shell.capture_event();
            return;
        }
        match event {
            Event::Window(window::Event::RedrawRequested(now)) => self.look(*now, shell),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right))
                if self.state.right.is_some() =>
            {
                let over = cursor.position().and_then(under);
                if let Some((level, row)) = self.state.right.take()
                    && over == Some((level, Some(row)))
                    && let Some(message) = self.right(level, row).cloned()
                {
                    self.state.pointer = true;
                    shell.publish(message);
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(_))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                let over = cursor.position().and_then(under);
                self.state.drag = None;
                if let Some((level, row)) = self.state.pressed.take()
                    && over == Some((level, Some(row)))
                {
                    self.state.pointer = true;
                    self.run(level, row, true, shell);
                    shell.capture_event();
                }
            }
            Event::Touch(touch::Event::FingerLost { .. }) => {
                self.state.pressed = None;
                self.state.right = None;
                self.state.drag = None;
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) => {
                self.drag(*id, *position, layout, shell);
                // Nothing below follows it, also not the finger that opened the menu by resting.
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(over) = cursor.position().and_then(under) {
                    self.hover(over, shell);
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                if let Some((level, _)) = cursor.position().and_then(under) {
                    let iced = self.shape.typed.is_some_and(|typed| typed.bar.is_some());
                    let notch = if iced { ICED_NOTCH } else { 2.0 * look.row };
                    let by = match delta {
                        mouse::ScrollDelta::Lines { y, .. } => y * notch,
                        mouse::ScrollDelta::Pixels { y, .. } => *y,
                    };
                    if self.scroll(level, layout.child(level).bounds(), by) {
                        let at = cursor.position().and_then(|at| self.under(layout, at));
                        if let Some(over) = at {
                            self.hover(over, shell);
                        }
                        changed(shell);
                    }
                }
                shell.capture_event();
            }
            _ => {}
        }
    }
}

impl<Message: Clone> Open<'_, Message> {
    /// Does what an event means, and says which submenus closed and opened.
    pub(crate) fn listen(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        let early = |since| crate::clock::now() - since < PAUSE;
        if is_press(event) && self.state.asked.is_some_and(early) {
            // The second click of a double click would answer a question that nobody has read.
            shell.capture_event();
            return;
        }
        let before = self.told();
        self.hear(event, layout, cursor, shell);
        self.tell(&before, shell);
    }

    /// The entries whose submenus are open.
    fn opened(&self) -> Vec<usize> {
        let levels = self.state.levels.iter();
        levels.map_while(|level| level.open).collect()
    }

    /// Says which submenus closed and opened since then.
    pub(super) fn tell(&self, before: &[Told<Message>], shell: &mut Shell<'_, Message>) {
        if !self.state.open {
            // That it closed says all.
            return;
        }
        let now = self.told();
        let is_in = |all: &[Told<Message>], one: &Told<Message>| {
            all.iter().any(|(at, row, _)| (*at, *row) == (one.0, one.1))
        };
        for one in before.iter().filter(|one| !is_in(&now, one)) {
            shell.publish(one.2[0].clone());
        }
        for one in now.iter().filter(|one| !is_in(before, one)) {
            shell.publish(one.2[1].clone());
        }
    }
}

pub(super) fn is_key(event: &Event, keys: &[Named]) -> bool {
    matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { key: Key::Named(key), .. }) if keys.contains(key))
}

fn is_repeat(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed { repeat: true, .. })
    )
}

pub(super) fn changed<Message>(shell: &mut Shell<'_, Message>) {
    shell.invalidate_layout();
    shell.request_redraw();
}

impl<Message, Renderer> Overlay<Message, Theme, Renderer> for Open<'_, Message>
where
    Message: Clone,
    Renderer: text::Renderer<Font = Font>,
{
    fn layout(&mut self, renderer: &Renderer, window: Size) -> layout::Node {
        let look = self.shape.look;
        let size = look.text.unwrap_or_else(|| renderer.default_size());
        if self.state.size != size {
            self.state.size = size;
            self.state.stood = None;
            for level in &mut self.state.levels {
                level.forget();
            }
        }
        self.state.low = false;
        self.state.low = self.shape.foot.is_some() && self.is_low(window);
        let mut menus: Vec<Rectangle> = Vec::new();
        let words = self.set(false, renderer.default_font());
        let heading = self.set(true, renderer.default_font());
        for at in 0..self.state.levels.len() {
            let items = rows(self.items, &self.state.levels, at).unwrap_or(&[]);
            if self.shape.typed.is_some() {
                // As wide as the field, and only what is in sight is ever measured.
                self.state.levels[at].widths.clear();
            } else if self.state.levels[at].widths.len() != items.len() {
                // Where the width is fixed, the words of a row count only when it is drawn.
                let is_fixed = look.width.0 == look.width.1;
                let widths = items.iter().map(|item| match item {
                    Item::Entry(entry) if is_fixed => {
                        (f32::INFINITY, self.behind::<Renderer>(entry, words))
                    }
                    Item::Entry(entry) => {
                        let set = Self::own(entry, words);
                        let label = paint::width::<Renderer>(&entry.label.text, set);
                        let label = label
                            + Self::indent::<Renderer>(entry, words)
                            + self.detail::<Renderer>(entry, words);
                        (label, self.behind::<Renderer>(entry, words))
                    }
                    Item::Heading(text) => (paint::width::<Renderer>(text, heading), 0.0),
                    Item::Line => (0.0, 0.0),
                });
                let widths = widths.collect();
                let wish = self.wish::<Renderer>(at, words);
                let level = &mut self.state.levels[at];
                (level.widths, level.wish) = (widths, wish);
            }
            let columns = self.columns(at);
            let least = if self.shape.wide && at == 0 {
                self.face.width
            } else {
                0.0
            };
            let (narrow, wide) = look.width;
            let width = match self.shape.typed {
                Some(_) => self.face.width,
                None => {
                    let foot = self.footed(at).map_or(0.0, |foot| {
                        let set = (self.foot_size(), words.1, words.2);
                        let words = paint::width::<Renderer>(&foot.words, set).ceil() + 1.0;
                        words + self.foot_sign() + 2.0 * (look.padding + look.sides)
                    });
                    columns
                        .width(look)
                        .max(foot)
                        .max(narrow)
                        .min(wide)
                        .max(least)
                }
            };
            // While somebody types it gets no narrower and stays on its side, or it would jump about.
            let stood = self.state.stood.filter(|stood| {
                let same = stood.window == window;
                self.state.seeks && at == 0 && same
            });
            let width = stood.map_or(width, |stood| width.max(stood.width));
            self.break_reasons::<Renderer>(
                at,
                width.min(place::room(window).width),
                &columns,
                words,
            );
            let rows = self.top(at, usize::MAX);
            let most = self
                .shape
                .most
                .map_or(f32::INFINITY, |most| most * self.line(self.state.size));
            let height = match self.shape.typed {
                Some(typed) if typed.fixed => typed.highest,
                _ => rows.min(most) + 2.0 * look.padding + self.foot(at),
            };
            let size = Size::new(
                width,
                height
                    .min(look.highest)
                    .min((self.shape.typed).map_or(f32::INFINITY, |typed| typed.highest)),
            );
            let menu = match at.checked_sub(1) {
                None if self.shape.typed.is_some_and(|typed| typed.iced) => {
                    place::roomier(self.face, size, window)
                }
                None => {
                    let gap = self.shape.typed.map_or(GAP, |typed| typed.gap);
                    let (gap, edge) = self.shape.stands.unwrap_or((gap, GAP));
                    let side = stood.map_or(Side::Below, |stood| stood.side);
                    let menu = place::at_edge(self.face, size, window, (side, gap), false, edge);
                    let side = if menu.y < self.face.y {
                        Side::Above
                    } else {
                        Side::Below
                    };
                    self.state.stood = self.state.seeks.then_some(Stood {
                        window,
                        width,
                        side,
                    });
                    menu
                }
                Some(before) => {
                    let menu = menus[before];
                    let entry = self.state.levels[before].open.unwrap_or(0);
                    let entry = self.place(before, menu, entry);
                    // Scrolled out of sight it counts as at the edge of its menu.
                    let last = (menu.y + menu.height - entry.height).max(menu.y);
                    let corner = Point::new(menu.x, entry.y.clamp(menu.y, last));
                    let face = Rectangle::new(corner, Size::new(menu.width, entry.height));
                    beside(face, size, window, look.padding)
                }
            };
            if std::mem::take(&mut self.state.levels[at].fresh) {
                self.reveal(at, menu);
            }
            let farthest = self.farthest(at, menu);
            let offset = &mut self.state.levels[at].offset;
            *offset = offset.min(farthest);
            menus.push(menu);
        }
        let node = |menu: Rectangle| layout::Node::new(menu.size()).move_to(menu.position());
        layout::Node::with_children(window, menus.into_iter().map(node).collect())
    }

    fn operate(&mut self, layout: Layout<'_>, _: &Renderer, operation: &mut dyn Operation) {
        // The window may look once more at a menu that has just closed.
        let Some(last) = self.state.levels.len().checked_sub(1) else {
            return;
        };
        for (at, menu) in layout.children().enumerate() {
            let menu = menu.bounds();
            let seeks = self.state.seeks && at == 0;
            let typed = Some(self.state.typed()).filter(|typed| seeks && !typed.is_empty());
            let info = Info {
                role: self.shape.roles.0,
                label: self.shape.label.to_owned(),
                description: self.foot_words(at).map(str::to_owned),
                state: access::State {
                    value: typed.map(str::to_owned),
                    ..access::State::default()
                },
            };
            access::report(operation, None, menu, &info, false);
            let level = &self.state.levels[at];
            let items = self.rows(at);
            let lead = self.lead(items);
            let is_entry = |item: &&Item<Message>| matches!(item, Item::Entry(_));
            let count = items.iter().filter(is_entry).count();
            let mut nth = 0;
            let mut group = None;
            for (row, place) in self.places(at, menu) {
                let item = &items[row];
                // Of thousands only those in sight, each with its number.
                let few = self.shape.typed.is_some();
                match item {
                    Item::Entry(_) => nth += 1,
                    Item::Heading(words) if few => group = Some(words.as_str()),
                    Item::Line => group = None,
                    Item::Heading(_) => {}
                }
                if few && place.intersection(&self.inner(at, menu)).is_none() {
                    continue;
                }
                let words = match item {
                    Item::Entry(entry) => {
                        let keys = Some(&entry.shortcut).filter(|keys| !keys.is_empty());
                        let why = entry.hindrance();
                        let info = Info {
                            role: self.shape.roles.1,
                            label: entry.label.text.clone(),
                            // The reason says more than the keys, which have a place of their own.
                            description: {
                                let detail = Some(&*entry.more().detail);
                                let detail = detail.filter(|words| !words.is_empty());
                                let more = why.or(keys.map(String::as_str));
                                let all: Vec<_> =
                                    [group, detail, more].into_iter().flatten().collect();
                                (!all.is_empty()).then(|| all.join("\n"))
                            },
                            state: access::State {
                                checked: entry.checked,
                                expanded: match entry.fold() {
                                    Some(open) => Some(open),
                                    None => entry.opens().map(|_| level.open == Some(row)),
                                },
                                disabled: !entry.is_enabled(),
                                keys: keys.filter(|_| why.is_some()).cloned(),
                                position: (seeks || few).then_some((nth, count)),
                                ..access::State::default()
                            },
                        };
                        // The letters still go to the field while only the pointer is on a row.
                        let away =
                            self.state.pointer && self.shape.typed.is_some_and(|typed| typed.own);
                        let here = match &self.state.lit {
                            Some(_) => self.state.ends(at, row),
                            None => at == last && level.cursor == Some(row) && !away,
                        };
                        access::report(operation, None, place, &info, here);
                        &entry.label.text
                    }
                    Item::Heading(words) => words,
                    Item::Line => continue,
                };
                let inner = self.inner(at, menu);
                if let Some(seen) = place.intersection(&inner) {
                    operation.text(None, seen, words);
                }
                let reason = match item {
                    Item::Entry(entry) => entry.hindrance().filter(|_| self.shape.look.reasons),
                    _ => None,
                };
                if let Some(reason) = reason {
                    let left = inner.x + self.shape.look.sides + lead;
                    let room = self.reason_place(at, row, left, place);
                    if let Some(seen) = room.intersection(&inner) {
                        operation.text(None, seen, reason);
                    }
                }
            }
            if let Some(words) = self.foot_words(at) {
                operation.text(None, self.foot_place(at, menu), words);
            }
        }
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        self.listen(event, layout, cursor, shell);
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
    ) -> mouse::Interaction {
        let typed =
            (self.shape.typed.is_some() || self.field.is_some()) && cursor.is_over(self.face);
        if !self.state.open || typed {
            return mouse::Interaction::None;
        }
        match cursor.position().and_then(|at| self.under(layout, at)) {
            Some((_, Some(_))) => mouse::Interaction::Pointer,
            // Also beside it, so that nothing below reacts to the pointer.
            _ => mouse::Interaction::Idle,
        }
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
    ) {
        self.draw_all(renderer, theme, layout, None);
    }
}

impl<Message: Clone> Open<'_, Message> {
    fn draw_all<'p, Renderer: text::Renderer<Font = Font> + 'p>(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        layout: Layout<'_>,
        pictures: Option<&Pictures<'p, Renderer>>,
    ) {
        for (at, menu) in layout.children().enumerate() {
            // Each in a layer of its own, because texts lie above all areas of one.
            renderer.with_layer(layout.bounds(), |renderer| {
                self.draw_level(renderer, theme, (at, menu.bounds()), pictures);
            });
        }
    }
}

/// The message for where the pointer went, when the program has the keyboard.
pub(super) type OnLit<'a, Message> = Box<dyn Fn(&[usize]) -> Message + 'a>;

/// What a menu stands at whose keyboard the program has.
pub(super) struct Control<'b, 'a, Message, Renderer> {
    pub content: &'b Element<'a, Message, Renderer>,
    pub tree: &'b Tree,
    pub place: Layout<'b>,
    pub moved: Vector,
    pub seen: Rectangle,
}

impl<Message, Renderer: iced_core::Renderer> Control<'_, '_, Message, Renderer> {
    /// Whether the pointer is where a field takes text.
    fn types(&self, cursor: mouse::Cursor, renderer: &Renderer) -> bool {
        let cursor = cursor - self.moved;
        let content = self.content.as_widget();
        cursor.is_over(self.place.bounds())
            && content.mouse_interaction(self.tree, self.place, cursor, &self.seen, renderer)
                == mouse::Interaction::Text
    }
}

/// An open menu with the pictures of the program, one in which typing searches, or one whose keyboard the
/// program has.
pub(super) struct Pictured<'b, 'a, Message, Renderer> {
    pub open: Open<'b, Message>,
    pub pictures: Option<&'b Pictures<'a, Renderer>>,
    pub on_type: Option<&'b seek::OnType<'a, Message>>,
    pub on_lit: Option<&'b OnLit<'a, Message>>,
    pub control: Option<Control<'b, 'a, Message, Renderer>>,
}

impl<'a, Message, Renderer> Overlay<Message, Theme, Renderer>
    for Pictured<'_, 'a, Message, Renderer>
where
    Message: Clone,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    fn layout(&mut self, renderer: &Renderer, window: Size) -> layout::Node {
        self.open.layout(renderer, window)
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.open.operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        if let Some(on_type) = self.on_type
            && self.open.seek(event, on_type, shell)
        {
            return;
        }
        let types = |control: &Control<'_, 'a, Message, Renderer>| control.types(cursor, renderer);
        let over = |menu: Layout<'_>| cursor.is_over(menu.bounds());
        let is_over = layout.children().any(over);
        if is_press(event) && !is_over && self.control.as_ref().is_some_and(types) {
            // The caret of the field goes there.
            return;
        }
        let before = self.open.opened();
        self.open.listen(event, layout, cursor, shell);
        let Some(on_lit) = self.on_lit.filter(|_| self.open.state.open) else {
            return;
        };
        let moves = matches!(
            event,
            Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::WheelScrolled { .. })
        );
        if (moves && is_over || self.open.opened() != before)
            && let Some(rows) = self.open.state.pointed()
        {
            shell.publish(on_lit(&way(self.open.items, &rows)));
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let shown = self.open.mouse_interaction(layout, cursor, renderer);
        let types = |control: &Control<'_, 'a, Message, Renderer>| control.types(cursor, renderer);
        if shown == mouse::Interaction::Idle && self.control.as_ref().is_some_and(types) {
            return mouse::Interaction::None;
        }
        shown
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
    ) {
        self.open.draw_all(renderer, theme, layout, self.pictures);
    }
}
