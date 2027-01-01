//! What pointer, finger and keyboard do with a list.

use iced_core::keyboard::{self, Modifiers, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::touch::{self, Finger};
use iced_core::widget::Tree;
use iced_core::widget::operation::scrollable::{AbsoluteOffset, RelativeOffset};
use iced_core::widget::operation::{Focusable, Scrollable};
use iced_core::{Clipboard, Event as Input, Layout, Point, Rectangle, Shell, Vector, window};

use super::bar::{Extent, Hit};
use super::cells::Remembered as Celled;
use super::keys::{Written, leads, leads_across, leads_over};
use super::rename::Remembered;
use super::sort::Sort;
use super::swipe::Goes;
use super::top::{Told, farthest};
use super::wheel::{NOTCH, Wheel};
use super::{Event, List, Scrolled, Sight};
#[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
use crate::access;
use crate::clock::Click;
use crate::look::Focus;
use crate::tree::Level;

/// How far a finger goes before it is no tap any more.
const FAR: f32 = 10.0;
/// How far a key moves the columns of a wide table.
const STEP: f32 = 48.0;

/// What a built part is, to know it again in the next view.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Slot<Key> {
    Row(usize, Key),
    Heading(usize),
    Empty,
    /// What stands below the rows.
    Foot,
    /// The row that does not exist yet, by the one that it is in.
    Draft(Option<Key>),
}

impl<Key: PartialEq> Slot<Key> {
    /// Whether it is about the same, wherever that is now.
    pub fn is(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Row(_, one), Self::Row(_, two)) => one == two,
            (one, two) => one == two,
        }
    }
}

/// A press on a row, which stays about this row whatever stands under the pointer by then.
pub(super) struct Press<Key> {
    pub key: Key,
    pub from: Point,
    /// Without Ctrl and Shift, which only choose.
    pub drags: bool,
    /// The row is one of several chosen ones, which might be dragged: it is chosen alone only when the
    /// button is let go.
    pub waits: bool,
}

/// A finger on the list. Only the first one counts.
pub(super) struct Touch<Key> {
    pub finger: Finger,
    pub on: Under<Key>,
    pub from: Point,
    pub last: Point,
    /// Where its last event was, and from there to where that is in here, less what the page around
    /// the list was scrolled.
    pub seen: Point,
    pub moved: Vector,
    pub scrolls: bool,
    /// What it does since then.
    pub goes: Goes,
    /// Another one went down since, here or anywhere else. Then it swipes nothing.
    pub joined: bool,
}

/// What a finger went down on, to tap nothing that came there since.
pub(super) type Under<Key> = Option<Slot<Key>>;

pub(super) struct State<Key> {
    pub who: u64,
    pub focused: bool,
    pub offset: f64,
    /// Where it would be if there was enough, and where it is therefore. Only for a list that goes by dots.
    pub wished: Option<(f64, f64)>,
    /// Where it was when the rows were laid out last, and how far it could go then.
    pub laid: (f64, f64),
    /// The row at the top, how much of it is scrolled over, and how high it was then. `None` after
    /// scrolling.
    pub top: Option<(usize, Key, f64, f64)>,
    /// The cursor that was last brought into sight.
    pub followed: Option<Key>,
    /// The last number of [`List::shows`](super::List::shows).
    pub shown: Option<u64>,
    pub slots: Vec<Slot<Key>>,
    /// How far it is scrolled, as told last.
    scrolled: Option<Scrolled>,
    /// What was told of them last.
    sight: Option<(Sight, Vec<Key>)>,
    pub told: Told,
    /// How high the part in sight was when the rows were laid out last.
    pub page: f64,
    pub over: Option<Key>,
    pub over_thumb: bool,
    /// The finger that holds the thumb, or the pointer, and where on it.
    pub grip: Option<(Option<Finger>, f32)>,
    pub modifiers: Modifiers,
    pub press: Option<Press<Key>>,
    pub click: Option<(Click, Key)>,
    pub touch: Option<Touch<Key>>,
    pub sort: Sort<Key>,
    pub renames: Remembered<Key>,
    pub drafts: super::draft::Remembered<Key>,
    pub cells: Celled<Key>,
    /// The last that was heard of was a finger: no pointer is where it was.
    by_finger: bool,
    pub wheel: Wheel,
    written: Written,
    /// What a screen reader wants of a row.
    #[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
    pub asked: Option<(Key, access::RowWish)>,
}

impl<Key> State<Key> {
    pub fn new(who: u64) -> Self {
        Self {
            who,
            scrolled: None,
            sight: None,
            told: Told::default(),
            page: 0.0,
            focused: false,
            offset: 0.0,
            wished: None,
            laid: (0.0, 0.0),
            top: None,
            followed: None,
            shown: None,
            slots: Vec::new(),
            over: None,
            over_thumb: false,
            grip: None,
            modifiers: Modifiers::empty(),
            press: None,
            click: None,
            touch: None,
            sort: Sort::default(),
            renames: Remembered::default(),
            drafts: None,
            cells: Celled::default(),
            by_finger: false,
            wheel: Wheel::default(),
            written: Written::default(),
            #[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
            asked: None,
        }
    }

    fn go(&mut self, to: f64) {
        self.offset = to;
        (self.top, self.wished) = (None, None);
        self.told.ask();
    }
}

impl<Key> Focusable for State<Key> {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

impl<Key> Scrollable for State<Key> {
    fn snap_to(&mut self, to: RelativeOffset<Option<f32>>) {
        if let Some(y) = to.y.filter(|y| y.is_finite()) {
            self.go(f64::from(y) * self.laid.1);
        }
    }

    fn scroll_to(&mut self, to: AbsoluteOffset<Option<f32>>) {
        if let Some(y) = to.y.filter(|y| y.is_finite()) {
            self.go(f64::from(y).clamp(0.0, self.laid.1));
        }
    }

    fn scroll_by(&mut self, by: AbsoluteOffset, _: Rectangle, _: Rectangle) {
        if by.y.is_finite() {
            self.go((self.offset + f64::from(by.y)).clamp(0.0, self.laid.1));
        }
    }
}

/// Where the parts of a list are.
pub(super) struct Places {
    /// The rows, without the bar.
    pub rows: Rectangle,
    pub track: Rectangle,
    pub extent: Extent,
}

impl Places {
    pub fn thumb(&self) -> Rectangle {
        let (start, length) = self.extent.thumb(self.track.height);
        Rectangle {
            y: self.track.y + start,
            height: length,
            ..self.track
        }
    }

    pub fn inside(&self, y: f32) -> f64 {
        f64::from(y - self.rows.y) + self.extent.offset
    }

    /// Where something of the list is in the window.
    pub fn seen(&self, y: f64) -> f32 {
        (y - self.extent.offset) as f32 + self.rows.y
    }
}

/// A row is opened, with Ctrl and Shift where that means something.
fn opened<Key>(key: Key, with: Option<(bool, bool)>) -> Event<Key> {
    match with {
        Some((ctrl, shift)) => Event::OpenWith { key, ctrl, shift },
        None => Event::Open(key),
    }
}

/// What a widget's update has besides the event.
pub(super) struct With<'s, 'm, Message, R> {
    pub renderer: &'s R,
    pub clipboard: &'s mut dyn Clipboard,
    pub shell: &'s mut Shell<'m, Message>,
    pub viewport: &'s Rectangle,
}

impl<Key, Message, R> List<'_, Key, Message, R>
where
    Key: Ord + Clone + 'static,
    R: iced_core::Renderer,
{
    /// The places in a list with these bounds that is scrolled so far.
    pub(super) fn places(&self, bounds: Rectangle, offset: f64) -> Places {
        let (vertical, horizontal) = self.look.padding;
        let bar = &self.look.bar;
        let plan = self.plan();
        let height = (bounds.height - 2.0 * vertical).max(0.0);
        let width = (bounds.width - 2.0 * horizontal).max(0.0);
        let mut page = if self.is_across() {
            f64::from((width - bar.room()).max(0.0))
        } else {
            f64::from(height)
        };
        // Words between two dots are blurred.
        let (mut step, mut total) = (1.0, plan.total());
        if self.stops() && total > page {
            let (row, gap) = (
                plan.rows.usual(),
                if self.is_across() {
                    -plan.around.1
                } else {
                    0.0
                },
            );
            let end = farthest(&plan, page);
            page = (((page + gap) / row + 0.01).floor() * row - gap).max(row.min(page));
            // So it ends where it is to stand last.
            (step, total) = (0.0, end + page);
        } else if self.look.whole_rows {
            step = plan.rows.at(0);
            // What is left of a row does not count, or the end would cut the one at the top.
            page = ((page / step + 0.01).floor() * step).max(step.min(page));
        }
        let offset = if self.look.whole_rows || self.stops() {
            offset
        } else {
            // The end may lie between two dots, and so may what the program asks for.
            offset.round()
        };
        let extent = Extent {
            offset,
            page,
            total,
            step,
            least: bar.least,
        }
        .settled();
        let room = if self.steady || extent.scrolls() {
            bar.room()
        } else {
            0.0
        };
        Places {
            rows: Rectangle {
                x: bounds.x + horizontal,
                y: bounds.y + vertical,
                width: (width - room).max(0.0),
                height: if self.look.only_whole && !self.is_across() {
                    height.min(page as f32)
                } else {
                    height
                },
            },
            track: Rectangle {
                x: bounds.x + bounds.width - bar.right - bar.width,
                y: bounds.y + bar.ends,
                width: bar.width,
                height: (bounds.height - 2.0 * bar.ends).max(0.0),
            },
            extent,
        }
    }

    /// All that takes a press for the bar.
    fn rail(&self, places: &Places) -> Rectangle {
        let (bar, track) = (&self.look.bar, places.track);
        Rectangle {
            // It may lie above the rows, with less than no room.
            x: track.x - bar.left.max(0.0),
            width: bar.left.max(0.0) + bar.width + bar.right,
            ..track
        }
    }

    pub(super) fn row_at(&self, places: &Places, at: Point) -> Option<usize> {
        if !places.rows.contains(at) {
            return None;
        }
        if self.is_across() {
            return self.across_at(places, at);
        }
        let (plan, y) = (self.plan(), places.inside(at.y));
        let (line, x) = (plan.row_at(y)?, at.x - places.rows.x);
        let deep = (y - plan.top_of(line)?) as f32;
        // The line below a row is no part of it.
        let height = plan.rows.at(line) as f32 - self.look.below();
        if self.tiles.is_none() {
            let edge = (self.row_edge.as_ref()).map_or(self.look.edge, |edge| edge(line));
            let wide = self.ground(line) + edge.left..places.rows.width - edge.right;
            let high = edge.top..height - edge.bottom;
            return (wide.contains(&x) && high.contains(&deep)).then_some(line);
        }
        self.rows_of(line).find(|row| {
            let (left, width, below) = self.spot(*row);
            let is_beside = (left..left + width.unwrap_or(places.rows.width)).contains(&x);
            is_beside && deep < height - below
        })
    }

    /// The row of a tree whose sign is at a place, and whether it is open.
    pub(super) fn sign_at(&self, places: &Places, at: Point) -> Option<(usize, bool)> {
        let (shape, level) = self.tree.as_ref()?;
        if !places.rows.contains(at) {
            return None;
        }
        let (plan, y) = (self.plan(), places.inside(at.y));
        let row = plan.row_at(y)?;
        let height = plan.rows.at(row) - f64::from(self.look.below());
        if y - plan.top_of(row)? >= height {
            return None;
        }
        let level = level(row);
        let x = at.x - places.rows.x - self.look.sides;
        let is_there = shape.sign_in(level.depth).contains(&x);
        level.open.filter(|_| is_there).map(|open| (row, open))
    }

    /// Asks to open or to close a row. The cursor does not vanish with what is in it.
    pub(super) fn turn(&self, row: usize, open: bool, shell: &mut Shell<'_, Message>) {
        let Some((key, (_, level))) = self.keys.get(row).zip(self.tree.as_ref()) else {
            return;
        };
        if !open && let Some(cursor) = self.chosen.cursor() {
            let depth = level(row).depth;
            let mut inside = (row + 1..self.keys.len()).take_while(|row| level(*row).depth > depth);
            if inside.any(|row| self.keys.get(row).as_ref() == Some(cursor)) {
                let (ctrl, shift) = (false, false);
                let key = key.clone();
                match &self.cells {
                    // What cannot be taken would be out of sight.
                    Some(_) if self.renamed.as_ref().is_some_and(|one| one.is_wrong) => return,
                    Some(cells) => {
                        self.go_to_cell(key, cells.cursor.unwrap_or(0), false, shell);
                    }
                    None => self.tell(Event::Go { key, ctrl, shift }, shell),
                }
            }
        }
        self.tell(Event::Turn { key, open }, shell);
    }

    /// Right and Left in a tree. Whether it was one of them.
    fn steps(&self, named: Named, from: Option<usize>, shell: &mut Shell<'_, Message>) -> bool {
        let Some((_, level)) = &self.tree else {
            return false;
        };
        let Some(row) = from.filter(|_| matches!(named, Named::ArrowRight | Named::ArrowLeft))
        else {
            return false;
        };
        let Level { depth, open } = level(row);
        let to = match (named, open) {
            (Named::ArrowRight, Some(false)) => return self.turned(row, true, shell),
            (Named::ArrowLeft, Some(true)) => return self.turned(row, false, shell),
            (Named::ArrowRight, _) => {
                let next =
                    Some(self.past_draft(row + 1, from)).filter(|row| *row < self.keys.len());
                next.filter(|row| level(*row).depth > depth)
            }
            _ => (0..row).rev().find(|row| level(*row).depth < depth),
        };
        if let Some(key) = to.and_then(|row| self.keys.get(row)) {
            let (ctrl, shift) = (false, false);
            self.tell(Event::Go { key, ctrl, shift }, shell);
        }
        true
    }

    /// Right and Left where the columns scroll, with Ctrl as far as they go. Whether it was one of them.
    fn shifts(&self, named: Named, far: bool, shell: &mut Shell<'_, Message>) -> bool {
        let Some(across) = self.across.as_ref().filter(|across| across.scrolls()) else {
            return false;
        };
        let way = match named {
            Named::ArrowLeft => -1.0,
            Named::ArrowRight => 1.0,
            _ => return false,
        };
        let step = if far { across.total() } else { STEP };
        across.by(way * step);
        shell.request_redraw();
        true
    }

    fn turned(&self, row: usize, open: bool, shell: &mut Shell<'_, Message>) -> bool {
        self.turn(row, open, shell);
        true
    }

    /// Tells how far it is scrolled, if that is another place than before.
    pub(super) fn tell_scroll(
        &self,
        state: &mut State<Key>,
        bounds: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(on_scroll) = &self.on_scroll else {
            return;
        };
        let places = self.places(bounds, state.offset);
        let now = Scrolled {
            offset: places.extent.offset as f32,
            height: places.rows.height,
            total: self.plan().total() as f32,
        };
        if state.scrolled != Some(now) {
            state.scrolled = Some(now);
            shell.publish(on_scroll(now));
        }
    }

    /// Tells which rows are built, if those are others than before.
    fn tell_sight(&self, state: &mut State<Key>, shell: &mut Shell<'_, Message>) {
        let Some(on_sight) = &self.on_sight else {
            return;
        };
        let built = state.slots.iter().filter_map(|slot| match slot {
            Slot::Row(row, key) => Some((*row, key)),
            _ => None,
        });
        let rows = built.clone().map(|(row, _)| row);
        // They stand in their order.
        let first = rows.clone().next().unwrap_or(0);
        let sight = Sight {
            rows: first..rows.last().map_or(first, |row| row + 1),
            columns: self.tiles.map_or(1, |tiles| tiles.columns),
        };
        // Others may stand at the same places.
        let keys = built.map(|(_, key)| key);
        let told = state.sight.as_ref();
        if !told.is_some_and(|(before, those)| *before == sight && those.iter().eq(keys.clone())) {
            state.sight = Some((sight.clone(), keys.cloned().collect()));
            shell.publish(on_sight(sight));
        }
    }

    /// The row or the heading at a place.
    fn under(&self, places: &Places, at: Point) -> Under<Key> {
        let sign = self.sign_at(places, at).map(|(row, _)| row);
        if let Some(row) = sign.or_else(|| self.row_at(places, at)) {
            return Some(Slot::Row(row, self.keys.get(row)?));
        }
        let heading = self.plan().heading_at(places.inside(at.y));
        heading.map(Slot::Heading)
    }

    pub(super) fn tell(&self, event: Event<Key>, shell: &mut Shell<'_, Message>) {
        let message = self.on_event.as_ref().and_then(|tell| tell(event));
        if let Some(message) = message {
            shell.publish(message);
        }
    }

    pub(super) fn scroll(
        &self,
        state: &mut State<Key>,
        places: &Places,
        to: f64,
        shell: &mut Shell<'_, Message>,
    ) {
        let to = self.stand_at(&places.extent, to);
        state.wished = None;
        if to != state.offset {
            state.told.ask();
            state.offset = to;
            state.top = None;
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }

    /// Does with a row what a click on it or on its sign would do.
    #[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
    fn does(&self, key: Key, wish: access::RowWish, shell: &mut Shell<'_, Message>) {
        let (ctrl, shift) = (false, false);
        match (wish, &self.cells) {
            (access::RowWish::Turn(open), _) => {
                if let Some(row) = self.keys.find(&key) {
                    self.turn(row, open, shell);
                }
            }
            (access::RowWish::Choose, Some(cells)) => {
                self.go_to_cell(key, cells.cursor.unwrap_or(0), false, shell);
            }
            (access::RowWish::Choose, None) => self.tell(Event::Click { key, ctrl, shift }, shell),
        }
    }

    /// Whether there is anybody to tell what is done with the rows or their cells.
    fn hears(&self) -> bool {
        self.on_event.is_some() || self.cells.is_some()
    }

    pub(super) fn takes_keys(&self) -> bool {
        matches!(self.look.focus, Focus::Ring(_)) && self.hears()
    }

    /// Hands an event to the parts in sight.
    fn hand_on(
        &mut self,
        trees: &mut [Tree],
        event: &Input,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        with: &mut With<'_, '_, Message, R>,
    ) {
        let parts = self.built.iter_mut().zip(trees).zip(layout.children());
        for ((part, tree), place) in parts {
            let Some(place) = place.children().next() else {
                continue;
            };
            part.as_widget_mut().update(
                tree,
                event,
                place,
                cursor,
                with.renderer,
                with.clipboard,
                with.shell,
                with.viewport,
            );
        }
    }

    pub(super) fn handle(
        &mut self,
        state: &mut State<Key>,
        trees: &mut [Tree],
        event: &Input,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        with: &mut With<'_, '_, Message, R>,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        #[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
        if let Some((key, wish)) = state.asked.take() {
            self.does(key, wish, with.shell);
        }
        if state.offset != state.laid.0 {
            // The program scrolled it. The rows in sight are built by the layout.
            with.shell.invalidate_layout();
            with.shell.request_redraw();
        }
        // What somebody sees is what was laid out.
        let places = self.places(layout.bounds(), state.laid.0);
        let cursor = self.follow(state, event, cursor, with.viewport);
        self.click_slowly(state, event, cursor, &places, with.shell);
        if let Input::Touch(touch::Event::FingerPressed { id, .. }) = event
            && let Some(first) = state.touch.as_mut().filter(|first| first.finger != *id)
        {
            first.joined = true;
            if matches!(first.goes, Goes::Swipes(_)) {
                first.goes = Goes::Nowhere;
                with.shell.request_redraw();
            }
        }
        if let Input::Touch(touch) = event
            && (self.bar_touched(state, *touch, cursor, &places, with)
                || self.touched(state, trees, (*touch, cursor), layout, &places, with))
        {
            state.by_finger = true;
            with.shell.capture_event();
            with.shell.request_redraw();
            return;
        }
        state.by_finger &= !matches!(event, Input::Mouse(_));
        if self.carried(state, event, cursor, &places, with.shell) {
            with.shell.capture_event();
            return;
        }
        if self.scrolled(state, event, cursor, &places, with.shell) {
            with.shell.capture_event();
            return;
        }
        if let Input::Window(window::Event::RedrawRequested(_)) = event {
            self.tell_sight(state, with.shell);
            state.cells.seen();
        }
        let pointer = cursor;
        if let Input::Mouse(mouse::Event::ButtonReleased(Button::Left)) = event {
            state.cells.let_go();
        }
        // What is scrolled out of sight takes no click, and where a finger was is no pointer.
        let cursor = match cursor.position_over(places.rows) {
            Some(_) if !state.by_finger => cursor,
            _ => mouse::Cursor::Unavailable,
        };
        self.hand_on(trees, event, layout, cursor, with);
        self.hover(state, pointer, &places, with.shell);
        if let Input::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            state.modifiers = *modifiers;
        }
        if with.shell.is_event_captured() {
            if matches!(
                event,
                Input::Mouse(mouse::Event::ButtonPressed(_))
                    | Input::Touch(touch::Event::FingerPressed { .. })
            ) {
                // A control in a row has it, or one elsewhere.
                state.focused = false;
                state.press = None;
                state.click = None;
            }
            return;
        }
        match event {
            Input::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(at) = pointer.land().position() {
                    self.cell_dragged(state, at, &places, with.shell);
                }
            }
            Input::Mouse(mouse::Event::ButtonPressed(button)) => {
                state.press = None;
                let within = cursor.position();
                let focused = within.is_some() && self.takes_keys();
                if focused != state.focused {
                    state.focused = focused;
                    with.shell.request_redraw();
                }
                if let Some(at) = within {
                    self.pressed(state, *button, at, &places, with.shell);
                }
            }
            Input::Touch(touch::Event::FingerPressed { .. }) => state.focused = false,
            Input::Mouse(mouse::Event::ButtonReleased(Button::Left)) => {
                let row = cursor.position().and_then(|at| self.row_at(&places, at));
                let key = row.and_then(|row| self.keys.get(row));
                if let Some(press) = state.press.take()
                    && press.waits
                    && key.as_ref() == Some(&press.key)
                {
                    let (ctrl, shift) = self.held_late(state);
                    let key = press.key;
                    self.tell(Event::Click { key, ctrl, shift }, with.shell);
                    with.shell.capture_event();
                }
            }
            Input::Keyboard(keyboard::Event::KeyPressed {
                key,
                modifiers,
                text,
                ..
            }) if state.focused && self.takes_keys() => {
                let text = text.as_deref();
                let used = self.cell_key(state, (key, *modifiers, text), &places, with);
                if used
                    .unwrap_or_else(|| self.key(state, key, *modifiers, text, &places, with.shell))
                {
                    with.shell.capture_event();
                }
            }
            _ => {}
        }
    }

    /// Wheel and bar.
    fn scrolled(
        &self,
        state: &mut State<Key>,
        event: &Input,
        cursor: mouse::Cursor,
        places: &Places,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let Places { track, extent, .. } = places;
        if !extent.scrolls() {
            state.grip = None;
            return false;
        }
        match event {
            Input::Mouse(mouse::Event::WheelScrolled { delta })
                if cursor.is_over(self.whole(places)) =>
            {
                if self.ways.top.is_some() && state.modifiers.command() {
                    return false;
                }
                let notch = self.look.notch.map(f64::from);
                let notch = notch.unwrap_or_else(|| self.plan().rows.at(0) * NOTCH);
                let delta = match *delta {
                    // On a Mac the system itself has turned it already.
                    mouse::ScrollDelta::Lines { x, y: _ }
                        if self.look.sideways && state.modifiers.shift() && !crate::MAC =>
                    {
                        mouse::ScrollDelta::Lines { x: 0.0, y: x }
                    }
                    delta => delta,
                };
                let (mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. }) =
                    delta;
                if y == 0.0 {
                    // To the side: what is around the list may scroll.
                    return false;
                }
                let by = state.wheel.turn(delta, notch, self.step(extent));
                self.scroll_by(state, places, by, shell);
                true
            }
            Input::Mouse(mouse::Event::ButtonPressed(Button::Left)) => {
                let Some(at) = cursor.position_over(self.rail(places)) else {
                    return false;
                };
                if !matches!(state.grip, Some((Some(_), _))) {
                    self.grab(state, None, at.y, places, shell);
                }
                true
            }
            Input::Mouse(mouse::Event::CursorMoved { .. }) => {
                let Some((None, grip)) = state.grip else {
                    return false;
                };
                if let Some(at) = cursor.land().position() {
                    let to = extent.offset_at(track.height, at.y - track.y - grip);
                    self.scroll(state, places, to, shell);
                }
                true
            }
            Input::Mouse(mouse::Event::ButtonReleased(Button::Left)) => {
                shell.request_redraw();
                state.grip.take_if(|(by, _)| by.is_none()).is_some()
            }
            _ => false,
        }
    }

    /// The bar is pressed: its thumb is held from now on, or the list goes on by a page.
    fn grab(
        &self,
        state: &mut State<Key>,
        by: Option<Finger>,
        y: f32,
        places: &Places,
        shell: &mut Shell<'_, Message>,
    ) {
        let Places { track, extent, .. } = places;
        match extent.hit(track.height, y - track.y) {
            Hit::Thumb(on) => state.grip = Some((by, on)),
            Hit::Above | Hit::Below if self.look.bar.jumps => {
                let middle = extent.thumb(track.height).1 / 2.0;
                state.grip = Some((by, middle));
                let to = extent.offset_at(track.height, y - track.y - middle);
                self.scroll(state, places, to, shell);
            }
            Hit::Above => self.scroll(state, places, extent.page_back(), shell),
            Hit::Below => self.scroll(state, places, extent.page_on(), shell),
        }
        shell.request_redraw();
    }

    /// A finger does with the bar what the pointer does. Whether it is about the bar.
    fn bar_touched(
        &self,
        state: &mut State<Key>,
        touch: touch::Event,
        cursor: mouse::Cursor,
        places: &Places,
        with: &mut With<'_, '_, Message, R>,
    ) -> bool {
        let Places { track, extent, .. } = places;
        if !extent.scrolls() {
            state.grip = None;
            return false;
        }
        match touch {
            touch::Event::FingerPressed { id, .. } => {
                let at = cursor.position_over(self.rail(places));
                if state.grip.is_some() {
                    // The hand has the bar already. Beside it a finger may do something else.
                    return at.is_some() || cursor.is_over(self.whole(places));
                }
                let is_free = state.touch.is_none()
                    && !with.shell.is_event_captured()
                    && cursor.is_over(*with.viewport);
                let Some(at) = at.filter(|_| is_free) else {
                    return false;
                };
                self.grab(state, Some(id), at.y, places, with.shell);
                true
            }
            touch::Event::FingerMoved { id, .. } => {
                let Some((_, grip)) = state.grip.filter(|(by, _)| *by == Some(id)) else {
                    return false;
                };
                if let Some(at) = cursor.land().position() {
                    let to = extent.offset_at(track.height, at.y - track.y - grip);
                    self.scroll(state, places, to, with.shell);
                }
                true
            }
            touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. } => {
                state.grip.take_if(|(by, _)| *by == Some(id)).is_some()
            }
        }
    }

    /// The rows with the bar beside them.
    fn whole(&self, places: &Places) -> Rectangle {
        Rectangle {
            width: places.track.x + places.track.width + self.look.bar.right - places.rows.x,
            ..places.rows
        }
    }

    fn hover(
        &self,
        state: &mut State<Key>,
        pointer: mouse::Cursor,
        places: &Places,
        shell: &mut Shell<'_, Message>,
    ) {
        let row = pointer
            .position_over(places.rows)
            .filter(|_| !state.by_finger && !self.is_busy(state));
        let row = row.and_then(|at| self.row_at(places, at));
        let over = row.and_then(|row| self.keys.get(row));
        let thumb = if self.look.bar.jumps {
            self.rail(places)
        } else {
            places.thumb()
        };
        let over_thumb = places.extent.scrolls() && pointer.is_over(thumb);
        if state.over != over || state.over_thumb != over_thumb {
            (state.over, state.over_thumb) = (over, over_thumb);
            shell.request_redraw();
        }
    }

    fn pressed(
        &self,
        state: &mut State<Key>,
        button: Button,
        at: Point,
        places: &Places,
        shell: &mut Shell<'_, Message>,
    ) {
        if !self.hears() {
            return;
        }
        if button == Button::Left
            && let Some((row, open)) = self.sign_at(places, at)
        {
            state.click = None;
            self.turn(row, !open, shell);
            shell.capture_event();
            return;
        }
        let Some(row) = self.row_at(places, at) else {
            state.click = None;
            let is_button = matches!(button, Button::Left | Button::Right);
            if self.ways.tells_beside && is_button && places.rows.contains(at) {
                let right = button == Button::Right;
                let is_heading = self.plan().heading_at(places.inside(at.y)).is_some();
                if self.heading.is_none() || !is_heading {
                    self.tell(Event::Beside { at, right }, shell);
                    shell.capture_event();
                    return;
                }
            }
            if self.heading.is_some()
                && button == Button::Left
                && let Some(group) = self.plan().heading_at(places.inside(at.y))
            {
                self.tell(Event::Fold(group), shell);
                shell.capture_event();
            }
            return;
        };
        let Some(key) = self.keys.get(row) else {
            return;
        };
        if self.cells.is_some() {
            self.cell_pressed(state, button, at, (row, key), places, shell);
            return;
        }
        match button {
            Button::Left => {
                let (ctrl, shift) = self.held(state);
                let before = state.click.take().filter(|(_, other)| *other == key);
                let handle = self.is_handle(row);
                let click = Click::new(at, button, before.map(|(click, _)| click));
                state.click = Some((click, key.clone()));
                let twice = click.is_double;
                let with_keys = self.opens_with(state.modifiers);
                if twice && !ctrl && !shift && !handle && with_keys.is_none() {
                    // It may be dragged from here as after any other press.
                    state.press = Some(Press {
                        key: key.clone(),
                        from: at,
                        drags: true,
                        waits: false,
                    });
                    self.tell(Event::Open(key), shell);
                } else {
                    let several = self.chosen.marked().len() > 1;
                    let several = several && !(self.drags() && self.look.drag.alone);
                    let waits = several && !ctrl && !shift && self.chosen.contains(&key);
                    let waits = waits || self.look.on_release || handle;
                    // After it is opened nothing more is told of it.
                    let is_over = waits && twice && with_keys.is_some();
                    state.press = Some(Press {
                        key: key.clone(),
                        from: at,
                        drags: self.look.drag.any_key
                            || !state.modifiers.command() && !state.modifiers.shift(),
                        waits: waits && !is_over,
                    });
                    if handle {
                        // The next picture begins to count how long it is held.
                        state.sort.rests = None;
                        shell.request_redraw();
                    }
                    let opens = self.look.opens_held || with_keys.is_some();
                    let opens = (twice && opens && self.pressed.is_none()).then(|| key.clone());
                    if !waits {
                        self.tell(Event::Click { key, ctrl, shift }, shell);
                    }
                    if let Some(key) = opens {
                        self.tell(opened(key, with_keys), shell);
                    }
                }
                shell.capture_event();
            }
            Button::Right => {
                state.click = None;
                self.menu(row, key, at, shell);
                shell.capture_event();
            }
            _ => {}
        }
    }

    /// Whether Ctrl and Shift are held, where they mean something.
    fn held(&self, state: &State<Key>) -> (bool, bool) {
        let held = state.modifiers;
        (self.several && held.command(), self.several && held.shift())
    }

    /// The same for a row that is opened, if the program wants to hear of it and one of them is held.
    fn opens_with(&self, held: Modifiers) -> Option<(bool, bool)> {
        let keys = (held.command(), held.shift());
        let wants = self.ways.opens_with && self.pressed.is_none();
        (wants && keys != (false, false)).then_some(keys)
    }

    /// The same for a click that counts when it is over. Without the look for it, it waited only
    /// because no key was held.
    fn held_late(&self, state: &State<Key>) -> (bool, bool) {
        if self.look.on_release {
            self.held(state)
        } else {
            (false, false)
        }
    }

    /// The menu is about all chosen rows when the row is one of them, else about the row alone.
    fn menu(&self, row: usize, key: Key, at: Point, shell: &mut Shell<'_, Message>) {
        if self.pressed.is_none()
            && self.cells.is_none()
            && !self.ways.keeps_choice
            && !self.is_chosen(row, &key)
        {
            let click = Event::Click {
                key: key.clone(),
                ctrl: false,
                shift: false,
            };
            self.tell(click, shell);
        }
        self.tell(Event::Menu { key, at }, shell);
    }

    fn key(
        &self,
        state: &mut State<Key>,
        key: &keyboard::Key,
        modifiers: Modifiers,
        text: Option<&str>,
        places: &Places,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if self.sort_key(state, key, modifiers, shell) {
            return true;
        }
        if modifiers.alt() || (modifiers.logo() && !modifiers.command()) {
            return false;
        }
        let (ctrl, shift) = (modifiers.command(), modifiers.shift());
        let cursor = self.chosen.cursor();
        let from = || cursor.and_then(|key| self.keys.find(key));
        let is = |named| *key == keyboard::Key::Named(named);
        let with_keys = self.opens_with(modifiers);
        if is(Named::Enter) && (with_keys.is_some() || !ctrl && !shift) {
            // What a filter hides is not opened unseen.
            let Some((_, key)) = from().zip(cursor) else {
                return false;
            };
            self.tell(opened(key.clone(), with_keys), shell);
            return true;
        }
        if is(Named::ContextMenu) || (is(Named::F10) && shift) {
            let Some((row, key)) = from().zip(cursor) else {
                return false;
            };
            let plan = self.plan();
            let line = self.line_of(row);
            let (left, _, free) = self.spot(row);
            let below = plan
                .top_of(line)
                .map(|top| top + plan.rows.at(line) - f64::from(free));
            let y = places.seen(below.unwrap_or(0.0));
            let (top, end) = (places.rows.y, places.rows.y + places.rows.height);
            let left = left + self.look.sides;
            let at = if self.is_across() {
                self.below_across(places, row)
            } else {
                Point::new(places.rows.x + left, y.clamp(top, end))
            };
            self.menu(row, key.clone(), at, shell);
            return true;
        }
        if let keyboard::Key::Named(named) = key
            && !ctrl
            && !shift
            && self.steps(*named, from(), shell)
        {
            return true;
        }
        if let keyboard::Key::Named(named) = key
            && self.shifts(*named, ctrl, shell)
        {
            return true;
        }
        let now = crate::clock::now();
        if is(Named::Space) && (ctrl || !state.written.goes_on(now)) {
            let Some((_, key)) = from().zip(cursor.cloned()) else {
                return false;
            };
            if (ctrl && self.several) || self.space_toggles {
                self.tell(Event::Toggle(key), shell);
            } else {
                let (ctrl, shift) = (false, shift && self.several);
                self.tell(Event::Click { key, ctrl, shift }, shell);
            }
            return true;
        }
        if ctrl && self.several && matches!(key.as_ref(), keyboard::Key::Character("a" | "A")) {
            self.tell(Event::All, shell);
            return true;
        }
        let len = self.keys.len();
        // Tab and Escape have a text, too.
        let is_word = |text: &&str| !text.is_empty() && !text.chars().any(char::is_control);
        let text = text.filter(|text| !ctrl && is_word(text));
        let to = match text {
            Some(text) => {
                let written = &mut state.written;
                written.write(text, now, from(), len, &self.name)
            }
            None => match self.tiles {
                Some(tiles) if tiles.across => leads_across(key, from(), len, tiles.columns),
                _ => {
                    let (plan, page) = (self.plan(), places.extent.page);
                    match self.lines() {
                        Some(lines) => leads_over(key, from(), len, lines, &plan, page),
                        None => leads(key, from(), len, &plan, page),
                    }
                }
            },
        };
        let to = to.map(|row| self.past_draft(row, from()));
        let Some(to) = to.and_then(|row| self.keys.get(row)) else {
            // A letter that leads nowhere is still for the list.
            return text.is_some() && state.written.goes_on(now);
        };
        if cursor == Some(&to) {
            // It is there already, but may be out of sight.
            state.followed = None;
            shell.invalidate_layout();
            shell.request_redraw();
        }
        let event = Event::Go {
            key: to,
            ctrl: ctrl && self.several,
            shift: shift && self.several && text.is_none(),
        };
        self.tell(event, shell);
        true
    }

    fn touched(
        &mut self,
        state: &mut State<Key>,
        trees: &mut [Tree],
        (touch, cursor): (touch::Event, mouse::Cursor),
        layout: Layout<'_>,
        places: &Places,
        with: &mut With<'_, '_, Message, R>,
    ) -> bool {
        // The cursor is where the finger is, also in a page that is scrolled itself.
        let at = cursor.land().position();
        match touch {
            touch::Event::FingerPressed { id, position: seen } => {
                let page = with.viewport.position() - Point::ORIGIN;
                if let Some(first) = &state.touch {
                    // Once a row is in the hand only that finger counts. Else a second one means
                    // something else, and nothing here.
                    let here = places.rows.contains(seen + first.moved + page);
                    if here && state.sort.carried.is_none() {
                        state.touch = None;
                    }
                    return here;
                }
                let Some(position) = at.filter(|at| places.rows.contains(*at)) else {
                    return false;
                };
                if self.guest().is_some() {
                    // Something is on its way here already.
                    return true;
                }
                if with.shell.is_event_captured() || !cursor.is_over(*with.viewport) {
                    return false;
                }
                state.sort.rests = None;
                state.touch = Some(Touch {
                    finger: id,
                    on: self.under(places, position),
                    from: position,
                    last: position,
                    seen,
                    moved: position - seen - page,
                    scrolls: false,
                    goes: Goes::Along,
                    joined: false,
                });
                true
            }
            touch::Event::FingerMoved { id, .. } => {
                let Some(touch) = state.touch.as_mut().filter(|touch| touch.finger == id) else {
                    return false;
                };
                if state.sort.carried.is_some() {
                    return true;
                }
                let position = at.unwrap_or(touch.last);
                let way = position - touch.from;
                if !touch.scrolls && way.x.hypot(way.y) >= FAR {
                    touch.scrolls = true;
                    touch.goes = match self.goes(touch.on.as_ref(), way) {
                        Goes::Swipes(_) if touch.joined => Goes::Nowhere,
                        goes => goes,
                    };
                }
                if matches!(touch.goes, Goes::Swipes(_)) {
                    touch.last = position;
                } else if touch.goes == Goes::Across {
                    let by = touch.last.x - position.x;
                    touch.last = position;
                    if let Some(across) = &self.across {
                        across.by(by);
                    }
                } else if touch.goes == Goes::Along && touch.scrolls {
                    // From where it went down, or the rows would lag behind the finger.
                    let y = if self.is_across() {
                        position.x - touch.last.x
                    } else {
                        position.y - touch.last.y
                    };
                    touch.last = position;
                    let way = mouse::ScrollDelta::Pixels { x: 0.0, y };
                    let by = state.wheel.turn(way, 1.0, self.step(&places.extent));
                    self.scroll_by(state, places, by, with.shell);
                }
                true
            }
            touch::Event::FingerLifted { id, .. } => {
                let Some(touch) = state.touch.take_if(|touch| touch.finger == id) else {
                    return false;
                };
                if state.sort.carried.is_some() {
                    return self.drop(state, cursor, places, with.shell);
                }
                if let Goes::Swipes(side) = touch.goes {
                    let way = at.unwrap_or(touch.last) - touch.from;
                    self.swiped(state, &touch, (side, way), layout, with.shell);
                    return true;
                }
                let now = self.under(places, touch.from);
                let same = match (&touch.on, &now) {
                    (Some(one), Some(two)) => one.is(two),
                    (one, two) => one.is_none() && two.is_none(),
                };
                if !touch.scrolls && same {
                    self.tapped(state, trees, &touch, layout, places, with);
                }
                true
            }
            touch::Event::FingerLost { id, .. } => {
                let ours = state.touch.take_if(|touch| touch.finger == id);
                if ours.is_some() && state.sort.carried.is_some() {
                    self.end(state, with.shell);
                }
                ours.is_some()
            }
        }
    }

    /// A finger was lifted where it went down: that is a press of what lies there, else a click.
    fn tapped(
        &mut self,
        state: &mut State<Key>,
        trees: &mut [Tree],
        touch: &Touch<Key>,
        layout: Layout<'_>,
        places: &Places,
        with: &mut With<'_, '_, Message, R>,
    ) {
        let (id, position) = (touch.finger, touch.from);
        let cursor = mouse::Cursor::Available(position);
        let mut used = false;
        for event in [
            touch::Event::FingerPressed { id, position },
            touch::Event::FingerLifted { id, position },
        ] {
            // What comes of the lifting must not find the press used already.
            let mut messages = Vec::new();
            let mut shell = Shell::new(&mut messages);
            let mut own = With {
                renderer: with.renderer,
                clipboard: &mut *with.clipboard,
                shell: &mut shell,
                viewport: with.viewport,
            };
            self.hand_on(trees, &Input::Touch(event), layout, cursor, &mut own);
            used |= shell.is_event_captured();
            with.shell.merge(shell, |message| message);
        }
        if used {
            state.focused = false;
            return;
        }
        state.focused = self.takes_keys();
        self.pressed(state, Button::Left, position, places, with.shell);
        state.cells.let_go();
        // Nothing was dragged.
        if let Some(press) = state.press.take()
            && press.waits
        {
            let (ctrl, shift) = self.held_late(state);
            let click = Event::Click {
                key: press.key,
                ctrl,
                shift,
            };
            self.tell(click, with.shell);
        }
    }
}
