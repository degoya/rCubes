//! A list as iced sees it.

use std::any::Any;

use iced_core::layout::{self, Limits, Node};
use iced_core::widget::operation::{Focusable, Scrollable, TextInput};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Border, Clipboard, Color, Event, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, mouse, overlay, renderer, text,
};

use super::across::Both;
use super::bar::Extent;
use super::hand::{Slot, State, With};
use super::plan::Item;
use super::{Chosen, List, Pressed};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::focus::{Held, Spot};
use crate::look::{self, BarStatus, Focus, RowStatus, draw_bar};
use crate::theme::{self, Colors};

impl<'a, Key, Message, R> List<'a, Key, Message, R>
where
    Key: Ord + Clone + 'static,
    R: iced_core::Renderer,
{
    /// Where the list stands after its rows may have changed: what was at the top is there again, and
    /// a cursor that went somewhere is in sight.
    fn stand(&self, state: &mut State<Key>, extent: Extent) {
        if self.stand_as_given(state, &extent) {
            state.page = extent.page;
            return;
        }
        let plan = self.plan();
        if self.by_dots {
            state.top = None;
            if let Some((wished, held)) = state.wished.take()
                && held == state.offset
            {
                state.offset = wished;
            }
        }
        if let Some((at, key, over, high)) = &mut state.top
            && state.offset > 0.0
        {
            // The rows are looked through only when they did change.
            let same = self.keys.get(*at).as_ref() == Some(key);
            let row = if same { Some(*at) } else { self.keys.find(key) };
            if let Some(row) = row
                && let Some(top) = plan.top_of(self.line_of(row))
            {
                let now = plan.rows.at(self.line_of(row));
                // Tiles are as high as their width makes them.
                let is_other = self.tiles.is_some() && *over > 0.0 && *high > 0.0;
                state.offset = top + if is_other { *over * now / *high } else { *over };
                *at = row;
            } else {
                state.top = None;
            }
        }
        let begun = self.begun(state);
        let drafted = self.draft_begun(state);
        let mut moved = state.followed.as_ref() != self.chosen.cursor();
        if self.shows.is_some() && self.shows != state.shown {
            state.shown = self.shows;
            moved = true;
        }
        if self.keeps_in_sight && !moved && state.page > 0.0 && state.page != extent.page {
            // Only one that was in sight.
            let (before, page) = (state.laid.0, state.page);
            let mut slots = state.slots.iter();
            let row = slots.find_map(|slot| match slot {
                Slot::Row(row, key) if Some(key) == self.chosen.cursor() => Some(*row),
                _ => None,
            });
            moved = row.is_some_and(|row| {
                plan.offset_to_show(self.line_of(row), before, page)
                    .is_none()
            });
        }
        if moved || begun.is_some() || drafted.is_some() {
            state.followed = self.chosen.cursor().cloned();
            let cursor = state.followed.as_ref().filter(|_| moved && !self.stays);
            // The field for a name has to be seen before the cursor.
            let row = begun.as_ref().or(cursor);
            let row = drafted.or_else(|| row.and_then(|key| self.keys.find(key)));
            // The room above tiles does not come along, as far as the gap below them makes up for it.
            let spare = self
                .tiles
                .map_or(0.0, |tiles| plan.heading.min(f64::from(tiles.gap)).max(0.0));
            // Below the last line that gap may be taken away.
            let last = row.is_some_and(|row| self.line_of(row) + 1 == plan.len());
            let spare = if last {
                (spare + plan.around.1.min(0.0)).max(0.0)
            } else {
                spare
            };
            let to = row.and_then(|row| {
                plan.offset_to_show(self.line_of(row), state.offset + spare, extent.page)
            });
            if let Some(to) = to.map(|to| to - spare) {
                state.top = None;
                state.offset = if self.look.whole_rows {
                    let step = plan.rows.at(0);
                    (to / step).ceil() * step
                } else {
                    to
                };
            }
        }
        // The program may have scrolled it anywhere.
        let wished = state.offset;
        state.offset = if self.look.whole_rows || self.stops() {
            self.stand_at(&extent, state.offset)
        } else {
            state.offset.clamp(0.0, extent.farthest())
        };
        if self.by_dots && wished > state.offset {
            // It goes back there when there is enough again.
            state.wished = Some((wished, state.offset));
        }
        state.laid = (state.offset, extent.farthest());
        state.page = extent.page;
    }

    /// What is in sight of the row where the keys are.
    fn cursor_seen(
        &self,
        state: &State<Key>,
        layout: Layout<'_>,
        rows: Rectangle,
    ) -> Option<Rectangle> {
        let cursor = self.chosen.cursor().filter(|_| state.focused)?;
        let mut slots = state.slots.iter().zip(layout.children());
        let is = |slot: &Slot<Key>| matches!(slot, Slot::Row(_, key) if key == cursor);
        let (_, place) = slots.find(|(slot, _)| is(slot))?;
        place.bounds().intersection(&rows)
    }

    /// Whether there is nothing but what stands there without rows.
    fn is_bare(&self) -> bool {
        self.keys.is_empty() && self.heading.is_none() && self.foot_height == 0.0
    }

    /// The room above and below what stands there without rows.
    fn around(&self) -> (f32, f32) {
        let (above, below) = self.look.around;
        (above as f32, below.max(0.0) as f32)
    }

    /// Whether the keyboard is on the row of the cursor: that of the list, or of a field above it.
    fn has_keys(&self, state: &State<Key>) -> bool {
        state.focused || self.ways.led.as_ref().is_some_and(|led| led.get())
    }

    fn fresh(&self) -> State<Key> {
        let mut state = State::new(self.who);
        if let Some(start) = self.start.filter(|start| start.is_finite()) {
            state.offset = f64::from(start);
            // That counts, and not where the cursor is.
            state.followed = self.chosen.cursor().cloned();
        }
        state
    }

    /// How large it is in this room, as high as its content if it is to be that.
    fn takes_up(&self, limits: &Limits, inside: f32) -> Size {
        let rows = inside + 2.0 * self.look.padding.0;
        let all = Size::new(limits.max().width, rows);
        limits.resolve(self.size.0, self.size.1, all)
    }

    /// What is in sight, and where it belongs inside of the bounds.
    fn in_sight(&self, state: &mut State<Key>, bounds: Rectangle) -> Vec<(Slot<Key>, Rectangle)> {
        self.stand(state, self.places(bounds, 0.0).extent);
        let places = self.places(bounds, state.offset);
        if self.is_bare() {
            let (above, below) = self.around();
            let rows = Rectangle {
                y: places.rows.y + above,
                height: (places.rows.height - above - below).max(0.0),
                ..places.rows
            };
            let empty = self.empty.as_ref().map(|_| (Slot::Empty, rows));
            return empty.into_iter().collect();
        }
        let plan = self.plan();
        // The first row that is at least partly in sight, below a heading that is.
        let top = plan.row_at(state.offset);
        let top = top.or_else(|| plan.row_at(state.offset + plan.heading));
        // Another width gives a line other tiles. The one that was at the top is kept until the next
        // scrolling, or it would be another one with each step.
        if self.tiles.is_none() || state.top.is_none() {
            state.top = top.and_then(|line| {
                let over = state.offset - plan.top_of(line)?;
                let row = self.rows_of(line).start;
                Some((row, self.keys.get(row)?, over, plan.rows.at(line)))
            });
        }
        let page = match (self.stops(), self.is_across()) {
            (false, _) => places.extent.page,
            (true, true) => f64::from(places.rows.width),
            (true, false) => f64::from(places.rows.height),
        };
        let shown = match self.tiles {
            // A line of pictures costs more than a row of words.
            Some(_) => plan.visible_with(state.offset, page, 1),
            None => plan.visible(state.offset, page),
        };
        let mut top = shown.above;
        let mut parts = Vec::new();
        for item in shown.items {
            let place = |height: f64| Rectangle {
                y: places.seen(top),
                height: height as f32,
                ..places.rows
            };
            top += match item {
                Item::Heading(at) => {
                    parts.push((Slot::Heading(at), place(plan.heading)));
                    plan.heading
                }
                Item::Row(line) => {
                    let height = plan.rows.at(line);
                    parts.extend(self.rows_of(line).filter_map(|row| {
                        let whole = place(height);
                        let (left, width, below) = self.spot(row);
                        if self.is_across() {
                            let place = Rectangle {
                                x: places.rows.x + (top - places.extent.offset) as f32,
                                y: places.rows.y + left,
                                width: height as f32 - below,
                                height: width.unwrap_or_default(),
                            };
                            return Some((Slot::Row(row, self.keys.get(row)?), place));
                        }
                        let place = Rectangle {
                            x: whole.x + left,
                            width: width.unwrap_or(whole.width),
                            height: whole.height - below,
                            ..whole
                        };
                        Some((self.slot(row)?, place))
                    }));
                    height
                }
            };
        }
        parts
    }

    fn content(&mut self, slot: &Slot<Key>) -> Option<Element<'a, Message, R>> {
        match slot {
            Slot::Row(row, key) => {
                let content = (self.row)(*row);
                Some(self.with_field(*row, key, content))
            }
            Slot::Heading(at) => self.heading.as_ref().map(|heading| heading(*at)),
            Slot::Draft(_) => self.draft.as_ref().map(|draft| (draft.build)()),
            Slot::Empty => self.empty.take(),
            // Laid out before all others.
            Slot::Foot => None,
        }
    }
}

/// Where the content of a row stands in its place.
fn content_of(look: &look::List, row: Rectangle) -> Rectangle {
    Rectangle {
        x: row.x + look.sides,
        width: (row.width - 2.0 * look.sides).max(0.0),
        height: (row.height - look.below()).max(0.0),
        ..row
    }
}

/// What is chosen: the keys, whether single cells are instead, and what the program says of a row.
type Choice<'c, 'a, Key> = (
    &'c Chosen<Key>,
    bool,
    Option<&'c (dyn Fn(usize) -> bool + 'a)>,
);

/// How a row is painted now.
fn status<Key: Ord + Clone>(
    pressed: Option<&Pressed<'_>>,
    (chosen, has_cells, own): Choice<'_, '_, Key>,
    state: &State<Key>,
    row: usize,
    key: &Key,
) -> RowStatus {
    RowStatus {
        chosen: !has_cells
            && match (pressed, own) {
                (Some(pressed), _) => (pressed.current)(row),
                (None, Some(own)) => own(row),
                (None, None) => chosen.contains(key),
            },
        cursor: chosen.cursor() == Some(key),
        focused: state.focused,
        hovered: state.over.as_ref() == Some(key),
        odd: row % 2 == 1,
        ..RowStatus::default()
    }
}

/// Lets through what an operation hears of a row, without its controls: Tab would else go through
/// those of all rows in sight. One that was clicked and has the focus is heard, or nobody could take
/// the focus from it.
struct Words<'o>(&'o mut dyn Operation);

impl Operation for Words<'_> {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        self.0.traverse(&mut |inner| visit(&mut Words(inner)));
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            self.0.focusable(id, bounds, state);
        }
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        self.0.container(id, bounds);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        moved: Vector,
        state: &mut dyn Scrollable,
    ) {
        self.0.scrollable(id, bounds, content, moved, state);
    }

    fn text_input(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn TextInput) {
        self.0.text_input(id, bounds, state);
    }

    fn text(&mut self, id: Option<&Id>, bounds: Rectangle, text: &str) {
        self.0.text(id, bounds, text);
    }

    fn custom(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        if state.is::<access::Node>()
            || state.is::<crate::focus::NoText>()
            || crate::carry::is_report(state)
        {
            self.0.custom(id, bounds, state);
        }
    }
}

/// Tells an operation all places so far away.
pub(crate) struct Moved<'o>(pub &'o mut dyn Operation, pub Vector);

impl Operation for Moved<'_> {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        let by = self.1;
        self.0.traverse(&mut |inner| visit(&mut Moved(inner, by)));
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        self.0.focusable(id, bounds + self.1, state);
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        self.0.container(id, bounds + self.1);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        moved: Vector,
        state: &mut dyn Scrollable,
    ) {
        let by = self.1;
        self.0
            .scrollable(id, bounds + by, content + by, moved, state);
    }

    fn text_input(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn TextInput) {
        self.0.text_input(id, bounds + self.1, state);
    }

    fn text(&mut self, id: Option<&Id>, bounds: Rectangle, text: &str) {
        self.0.text(id, bounds + self.1, text);
    }

    fn custom(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        if let Some(node) = state.downcast_mut::<access::Node>() {
            // It says its place itself, too.
            node.bounds = node.bounds + self.1;
        }
        self.0.custom(id, bounds + self.1, state);
    }
}

/// What stands below the rows, with its state and its place.
type Foot<'a, Message, R> = (Element<'a, Message, R>, Tree, Node);

impl<'a, Key, Message, R> List<'a, Key, Message, R>
where
    Key: Ord + Clone + 'static,
    R: iced_core::Renderer,
{
    /// Lays out what stands below the rows, whose height decides whether there is a bar beside it.
    fn lay_foot(
        &mut self,
        state: &mut State<Key>,
        trees: &mut Vec<Tree>,
        renderer: &R,
        limits: &Limits,
    ) -> Option<Foot<'a, Message, R>> {
        self.foot_height = 0.0;
        let was = state.slots.last() == Some(&Slot::Foot);
        let before = was.then(|| (state.slots.pop(), trees.pop()).1).flatten();
        let mut content = self.foot.take()?;
        let mut tree = before.unwrap_or_else(|| Tree::new(&content));
        tree.diff(&content);
        let mut laid: Option<(f32, Node)> = None;
        for _ in 0..2 {
            let size = self.takes_up(limits, self.plan().total() as f32);
            let places = self.places(Rectangle::with_size(size), 0.0);
            let clear = self.clear.filter(|_| places.extent.scrolls());
            let most = clear.map_or(f32::INFINITY, |clear| places.track.x - clear);
            let sides = self.look.sides;
            let width = (places.rows.width - 2.0 * sides).min(most - places.rows.x - sides);
            let width = width.max(0.0);
            if laid.as_ref().is_some_and(|(before, _)| *before == width) {
                break;
            }
            let room = Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
            let node = content.as_widget_mut().layout(&mut tree, renderer, &room);
            self.foot_height = node.size().height;
            laid = Some((width, node));
        }
        let (_, node) = laid?;
        let size = Size::new(node.size().width + 2.0 * self.look.sides, self.foot_height);
        let node = node.move_to(Point::new(self.look.sides, 0.0));
        Some((content, tree, Node::with_children(size, vec![node])))
    }
}

impl<Key, Message, R> Widget<Message, Theme, R> for List<'_, Key, Message, R>
where
    Key: Ord + Clone + 'static,
    R: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Key>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(self.fresh())
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State<Key>>();
        if state.who != self.who {
            *state = self.fresh();
            tree.children.clear();
        }
        state.focused &= self.takes_keys();
        // The rows follow in the layout, which knows what is in sight.
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.size.0, self.size.1)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let height = self.size.1;
        let state = tree.state.downcast_mut::<State<Key>>();
        // The same view may be laid out more than once, and there is only one of it.
        if state.slots.last() == Some(&Slot::Foot)
            && let Some(content) = self.built.pop()
        {
            self.foot = Some(content);
        }
        if state.slots.first() == Some(&Slot::Empty)
            && let Some(content) = self.built.pop()
        {
            self.empty = Some(content);
        }
        let foot = self.lay_foot(state, &mut tree.children, renderer, limits);
        let mut inside = self.plan().total() as f32;
        if self.is_bare() && height == Length::Shrink {
            let places = self.places(Rectangle::with_size(limits.max()), 0.0);
            let (above, below) = self.around();
            let height = (places.rows.height - above - below).max(0.0);
            let room = Limits::new(Size::ZERO, Size::new(places.rows.width, height));
            if let Some(empty) = &mut self.empty {
                let mut tree = Tree::new(&*empty);
                let node = empty.as_widget_mut().layout(&mut tree, renderer, &room);
                inside = above + node.size().height + below;
            }
        }
        let size = self.takes_up(limits, inside);
        let parts = self.in_sight(state, Rectangle::with_size(size));
        let places = self.places(Rectangle::with_size(size), state.offset);
        let clear = self.clear.filter(|_| places.extent.scrolls());
        let most = clear.map_or(f32::INFINITY, |clear| places.track.x - clear);

        let slots = std::mem::take(&mut state.slots);
        let mut before: Vec<_> = slots.into_iter().zip(tree.children.drain(..)).collect();
        self.built.clear();
        let mut nodes = Vec::new();
        for (slot, place) in parts {
            let Some(mut content) = self.content(&slot) else {
                continue;
            };
            let known = before.iter().position(|(other, _)| other.is(&slot));
            let mut child = match known {
                // What a control in the row remembers goes with the row and not with its place.
                Some(at) => before.swap_remove(at).1,
                None => Tree::new(&content),
            };
            if known.is_some() {
                child.diff(&content);
            }
            let sides = match slot {
                Slot::Empty | Slot::Foot => 0.0,
                Slot::Row(..) | Slot::Draft(_) | Slot::Heading(_) => self.look.sides,
            };
            let below = match slot {
                Slot::Row(..) | Slot::Draft(_) => self.look.below(),
                _ => 0.0,
            };
            let height = (place.height - below).max(0.0);
            let width = (place.width - 2.0 * sides).min(most - place.x - sides);
            let room = Size::new(width.max(0.0), height);
            let limits = Limits::new(Size::ZERO, room);
            let node = content
                .as_widget_mut()
                .layout(&mut child, renderer, &limits);
            let y = ((height - node.size().height) / 2.0).max(0.0);
            let node = node.move_to(Point::new(sides, y));
            nodes.push(Node::with_children(place.size(), vec![node]).move_to(place.position()));
            state.slots.push(slot);
            tree.children.push(child);
            self.built.push(content);
        }
        if let Some((content, child, node)) = foot {
            let y = places.seen(self.plan().total()) - self.foot_height;
            nodes.push(node.move_to(Point::new(places.rows.x, y)));
            state.slots.push(Slot::Foot);
            tree.children.push(child);
            self.built.push(content);
        }
        layout::Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State<Key>>();
        let (id, bounds) = (self.id.as_ref(), layout.bounds());
        let role = if self.cells.is_some() {
            Role::Grid
        } else {
            Role::List
        };
        let info = Info::new(role, self.label.clone());
        if self.takes_keys() {
            crate::focus::no_text(operation, id, bounds, state);
        }
        access::report(operation, id, bounds, &info, state.focused);
        if self.holds(state) {
            operation.custom(None, bounds, &mut Held);
        }
        let places = self.places(bounds, state.laid.0);
        self.tell_drag(state, &places, bounds, operation);
        let content = if self.is_across() {
            Rectangle {
                x: places.rows.x - places.extent.offset as f32,
                width: self.plan().total() as f32,
                ..places.rows
            }
        } else if self.is_bare() {
            // What stands there without rows has all the room, and nothing scrolls.
            places.rows
        } else {
            Rectangle {
                y: places.seen(0.0),
                height: self.plan().total() as f32,
                ..places.rows
            }
        };
        // Told before its rows, so that what follows it is not the list, which does that itself, but what
        // is around it.
        if let Some(seen) = self.cursor_seen(state, layout, places.rows) {
            operation.custom(None, seen, &mut Spot::Row);
        }
        // The rows stand where they are seen, so there is nothing to move.
        // On wish it is told as iced would have it: where they would stand, and how far that is moved.
        let moved = Vector::new(
            0.0,
            if self.by_dots {
                places.rows.y - content.y
            } else {
                0.0
            },
        );
        #[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
        operation.custom(None, places.rows, &mut crate::focus::Slow);
        match self.across.as_ref().filter(|across| across.scrolls()) {
            Some(across) => {
                // The columns, too, stand where they are seen.
                let content = Rectangle {
                    x: content.x - across.now(),
                    width: content.width + across.farthest(),
                    ..content
                };
                let mut both = Both(state, across);
                operation.scrollable(id, places.rows, content + moved, moved, &mut both);
            }
            None => operation.scrollable(id, places.rows, content + moved, moved, state),
        }
        let renamed = self.renamed.as_ref().map(|one| &one.key);
        let choice = (
            self.chosen,
            self.cells.is_some(),
            self.ways.is_chosen.as_deref(),
        );
        let focused = self.has_keys(state);
        #[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
        let mut asked = None;
        operation.traverse(&mut |operation| {
            let mut all = Moved(operation, moved);
            let operation: &mut dyn Operation = &mut all;
            let parts = self.built.iter_mut().zip(&mut tree.children);
            let slots = state.slots.iter().zip(layout.children());
            for ((part, child), (slot, place)) in parts.zip(slots) {
                let Some(inner) = place.children().next() else {
                    continue;
                };
                let part = part.as_widget_mut();
                let Slot::Row(row, key) = slot else {
                    if let (Slot::Draft(_), Some(draft)) = (slot, &self.draft) {
                        let at = (self.keys.draft, self.keys.len());
                        draft.report(operation, at, place.bounds());
                    }
                    part.operate(child, inner, renderer, operation);
                    continue;
                };
                let status = RowStatus {
                    focused,
                    ..status(self.pressed.as_ref(), choice, state, *row, key)
                };
                let level = self.tree.as_ref().map(|(_, level)| level(*row));
                let info = Info {
                    role: Role::Row,
                    label: (self.name)(*row),
                    description: None,
                    state: access::State {
                        expanded: level.and_then(|level| level.open),
                        level: level.map(|level| level.depth + 1),
                        checked: Some(status.chosen),
                        position: Some((row + 1, self.keys.len())),
                        ..access::State::default()
                    },
                };
                let focused = status.focused && status.cursor;
                let is_row = focused && self.cells.is_none();
                access::report(operation, None, place.bounds(), &info, is_row);
                #[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
                {
                    let mut asks = access::AsksRow(None);
                    operation.custom(None, place.bounds(), &mut asks);
                    if let Some(wish) = asks.0 {
                        asked = Some((key.clone(), wish));
                    }
                }
                if status.cursor {
                    let at = content_of(&self.look, place.bounds());
                    if let Some(cells) = &self.cells {
                        cells.report(operation, *row, focused, level, at);
                    }
                }
                if status.cursor || renamed == Some(key) {
                    part.operate(child, inner, renderer, operation);
                } else {
                    part.operate(child, inner, renderer, &mut Words(operation));
                }
            }
        });
        #[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
        if asked.is_some() {
            state.asked = asked;
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State<Key>>();
        let mut with = With {
            renderer,
            clipboard,
            shell,
            viewport,
        };
        self.handle(state, &mut tree.children, event, layout, cursor, &mut with);
        self.tell_scroll(state, layout.bounds(), shell);
        self.tell_top(state, layout.bounds(), shell);
        self.tell_room(state, layout.bounds(), shell);
        self.tell_gone(state, shell);
        self.tell_draft_gone(state, shell);
        if state.offset != state.laid.0 && shell.is_empty() {
            // With a message the view is built anew and laid out anyhow, and the rows would be laid out twice.
            shell.invalidate_layout();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &R,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State<Key>>();
        let places = self.places(layout.bounds(), state.laid.0);
        if let Some(drags) = self.grabbing(state, &places, self.pointer(state, cursor)) {
            return drags;
        }
        if !cursor.is_over(places.rows) {
            return mouse::Interaction::default();
        }
        let parts = self.built.iter().zip(&tree.children).zip(layout.children());
        let each = parts.filter_map(|((part, child), place)| {
            let place = place.children().next()?;
            let part = part.as_widget();
            Some(part.mouse_interaction(child, place, cursor, viewport, renderer))
        });
        let inside = each.max().unwrap_or_default();
        // What is in the row says it first.
        if inside == mouse::Interaction::None
            && let Some(own) = self.look.pointer
            && let Some(at) = cursor.position()
            && self.row_at(&places, at).is_some()
        {
            return own;
        }
        inside
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State<Key>>();
        let bounds = layout.bounds();
        let places = self.places(bounds, state.laid.0);
        let Some(seen) = places.rows.intersection(viewport) else {
            return;
        };
        let pointer = self.pointer(state, cursor);
        // A row that is partly in sight must not take the pointer outside.
        let cursor = if cursor.is_over(seen) {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };
        let (held, goal) = self.in_hand(state, &places, pointer);
        let mut has_cursor = false;
        let choice = (
            self.chosen,
            self.cells.is_some(),
            self.ways.is_chosen.as_deref(),
        );
        renderer.with_layer(seen, |renderer| {
            let parts = self.built.iter().zip(&tree.children);
            let slots = state.slots.iter().zip(layout.children());
            for ((part, child), (slot, place)) in parts.zip(slots) {
                let at = place.bounds();
                let Some(inside) = at.intersection(&seen) else {
                    continue;
                };
                let (mut style, mut cell) = (*style, None);
                if let Slot::Row(row, key) = slot {
                    let status = RowStatus {
                        held: held == Some(*row),
                        goal: goal == Some(*row),
                        naming: self.renamed.as_ref().is_some_and(|one| one.key == *key),
                        focused: self.has_keys(state),
                        ..status(self.pressed.as_ref(), choice, state, *row, key)
                    };
                    has_cursor |= status.cursor;
                    let status = RowStatus {
                        // The cell has it.
                        cursor: status.cursor && self.cells.is_none(),
                        ..status
                    };
                    let ground = self.ground(*row);
                    let at = Rectangle {
                        x: at.x + ground,
                        width: (at.width - ground).max(0.0),
                        height: (at.height - self.look.below()).max(0.0),
                        ..at
                    };
                    let mut look = match &self.pressed {
                        Some(pressed) => (pressed.paint)(*row, theme, status),
                        None => self.look.paint.style(theme, status),
                    };
                    if let Some(own) = &self.row_style {
                        look = own(*row, status, look);
                    }
                    style.text_color = look.text.unwrap_or(style.text_color);
                    look.draw(renderer, at);
                    let is_edited = self.renamed.as_ref().is_some_and(|one| one.key == *key);
                    // The field has an edge of its own.
                    let is_cursor = self.chosen.cursor() == Some(key) && !is_edited;
                    cell = Some((*row, is_cursor, state.focused));
                }
                let inner = content_of(&self.look, at);
                if let Some(cell) = cell {
                    self.draw_cells(renderer, theme, cell, (inner, inside), false);
                }
                if let Some(place) = place.children().next() {
                    let part = part.as_widget();
                    part.draw(child, renderer, theme, &style, place, cursor, &inside);
                }
                if let Some(cell) = cell {
                    self.draw_cells(renderer, theme, cell, (inner, inside), true);
                }
                // Above the edge of the ground, which may lie between two dots.
                if let (Slot::Row(..) | Slot::Draft(_), Some((line, color))) =
                    (slot, &self.look.line)
                    && line.height > 0.0
                {
                    let quad = renderer::Quad {
                        bounds: Rectangle {
                            // As a rule of iced: never between two dots.
                            y: (at.y + at.height - line.below - line.height).round(),
                            height: line.height,
                            ..at
                        },
                        snap: true,
                        ..renderer::Quad::default()
                    };
                    renderer.fill_quad(quad, color.style(theme, ()));
                }
            }
        });
        self.draw_beside(state, renderer, theme, layout, (places.rows, seen));
        self.draw_swipe(state, renderer, theme, layout, seen);
        self.draw_hand(state, renderer, theme, &places, pointer, viewport);
        if places.extent.scrolls() {
            let status = match (state.grip, state.over_thumb) {
                (Some(_), _) => BarStatus::Dragged,
                (None, true) => BarStatus::Hovered,
                (None, false) => BarStatus::Resting,
            };
            let rail = self.look.rail.style(theme, status);
            // Above the shadow of what is dragged.
            renderer.with_layer(*viewport, |renderer| {
                draw_bar(renderer, &rail, places.track, places.thumb());
            });
        }
        // The row of the cursor shows where the keyboard is. When it is out of sight, this does.
        if let Focus::Ring(ring) = self.look.focus
            && state.focused
            && !has_cursor
            // A heading in the hand is no matter of the keyboard.
            && held.is_none()
        {
            let color = ring.color.map_or_else(
                || Colors::of(theme).get(theme::Role::Text).into(),
                |color| color(theme),
            );
            let quad = renderer::Quad {
                bounds,
                border: Border {
                    color,
                    width: ring.width,
                    radius: ring.radius.into(),
                },
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, Color::TRANSPARENT);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let parts = self.built.iter_mut().zip(&mut tree.children);
        let each = parts.zip(layout.children()).filter_map(|(part, place)| {
            let place = place.children().next()?;
            let (part, child) = part;
            let part = part.as_widget_mut();
            part.overlay(child, place, renderer, viewport, translation)
        });
        let all: Vec<_> = each.collect();
        (!all.is_empty()).then(|| overlay::Group::with_children(all).overlay())
    }
}

impl<'a, Key, Message, R> From<List<'a, Key, Message, R>> for Element<'a, Message, R>
where
    Key: Ord + Clone + 'static,
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(list: List<'a, Key, Message, R>) -> Self {
        Self::new(list)
    }
}
