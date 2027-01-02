//! Chips beside and below each other, and behind them a field or a button.

use std::borrow::Cow;
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use iced_core::clipboard::Kind;
use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::layout::{self, Limits, Node};
use iced_core::mouse::{self, Button};
use iced_core::text::{Renderer, Shaping};
use iced_core::time::Instant;
use iced_core::touch::{self, Finger};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Event as Input, Font, Layout, Length, Pixels, Point, Rectangle, Shell, Size,
    Theme, Vector, Widget, overlay, renderer, window,
};
use iced_widget::text_input::{Status, cursor};

use super::carry::Way;
use super::{Chip, Event, has_end, parts};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::bar::room_for;
use crate::clock::Click;
use crate::float::paint::{self, Set};
use crate::float::typing::{Text, Written, text_in};
use crate::float::{Face, REACH, is_press};
use crate::focus::{Spot, Stop, holds_focus, key};
use crate::input::edit_menu::Deed;
use crate::list::{Extent, Hand, NOTCH, Wheel};
use crate::look;
use crate::text::{Cut, SHORTENED, shorten};

/// What stands behind the last chip.
pub(crate) enum End<'a, Message, R> {
    /// Where the next one is typed.
    Field(Box<Stop<'a, Message, R>>),
    /// Something else, such as a button.
    Other(Option<Element<'a, Message, R>>),
}

/// Chips with what stands behind them. They are one stop: the keyboard goes from one to the next with
/// the arrows. Before a field they are none, there one goes to them from the text.
pub(crate) struct Flow<'a, Message, R> {
    pub label: String,
    pub chips: Cow<'a, [Chip<'a>]>,
    pub end: End<'a, Message, R>,
    pub on_event: Box<dyn Fn(Event) -> Message + 'a>,
    pub separators: Cow<'a, [char]>,
    pub cross: Option<String>,
    pub enabled: bool,
    pub wrong: bool,
    /// A chip can be opened.
    pub opens: bool,
    /// Chips go to other fields and come from there, and what is in the hand now.
    pub moves: Option<Option<Hand>>,
    /// They are only to look at, and those without room are counted.
    pub counts: bool,
    pub fresh: Option<Rc<Cell<bool>>>,
    /// So much room is left for an arrow at the right.
    pub arrow: f32,
    pub id: Option<Id>,
    pub look: look::Chips,
}

/// A place on a chip: which one, and whether on its cross.
pub(super) type On = (usize, bool);

#[derive(Debug, Clone, Copy)]
pub(super) struct Press {
    pub on: Option<On>,
    pub finger: Option<Finger>,
    pub from: Point,
    last: Point,
    /// It has moved so far that it scrolls and presses nothing.
    pub scrolls: bool,
    /// Since when a finger rests.
    pub since: Option<Instant>,
}

/// The words of a chip as they are drawn.
#[derive(Debug, Clone)]
struct Words {
    /// `None` where all of them have room.
    short: Option<String>,
    width: f32,
}

#[derive(Default)]
pub(super) struct State {
    /// Whose chips they are.
    pub who: u64,
    /// The chip that the keyboard is on.
    pub at: Option<usize>,
    /// The one that it was on last.
    last: usize,
    /// How many there were when the view was built.
    count: usize,
    over: Option<On>,
    pub press: Option<Press>,
    pub click: Option<(Click, usize)>,
    pub way: Way,
    /// From the corner of the whole, scrolled as they are.
    places: Vec<Rectangle>,
    /// Which words each place shows.
    keys: Vec<u64>,
    /// Measured only once for each chip.
    known: HashMap<u64, Words>,
    size: (f32, f32, Pixels),
    offset: f32,
    page: f32,
    total: f32,
    /// What the keyboard is on has to come into sight.
    fresh: bool,
    wheel: Wheel,
    /// How wide the number of those without room is.
    more: f32,
}

impl Focusable for State {
    fn is_focused(&self) -> bool {
        self.at.is_some()
    }

    fn focus(&mut self) {
        self.at = self.count.checked_sub(1).map(|last| self.last.min(last));
        self.fresh = true;
    }

    fn unfocus(&mut self) {
        self.at = None;
    }
}

impl State {
    fn go(&mut self, at: usize) {
        (self.at, self.last, self.fresh) = (Some(at), at, true);
    }

    fn extent(&self) -> Extent {
        Extent {
            offset: f64::from(self.offset),
            page: f64::from(self.page),
            total: f64::from(self.total),
            step: 0.0,
            least: 16.0,
        }
    }
}

impl<Message, R> End<'_, Message, R> {
    fn is_field(&self) -> bool {
        matches!(self, Self::Field(_))
    }
}

impl<Message: Clone, R: Renderer<Font = Font>> End<'_, Message, R> {
    fn part(&self) -> Option<&dyn Widget<Message, Theme, R>> {
        match self {
            Self::Field(field) => Some(field.as_ref()),
            Self::Other(other) => other.as_ref().map(Element::as_widget),
        }
    }

    fn part_mut(&mut self) -> Option<&mut dyn Widget<Message, Theme, R>> {
        match self {
            Self::Field(field) => Some(field.as_mut()),
            Self::Other(Some(other)) => Some(other.as_widget_mut()),
            Self::Other(None) => None,
        }
    }
}

/// The field of iced behind the chips: the stop, what keeps the text, and the field itself.
fn caret<R: Renderer>(tree: &mut Tree) -> &mut Written<R> {
    let typing = &mut tree.children[0].children[0];
    typing.children[0].state.downcast_mut::<Written<R>>()
}

fn typed(tree: &mut Tree) -> &mut Text {
    text_in(&mut tree.children[0].children[0])
}

/// A chip has no room for less than this and `…`.
const LEAST: f32 = 24.0;
/// What takes a click on the cross is at least so wide.
const TARGET: f32 = 24.0;
const BAR: f32 = 3.0;

impl<Message, R> Flow<'_, Message, R>
where
    Message: Clone,
    R: Renderer<Font = Font>,
{
    fn set(&self, renderer: &R) -> Set<Font> {
        let size = self.look.text.unwrap_or_else(|| renderer.default_size());
        let font = self.look.font.unwrap_or_else(|| renderer.default_font());
        (size, font, self.look.shaping)
    }

    fn has_cross(&self, chip: &Chip<'_>) -> bool {
        self.cross.is_some() && self.enabled && !chip.fixed
    }

    /// What a chip has beside its words.
    fn beside(&self, chip: &Chip<'_>) -> f32 {
        let cross = if self.has_cross(chip) {
            self.look.cross.0 + self.look.cross.1
        } else {
            0.0
        };
        let square = chip
            .color
            .map_or(0.0, |_| self.look.square.0 + self.look.square.1);
        self.look.sides.0 + self.look.sides.1 + cross + square
    }

    /// The words of a chip in the room it has. The one with the keyboard shows all it can.
    fn measure(&self, state: &mut State, at: usize, set: Set<Font>, room: f32) -> (u64, f32) {
        let chip = &self.chips[at];
        let chosen = state.at == Some(at);
        let beside = self.beside(chip);
        let widest = if chosen {
            room
        } else {
            room.min(self.look.widest)
        };
        let words = (widest - beside).max(LEAST);
        let who = key((&chip.words, &chip.note, chosen, words.to_bits()));
        let known = state.known.entry(who).or_insert_with(|| {
            let whole = chip.whole();
            let width = paint::width::<R>(&whole, set);
            if width <= words {
                return Words { short: None, width };
            }
            // The note stays, or nobody would know what the colour means.
            let note = chip.note.as_ref().map(|note| format!(" \u{b7} {note}"));
            let note = note.unwrap_or_default();
            let fits = |part: &str| paint::width::<R>(&format!("{part}{note}"), set) <= words;
            let mut short = shorten(&chip.words, Cut::End, fits).unwrap_or_default();
            short.push_str(&note);
            if paint::width::<R>(&short, set) > words {
                let fits = |part: &str| paint::width::<R>(part, set) <= words;
                short = shorten(&whole, Cut::End, fits).unwrap_or_default();
            }
            Words {
                width: paint::width::<R>(&short, set),
                short: Some(short),
            }
        });
        (who, known.width + beside)
    }

    /// The chip under a point of the window, and whether that is on its cross.
    fn on(&self, state: &State, layout: Layout<'_>, point: Point) -> Option<On> {
        let bounds = layout.bounds();
        if !self.inner(bounds).contains(point) {
            return None;
        }
        let point = point - Vector::new(bounds.x, bounds.y);
        let at = state
            .places
            .iter()
            .position(|place| place.contains(point))?;
        let place = state.places[at];
        let chip = self.chips.get(at)?;
        let cross = self.has_cross(chip) && point.x >= place.x + place.width - self.target();
        Some((at, cross))
    }

    fn target(&self) -> f32 {
        TARGET.max(self.look.cross.0 + self.look.sides.1 + self.look.cross.1 / 2.0)
    }

    /// The part of the field in which the chips show.
    fn inner(&self, bounds: Rectangle) -> Rectangle {
        let padding = self.look.field.padding;
        Rectangle {
            x: bounds.x + padding.left,
            y: bounds.y + padding.top,
            width: (bounds.width - padding.left - padding.right - self.arrow).max(0.0),
            height: (bounds.height - padding.top - padding.bottom).max(0.0),
        }
    }

    fn operate_end(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        if let (Some(part), Some(child)) = (self.end.part_mut(), tree.children.first_mut()) {
            part.operate(child, layout.child(0), renderer, operation);
        }
    }

    /// The keyboard goes into the field, with the caret at the start or at the end.
    fn enter(&self, tree: &mut Tree, start: bool) {
        let state = tree.state.downcast_mut::<State>();
        (state.at, state.fresh) = (None, true);
        if self.end.is_field() {
            let caret = caret::<R>(tree);
            if !caret.is_focused() {
                caret.focus();
            }
            if start {
                caret.move_cursor_to_front();
            } else {
                caret.move_cursor_to_end();
            }
        }
    }

    /// The keyboard goes on a chip.
    fn go(&self, tree: &mut Tree, at: usize) {
        tree.state.downcast_mut::<State>().go(at);
        if self.end.is_field() {
            caret::<R>(tree).unfocus();
        }
    }

    pub(super) fn tell(&self, event: Event, shell: &mut Shell<'_, Message>) {
        shell.publish((self.on_event)(event));
        shell.invalidate_layout();
        shell.request_redraw();
    }

    /// Takes a chip out. More keys may come before the view is built anew, so it goes here, too.
    fn drop_chip(&mut self, tree: &mut Tree, at: usize) {
        self.chips.to_mut().remove(at);
        let state = tree.state.downcast_mut::<State>();
        state.count = self.chips.len();
        if at < state.places.len() {
            state.places.remove(at);
            state.keys.remove(at);
        }
        (state.over, state.press) = (None, None);
    }

    fn remove(&mut self, tree: &mut Tree, at: usize, shell: &mut Shell<'_, Message>) {
        if !self.enabled || self.chips.get(at).is_none_or(|chip| chip.fixed) {
            return;
        }
        let by_keys = tree.state.downcast_ref::<State>().at.is_some();
        self.drop_chip(tree, at);
        // On to the one behind it, else to the last one there is.
        match self.chips.len().checked_sub(1) {
            Some(last) if by_keys => self.go(tree, at.min(last)),
            _ if self.end.is_field() => self.enter(tree, false),
            // The empty bar keeps the keyboard, so that Tab goes on from there.
            _ => tree.state.downcast_mut::<State>().at = by_keys.then_some(0),
        }
        self.tell(Event::Removed(at), shell);
    }

    fn open(&mut self, tree: &mut Tree, at: usize, shell: &mut Shell<'_, Message>) {
        if !self.enabled || !self.opens || self.chips.get(at).is_none_or(|chip| chip.fixed) {
            return;
        }
        if self.end.is_field() {
            self.drop_chip(tree, at);
            self.enter(tree, false);
        }
        self.tell(Event::Opened(at), shell);
    }

    /// What a key does while the keyboard is on a chip. `None` when it is none of its keys.
    fn chip_key(
        &mut self,
        tree: &mut Tree,
        at: usize,
        (key, repeat): (Named, bool),
        shell: &mut Shell<'_, Message>,
    ) -> Option<()> {
        let last = self.chips.len().checked_sub(1)?;
        match key {
            Named::Backspace | Named::Delete => {
                // A key that is held takes nobody out.
                if !repeat {
                    self.remove(tree, at, shell);
                }
            }
            Named::Enter | Named::F2 if self.opens => {
                if !repeat {
                    self.open(tree, at, shell);
                }
            }
            Named::ArrowLeft => self.go(tree, at.saturating_sub(1)),
            Named::ArrowRight if at < last => self.go(tree, at + 1),
            Named::ArrowRight if self.end.is_field() => self.enter(tree, true),
            Named::ArrowRight => {}
            Named::Home => self.go(tree, 0),
            Named::End => self.go(tree, last),
            Named::Escape if self.end.is_field() => self.enter(tree, false),
            _ => return None,
        }
        shell.invalidate_layout();
        shell.request_redraw();
        Some(())
    }

    /// Pasted text with several entries. iced would make one line of it.
    fn paste(
        &self,
        tree: &mut Tree,
        clipboard: &dyn Clipboard,
        repeat: bool,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let text = clipboard.read(Kind::Standard);
        let Some(text) = text.filter(|text| has_end(text, &self.separators)) else {
            return false;
        };
        let words = parts(&text, &self.separators);
        if !repeat && !words.is_empty() {
            let typed = typed(tree).typed.clone();
            tree.state.downcast_mut::<State>().fresh = true;
            self.tell(Event::Added { words, typed }, shell);
        }
        true
    }

    /// The keys of the chips and of the field that the field of iced does not get.
    fn key(
        &mut self,
        tree: &mut Tree,
        event: &Input,
        clipboard: &dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let Input::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            repeat,
            text,
            ..
        }) = event
        else {
            return false;
        };
        let at = tree.state.downcast_ref::<State>().at;
        let at = at.filter(|at| *at < self.chips.len());
        let pastes = modifiers.command()
            && !modifiers.alt()
            && key.to_latin(*physical_key) == Some('v')
            && self.end.is_field();
        if let Some(at) = at {
            if let (Key::Named(named), true) = (key, modifiers.is_empty())
                && self.chip_key(tree, at, (*named, *repeat), shell).is_some()
            {
                return true;
            }
            if modifiers.command()
                && !modifiers.alt()
                && !modifiers.shift()
                && key.to_latin(*physical_key) == Some('x')
                && self.can_go(at)
            {
                if !repeat {
                    self.take(tree, at, (true, None), shell);
                }
                return true;
            }
            let writes = !modifiers.command()
                && text
                    .as_ref()
                    .is_some_and(|text| text.chars().any(|letter| !letter.is_control()));
            if !(self.end.is_field() && (writes || pastes)) {
                return false;
            }
            // Typing goes on in the field.
            self.enter(tree, false);
        }
        if !self.end.is_field() || !caret::<R>(tree).is_focused() {
            return false;
        }
        if pastes {
            return self.paste(tree, clipboard, *repeat, shell);
        }
        if *modifiers != Modifiers::empty() {
            return false;
        }
        let text = typed(tree).typed.clone();
        let last = self.chips.len().checked_sub(1);
        match key {
            Key::Named(Named::Enter) => {
                let words = parts(&text, &self.separators);
                if !words.is_empty() {
                    if !repeat {
                        typed(tree).typed.clear();
                        tree.state.downcast_mut::<State>().fresh = true;
                        let typed = String::new();
                        self.tell(Event::Added { words, typed }, shell);
                    }
                    return true;
                }
                let Some(last) = last else { return false };
                if !repeat {
                    self.open(tree, last, shell);
                }
                true
            }
            Key::Named(key @ (Named::ArrowLeft | Named::Backspace)) => {
                let value = iced_widget::text_input::Value::new(&text);
                let state = caret::<R>(tree).cursor().state(&value);
                let at_start = state == cursor::State::Index(0);
                // Held down until the text is gone, Backspace ends there.
                let goes = *key == Named::ArrowLeft || !repeat;
                match last {
                    Some(last) if at_start && goes => {
                        self.go(tree, last);
                        shell.invalidate_layout();
                        shell.request_redraw();
                        true
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    /// Something was typed. What a separator ended becomes chips.
    fn typed(&mut self, tree: &mut Tree, shell: &mut Shell<'_, Message>) {
        let text = typed(tree);
        if !std::mem::take(&mut text.fresh) {
            return;
        }
        let now = text.typed.clone();
        let state = tree.state.downcast_mut::<State>();
        (state.at, state.fresh) = (None, true);
        if let Some(fresh) = &self.fresh {
            fresh.set(true);
        }
        let end = now.rfind(|letter| self.separators.contains(&letter));
        let Some(end) = end else {
            self.tell(Event::Typed(now), shell);
            return;
        };
        let behind = now[end..].chars().next().map_or(0, char::len_utf8);
        let (ended, rest) = (&now[..end], now[end + behind..].trim_start().to_owned());
        let words = parts(ended, &self.separators);
        typed_is(tree, &rest);
        caret::<R>(tree).move_cursor_to_front();
        self.tell(
            if words.is_empty() {
                Event::Typed(rest)
            } else {
                Event::Added { words, typed: rest }
            },
            shell,
        );
    }

    /// The button or a finger comes up over what it went down on.
    fn let_go(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        at: Option<Point>,
        shell: &mut Shell<'_, Message>,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let Some(press) = state.press.take() else {
            return;
        };
        shell.request_redraw();
        shell.capture_event();
        let over = at.and_then(|at| self.on(state, layout, at));
        if at.is_some() && press.finger.is_some() && press.on.is_none() && !press.scrolls {
            // Only now it is sure that the finger did not want to scroll.
            self.enter(tree, false);
            shell.invalidate_layout();
            return;
        }
        let Some((at, cross)) = press.on.filter(|_| over == press.on && !press.scrolls) else {
            return;
        };
        if cross {
            state.at = None;
            self.remove(tree, at, shell);
            return;
        }
        let before = state
            .click
            .filter(|(_, on)| *on == at)
            .map(|(click, _)| click);
        let click = Click::new(press.from, Button::Left, before);
        state.click = Some((click, at));
        if click.is_double {
            self.open(tree, at, shell);
        } else {
            self.go(tree, at);
            shell.invalidate_layout();
        }
    }

    fn scroll(&self, state: &mut State, by: f64, shell: &mut Shell<'_, Message>) -> bool {
        let extent = state.extent();
        let to = (extent.offset + by).clamp(0.0, extent.farthest());
        #[expect(clippy::cast_possible_truncation, reason = "a field is not that high")]
        let to = to as f32;
        let moves = (to - state.offset).abs() > f32::EPSILON;
        if moves {
            state.offset = to;
            shell.invalidate_layout();
            shell.request_redraw();
        }
        moves
    }

    /// What the pointer and the fingers do.
    fn pointer(
        &mut self,
        tree: &mut Tree,
        event: &Input,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        let bounds = layout.bounds();
        let within = cursor
            .position_over(bounds)
            .filter(|at| viewport.contains(*at));
        let state = tree.state.downcast_mut::<State>();
        let over = within.and_then(|at| self.on(state, layout, at));
        if over != state.over && !matches!(event, Input::Touch(_)) {
            state.over = over;
            shell.request_redraw();
        }
        if self.counts {
            let rest = self.rest(state, bounds);
            state.way.over_rest =
                within.is_some_and(|at| rest.is_some_and(|rest| rest.contains(at)));
            return;
        }
        let holds = |finger: Option<Finger>| {
            let press = state.press.as_ref();
            press.is_some_and(|press| press.finger == finger)
        };
        match event {
            Input::Window(window::Event::Unfocused) => state.press = None,
            Input::Window(window::Event::RedrawRequested(_))
            | Input::Mouse(mouse::Event::CursorMoved { .. })
                if self.moves.is_some() && state.press.is_some() =>
            {
                self.pick(tree, event, cursor, shell);
            }
            _ if is_press(event) => {
                let left = Input::Mouse(mouse::Event::ButtonPressed(Button::Left));
                let finger = match event {
                    Input::Touch(touch::Event::FingerPressed { id, .. }) => Some(*id),
                    _ => None,
                };
                if state.press.is_some() && !holds(finger) {
                    // Another finger waits.
                    shell.capture_event();
                    return;
                }
                let Some(at) = within.filter(|_| finger.is_some() || *event == left) else {
                    return;
                };
                if !self.enabled || over.is_none() && !self.end.is_field() {
                    return;
                }
                state.press = Some(Press {
                    on: over,
                    finger,
                    from: at,
                    last: at,
                    scrolls: false,
                    since: None,
                });
                if over.is_none() && finger.is_none() {
                    // Beside the chips one types.
                    self.enter(tree, false);
                }
                shell.capture_event();
                shell.request_redraw();
            }
            Input::Mouse(mouse::Event::ButtonReleased(Button::Left)) if holds(None) => {
                self.let_go(tree, layout, within, shell);
            }
            Input::Touch(touch::Event::FingerLifted { id, position }) if holds(Some(*id)) => {
                self.let_go(tree, layout, Some(*position), shell);
            }
            Input::Touch(touch::Event::FingerLost { id, .. }) if holds(Some(*id)) => {
                state.press = None;
            }
            Input::Touch(touch::Event::FingerMoved { id, position }) if holds(Some(*id)) => {
                let Some(mut press) = state.press else {
                    return;
                };
                if !press.scrolls && press.from.distance(*position) <= REACH {
                    return;
                }
                press.scrolls = true;
                let way = press.last - *position;
                let way = if self.look.one_line { way.x } else { way.y };
                press.last = *position;
                state.press = Some(press);
                if self.scroll(state, f64::from(way), shell) {
                    shell.capture_event();
                }
            }
            Input::Mouse(mouse::Event::WheelScrolled { delta }) if within.is_some() => {
                let delta = match delta {
                    // Sideways, as far as there is one.
                    mouse::ScrollDelta::Pixels { x, y } if self.look.one_line => {
                        let y = if x.abs() > y.abs() { *x } else { *y };
                        mouse::ScrollDelta::Pixels { x: 0.0, y }
                    }
                    delta => *delta,
                };
                let line = f64::from(self.look.height + self.look.gap);
                let notch = if self.look.one_line { NOTCH } else { 1.0 };
                let by = state.wheel.turn(delta, notch * line, 0.0);
                if self.scroll(state, by, shell) {
                    // It is another chip now.
                    state.press = None;
                    shell.capture_event();
                }
            }
            _ => {}
        }
    }
}

impl<Message, R> Flow<'_, Message, R>
where
    Message: Clone,
    R: Renderer<Font = Font>,
{
    /// Whether the keyboard is on a chip or in the text.
    pub(super) fn has_keys(&self, tree: &mut Tree) -> bool {
        let on_chip = tree.state.downcast_ref::<State>().at.is_some();
        on_chip || self.end.is_field() && caret::<R>(tree).is_focused()
    }
}

fn typed_is(tree: &mut Tree, text: &str) {
    text.clone_into(&mut typed(tree).typed);
}

impl<Message, R> Widget<Message, Theme, R> for Flow<'_, Message, R>
where
    Message: Clone,
    R: Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            who: key(&self.label),
            count: self.chips.len(),
            // One line begins where one types.
            fresh: self.look.one_line,
            ..State::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.end.part().map(Tree::new).into_iter().collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let parts: Vec<_> = self.end.part().into_iter().collect();
        // The button that took all away goes as well.
        let behind = parts.is_empty() && tree.children.iter().any(holds_focus);
        tree.diff_children(&parts);
        let state = tree.state.downcast_mut::<State>();
        let (who, count) = (key(&self.label), self.chips.len());
        if state.who != who {
            *state = State {
                who,
                ..State::default()
            };
        }
        if count > state.count && state.at.is_none() {
            // The new ones are the last ones.
            state.fresh = true;
        }
        if count != state.count {
            // Another one may lie under the pointer now.
            state.press = state.press.filter(|press| press.on.is_none());
            state.click = None;
        }
        state.count = count;
        if !self.enabled {
            state.at = None;
        }
        if let Some(at) = state.at.filter(|at| *at >= count) {
            // The program took it out.
            match count.checked_sub(1) {
                Some(last) => state.go(last.min(at)),
                None if self.end.is_field() => {
                    state.at = None;
                    caret::<R>(tree).focus();
                }
                None => state.at = Some(0),
            }
        } else if behind {
            state.go(0);
        }
    }

    fn size(&self) -> Size<Length> {
        let width = if self.end.is_field() {
            Length::Fill
        } else {
            Length::Shrink
        };
        Size::new(width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let set = self.set(renderer);
        let padding = self.look.field.padding;
        let all = limits.max().width;
        let room = (all - padding.left - padding.right - self.arrow).max(0.0);
        let (height, gap, one) = (self.look.height, self.look.gap, self.look.one_line);
        let state = tree.state.downcast_mut::<State>();
        let size = (room, self.look.widest, set.0);
        if state.size != size || state.known.len() > 4 * self.chips.len() + 64 {
            state.known.clear();
            state.size = size;
        }
        // From the corner of all chips, not scrolled yet.
        let (mut places, mut keys): (Vec<Rectangle>, Vec<_>) = Default::default();
        places.reserve_exact(self.chips.len());
        keys.reserve_exact(self.chips.len());
        let mut next = Point::ORIGIN;
        for at in 0..self.chips.len() {
            let (key, width) = self.measure(state, at, set, room);
            let width = width.min(room.max(LEAST));
            if !one && next.x > 0.0 && next.x + width > room {
                next = Point::new(0.0, next.y + height + gap);
            }
            places.push(Rectangle::new(next, Size::new(width, height)));
            keys.push(key);
            next.x += width + gap;
        }
        if self.counts {
            let most = format!("+{}", self.chips.len());
            state.more = paint::width::<R>(&most, set);
            let widths: Vec<_> = places.iter().map(|place| place.width).collect();
            let shown = room_for(&widths, state.more, gap, room);
            if shown == 0 && !places.is_empty() {
                // One shows, and be it short.
                let more = if places.len() > 1 {
                    gap + state.more
                } else {
                    0.0
                };
                let (key, width) = self.measure(state, 0, set, room - more);
                (keys[0], places[0].width) = (key, width);
            }
            places.truncate(shown.max(1));
            keys.truncate(shown.max(1));
            let end = places.last().map_or(0.0, |last| last.x + last.width);
            next.x = end + gap;
        }
        let is_field = self.end.is_field();
        let least = self.look.typing.min(room);
        let mut end = Rectangle::new(next, Size::new(0.0, 0.0));
        let mut node = None;
        if is_field {
            if !one && next.x > 0.0 && next.x + least > room {
                next = Point::new(0.0, next.y + height + gap);
            }
            // Not as near to a chip as that is to the next one, where the program wants it so.
            let inset = self.look.inset;
            next.x += if next.x > 0.0 {
                (inset - gap).max(0.0)
            } else {
                inset
            };
            let width = (room - next.x).max(least);
            end = Rectangle::new(next, Size::new(width, height));
        }
        if let (Some(part), Some(child)) = (self.end.part_mut(), tree.children.first_mut()) {
            let space = if is_field {
                end.size()
            } else {
                Size::new(room, f32::INFINITY)
            };
            let limits = Limits::new(Size::ZERO, space);
            let part = part.layout(child, renderer, &limits);
            let size = part.size();
            if !is_field {
                if !one && next.x > 0.0 && next.x + size.width > room {
                    next = Point::new(0.0, next.y + height + gap);
                }
                end = Rectangle::new(next, Size::new(size.width, height.max(size.height)));
            }
            node = Some(part);
        }
        let state = tree.state.downcast_mut::<State>();
        let right = places.iter().map(|place| place.x + place.width);
        let right = right.fold(if self.counts { 0.0 } else { end.x + end.width }, f32::max);
        let right = if places.len() < self.chips.len() {
            right + gap + state.more
        } else {
            right
        };
        let empty = places.is_empty() && node.is_none();
        let bottom = places.last().map_or(0.0, |last| last.y + last.height);
        let bottom = if empty {
            0.0
        } else {
            bottom.max(end.y + end.height)
        };
        let most = self.look.lines * (height + gap) - gap;
        let shows = if one {
            height
        } else if is_field {
            bottom.min(most)
        } else {
            bottom
        };
        (state.page, state.total) = if one { (room, right) } else { (shows, bottom) };
        let farthest = (state.total - state.page).max(0.0);
        if std::mem::take(&mut state.fresh) {
            let to = state.at.and_then(|at| places.get(at)).unwrap_or(&end);
            let (from, long) = if one {
                (to.x, to.width)
            } else {
                (to.y, to.height)
            };
            let last = (from + long - state.page).min(from);
            state.offset = state.offset.clamp(last, from.max(last));
        }
        state.offset = state.offset.clamp(0.0, farthest);
        let moved = if one {
            Vector::new(padding.left - state.offset, padding.top)
        } else {
            Vector::new(padding.left, padding.top - state.offset)
        };
        for place in &mut places {
            *place = *place + moved;
        }
        (state.places, state.keys) = (places, keys);
        let node = node.map(|node| {
            let down = (end.height - node.size().height) / 2.0;
            node.move_to(end.position() + moved + Vector::new(0.0, down))
        });
        let width = if is_field {
            all
        } else {
            right + padding.left + padding.right
        };
        let size = Size::new(width, shows + padding.top + padding.bottom);
        let size = if empty { Size::new(width, 0.0) } else { size };
        layout::Node::with_children(size, node.into_iter().collect())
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
        let is_field = self.end.is_field();
        if is_field {
            let types = caret::<R>(tree).is_focused();
            operation.custom(None, bounds, &mut Face(types));
        }
        if is_field {
            // The field comes first: from a chip Tab goes on behind both.
            self.operate_end(tree, layout, renderer, operation);
        }
        let state = tree.state.downcast_mut::<State>();
        self.tell_drag(state, bounds, operation);
        let at = state.at;
        // Before a field the chips are a stop only while the keyboard is on them.
        let is_stop = at.is_some() || !is_field && !self.chips.is_empty() && !self.counts;
        if self.enabled && is_stop {
            if is_field {
                // Whoever is on a chip before a field still fills in the field.
                operation.focusable(self.id.as_ref(), bounds, state);
            } else {
                crate::focus::no_text(operation, self.id.as_ref(), bounds, state);
            }
        }
        let is_empty = self.chips.is_empty();
        if !is_empty || at.is_some() {
            let info = Info::new(Role::List, &self.label);
            access::report(operation, None, bounds, &info, is_empty);
        }
        let inner = self.inner(bounds);
        let count = self.chips.len();
        for (index, (chip, place)) in self.chips.iter().zip(&state.places).enumerate() {
            let place = *place + moved;
            let is_here = at == Some(index);
            if is_here {
                operation.custom(None, place, &mut Spot::Part);
            }
            let Some(seen) = place.intersection(&inner) else {
                continue;
            };
            let info = Info {
                role: Role::ListItem,
                label: chip.words.to_string(),
                description: chip.note.as_ref().map(ToString::to_string),
                state: access::State {
                    disabled: !self.enabled,
                    invalid: chip.wrong,
                    position: Some((index + 1, count)),
                    ..access::State::default()
                },
            };
            access::report(operation, None, place, &info, is_here);
            let whole = chip.whole();
            let known = state.known.get(&state.keys[index]);
            let short = known.and_then(|words| words.short.as_deref());
            let shown = short.unwrap_or(&whole);
            operation.text(None, seen, shown);
            if short.is_some() && state.over.is_some_and(|(over, _)| over == index) {
                operation.text(Some(&SHORTENED), seen, &whole);
            }
            if let Some(name) = self.cross.as_ref().filter(|_| self.has_cross(chip)) {
                let wide = self.target();
                let cross = Rectangle {
                    x: place.x + place.width - wide,
                    width: wide,
                    ..place
                };
                let mut info = Info::new(Role::Button, name);
                info.description = Some(chip.words.to_string());
                access::report(operation, None, cross, &info, false);
            }
        }
        if let Some(place) = self.rest(state, bounds) {
            let (count, names) = self.hidden(state);
            // Whoever cannot see them hears of all.
            for (index, chip) in self.chips.iter().enumerate().skip(state.places.len()) {
                let mut info = Info::new(Role::ListItem, chip.words.as_ref());
                info.description = chip.note.as_ref().map(ToString::to_string);
                info.state.position = Some((index + 1, self.chips.len()));
                access::report(operation, None, place, &info, false);
            }
            operation.text(None, place, &count);
            if state.way.over_rest {
                operation.text(Some(&SHORTENED), place, &names);
            }
        }
        if !is_field {
            self.operate_end(tree, layout, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Input,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        if self.moves.is_some() {
            self.carried(tree, event, layout, cursor, shell);
        }
        if self.end.is_field() {
            let served = &mut typed(tree).served;
            if served.swallows(event) {
                shell.capture_event();
                return;
            }
            // As the key does it.
            if served.deed == Some(Deed::Paste) && self.paste(tree, clipboard, false, shell) {
                typed(tree).served.deed = None;
            }
        }
        if self.enabled && !shell.is_event_captured() && self.key(tree, event, clipboard, shell) {
            shell.capture_event();
            return;
        }
        let inner = self.inner(layout.bounds());
        let seen = inner.intersection(viewport).unwrap_or_default();
        let state = tree.state.downcast_mut::<State>();
        // Also when something else takes the press.
        if is_press(event) && state.at.take().is_some() {
            shell.invalidate_layout();
            shell.request_redraw();
        }
        let is_chip = |at| self.on(state, layout, at).is_some();
        let covered = cursor
            .position()
            .is_some_and(|at| !seen.contains(at) || is_chip(at));
        let press = state.press.is_some();
        if let (Some(part), Some(child)) = (self.end.part_mut(), tree.children.first_mut())
            && !(press && matches!(event, Input::Touch(_)))
        {
            let under = if covered {
                mouse::Cursor::Unavailable
            } else {
                cursor
            };
            part.update(
                child,
                event,
                layout.child(0),
                under,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        if self.end.is_field() {
            self.typed(tree, shell);
        }
        if !shell.is_event_captured() {
            self.pointer(tree, event, layout, cursor, viewport, shell);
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
        let state = tree.state.downcast_ref::<State>();
        if let Some(shows) = self.grabbing(state, layout, cursor) {
            return shows;
        }
        let at = cursor.position().filter(|at| viewport.contains(*at));
        if at.is_some_and(|at| self.on(state, layout, at).is_some()) {
            return if self.counts {
                mouse::Interaction::default()
            } else if self.enabled && self.moves.is_some() {
                mouse::Interaction::Grab
            } else if self.enabled {
                mouse::Interaction::Pointer
            } else {
                mouse::Interaction::default()
            };
        }
        match (self.end.part(), tree.children.first()) {
            (Some(part), Some(child)) => {
                part.mouse_interaction(child, layout.child(0), cursor, viewport, renderer)
            }
            _ => mouse::Interaction::default(),
        }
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
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();
        let mut ink = None;
        if self.end.is_field() {
            let typing = &tree.children[0].children[0].children[0];
            let types = typing.state.downcast_ref::<Written<R>>().is_focused();
            let is_hovered = cursor.is_over(bounds);
            let status = if !self.enabled {
                Status::Disabled
            } else if types || state.at.is_some() || state.way.aimed {
                Status::Focused { is_hovered }
            } else if is_hovered {
                Status::Hovered
            } else {
                Status::Active
            };
            let style = self.look.field.paint.style(theme, status);
            let mut border = style.border;
            if self.wrong {
                border.color = crate::theme::Colors::of(theme)
                    .get(crate::theme::Role::Danger)
                    .into();
            }
            let quad = renderer::Quad {
                bounds,
                border,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, style.background);
            ink = Some(style.placeholder);
        }
        let inner = self.inner(bounds);
        let Some(clip) = inner.intersection(viewport) else {
            return;
        };
        let (moved, set) = (Vector::new(bounds.x, bounds.y), self.set(renderer));
        renderer.with_layer(clip, |renderer| {
            for (at, (chip, place)) in self.chips.iter().zip(&state.places).enumerate() {
                let place = *place + moved;
                if place.intersection(&clip).is_none() {
                    continue;
                }
                let known = state.known.get(&state.keys[at]);
                let words = known.and_then(|words| words.short.clone());
                let words = words.unwrap_or_else(|| chip.whole().into_owned());
                self.draw_chip(renderer, theme, state, (at, chip), (place, words, set));
            }
            if let Some(place) = self.rest(state, bounds) {
                let muted = crate::theme::Colors::of(theme).get(crate::theme::Role::TextMuted);
                let color = self.look.more.as_ref().map(|paint| paint.style(theme, ()));
                let at = Point::new(place.x, place.center_y());
                let at = (at, color.unwrap_or(muted.into()));
                paint::write(renderer, self.hidden(state).0, set, at, place);
            }
            if let (Some(part), Some(child)) = (self.end.part(), tree.children.first()) {
                part.draw(
                    child,
                    renderer,
                    theme,
                    style,
                    layout.child(0),
                    cursor,
                    &clip,
                );
            }
        });
        if let (Some(ink), true) = (ink, state.extent().settled().scrolls()) {
            self.draw_bar(renderer, state, bounds, ink);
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
        let part = self.end.part_mut()?;
        let child = tree.children.first_mut()?;
        part.overlay(child, layout.child(0), renderer, viewport, moved)
    }
}

impl<Message, R> Flow<'_, Message, R>
where
    Message: Clone,
    R: Renderer<Font = Font>,
{
    fn draw_chip(
        &self,
        renderer: &mut R,
        theme: &Theme,
        state: &State,
        (at, chip): (usize, &Chip<'_>),
        (place, words, set): (Rectangle, String, Set<Font>),
    ) {
        let status = look::ChipStatus {
            chosen: state.at == Some(at),
            hovered: state.over.is_some_and(|(over, _)| over == at) && self.enabled,
            wrong: chip.wrong,
            noted: chip.note.is_some(),
            disabled: !self.enabled,
            held: self.is_held(state, at),
            color: chip.color,
        };
        let style = self.look.chip.style(theme, status);
        let quad = renderer::Quad {
            bounds: place,
            border: style.border,
            ..renderer::Quad::default()
        };
        renderer.fill_quad(quad, style.ground.unwrap_or(Color::TRANSPARENT.into()));
        let mut start = Point::new(place.x + self.look.sides.0, place.center_y());
        if let Some(color) = style.square.or(chip.color).filter(|_| chip.color.is_some()) {
            let (size, gap) = self.look.square;
            let quad = renderer::Quad {
                bounds: Rectangle::new(
                    Point::new(start.x, start.y - size / 2.0),
                    Size::new(size, size),
                ),
                border: style.square_border,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, color);
            start.x += size + gap;
        }
        paint::write(renderer, words, set, (start, style.text), place);
        if self.has_cross(chip) {
            let sign = self.look.sign;
            let size = self.look.cross.0;
            let x = place.x + place.width - self.look.sides.1 - size;
            let set = (size.into(), sign.font, Shaping::Advanced);
            let at = (Point::new(x, place.center_y()), style.cross);
            paint::write(renderer, sign.code.to_string(), set, at, place);
        }
    }

    /// Where the number of those without room stands.
    fn rest(&self, state: &State, bounds: Rectangle) -> Option<Rectangle> {
        let last = state.places.last()?;
        if !self.counts || state.places.len() >= self.chips.len() {
            return None;
        }
        let at = Point::new(last.x + last.width + self.look.gap, last.y);
        let place = Rectangle::new(at, Size::new(state.more, last.height));
        Some(place + Vector::new(bounds.x, bounds.y))
    }

    /// Their number and their names, one below the other.
    fn hidden(&self, state: &State) -> (String, String) {
        let rest = &self.chips[state.places.len().min(self.chips.len())..];
        let names: Vec<_> = rest.iter().map(Chip::whole).collect();
        (format!("+{}", rest.len()), names.join("\n"))
    }

    /// Shows where the chips stand while there are more than fit.
    fn draw_bar(&self, renderer: &mut R, state: &State, bounds: Rectangle, ink: Color) {
        let (one, extent) = (self.look.one_line, state.extent());
        let inner = self.inner(bounds);
        let (from, long) = extent.thumb(if one { inner.width } else { inner.height });
        let place = if one {
            let y = bounds.y + bounds.height - BAR - 1.0;
            Rectangle::new(Point::new(inner.x + from, y), Size::new(long, BAR))
        } else {
            let x = bounds.x + bounds.width - BAR - 2.0;
            Rectangle::new(Point::new(x, inner.y + from), Size::new(BAR, long))
        };
        paint::fill(renderer, place, BAR / 2.0, ink);
    }
}

impl<'a, Message, R> From<Flow<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(flow: Flow<'a, Message, R>) -> Self {
        Self::new(flow)
    }
}
