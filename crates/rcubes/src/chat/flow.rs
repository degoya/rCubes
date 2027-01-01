//! The messages below each other. Only those in sight are built.

use std::collections::VecDeque;
use std::rc::Rc;

use iced_core::keyboard::{self, Key as Pressed, key::Named};
use iced_core::layout::{Limits, Node};
use iced_core::mouse::{self, Button};
use iced_core::text::Renderer;
use iced_core::touch::{self, Finger};
use iced_core::widget::operation::scrollable::{AbsoluteOffset, RelativeOffset};
use iced_core::widget::operation::{Focusable, Scrollable};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Event, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme, Vector,
    Widget, border, overlay, renderer,
};

use super::stand::{Heights, Top, before};
use super::{Post, Side};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::focus::key;
use crate::icon::Icon;
use crate::input::{button, quietly};
use crate::list::{Keys, Wheel};
use crate::look::{self, ICED_NOTCH};
use crate::side::{Room, Side as Bar};
use crate::theme::{Colors, RADIUS, RING_WIDTH, Role as Ink};

/// How far an arrow goes.
const LINE: f64 = 40.0;
/// How far a finger goes before it is no tap any more.
const FAR: f32 = 10.0;
/// Between the button to the end and the lower edge.
const ABOVE: f32 = 12.0;
/// So many messages at the end are looked at to tell what is new. More at once is an old talk that was loaded.
const NEW: usize = 20;
/// So many letters of a new message are told.
const TOLD: usize = 1000;
/// What is lost when heights are added.
const NOTHING: f64 = 0.01;

type Build<'a, Message, R> = Rc<dyn Fn(usize) -> Post<'a, Message, R> + 'a>;

/// Messages of two sides below each other. See the [module](super).
///
/// It begins at the end and stays there while more arrives. Whoever reads further up stays at the same line, and
/// gets a button that leads back when the program has [words](Self::to_end) for it. A message of one's own
/// leads to the end, too.
///
/// It fills the room it gets and scrolls by itself: do not put it into a scrollable. Only the messages in sight
/// are built, so ten thousand are as quick as ten. What a control in a message remembers is lost once it is out
/// of sight; what is marked in a [`Rich`](crate::rich::Rich) is not, because the program has it.
pub struct Chat<'a, Key, Message, R = iced_widget::Renderer> {
    label: String,
    id: Option<Id>,
    keys: Keys<'a, Key>,
    post: Build<'a, Message, R>,
    look: look::Chat,
    size: (Length, Length),
    /// The button that leads to the end. Only the chat hears of it.
    end: Option<Element<'a, (), R>>,
    empty: Option<Element<'a, Message, R>>,
    built: Vec<Element<'a, Message, R>>,
}

impl<'a, Key, Message, R> Chat<'a, Key, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// The label says what it is for whoever cannot see it. The keys tell the messages apart, the oldest one
    /// first, and `post` builds one. It is asked for those in sight, and for new ones at the end.
    pub fn new(
        label: impl Into<String>,
        keys: Keys<'a, Key>,
        post: impl Fn(usize) -> Post<'a, Message, R> + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            id: None,
            keys,
            post: Rc::new(post),
            look: look::Chat::default(),
            size: (Length::Fill, Length::Fill),
            end: None,
            empty: None,
            built: Vec::new(),
        }
    }

    /// The words of a button that leads to the end. It is there while somebody reads further up.
    #[must_use]
    pub fn to_end(mut self, words: impl Into<String>) -> Self {
        // no-keyboard: a `Button` is a stop already
        let button = button(words, Some(())).icon(Icon::MoveDown);
        self.end = Some(button.into());
        self
    }

    /// What stands there while there are no messages.
    #[must_use]
    pub fn empty(mut self, content: impl Into<Element<'a, Message, R>>) -> Self {
        self.empty = Some(content.into());
        self
    }

    /// Names it whatever its label says. Another talk at this place needs another id, and begins at its end.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How wide it is, else all there is.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.size.0 = width.into();
        self
    }

    /// How high it is, else all there is.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.size.1 = height.into();
        self
    }

    /// Looks as the program says.
    #[must_use]
    pub fn look(mut self, look: look::Chat) -> Self {
        self.look = look;
        self
    }

    fn who(&self) -> u64 {
        self.id.as_ref().map_or_else(|| key(&self.label), key)
    }

    /// The room beside the bar.
    fn width_of(&self, all: f32) -> f32 {
        (all - self.look.bars.bar.room()).max(0.0)
    }

    fn bar(&self, bounds: Rectangle, state: &State<Key>) -> Room {
        let wide = self.look.bars.bar.room();
        Room {
            area: Rectangle::default(),
            bar: Rectangle {
                x: bounds.x + bounds.width - wide,
                width: wide,
                ..bounds
            },
            page: f64::from(bounds.height),
            total: state.total,
            down: true,
            notch: 0.0,
        }
    }
}

struct State<Key> {
    who: u64,
    focused: bool,
    /// The message at the upper edge, once something was laid out.
    top: Option<Top<Key>>,
    /// The end is in sight, and stays there.
    at_end: bool,
    /// Somebody marks something in a message, and nothing moves under the hand.
    held: bool,
    heights: Heights,
    /// The first message and the last one, and how many there were.
    first: Option<Key>,
    last: Option<Key>,
    /// How high all of it is, and how much is above the edge, as far as anybody knows.
    total: f64,
    offset: f64,
    width: f32,
    page: f64,
    /// The messages that are built.
    slots: Vec<(usize, Key, String)>,
    /// An operation scrolled it.
    stale: bool,
    bar: Bar,
    wheel: Wheel,
    touch: Option<Touch>,
    /// The last message that was told, and its words.
    told: Option<Key>,
    news: String,
    /// It was laid out before, so what comes now is new.
    begun: bool,
}

/// The finger that is on the messages.
struct Touch {
    finger: Finger,
    from: Point,
    last: Point,
    scrolls: bool,
}

impl<Key> State<Key> {
    fn new(who: u64) -> Self {
        Self {
            who,
            focused: false,
            top: None,
            at_end: true,
            held: false,
            heights: Heights::default(),
            first: None,
            last: None,
            total: 0.0,
            offset: 0.0,
            width: 0.0,
            page: 0.0,
            slots: Vec::new(),
            stale: false,
            bar: Bar::default(),
            wheel: Wheel::default(),
            touch: None,
            told: None,
            news: String::new(),
            begun: false,
        }
    }

    /// So far down, or up. Whether there was a way to go.
    fn by(&mut self, by: f64) -> bool {
        let Some(top) = self.top.as_mut().filter(|_| by.is_finite()) else {
            return false;
        };
        let at_start = top.at == 0 && top.into <= 0.0;
        if by == 0.0 || (by > 0.0 && self.at_end) || (by < 0.0 && at_start) {
            return false;
        }
        top.into += by;
        self.at_end = false;
        true
    }

    fn finish(&mut self) -> bool {
        !std::mem::replace(&mut self.at_end, true)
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

/// For the focus, which brings a control into sight, and for a program that leads somewhere.
struct Way<'s, Key> {
    state: &'s mut State<Key>,
    wanted: Option<f64>,
}

impl<Key> Scrollable for Way<'_, Key> {
    fn snap_to(&mut self, to: RelativeOffset<Option<f32>>) {
        if let Some(y) = to.y.filter(|y| y.is_finite()) {
            self.wanted = Some(f64::from(y) * (self.state.total - self.state.page).max(0.0));
        }
    }

    fn scroll_to(&mut self, to: AbsoluteOffset<Option<f32>>) {
        self.wanted = to.y.filter(|y| y.is_finite()).map(f64::from);
    }

    fn scroll_by(&mut self, by: AbsoluteOffset, _: Rectangle, _: Rectangle) {
        self.state.stale |= self.state.by(f64::from(by.y));
    }
}

/// A message that is laid out: its number, its content, what that remembers, and where it is.
struct Laid<'a, Message, R> {
    at: usize,
    name: String,
    content: Element<'a, Message, R>,
    tree: Tree,
    node: Node,
    /// With the room above it, and below the last one.
    height: f64,
}

/// Those that are laid out, one after the other.
type Row<'a, Message, R> = VecDeque<Laid<'a, Message, R>>;

impl<'a, Key, Message, R> Chat<'a, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// Lays one message out, as wide as it may be.
    fn lay(
        &self,
        at: usize,
        state: &mut State<Key>,
        trees: &mut Vec<(Key, Tree)>,
        renderer: &R,
        width: f32,
    ) -> Option<Laid<'a, Message, R>> {
        let key = self.keys.get(at)?;
        let post = (self.post)(at);
        let (side, name) = (post.side, post.name());
        let mut content = post.build(&self.look);
        let mut tree = match trees.iter().position(|(other, _)| *other == key) {
            Some(known) => {
                let mut tree = trees.swap_remove(known).1;
                tree.diff(&content);
                tree
            }
            None => Tree::new(&content),
        };
        let gap = self.look.gap;
        let room = (width - 2.0 * gap).max(0.0);
        // A narrow window has other needs for that room.
        let inset = self.look.inset.min(room / 8.0);
        let most = (room - inset).min(self.look.most);
        let limits = Limits::new(Size::ZERO, Size::new(most, f32::INFINITY));
        let node = content.as_widget_mut().layout(&mut tree, renderer, &limits);
        let size = node.size();
        let x = match side {
            Side::Own => width - gap - size.width,
            Side::Other => gap,
        };
        let is_last = at + 1 == self.keys.len();
        let height = size.height + if is_last { 2.0 * gap } else { gap };
        let height = f64::from(height);
        state.heights.note(at, height);
        Some(Laid {
            at,
            name,
            content,
            tree,
            node: node.move_to(Point::new(x, gap)),
            height,
        })
    }

    /// Notes which messages came and went since the last time, and what there is to tell of them.
    fn notice(&self, state: &mut State<Key>) {
        let len = self.keys.len();
        let (first, last) = (
            self.keys.get(0),
            len.checked_sub(1).and_then(|at| self.keys.get(at)),
        );
        let was = state.heights.len();
        if first != state.first || len != was {
            let more = before(state.first.as_ref(), was, &self.keys);
            state.heights.fit(more, len);
        }
        if let Some(top) = &mut state.top
            && self.keys.get(top.at).as_ref() != Some(&top.key)
        {
            match self.keys.find(&top.key) {
                Some(at) => top.at = at,
                // It is gone. What is in its place now is the nearest.
                None => match self.keys.get(top.at.min(len.saturating_sub(1))) {
                    Some(key) => {
                        *top = Top {
                            key,
                            at: top.at.min(len - 1),
                            into: 0.0,
                        }
                    }
                    None => state.top = None,
                },
            }
        }
        let newest = || (0..len).rev().take(NEW);
        let is_lost = |known: &Option<Key>| {
            known.is_some() && !newest().any(|at| self.keys.get(at) == *known)
        };
        let new = |known: &Option<Key>| {
            let found = newest()
                .take_while(|at| self.keys.get(*at) != *known)
                .collect::<Vec<_>>();
            // The one that is known is gone, has another key or is far away. Then only the last one is new,
            // and only when there are more than before.
            let most = if is_lost(known) {
                usize::from(len > was)
            } else if found.len() == NEW {
                1
            } else {
                NEW
            };
            found.into_iter().take(most)
        };
        if state.begun && last != state.last {
            let own = new(&state.last).any(|at| (self.post)(at).side == Side::Own);
            state.at_end |= own;
        }
        if last != state.told {
            if is_lost(&state.told) {
                // On from the one in its place.
                let mut old = newest().skip(usize::from(len > was));
                let old = old.find(|at| (self.post)(*at).grows.is_none());
                state.told = old.and_then(|at| self.keys.get(at));
            }
            let mut said = Vec::new();
            for at in new(&state.told).collect::<Vec<_>>().into_iter().rev() {
                let post = (self.post)(at);
                // What follows it waits, too, or the order would be another one.
                if post.grows.is_some() {
                    break;
                }
                state.told = self.keys.get(at);
                if state.begun && post.side == Side::Other {
                    said.push(post.name());
                }
            }
            if !said.is_empty() {
                let mut news = said.join("\n");
                if let Some((end, _)) = news.char_indices().nth(TOLD) {
                    news.truncate(end);
                    news.push('…');
                }
                if news == state.news {
                    // A screen reader says only what is something else than before.
                    news.push('\u{a0}');
                }
                state.news = news;
            }
        }
        (state.first, state.last, state.begun) = (first, last, true);
    }

    /// Lays out what is in sight, and one message more on each side for the focus to go to.
    fn stand(
        &self,
        state: &mut State<Key>,
        mut trees: Vec<(Key, Tree)>,
        renderer: &R,
        size: Size,
    ) -> Row<'a, Message, R> {
        let width = self.width_of(size.width);
        let page = f64::from(size.height);
        let mut row = Row::new();
        let Some(last) = self.keys.len().checked_sub(1) else {
            (state.top, state.total, state.offset) = (None, 0.0, 0.0);
            return row;
        };
        #[expect(clippy::float_cmp, reason = "the same width again")]
        let is_other = state.width != width;
        let share = state
            .top
            .as_ref()
            .filter(|_| is_other)
            .map(|top| top.into / state.heights.of(top.at).max(1.0));
        if is_other {
            state.heights.forget();
            state.width = width;
        }
        let mut lay =
            |at: usize, state: &mut State<Key>| self.lay(at, state, &mut trees, renderer, width);
        let mut into = 0.0;
        let mut first = last;
        let from = state.top.clone();
        let sticks = state.at_end && !state.held;
        if let Some(top) = from.filter(|_| !sticks) {
            (first, into) = (top.at, top.into);
            row.extend(lay(first, state));
            if let (Some(share), Some(one)) = (share, row.front()) {
                // Its lines break elsewhere, and about the same words are at the edge.
                into = share.clamp(0.0, 1.0) * one.height;
            }
            while into < 0.0 && first > 0 {
                first -= 1;
                let one = lay(first, state);
                into += one.as_ref().map_or(0.0, |one| one.height);
                if let Some(one) = one {
                    row.push_front(one);
                }
            }
            into = into.max(0.0);
        } else {
            row.extend(lay(last, state));
        }
        let mut high: f64 = row.iter().map(|one| one.height).sum();
        // Down to the lower edge.
        while high - into < page
            && let Some(next) = row.back().map(|one| one.at + 1).filter(|at| *at <= last)
            && let Some(one) = lay(next, state)
        {
            high += one.height;
            row.push_back(one);
            // Those that are far above are not needed.
            while row.len() > 1 && row[0].height <= into {
                into -= row[0].height;
                high -= row[0].height;
                row.pop_front();
                first += 1;
            }
        }
        let ends = row.back().is_some_and(|one| one.at == last);
        if sticks || (ends && high - into <= page + NOTHING) {
            // Up from the end, until it is full.
            while high < page
                && first > 0
                && let Some(one) = lay(first - 1, state)
            {
                first -= 1;
                high += one.height;
                row.push_front(one);
            }
            into = (high - page).max(0.0);
            state.at_end = true;
        }
        if state.held {
            // What has come under the hand does not lead to the end once it is let go.
            state.at_end = ends && high - into <= page + NOTHING;
        }
        while row.len() > 1 && row[0].height <= into {
            into -= row[0].height;
            row.pop_front();
            first += 1;
        }
        state.top = self.keys.get(first).map(|key| Top {
            key,
            at: first,
            into,
        });
        if first > 0
            && let Some(one) = lay(first - 1, state)
        {
            into += one.height;
            row.push_front(one);
        }
        if let Some(next) = row.back().map(|one| one.at + 1).filter(|at| *at <= last)
            && let Some(one) = lay(next, state)
        {
            row.push_back(one);
        }
        let above;
        (state.total, above) = state.heights.sums(first);
        state.offset = above + state.top.as_ref().map_or(0.0, |top| top.into);
        if state.at_end {
            state.offset = (state.total - page).max(0.0);
        }
        (state.page, state.bar.offset) = (page, state.offset);
        // In whole dots, or letters would tremble.
        let mut y = -into;
        for one in &mut row {
            let place = Point::new(0.0, y.round() as f32);
            let node = std::mem::take(&mut one.node);
            let size = Size::new(width, one.height as f32);
            one.node = Node::with_children(size, vec![node]).move_to(place);
            y += one.height;
        }
        row
    }

    /// Goes to a place that the bar or a program asked for.
    fn go(&self, state: &mut State<Key>, offset: f64) -> bool {
        if offset >= state.total - state.page - NOTHING {
            return state.finish();
        }
        let (at, into) = state.heights.at(offset);
        let Some(key) = self.keys.get(at) else {
            return false;
        };
        state.top = Some(Top { key, at, into });
        state.at_end = false;
        true
    }

    /// Where a key leads. Whether it was one for that.
    fn key(&self, state: &mut State<Key>, pressed: &Pressed) -> bool {
        let page = (state.page - LINE).max(LINE);
        let Pressed::Named(pressed) = pressed else {
            return false;
        };
        _ = match pressed {
            Named::ArrowUp => state.by(-LINE),
            Named::ArrowDown => state.by(LINE),
            Named::PageUp => state.by(-page),
            Named::PageDown => state.by(page),
            Named::Home => self.go(state, 0.0),
            Named::End => state.finish(),
            _ => return false,
        };
        true
    }

    /// What a finger does. `true` while it scrolls.
    fn finger(state: &mut State<Key>, event: touch::Event, bounds: Rectangle) -> Option<Dragged> {
        match event {
            touch::Event::FingerPressed { id, position } => {
                if state.touch.is_none() && bounds.contains(position) {
                    state.touch = Some(Touch {
                        finger: id,
                        from: position,
                        last: position,
                        scrolls: false,
                    });
                }
                None
            }
            touch::Event::FingerMoved { id, position } => {
                let touch = state.touch.as_mut().filter(|touch| touch.finger == id)?;
                let begins = !touch.scrolls && (position.y - touch.from.y).abs() > FAR;
                touch.scrolls |= begins;
                if !touch.scrolls {
                    return None;
                }
                let by = touch.last.y - position.y;
                touch.last = position;
                state.by(f64::from(by));
                Some(if begins {
                    Dragged::Begins(id, position)
                } else {
                    Dragged::Goes
                })
            }
            touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. } => {
                let touch = state.touch.take_if(|touch| touch.finger == id)?;
                touch.scrolls.then_some(Dragged::Goes)
            }
        }
    }
}

/// A finger that scrolls.
enum Dragged {
    /// It was on something until now, which does not have it any more.
    Begins(Finger, Point),
    Goes,
}

impl<'a, Key, Message, R> Widget<Message, Theme, R> for Chat<'a, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Key>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Key>::new(self.who()))
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State<Key>>();
        if state.who != self.who() {
            *state = State::new(self.who());
            tree.children.clear();
        }
        // The messages follow in the layout, which knows what is in sight.
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.size.0, self.size.1)
    }

    /// The first child is the button to the end, or what stands there without messages. The others are the
    /// messages.
    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let size = limits.resolve(self.size.0, self.size.1, limits.max());
        let state = tree.state.downcast_mut::<State<Key>>();
        self.notice(state);
        let mut children = std::mem::take(&mut tree.children).into_iter();
        let extra = children.next();
        let slots = std::mem::take(&mut state.slots).into_iter();
        let trees = slots.map(|(_, key, _)| key).zip(children).collect();
        let row = self.stand(state, trees, renderer, size);

        let mut extra = extra.unwrap_or_else(Tree::empty);
        let room = Limits::new(Size::ZERO, size);
        let mut node = Node::new(Size::ZERO);
        if self.keys.is_empty() {
            if let Some(empty) = &mut self.empty {
                extra.diff(&*empty);
                node = empty.as_widget_mut().layout(&mut extra, renderer, &room);
            }
        } else if let Some(end) = self.end.as_mut().filter(|_| !state.at_end) {
            extra.diff(&*end);
            node = end.as_widget_mut().layout(&mut extra, renderer, &room);
            let of = node.size();
            node = node.move_to(Point::new(
                ((size.width - of.width) / 2.0).round(),
                (size.height - of.height - ABOVE).max(0.0).round(),
            ));
        } else {
            extra = Tree::empty();
        }
        let mut nodes = vec![node];
        tree.children = vec![extra];
        self.built.clear();
        for one in row {
            if let Some(key) = self.keys.get(one.at) {
                state.slots.push((one.at, key, one.name));
                nodes.push(one.node);
                tree.children.push(one.tree);
                self.built.push(one.content);
            }
        }
        Node::with_children(size, nodes)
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
        crate::focus::no_text(operation, id, bounds, state);
        let info = Info::new(Role::List, self.label.clone());
        access::report(operation, id, bounds, &info, state.focused);
        let seen = Rectangle {
            width: self.width_of(bounds.width),
            ..bounds
        };
        let content = Rectangle {
            y: bounds.y - state.offset as f32,
            height: state.total as f32,
            ..seen
        };
        let mut way = Way {
            state,
            wanted: None,
        };
        // The messages stand where they are seen, so there is nothing to move.
        operation.scrollable(id, seen, content, Vector::ZERO, &mut way);
        if let Some(wanted) = way.wanted {
            state.stale |= self.go(state, wanted);
        }
        let len = self.keys.len();
        operation.traverse(&mut |operation| {
            let mut places = layout.children();
            let mut trees = tree.children.iter_mut();
            let (extra, place) = (trees.next(), places.next());
            let parts = self.built.iter_mut().zip(trees).zip(places);
            for (((part, child), place), (at, _, name)) in parts.zip(&state.slots) {
                let mut info = Info::new(Role::ListItem, name.clone());
                info.state.position = Some((at + 1, len));
                access::report(operation, None, place.bounds(), &info, false);
                if let Some(inner) = place.children().next() {
                    let part = part.as_widget_mut();
                    part.operate(child, inner, renderer, operation);
                }
            }
            if let (Some(tree), Some(place)) = (extra, place) {
                if self.keys.is_empty() {
                    if let Some(empty) = &mut self.empty {
                        let empty = empty.as_widget_mut();
                        empty.operate(tree, place, renderer, operation);
                    }
                } else if let Some(end) = self.end.as_mut().filter(|_| place.bounds().height > 0.0)
                {
                    end.as_widget_mut()
                        .operate(tree, place, renderer, operation);
                }
            }
        });
        if !state.news.is_empty() {
            let info = Info::new(Role::Status, state.news.clone());
            access::report(operation, None, bounds, &info, false);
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
        let event = &*crate::focus::keypad::meant(event);
        let bounds = layout.bounds();
        let Some(seen) = bounds.intersection(viewport) else {
            return;
        };
        let state = tree.state.downcast_mut::<State<Key>>();
        let mut moved = std::mem::take(&mut state.stale);
        let mut places = layout.children();
        let mut trees = tree.children.iter_mut();
        let (extra, place) = (trees.next(), places.next());
        let mut inside = cursor;
        if let (Some(tree), Some(place)) = (extra, place) {
            if self.keys.is_empty() {
                if let Some(empty) = &mut self.empty {
                    let empty = empty.as_widget_mut();
                    empty.update(
                        tree, event, place, cursor, renderer, clipboard, shell, viewport,
                    );
                }
            } else if let Some(end) = self.end.as_mut().filter(|_| place.bounds().height > 0.0) {
                let pressed = quietly(shell, |shell| {
                    let end = end.as_widget_mut();
                    end.update(
                        tree, event, place, cursor, renderer, clipboard, shell, viewport,
                    );
                });
                if pressed {
                    // The button goes, and the keyboard has to be somewhere.
                    state.focused = true;
                    moved |= state.finish();
                }
                if cursor.is_over(place.bounds()) {
                    inside = mouse::Cursor::Unavailable;
                }
            }
        }

        let room = self.bar(bounds, state);
        if !shell.is_event_captured() {
            let at = state.bar.offset;
            if state
                .bar
                .update(event, inside, false, &room, &self.look.bars.bar)
            {
                let to = state.bar.offset;
                if (to - at).abs() > 0.0 {
                    moved |= self.go(state, to);
                }
                shell.capture_event();
                shell.request_redraw();
            }
        }
        if cursor.is_over(room.bar) && room.scrolls() {
            inside = mouse::Cursor::Unavailable;
        }

        let dragged = match event {
            Event::Touch(event) if !shell.is_event_captured() => Self::finger(state, *event, seen),
            _ => None,
        };
        let lost;
        let event = match dragged {
            Some(Dragged::Goes) => {
                shell.capture_event();
                None
            }
            Some(Dragged::Begins(id, position)) => {
                lost = Event::Touch(touch::Event::FingerLost { id, position });
                Some(&lost)
            }
            None => Some(event),
        };
        moved |= dragged.is_some();
        if let Some(event) = event {
            let was = shell.is_event_captured();
            // One that is only partly in sight does not count outside.
            let inside = if inside.is_over(seen) || state.held {
                inside
            } else {
                mouse::Cursor::Unavailable
            };
            for ((part, child), place) in self.built.iter_mut().zip(trees).zip(places) {
                if let Some(inner) = place.children().next() {
                    part.as_widget_mut().update(
                        child, event, inner, inside, renderer, clipboard, shell, &seen,
                    );
                }
            }
            let taken = shell.is_event_captured() && !was;
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(button)) => {
                    let over = inside.is_over(seen);
                    state.held = over && taken && *button == Button::Left;
                    state.focused = over && !shell.is_event_captured();
                    if state.focused {
                        shell.request_redraw();
                    }
                }
                Event::Touch(touch::Event::FingerPressed { position, .. })
                    if state.focused && !seen.contains(*position) =>
                {
                    state.focused = false;
                    shell.request_redraw();
                }
                Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) => {
                    moved |= std::mem::take(&mut state.held);
                }
                Event::Window(iced_core::window::Event::Unfocused) => {
                    moved |= std::mem::take(&mut state.held);
                }
                Event::Mouse(mouse::Event::WheelScrolled { delta })
                    if !shell.is_event_captured() && inside.is_over(seen) =>
                {
                    let notch = self.look.bars.notch.unwrap_or(ICED_NOTCH);
                    let by = state.wheel.turn(*delta, f64::from(notch), 0.0);
                    if state.by(by) {
                        moved = true;
                        shell.capture_event();
                    }
                }
                Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                    if state.focused && !shell.is_event_captured() && modifiers.is_empty() =>
                {
                    if self.key(state, key) {
                        moved = true;
                        shell.capture_event();
                    }
                }
                _ => {}
            }
        }
        if moved {
            shell.invalidate_layout();
            shell.request_redraw();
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
        let bounds = layout.bounds();
        let mut places = layout.children();
        let mut trees = tree.children.iter();
        if let (Some(tree), Some(place)) = (trees.next(), places.next())
            && cursor.is_over(place.bounds())
        {
            let (empty, end) = (self.empty.as_ref(), self.end.as_ref());
            let one = if self.keys.is_empty() {
                empty.map(|empty| {
                    let empty = empty.as_widget();
                    empty.mouse_interaction(tree, place, cursor, viewport, renderer)
                })
            } else {
                end.map(|end| {
                    let end = end.as_widget();
                    end.mouse_interaction(tree, place, cursor, viewport, renderer)
                })
            };
            return one.unwrap_or_default();
        }
        let room = self.bar(bounds, state);
        if !cursor.is_over(bounds) || (room.scrolls() && cursor.is_over(room.bar)) {
            return mouse::Interaction::default();
        }
        let parts = self.built.iter().zip(trees).zip(places);
        let all = parts.filter_map(|((part, child), place)| {
            let (part, inner) = (part.as_widget(), place.children().next()?);
            Some(part.mouse_interaction(child, inner, cursor, viewport, renderer))
        });
        all.max().unwrap_or_default()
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
        let Some(seen) = bounds.intersection(viewport) else {
            return;
        };
        let mut places = layout.children();
        let mut trees = tree.children.iter();
        let extra = trees.next().zip(places.next());
        let covered = extra.is_some_and(|(_, place)| cursor.is_over(place.bounds()));
        let inside = if cursor.is_over(seen) && !covered {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };
        renderer.with_layer(seen, |renderer| {
            for ((part, child), place) in self.built.iter().zip(trees).zip(places) {
                if place.bounds().intersects(&seen)
                    && let Some(inner) = place.children().next()
                {
                    let part = part.as_widget();
                    part.draw(child, renderer, theme, style, inner, inside, &seen);
                }
            }
        });
        renderer.with_layer(seen, |renderer| {
            let room = self.bar(bounds, state);
            state.bar.draw(renderer, theme, &room, &self.look.bars);
            let Some((tree, place)) = extra.filter(|(_, place)| place.bounds().height > 0.0) else {
                return;
            };
            if self.keys.is_empty() {
                if let Some(empty) = &self.empty {
                    let empty = empty.as_widget();
                    empty.draw(tree, renderer, theme, style, place, cursor, &seen);
                }
            } else if let Some(end) = &self.end {
                let end = end.as_widget();
                end.draw(tree, renderer, theme, style, place, cursor, &seen);
            }
        });
        if state.focused {
            // Inside the edge and above the messages, whose own grounds stay as they are.
            renderer.with_layer(seen, |renderer| {
                let ring = renderer::Quad {
                    bounds: bounds.shrink(RING_WIDTH),
                    border: border::rounded(RADIUS)
                        .width(RING_WIDTH)
                        .color(Colors::of(theme).get(Ink::Text)),
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(ring, Color::TRANSPARENT);
            });
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let viewport = layout.bounds().intersection(viewport)?;
        let mut places = layout.children();
        let mut trees = tree.children.iter_mut();
        let extra = trees.next().zip(places.next());
        let mut all = Vec::new();
        if let (Some((tree, place)), Some(empty)) = (extra, &mut self.empty)
            && self.keys.is_empty()
        {
            let empty = empty.as_widget_mut();
            all.extend(empty.overlay(tree, place, renderer, &viewport, moved));
        }
        for ((part, child), place) in self.built.iter_mut().zip(trees).zip(places) {
            if let Some(inner) = place.children().next() {
                let part = part.as_widget_mut();
                all.extend(part.overlay(child, inner, renderer, &viewport, moved));
            }
        }
        (!all.is_empty()).then(|| overlay::Group::with_children(all).overlay())
    }
}

impl<'a, Key, Message, R> From<Chat<'a, Key, Message, R>> for Element<'a, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(chat: Chat<'a, Key, Message, R>) -> Self {
        Self::new(chat)
    }
}
