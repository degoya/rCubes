//! The tabs as iced sees them.

use std::ops::Range;

use iced_core::keyboard::{self, Key as Pressed, Modifiers, key::Named};
use iced_core::layout::{self, Limits, Node};
use iced_core::mouse::{self, Button};
use iced_core::touch::{self, Finger};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Alignment, Background, Border, Clipboard, Color, Event, Font, Layout, Length, Point, Rectangle,
    Shell, Size, Theme, Vector, Widget, overlay, renderer, text, window,
};
use iced_widget::{Row, container};

use super::fit::{target, visible};
use super::{Tab, Tabs};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::carry::{Effect, Here, Report};
use crate::float::{Entry, Item, Listed, Open, Shape, Tooltip, paint};
use crate::focus::Held;
use crate::icon::{Icon, icon};
use crate::list::{Aim, Hand, edge, is_paste};
use crate::look::{self, Focus, TabStatus, TabStyle};
use crate::text::shortened;
use crate::theme::{self, Colors};

/// How far a tab is dragged before it moves.
const FAR: f32 = 5.0;
/// A finger may leave the row by so much while it drags a tab.
const WIDE: f32 = 24.0;
/// The room of the cross, and between it and the edge of its tab.
const CROSS: (f32, f32) = (24.0, 2.0);
/// The button of the list behind the tabs.
const MORE: &str = "\u{bb}";

/// What the pointer can be on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Tab(usize),
    Cross(usize),
    More,
}

/// What is held.
struct Press<Key> {
    /// The tab, `None` for the button behind them.
    key: Option<Key>,
    cross: bool,
    from: Point,
    /// It has gone far enough to move.
    moves: bool,
    finger: Option<Finger>,
    /// From where the event was to where that is in here, because of what is scrolled.
    moved: Vector,
}

/// Where everything stands, from the corner of the row.
#[derive(Default)]
struct Laid {
    shown: Range<usize>,
    /// The tabs with their marks. Those that do not show have no size.
    tabs: Vec<Rectangle>,
    more: Option<Rectangle>,
    /// How much shorter the marks are, where that depends on the words.
    insets: Vec<f32>,
    /// All tabs together, without the line below them.
    all: Size,
    /// Between two tabs.
    spacing: f32,
}

impl Laid {
    /// The gap that a point is over, counted with all tabs in their places, and where its mark stands.
    /// `None` beside the row, which a finger may leave a little.
    fn gap(&self, bounds: Rectangle, at: Point, by_finger: bool) -> Option<(usize, Rectangle)> {
        let row = if by_finger {
            bounds.expand(WIDE)
        } else {
            bounds
        };
        if !row.contains(at) {
            return None;
        }
        let moved = Vector::new(bounds.x, bounds.y);
        let place = |one: usize| self.tabs[one] + moved;
        // The nearest line, when there are several.
        let far = |one: &usize| {
            let place = place(*one);
            let (above, below) = (place.y, place.y + place.height);
            (above - at.y).max(at.y - below).max(0.0)
        };
        let near = self
            .shown
            .clone()
            .min_by(|one, two| far(one).total_cmp(&far(two)))?;
        let top = place(near).y;
        let in_line = |one: &usize| (place(*one).y - top).abs() < 0.5;
        let first = self.shown.clone().find(in_line)?;
        let before = self.shown.clone().filter(in_line);
        let before = before.filter(|one| place(*one).center_x() <= at.x);
        let gap = first + before.count();
        let half = self.spacing / 2.0;
        let edge = if gap > first {
            let place = place(gap - 1);
            place.x + place.width + half
        } else {
            place(first).x - half
        };
        let mark = Rectangle {
            x: (edge - 1.0).max(bounds.x),
            y: top,
            width: 2.0,
            height: place(near).height,
        };
        Some((gap, mark))
    }
}

struct State<Key> {
    /// Which tabs they are, so that others at this place do not go on with them.
    who: String,
    /// See [`Tabs::several`].
    id: Option<Id>,
    focused: bool,
    over: Option<Part>,
    press: Option<Press<Key>>,
    pointer: Point,
    list: Listed,
    laid: Laid,
    aim: Aim,
}

impl<Key> State<Key> {
    fn new(who: &str, several: bool) -> Self {
        Self {
            who: who.to_owned(),
            id: several.then(Id::unique),
            focused: false,
            over: None,
            press: None,
            pointer: Point::ORIGIN,
            list: Listed::default(),
            laid: Laid::default(),
            aim: Aim::default(),
        }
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

/// A tab that somebody drags, for what the tabs are a part of.
pub(crate) struct Dragged<Key> {
    pub key: Key,
    pub at: Point,
    /// Over its own row, which then says itself where it goes.
    pub at_home: bool,
}

fn state_of<Key: 'static>(tree: &Tree) -> Option<&State<Key>> {
    let is_one = tree.tag == tree::Tag::of::<State<Key>>();
    is_one.then(|| tree.state.downcast_ref())
}

/// What is dragged out of the tabs with this state.
pub(crate) fn dragged<Key: Clone + 'static>(
    tree: &Tree,
    bounds: Rectangle,
) -> Option<Dragged<Key>> {
    let state = state_of::<Key>(tree)?;
    let press = state.press.as_ref().filter(|press| press.moves)?;
    let by_finger = press.finger.is_some();
    Some(Dragged {
        key: press.key.clone()?,
        at: state.pointer,
        at_home: state.laid.gap(bounds, state.pointer, by_finger).is_some(),
    })
}

/// Where the pointer or the finger was that held a tab last.
pub(crate) fn pointer<Key: 'static>(tree: &Tree) -> Option<Point> {
    state_of::<Key>(tree).map(|state| state.pointer)
}

/// The number that a tab from elsewhere gets at this point, and the mark for it.
pub(crate) fn gap_at<Key: 'static>(
    tree: &Tree,
    bounds: Rectangle,
    at: Point,
) -> Option<(usize, Rectangle)> {
    state_of::<Key>(tree)?.laid.gap(bounds, at, false)
}

/// Whether the tabs themselves have the keyboard.
pub(crate) fn is_focused<Key: 'static>(tree: &Tree) -> bool {
    state_of::<Key>(tree).is_some_and(|state| state.focused)
}

pub(super) struct Strip<'a, Key, Message, R> {
    tabs: Tabs<'a, Key, Message, R>,
    look: look::Tabs,
    /// The faces of the tabs, then their crosses, then the button behind them.
    parts: Vec<Element<'a, Message, R>>,
    /// All tabs, for the list.
    items: Vec<Item<Message>>,
}

impl<'a, Key, Message, R> Strip<'a, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    pub fn new(mut tabs: Tabs<'a, Key, Message, R>) -> Self {
        let density = tabs.density;
        let look = tabs.look.take();
        let look = look.unwrap_or_else(|| look::Tabs::usual(density));
        let mut parts = Vec::with_capacity(tabs.tabs.len() * 2 + 1);
        for tab in &mut tabs.tabs {
            let chosen = tab.key == tabs.chosen;
            parts.push(face(tab, chosen, &look));
        }
        if let Some(closing) = &tabs.on_close
            && let Some(words) = &closing.words
        {
            parts.extend(tabs.tabs.iter().map(|_| {
                let cross = container(icon(Icon::Close, 14)).center(Length::Fill);
                let tip = Tooltip::new(cross, words.clone()).look(look.tip.clone());
                Element::from(tip)
            }));
        }
        let mut items = Vec::new();
        if let Some(more) = &tabs.more {
            let mut sign = shortened(MORE).shaping(look.shaping);
            if let Some(size) = look.text {
                sign = sign.points(size);
            }
            if let Some(font) = look.font {
                sign = sign.font(font);
            }
            let sign = tall(container(sign).padding(look.padding), &look);
            let tip = Tooltip::new(sign, more.words.clone()).look(look.tip.clone());
            parts.push(tip.into());
            items.extend(tabs.tabs.iter().map(|tab| {
                let chosen = tab.key == tabs.chosen;
                let send = (tabs.on_select)(tab.key.clone());
                let entry = Entry::value(tab.title.clone(), chosen, send);
                match tab.icon {
                    Some(icon) => entry.icon(icon),
                    None => entry,
                }
                .into()
            }));
        }
        Self {
            tabs,
            look,
            parts,
            items,
        }
    }
}

impl<Key, Message, R> Strip<'_, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone,
    R: text::Renderer<Font = Font>,
{
    fn count(&self) -> usize {
        self.tabs.tabs.len()
    }

    fn find(&self, key: &Key) -> Option<usize> {
        self.tabs.tabs.iter().position(|tab| tab.key == *key)
    }

    fn chosen(&self) -> Option<usize> {
        self.find(&self.tabs.chosen)
    }

    fn has_crosses(&self) -> bool {
        let closing = self.tabs.on_close.as_ref();
        closing.is_some_and(|closing| closing.words.is_some())
    }

    fn has_cross(&self, at: usize) -> bool {
        self.has_crosses() && self.tabs.tabs[at].closes
    }

    /// The place of a cross among the parts.
    fn cross_at(&self, at: usize) -> usize {
        self.count() + at
    }

    /// What the mouse or a finger holds now, for the tabs.
    fn dragged(&self) -> Option<&Hand> {
        let hand = self.tabs.goals.as_ref()?.hand;
        hand.filter(|hand| !hand.is_cut())
    }

    /// Says which tab is dragged and whether it can go there, or which tab would take what is dragged.
    fn tell_drag(&self, state: &State<Key>, bounds: Rectangle, operation: &mut dyn Operation) {
        let held = state.press.as_ref().filter(|press| press.moves);
        let tab = held.and_then(|press| {
            let key = press.key.as_ref()?;
            let tab = self.tabs.tabs.iter().find(|tab| tab.key == *key)?;
            Some((tab, press.finger))
        });
        let here = if let Some((tab, finger)) = tab {
            let hand = Hand::out_of(0, tab.title.clone(), false, finger);
            Report::holds(&hand, operation, bounds);
            let gap = self.gap(state, bounds);
            gap.map(|_| Here::does(Effect::Order))
        } else if let Some(hand) = self.dragged() {
            Report::holds(hand, operation, bounds);
            let over = state.aim.over.and_then(|at| self.tabs.tabs.get(at));
            over.map(|tab| Here::to(&tab.title))
        } else {
            return;
        };
        if let Some(here) = here {
            Report::Over(here).tell(operation, bounds);
        }
    }

    /// Whether this tab takes what is in the hand.
    fn takes(&self, at: usize) -> bool {
        let goals = self.tabs.goals.as_ref();
        goals.is_some_and(|goals| (goals.takes)(&self.tabs.tabs[at].key))
    }

    fn give(&self, at: usize, shell: &mut Shell<'_, Message>) {
        if let Some(goals) = &self.tabs.goals {
            shell.publish((goals.put)(self.tabs.tabs[at].key.clone()));
            shell.capture_event();
        }
    }

    fn takes_keys(&self) -> bool {
        !matches!(self.look.focus, Focus::Program) && self.count() > 0
    }

    /// The parts that show now, with their places among all parts.
    fn seen(&self, laid: &Laid) -> Vec<usize> {
        let crosses = laid.shown.clone().filter(|at| self.has_cross(*at));
        let crosses = crosses.map(|at| self.cross_at(at));
        let more = laid.more.map(|_| self.parts.len() - 1);
        laid.shown.clone().chain(crosses).chain(more).collect()
    }

    fn is_all_shown(&self, laid: &Laid) -> bool {
        laid.shown.len() == self.count()
    }

    /// What the mark takes below a face.
    fn below(&self) -> f32 {
        self.look.mark.0 + self.look.mark_gap
    }

    /// How much shorter than its tab the mark is at each side.
    fn inset(&self, laid: &Laid, part: Part) -> f32 {
        match part {
            Part::Tab(at) => laid.insets.get(at).copied(),
            _ => None,
        }
        .unwrap_or(self.look.mark.1)
    }

    /// The face of a tab without the mark below it.
    fn ground(&self, place: Rectangle) -> Rectangle {
        Rectangle {
            height: (place.height - self.below()).max(0.0),
            ..place
        }
    }

    fn cross(&self, place: Rectangle) -> Rectangle {
        let ground = self.ground(place);
        let (room, edge) = CROSS;
        let height = room.min(ground.height);
        Rectangle {
            x: ground.x + ground.width - edge - room,
            y: ground.center_y() - height / 2.0,
            width: room,
            height,
        }
    }

    fn part_at(&self, laid: &Laid, bounds: Rectangle, point: Point) -> Option<Part> {
        let moved = Vector::new(bounds.x, bounds.y);
        if let Some(more) = laid.more
            && self.ground(more + moved).contains(point)
        {
            return Some(Part::More);
        }
        let at = laid.shown.clone().find(|at| {
            let place = laid.tabs[*at] + moved;
            self.ground(place).contains(point)
        })?;
        let on_cross = self.has_cross(at) && self.cross(laid.tabs[at] + moved).contains(point);
        Some(if on_cross {
            Part::Cross(at)
        } else {
            Part::Tab(at)
        })
    }

    /// The gap that the pointer is over while something is held.
    fn gap(&self, state: &State<Key>, bounds: Rectangle) -> Option<(usize, Rectangle)> {
        let by_finger = state.press.as_ref()?.finger.is_some();
        state.laid.gap(bounds, state.pointer, by_finger)
    }

    fn select(&self, at: usize, shell: &mut Shell<'_, Message>) {
        if let Some(tab) = self.tabs.tabs.get(at) {
            shell.publish((self.tabs.on_select)(tab.key.clone()));
        }
    }

    fn close(&self, at: usize, shell: &mut Shell<'_, Message>) -> bool {
        let Some(closing) = &self.tabs.on_close else {
            return false;
        };
        let tab = &self.tabs.tabs[at];
        if tab.closes {
            shell.publish((closing.send)(tab.key.clone()));
        }
        tab.closes
    }

    /// The tab goes into this gap.
    fn put(&self, key: &Key, gap: usize, shell: &mut Shell<'_, Message>) {
        if let Some(on_move) = &self.tabs.on_move
            && let Some(from) = self.find(key)
            && let Some(to) = target(from, gap)
        {
            shell.publish(on_move((key.clone(), to)));
        }
    }

    fn open(&self, state: &mut State<Key>, pointer: bool, shell: &mut Shell<'_, Message>) {
        let Some(more) = &self.tabs.more else {
            return;
        };
        if let Some(on_press) = &more.on_press {
            shell.publish(on_press.clone());
        } else {
            state.list.pointer = pointer;
            state.list.begin(&self.items, self.chosen().or(Some(0)));
            shell.invalidate_layout();
        }
        shell.request_redraw();
    }

    /// What a key does while the tabs have the keyboard.
    fn key(
        &self,
        state: &mut State<Key>,
        key: &Pressed,
        modifiers: Modifiers,
        repeat: bool,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let Pressed::Named(key) = key else {
            return false;
        };
        let (chosen, last) = (self.chosen(), self.count() - 1);
        let go = |to: usize, shell: &mut Shell<'_, Message>| {
            if chosen != Some(to) {
                self.select(to, shell);
            }
        };
        let hides = !self.is_all_shown(&state.laid);
        if modifiers.is_empty() {
            match key {
                Named::ArrowLeft | Named::ArrowUp => {
                    go(chosen.map_or(0, |at| at.saturating_sub(1)), shell);
                }
                Named::ArrowRight | Named::ArrowDown => {
                    go(chosen.map_or(0, |at| (at + 1).min(last)), shell);
                }
                Named::Home => go(0, shell),
                Named::End => go(last, shell),
                Named::Enter | Named::Space | Named::F4 if hides => {
                    if !repeat {
                        self.open(state, false, shell);
                    }
                }
                // Also when it is held, or the program would delete something else.
                Named::Delete if self.tabs.on_close.is_some() => {
                    if let Some(at) = chosen.filter(|_| !repeat) {
                        self.close(at, shell);
                    }
                }
                Named::ContextMenu => return self.menu(chosen, shell),
                _ => return false,
            }
            return true;
        }
        if modifiers == Modifiers::SHIFT && *key == Named::F10 {
            return self.menu(chosen, shell);
        }
        if modifiers == Modifiers::ALT && *key == Named::ArrowDown && hides {
            self.open(state, false, shell);
            return true;
        }
        if modifiers == Modifiers::COMMAND
            && self.tabs.on_move.is_some()
            && let Some(at) = chosen
        {
            let gap = match key {
                Named::ArrowLeft => at.saturating_sub(1),
                Named::ArrowRight => (at + 2).min(last + 1),
                Named::Home => 0,
                Named::End => last + 1,
                _ => return false,
            };
            self.put(&self.tabs.chosen, gap, shell);
            return true;
        }
        false
    }

    fn menu(&self, at: Option<usize>, shell: &mut Shell<'_, Message>) -> bool {
        let (Some(on_menu), Some(at)) = (&self.tabs.on_menu, at) else {
            return false;
        };
        shell.publish(on_menu(self.tabs.tabs[at].key.clone()));
        true
    }

    /// The left button or a finger goes down.
    fn pressed(
        &self,
        state: &mut State<Key>,
        part: Part,
        at: Point,
        finger: Option<(Finger, Point)>,
        shell: &mut Shell<'_, Message>,
    ) {
        let key = match part {
            Part::Tab(at) | Part::Cross(at) => Some(self.tabs.tabs[at].key.clone()),
            Part::More => None,
        };
        let at_once = self.look.on_press && self.tabs.on_move.is_none();
        match part {
            Part::Tab(at) if at_once => self.select(at, shell),
            Part::More if at_once => self.open(state, true, shell),
            _ => {
                state.press = Some(Press {
                    key,
                    cross: matches!(part, Part::Cross(_)),
                    from: at,
                    moves: false,
                    finger: finger.map(|(id, _)| id),
                    moved: finger.map_or(Vector::ZERO, |(_, from)| at - from),
                });
            }
        }
        state.pointer = at;
        shell.capture_event();
        shell.request_redraw();
    }

    /// What is held went on.
    fn moved(&self, state: &mut State<Key>, to: Point, shell: &mut Shell<'_, Message>) {
        state.pointer = to;
        if let Some(press) = &mut state.press {
            let drags = self.tabs.on_move.is_some() && press.key.is_some() && !press.cross;
            press.moves |= drags && press.from.distance(to) > FAR;
            if press.moves {
                shell.request_redraw();
                shell.capture_event();
            }
        }
    }

    fn let_go(
        &self,
        state: &mut State<Key>,
        over: Option<Part>,
        bounds: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        let gap = self.gap(state, bounds);
        let Some(press) = state.press.take() else {
            return;
        };
        shell.capture_event();
        shell.request_redraw();
        let Some(key) = press.key else {
            if over == Some(Part::More) {
                self.open(state, press.finger.is_none(), shell);
            }
            return;
        };
        if press.moves {
            if let Some((gap, _)) = gap {
                self.put(&key, gap, shell);
            }
            return;
        }
        let is_it = |at: usize| self.tabs.tabs[at].key == key;
        match over {
            Some(Part::Cross(at)) if press.cross && is_it(at) => {
                self.close(at, shell);
            }
            Some(Part::Tab(at) | Part::Cross(at)) if !press.cross && is_it(at) => {
                self.select(at, shell);
            }
            _ => {}
        }
    }

    fn status(&self, state: &State<Key>, part: Part) -> TabStatus {
        let press = state.press.as_ref();
        let over =
            |at: usize| state.over == Some(Part::Tab(at)) || state.over == Some(Part::Cross(at));
        match part {
            Part::Tab(at) | Part::Cross(at) => {
                let key = &self.tabs.tabs[at].key;
                TabStatus {
                    chosen: *key == self.tabs.chosen,
                    hovered: over(at),
                    pressed: press.is_some_and(|press| press.key.as_ref() == Some(key)),
                    // A tab that is dragged over it does not close it.
                    on_close: state.over == Some(Part::Cross(at))
                        && !press.is_some_and(|press| press.moves),
                }
            }
            Part::More => TabStatus {
                hovered: state.over == Some(Part::More),
                pressed: state.list.open || press.is_some_and(|press| press.key.is_none()),
                ..TabStatus::default()
            },
        }
    }

    fn style(&self, theme: &Theme, state: &State<Key>, part: Part) -> TabStyle {
        let status = self.status(state, part);
        let own = match part {
            Part::Tab(at) | Part::Cross(at) => self.tabs.tabs[at].paint.as_ref(),
            Part::More => None,
        };
        own.unwrap_or(&self.look.tab).style(theme, status)
    }
}

/// As high as the look says, else as its content.
fn tall<'a, Message, R>(
    content: iced_widget::Container<'a, Message, Theme, R>,
    look: &look::Tabs,
) -> iced_widget::Container<'a, Message, Theme, R>
where
    R: text::Renderer<Font = Font> + 'a,
{
    match look.height {
        Some(height) => content.center_y(height),
        None => content,
    }
}

/// The title of a tab with what stands before it.
fn face<'a, Key, Message, R>(
    tab: &mut Tab<'a, Key, Message, R>,
    chosen: bool,
    look: &look::Tabs,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let shaping = match tab.fixed_to {
        // Only then the ellipsis stands where the title was measured to end.
        Some(_) => text::Shaping::Advanced,
        None => look.shaping,
    };
    let mut title = shortened(tab.title.clone()).cut(look.cut).shaping(shaping);
    if let Some(words) = tab.long.take() {
        title = title.told(words);
    }
    if let Some(size) = look.text {
        title = title.points(size);
    }
    let own = look.chosen.filter(|_| chosen);
    if let Some(font) = own.or(look.font) {
        title = title.font(font);
    }
    let paint = tab.paint.clone().unwrap_or_else(|| look.tab.clone());
    let icon = tab.icon.map(|glyph| {
        icon(glyph, look.icon.0).style(move |theme: &Theme| {
            let status = TabStatus {
                chosen,
                ..TabStatus::default()
            };
            text_color(paint.style(theme, status).icon)
        })
    });
    let title: Element<'a, Message, R> = match look.chosen {
        // The wider one of the title as it is when it is chosen and when not makes the room and is not
        // seen.
        Some(font) if look.steady => {
            let mut room = shortened(tab.title.clone()).cut(look.cut).silent();
            if let Some(size) = look.text {
                room = room.points(size);
            }
            let room = room.shaping(shaping).font(font).also_in(look.font);
            let room = room.style(|_| text_color(Some(Color::TRANSPARENT)));
            iced_widget::Stack::new()
                .push(room)
                .push(container(title).center(Length::Fill))
                .into()
        }
        _ => title.into(),
    };
    let (mut widest, mut padding, mut tip) = (look.widest, look.padding, look.tip.clone());
    if let Some((width, side)) = tab.fixed_to {
        // A title takes half a dot more than its room.
        widest = widest.min(width - 2.0 * side - 0.5).max(0.0);
        (padding.left, padding.right) = (side, side);
        // The hint is that of the whole tab.
        tip.gap += look.mark.0 + look.mark_gap;
    }
    let row = Row::new()
        .push(tab.sign.take())
        .push(icon)
        .push(container(title).max_width(widest))
        .spacing(look.icon.1)
        .align_y(Alignment::Center);
    let mut face = tall(container(row).padding(padding), look);
    if let Some((width, _)) = tab.fixed_to {
        face = face.width(width);
    }
    let words = tab.hint.clone().unwrap_or_default();
    Tooltip::new(face, words).look(tip).into()
}

/// How long the mark of a tab is that goes with its words, in this size and so much longer.
fn marked<R: text::Renderer<Font = Font>>(
    title: &str,
    (size, font): (iced_core::Pixels, Font),
    more: f32,
) -> f32 {
    paint::width::<R>(title, (size, font, text::Shaping::Advanced)).ceil() + more
}

fn text_color(color: Option<Color>) -> iced_widget::text::Style {
    iced_widget::text::Style { color }
}

impl<Key, Message, R> Strip<'_, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone,
    R: text::Renderer<Font = Font>,
{
    /// Lays the face of a tab out in at most this width. Gives what it takes and the size of the tab.
    fn measure(&mut self, at: usize, tree: &mut Tree, renderer: &R, width: f32) -> (Node, Size) {
        let (room, edge) = CROSS;
        let more = if self.has_cross(at) {
            room + 2.0 * edge - self.look.padding.right
        } else {
            0.0
        };
        let limits = Limits::new(
            Size::ZERO,
            Size::new((width - more).max(0.0), f32::INFINITY),
        );
        let face = self.parts[at].as_widget_mut();
        let node = face.layout(&mut tree.children[at], renderer, &limits);
        let size = node.size();
        (
            node,
            Size::new(size.width + more, size.height + self.below()),
        )
    }

    /// Sets all tabs in one line, however long. A mark that is wider than its tab keeps the others away.
    fn in_row(&self, sizes: &[Size], renderer: &R) -> Laid {
        let font = self.look.font.unwrap_or_else(|| renderer.default_font());
        let tabs = self.tabs.tabs.iter().zip(sizes);
        let over: Vec<f32> = tabs
            .map(|(tab, size)| match self.look.mark_words {
                Some((words, more)) if tab.fixed_to.is_none() => {
                    (marked::<R>(&tab.title, (words, font), more) - size.width).max(0.0)
                }
                _ => 0.0,
            })
            .collect();
        let sizes = sizes.iter().zip(&over);
        let sizes: Vec<_> = sizes
            .map(|(size, over)| Size::new(size.width + over, size.height))
            .collect();
        let mut laid = self.in_lines(&sizes, f32::INFINITY);
        for (place, over) in laid.tabs.iter_mut().zip(over) {
            place.x += over / 2.0;
            place.width -= over;
        }
        laid
    }

    /// Sets the tabs in one line, and the button behind them when some have no room.
    fn in_line(
        &self,
        sizes: &mut [Size],
        button: Option<Size>,
        width: f32,
        again: &mut dyn FnMut(usize, f32) -> Size,
    ) -> Laid {
        let spacing = self.look.spacing;
        let button = button.unwrap_or(Size::ZERO);
        let widths: Vec<_> = sizes.iter().map(|size| size.width).collect();
        let chosen = self.chosen().unwrap_or(0);
        let shown = visible(&widths, chosen, width, button.width, spacing);
        let hides = shown.len() < sizes.len();
        // The chosen one alone may be wider than the room.
        let room = (width - button.width - spacing).max(0.0);
        if hides && shown.len() == 1 && sizes[shown.start].width > room {
            sizes[shown.start] = again(shown.start, room);
        }
        let high = |size: &Size| size.height;
        let height = sizes[shown.clone()].iter().map(high).fold(0.0, f32::max);
        let height = if hides {
            height.max(button.height + self.below())
        } else {
            height
        };
        let mut x = 0.0;
        let mut tabs = vec![Rectangle::default(); sizes.len()];
        for at in shown.clone() {
            let size = sizes[at];
            let corner = Point::new(x, height - size.height);
            tabs[at] = Rectangle::new(corner, size);
            x += size.width + spacing;
        }
        let more = hides.then(|| {
            let size = Size::new(button.width, button.height + self.below());
            Rectangle::new(Point::new(x, height - size.height), size)
        });
        let right = more.map_or((x - spacing).max(0.0), |more| more.x + more.width);
        Laid {
            shown,
            tabs,
            more,
            insets: Vec::new(),
            all: Size::new(right, height),
            spacing,
        }
    }

    /// Sets the tabs in as many lines as they need.
    fn in_lines(&self, sizes: &[Size], width: f32) -> Laid {
        let spacing = self.look.spacing;
        let (mut x, mut y, mut high) = (0.0_f32, 0.0_f32, 0.0_f32);
        let mut all = Size::ZERO;
        let mut tabs = Vec::with_capacity(sizes.len());
        for size in sizes {
            if x > 0.0 && x + size.width > width + 0.5 {
                y += high + spacing;
                (x, high) = (0.0, 0.0);
            }
            tabs.push(Rectangle::new(Point::new(x, y), *size));
            high = high.max(size.height);
            all.width = all.width.max(x + size.width);
            all.height = y + high;
            x += size.width + spacing;
        }
        Laid {
            shown: 0..sizes.len(),
            tabs,
            more: None,
            insets: Vec::new(),
            all,
            spacing,
        }
    }
}

impl<Key, Message, R> Widget<Message, Theme, R> for Strip<'_, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone,
    R: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Key>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Key>::new(&self.tabs.label, self.tabs.several))
    }

    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State<Key>>();
        if state.who != self.tabs.label {
            *state = State::new(&self.tabs.label, self.tabs.several);
        }
        state.focused &= self.takes_keys();
        if self.dragged().is_none() {
            state.aim = Aim::default();
        }
        // A tab that is gone is held no more.
        let gone = |press: &mut Press<Key>| {
            let key = press.key.as_ref();
            key.is_some_and(|key| self.find(key).is_none())
        };
        state.press.take_if(gone);
        if state.list.open {
            state.list.follow(&self.items);
        }
        tree.diff_children(&self.parts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.tabs.width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let limits = limits.width(self.tabs.width);
        let width = limits.max().width;
        let count = self.count();
        // One that ends at the edge is whole all the same.
        let room = if self.tabs.ends { f32::INFINITY } else { width };
        let mut nodes = vec![Node::new(Size::ZERO); self.parts.len()];
        let mut sizes = Vec::with_capacity(count);
        for (at, place) in nodes.iter_mut().enumerate().take(count) {
            let (node, size) = self.measure(at, tree, renderer, room);
            *place = node;
            sizes.push(size);
        }
        let mut laid = if self.tabs.more.is_some() {
            let last = self.parts.len() - 1;
            let loose = Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
            let more = self.parts[last].as_widget_mut();
            let more = more.layout(&mut tree.children[last], renderer, &loose);
            let button = more.size();
            nodes[last] = more;
            // Only the chosen one is ever set anew.
            let chosen = self.chosen().unwrap_or(0);
            let spare = (width - button.width - self.look.spacing).max(0.0);
            let is_wide = sizes.get(chosen).is_some_and(|size| size.width > spare);
            let narrow = is_wide.then(|| self.measure(chosen, tree, renderer, spare));
            let mut is_used = false;
            let laid = self.in_line(&mut sizes, Some(button), width, &mut |_, _| {
                is_used = true;
                narrow.as_ref().map_or(Size::ZERO, |(_, size)| *size)
            });
            if let Some((node, _)) = narrow {
                if is_used {
                    nodes[chosen] = node;
                } else {
                    nodes[chosen] = self.measure(chosen, tree, renderer, width).0;
                }
            }
            laid
        } else if self.tabs.ends {
            self.in_row(&sizes, renderer)
        } else {
            self.in_lines(&sizes, width)
        };
        if let Some((size, more)) = self.look.mark_words {
            let font = self.look.font.unwrap_or_else(|| renderer.default_font());
            let tabs = self.tabs.tabs.iter().zip(&laid.tabs);
            let inset = tabs.map(|(tab, place)| {
                if let Some((_, side)) = tab.fixed_to {
                    return side;
                }
                (place.width - marked::<R>(&tab.title, (size, font), more)) / 2.0
            });
            laid.insets = inset.collect();
        }
        for at in laid.shown.clone() {
            let place = laid.tabs[at];
            nodes[at].move_to_mut(place.position());
            if self.has_cross(at) {
                let cross = self.cross(place);
                let limits = Limits::new(Size::ZERO, cross.size());
                let one = self.cross_at(at);
                let part = self.parts[one].as_widget_mut();
                let node = part.layout(&mut tree.children[one], renderer, &limits);
                nodes[one] = node.move_to(cross.position());
            }
        }
        if let (Some(more), Some(node)) = (laid.more, nodes.last_mut()) {
            node.move_to_mut(more.position());
        }
        let own = Size::new(laid.all.width, laid.all.height + self.look.line);
        let size = limits.resolve(self.tabs.width, Length::Shrink, own);
        laid.all.width = laid.all.width.min(size.width);
        tree.state.downcast_mut::<State<Key>>().laid = laid;
        layout::Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        let moved = Vector::new(bounds.x, bounds.y);
        let takes_keys = self.takes_keys();
        let state = tree.state.downcast_mut::<State<Key>>();
        if state.press.is_some() {
            operation.custom(None, bounds, &mut Held);
        }
        self.tell_drag(state, bounds, operation);
        let all = Info {
            role: Role::Tabs,
            label: self.tabs.label.clone(),
            description: None,
            state: access::State::default(),
        };
        if takes_keys {
            let id = state.id.clone();
            crate::focus::no_text(operation, id.as_ref(), bounds, state);
        }
        let chosen = self.chosen();
        access::report(
            operation,
            state.id.as_ref(),
            bounds,
            &all,
            state.focused && chosen.is_none(),
        );
        for at in state.laid.shown.clone() {
            let tab = &self.tabs.tabs[at];
            let is_chosen = chosen == Some(at);
            let info = Info {
                role: Role::Tab,
                label: tab.title.clone(),
                description: tab.hint.clone(),
                state: access::State {
                    checked: Some(is_chosen),
                    position: Some((at + 1, self.tabs.tabs.len())),
                    letters: tab.letters.clone(),
                    ..access::State::default()
                },
            };
            let mut place = state.laid.tabs[at] + moved;
            // One that is whole keeps its place to the last digit.
            if self.tabs.ends && place.x + place.width > bounds.x + bounds.width {
                place = place.intersection(&bounds).unwrap_or_default();
            }
            access::report(operation, None, place, &info, state.focused && is_chosen);
        }
        if let (Some(place), Some(more)) = (state.laid.more, &self.tabs.more) {
            let info = Info {
                role: Role::Button,
                label: more.words.clone(),
                description: None,
                state: access::State {
                    expanded: Some(state.list.open),
                    ..access::State::default()
                },
            };
            access::report(operation, None, place + moved, &info, false);
        }
        let seen = self.seen(&state.laid);
        operation.traverse(&mut |operation| {
            for at in &seen {
                let part = self.parts[*at].as_widget_mut();
                part.operate(
                    &mut tree.children[*at],
                    layout.child(*at),
                    renderer,
                    operation,
                );
            }
        });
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
        let state = tree.state.downcast_mut::<State<Key>>();
        // For the hints: a tab itself takes nothing. While one is dragged there are none.
        let drags = state.press.as_ref().is_some_and(|press| press.moves);
        let beyond = self.tabs.ends && !cursor.is_over(layout.bounds());
        let theirs = if drags || beyond {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        for at in self.seen(&state.laid) {
            let (part, place) = (self.parts[at].as_widget_mut(), layout.child(at));
            let child = &mut tree.children[at];
            part.update(
                child, event, place, theirs, renderer, clipboard, shell, viewport,
            );
        }
        // Also when something else took the press.
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) && std::mem::take(&mut state.focused)
        {
            shell.request_redraw();
        }
        let bounds = layout.bounds();
        let within = cursor.position_over(bounds);
        let within = within.filter(|at| viewport.contains(*at));
        let over = within.and_then(|at| self.part_at(&state.laid, bounds, at));
        if over != state.over {
            state.over = over;
            shell.request_redraw();
        }
        if let Some(hand) = self.dragged() {
            let at = match over {
                Some(Part::Tab(at) | Part::Cross(at)) if self.takes(at) => Some(at),
                _ => None,
            };
            let was = state.aim.over;
            let used = shell.is_event_captured();
            if let Some(at) = state.aim.follow(event, hand, at, used) {
                self.give(at, shell);
            }
            if state.aim.over != was {
                shell.request_redraw();
            }
        } else if is_paste(event)
            && state.focused
            && !shell.is_event_captured()
            && let Some(goals) = &self.tabs.goals
            && goals.hand.is_some_and(Hand::is_cut)
            && let Some(at) = self.chosen().filter(|at| self.takes(*at))
        {
            self.give(at, shell);
        }
        if shell.is_event_captured() {
            return;
        }
        let holds = |id: Option<Finger>| {
            let press = state.press.as_ref();
            press.is_some_and(|press| press.finger == id)
        };
        // The pointer may be at another finger.
        let moved = state.press.as_ref().map(|press| press.moved);
        let inside = |at: Point| at + moved.unwrap_or(Vector::ZERO);
        match event {
            Event::Window(window::Event::Unfocused) => {
                if state.press.take().is_some() {
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(button)) => {
                let (Some(part), Some(at)) = (over, within) else {
                    return;
                };
                match (button, part) {
                    (Button::Left, _) => self.pressed(state, part, at, None, shell),
                    (Button::Middle, Part::Tab(at) | Part::Cross(at)) => {
                        if self.close(at, shell) {
                            shell.capture_event();
                        }
                    }
                    (Button::Right, Part::Tab(at) | Part::Cross(at)) => {
                        if self.menu(Some(at), shell) {
                            shell.capture_event();
                        }
                    }
                    _ => {}
                }
            }
            Event::Touch(touch::Event::FingerPressed { id, position }) if state.press.is_none() => {
                if let (Some(part), Some(at)) = (over, within) {
                    self.pressed(state, part, at, Some((*id, *position)), shell);
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) if holds(None) => {
                self.moved(state, cursor.land().position().unwrap_or(*position), shell);
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) if holds(Some(*id)) => {
                self.moved(state, inside(*position), shell);
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) if holds(None) => {
                self.let_go(state, over, bounds, shell);
            }
            Event::Touch(touch::Event::FingerLifted { id, position }) if holds(Some(*id)) => {
                state.pointer = inside(*position);
                let at = Some(state.pointer).filter(|at| viewport.contains(*at));
                let over = at.and_then(|at| self.part_at(&state.laid, bounds, at));
                self.let_go(state, over, bounds, shell);
            }
            Event::Touch(touch::Event::FingerLost { id, .. }) if holds(Some(*id)) => {
                state.press = None;
                shell.request_redraw();
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                modifiers,
                repeat,
                ..
            }) => {
                let escapes = *key == Pressed::Named(Named::Escape) && state.press.is_some();
                if escapes {
                    // As if nothing had happened.
                    state.press = None;
                }
                if escapes || state.focused && self.key(state, key, *modifiers, *repeat, shell) {
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        _: &R,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State<Key>>();
        if state.press.as_ref().is_some_and(|press| press.moves) {
            return mouse::Interaction::Grabbing;
        }
        if self.dragged().is_some() && cursor.is_over(layout.bounds()) {
            return if state.aim.over.is_some() {
                mouse::Interaction::Grabbing
            } else {
                mouse::Interaction::NotAllowed
            };
        }
        let at = cursor.position().filter(|at| viewport.contains(*at));
        match at.and_then(|at| self.part_at(&state.laid, layout.bounds(), at)) {
            Some(_) => mouse::Interaction::Pointer,
            None => mouse::Interaction::default(),
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State<Key>>();
        let bounds = layout.bounds();
        let moved = Vector::new(bounds.x, bounds.y);
        let row = self.look.row.style(theme, ());
        let is_cut = self.tabs.ends
            && state
                .laid
                .tabs
                .iter()
                .any(|tab| tab.x + tab.width > bounds.width);
        // A title in two fonts is cut at what is in sight and not at the layer around it.
        let seen = if is_cut {
            bounds.intersection(viewport).unwrap_or_default()
        } else {
            *viewport
        };
        if is_cut {
            renderer.start_layer(bounds);
        }
        let fill = |renderer: &mut R, bounds, border, ground: Background| {
            let quad = renderer::Quad {
                bounds,
                border,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, ground);
        };
        let line = Rectangle {
            y: bounds.y + bounds.height - self.look.line,
            height: self.look.line,
            ..bounds
        };
        if self.look.line > 0.0 {
            fill(renderer, line, Border::default(), row.line.into());
        }
        let count = self.tabs.tabs.len();
        for one in self.seen(&state.laid) {
            let part = if one < count {
                Part::Tab(one)
            } else if Some(one) == self.parts.len().checked_sub(1) && state.laid.more.is_some() {
                Part::More
            } else {
                Part::Cross(one - count)
            };
            let style = self.style(theme, state, part);
            let place = match part {
                Part::Tab(at) => state.laid.tabs[at] + moved,
                Part::Cross(at) => self.cross(state.laid.tabs[at] + moved),
                Part::More => state.laid.more.unwrap_or_default() + moved,
            };
            if let Part::Cross(_) = part {
                if let Some(ground) = style.close {
                    let border = Border::default().rounded(theme::RADIUS);
                    fill(renderer, place, border, ground);
                }
            } else {
                if style.ground.is_some() || style.border.width > 0.0 || style.shadow.color.a > 0.0
                {
                    let quad = renderer::Quad {
                        bounds: self.ground(place),
                        border: style.border,
                        shadow: style.shadow,
                        ..renderer::Quad::default()
                    };
                    let none = Color::TRANSPARENT.into();
                    renderer.fill_quad(quad, style.ground.unwrap_or(none));
                }
                if let Some(mark) = style.mark {
                    let (high, inset) = (self.look.mark.0, self.inset(&state.laid, part));
                    let below = Rectangle {
                        x: place.x + inset,
                        y: place.y + place.height - high,
                        width: (place.width - 2.0 * inset).max(0.0),
                        height: high,
                    };
                    let border = Border::default().rounded(self.look.mark_radius);
                    fill(renderer, below, border, mark.into());
                }
            }
            let ink = renderer::Style {
                text_color: style.text,
            };
            let (face, child) = (self.parts[one].as_widget(), &tree.children[one]);
            let inner = layout.child(one);
            face.draw(child, renderer, theme, &ink, inner, cursor, &seen);
        }
        if let Focus::Ring(ring) = self.look.focus
            && state.focused
        {
            let chosen = self.chosen().filter(|at| state.laid.shown.contains(at));
            let place = match chosen {
                Some(at) if !self.look.whole => self.ground(state.laid.tabs[at] + moved),
                _ => Rectangle::new(bounds.position(), state.laid.all),
            };
            let color = ring.color.map_or_else(
                || Colors::of(theme).get(theme::Role::Text).into(),
                |color| color(theme),
            );
            let border = Border {
                color,
                width: ring.width,
                radius: ring.radius.into(),
            };
            let around = place.expand(ring.gap + ring.width);
            fill(renderer, around, border, Color::TRANSPARENT.into());
        }
        if let Some(press) = state.press.as_ref().filter(|press| press.moves)
            && let Some((gap, mark)) = self.gap(state, bounds)
            && let Some(from) = press.key.as_ref().and_then(|key| self.find(key))
            && target(from, gap).is_some()
        {
            fill(renderer, mark, Border::default(), row.place.into());
        }
        if self.dragged().is_some()
            && let Some(at) = state.aim.over.filter(|at| state.laid.shown.contains(at))
        {
            let place = self.ground(state.laid.tabs[at] + moved);
            edge(renderer, theme, place, theme::RADIUS, None);
        }
        if is_cut {
            renderer.end_layer();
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
        if tree.state.downcast_ref::<State<Key>>().list.open {
            let state = tree.state.downcast_mut::<State<Key>>();
            let corner = layout.position();
            let bounds = layout.bounds();
            let more = state
                .laid
                .more
                .map(|more| more + Vector::new(corner.x, corner.y));
            return Some(overlay::Element::new(Box::new(Open {
                face: more.unwrap_or(bounds) + moved,
                items: &self.items,
                state: &mut state.list,
                on_close: None,
                field: None,
                shape: Shape {
                    stands: None,
                    in_place: false,
                    label: self.tabs.more.as_ref().map_or("", |more| &more.words),
                    look: &self.look.list,
                    wide: false,
                    most: None,
                    foot: None,
                    typed: None,
                    again: false,
                    roles: (Role::List, Role::ListItem),
                },
            })));
        }
        // The other parts have no place.
        let seen = self.seen(&tree.state.downcast_ref::<State<Key>>().laid);
        let parts = self.parts.iter_mut().zip(&mut tree.children);
        let parts = parts.zip(layout.children()).enumerate();
        let above: Vec<_> = parts
            .filter(|(at, _)| seen.contains(at))
            .filter_map(|(_, ((part, child), place))| {
                let part = part.as_widget_mut();
                part.overlay(child, place, renderer, viewport, moved)
            })
            .collect();
        (!above.is_empty()).then(|| overlay::Group::with_children(above).overlay())
    }
}
