//! The lines in their frame, and how they scroll.
//!
//! The editor of iced scrolls by itself, but it does not tell where it stands. So nothing could show how
//! much more there is, and the wheel would never go on to the page around it. Here it is as high as
//! its text, and this widget shows a part of it.

use std::cell::Cell;
use std::ops::RangeInclusive;
use std::rc::Rc;
use std::time::Duration;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::text::editor::{Cursor as Caret, Position};
use iced_core::text::{LineHeight, Renderer, highlighter::PlainText};
use iced_core::time::Instant;
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, InputMethod, Layout, Length, Padding, Pixels, Point, Rectangle, Shell,
    Size, Theme, Vector, Widget, input_method, layout, mouse, overlay, renderer, touch, window,
};
use iced_widget::text_editor::{self, Action, Content};
use iced_widget::text_input::{Status, Style};

use super::place::Broken;
use crate::Element;
use crate::float::{Here, Wants};
use crate::focus::Spot;
use crate::input::edit_menu::{Deed, Opened, Told};
use crate::input::past::{Kind, Past};
use crate::list::{Extent, Hit, Wheel};
use crate::look::{Bar, BarStatus, List, Paint, draw_bar};
use crate::theme::Density;

/// The lines that a notch of the wheel goes, as in the editor of iced.
const NOTCH: f32 = 4.0;
/// A finger that moves less than that only taps.
const REACH: f32 = 8.0;
/// While something is marked beyond the edge, the text goes on so often.
const PULL: Duration = Duration::from_millis(40);

type Editor = text_editor::State<PlainText>;

pub(super) struct Lines<'a, Message, R: Renderer> {
    /// The editor of iced.
    pub content: Element<'a, Message, R>,
    pub frame: Frame<'a, R>,
    pub on_action: Option<OnAction<'a, Message>>,
    /// What the program says about undo and the menu of this field.
    pub own: Told,
}

pub(super) type OnAction<'a, Message> = Rc<dyn Fn(Action) -> Message + 'a>;

/// All but the editor itself.
pub(super) struct Frame<'a, R: Renderer> {
    pub text: &'a Content<R>,
    pub paint: Paint<Status, Style>,
    pub id: Option<Id>,
    pub who: u64,
    pub padding: Padding,
    pub size: Option<Pixels>,
    pub font: Option<Font>,
    pub line: LineHeight,
    pub lines: RangeInclusive<u16>,
    /// `None` for one that grows.
    pub height: Option<Length>,
    pub enabled: bool,
    /// Enter submits.
    pub sends: bool,
    pub has_bar: bool,
    /// How many lines a page key goes.
    pub page: Rc<Cell<usize>>,
}

/// How far it is scrolled, for the tests.
#[cfg(test)]
pub(crate) struct Scrolled(pub f32);

/// The finger that is down.
#[derive(Debug, Clone, Copy)]
struct Tap {
    finger: touch::Finger,
    from: Point,
    /// The same in the text.
    at: Point,
    /// Where the text stood then.
    offset: f32,
    moved: bool,
}

#[derive(Debug, Default)]
pub(super) struct State {
    who: u64,
    /// How far it is scrolled, how high all lines are, and how high one is.
    pub offset: f32,
    total: f32,
    pub line: f32,
    /// How wide the lines are.
    width: f32,
    /// The bar takes its room.
    barred: bool,
    wheel: Wheel,
    /// Who holds the thumb, and how far below its upper edge.
    grip: Option<(Option<touch::Finger>, f32)>,
    over_bar: bool,
    tap: Option<Tap>,
    /// The mouse marks something, and when the text went on by itself.
    marking: bool,
    pulled: Option<Instant>,
    /// A key was used, so the caret shall be in sight.
    pub typed: bool,
    /// The caret as it was last, while the field has the keyboard.
    caret: Option<Caret>,
    /// The last place in the text of which it is known how far below the first line it is.
    known: Option<(Position, f32)>,
    /// The caret has just moved: where it is on the page around the field.
    spot: Option<Rectangle>,
    pub past: Past<Caret>,
    /// Where the caret goes once the program has taken a step back.
    pub goes: Option<Caret>,
    pub opened: Opened,
    /// What was chosen in the menu.
    pub deeds: Vec<Deed>,
    /// An input method has letters that are not in the text yet.
    composes: bool,
    /// The program has heard of something and not answered yet, so it cannot say what Enter would send.
    said: bool,
    /// Enter and what was typed behind it, until it has answered.
    waits: Vec<Event>,
    /// A name that takes the place of what was typed.
    pub put: Option<(String, String)>,
    pub told: Told,
}

pub(super) fn editor(tree: &mut Tree) -> &mut Editor {
    tree.children[0].state.downcast_mut()
}

impl<R: Renderer<Font = Font>> Frame<'_, R> {
    /// The part of the frame where the lines are.
    pub(super) fn seen(&self, bounds: Rectangle, state: &State) -> Rectangle {
        let room = if state.barred { BAR.room() } else { 0.0 };
        Rectangle {
            x: bounds.x + self.padding.left,
            y: bounds.y + self.padding.top,
            width: (bounds.width - self.padding.x() - room).max(0.0),
            height: (bounds.height - self.padding.y()).max(0.0),
        }
    }

    /// How the text is broken into lines.
    pub(super) fn broken(&self, state: &State, renderer: &R) -> Broken {
        Broken {
            font: self.font.unwrap_or_else(|| renderer.default_font()),
            size: self.size.unwrap_or_else(|| renderer.default_size()),
            line: state.line,
            width: state.width,
        }
    }

    fn extent(&self, bounds: Rectangle, state: &State) -> Extent {
        Extent {
            offset: f64::from(state.offset),
            page: f64::from(self.seen(bounds, state).height),
            total: f64::from(state.total),
            step: 0.0,
            least: BAR.least,
        }
        .settled()
    }

    /// The bar with all of its room. The thumb goes along [`rail`].
    fn track(bounds: Rectangle) -> Rectangle {
        Rectangle {
            x: bounds.x + bounds.width - BAR.room(),
            width: BAR.room(),
            ..bounds
        }
    }

    /// Scrolls there and says whether that is another place.
    fn scroll<M>(state: &mut State, to: f64, shell: &mut Shell<'_, M>) -> bool {
        #[expect(clippy::cast_possible_truncation, reason = "no text is that high")]
        let to = to as f32;
        let moves = (to - state.offset).abs() > f32::EPSILON;
        if moves {
            state.offset = to;
            shell.request_redraw();
        }
        moves
    }

    /// The pointer in the text. Outside of the field there is none, but while something is marked
    /// there is always the nearest place.
    fn pointer(&self, state: &State, bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Cursor {
        let moved = Vector::new(0.0, state.offset);
        if state.marking
            && let Some(at) = cursor.land().position()
        {
            let seen = self.seen(bounds, state);
            let least = Point::new(seen.x, seen.y);
            let right = (seen.x + seen.width - 1.0).max(least.x);
            let below = (seen.y + state.total - 1.0).max(least.y);
            let at = at + moved;
            return mouse::Cursor::Available(Point::new(
                at.x.clamp(least.x, right),
                at.y.clamp(least.y, below),
            ));
        }
        let on_bar = state.barred && cursor.is_over(Self::track(bounds));
        match cursor.position_over(bounds) {
            Some(at) if !on_bar => mouse::Cursor::Available(at + moved),
            _ => mouse::Cursor::Unavailable,
        }
    }

    /// What the bar does with an event. Says whether it is only for the bar.
    fn drag_bar<M>(
        &self,
        state: &mut State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, M>,
    ) -> bool {
        let track = Self::track(bounds);
        let over = state.barred && cursor.is_over(track);
        let left = mouse::Button::Left;
        let held = state.grip.map(|(by, _)| by);
        let by = match event {
            Event::Mouse(mouse::Event::ButtonPressed(button)) if *button == left && over => None,
            Event::Touch(touch::Event::FingerPressed { id, .. }) if over && held.is_none() => {
                Some(*id)
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if std::mem::replace(&mut state.over_bar, over) != over {
                    shell.request_redraw();
                }
                if held != Some(None) {
                    return false;
                }
                None
            }
            Event::Touch(touch::Event::FingerMoved { id, .. }) if held == Some(Some(*id)) => {
                Some(*id)
            }
            Event::Mouse(mouse::Event::ButtonReleased(button))
                if *button == left && held == Some(None) =>
            {
                state.grip = None;
                shell.request_redraw();
                return true;
            }
            Event::Touch(
                touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
            ) if held == Some(Some(*id)) => {
                state.grip = None;
                shell.request_redraw();
                return true;
            }
            // Another finger waits until the bar is free.
            Event::Touch(_) => return held.is_some(),
            _ => return false,
        };
        let Some(at) = cursor.land().position() else {
            return true;
        };
        let (rail, extent) = (rail(track), self.extent(bounds, state));
        let y = at.y - rail.y;
        if held.is_none() {
            let to = match extent.hit(rail.height, y) {
                Hit::Thumb(on) => {
                    state.grip = Some((by, on));
                    extent.offset
                }
                Hit::Above => extent.page_back(),
                Hit::Below => extent.page_on(),
            };
            Self::scroll(state, to, shell);
        } else if let Some((_, on)) = state.grip {
            Self::scroll(state, extent.offset_at(rail.height, y - on), shell);
        }
        shell.capture_event();
        shell.request_redraw();
        true
    }

    /// One finger scrolls, and a tap is a click. What does not scroll here is for the page.
    fn touch<M>(
        &self,
        state: &mut State,
        event: touch::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, M>,
    ) -> Option<Touched> {
        let extent = self.extent(bounds, state);
        match event {
            touch::Event::FingerPressed { id, position } => {
                if state.tap.is_some() {
                    return None;
                }
                let Some(at) = cursor.position_over(bounds) else {
                    return Some(Touched::Elsewhere);
                };
                state.tap = Some(Tap {
                    finger: id,
                    from: position,
                    at: at + Vector::new(0.0, state.offset),
                    offset: state.offset,
                    moved: false,
                });
                if extent.scrolls() {
                    shell.capture_event();
                }
                None
            }
            touch::Event::FingerMoved { id, position } => {
                let tap = state.tap.as_mut().filter(|tap| tap.finger == id)?;
                tap.moved |= tap.from.distance(position) > REACH;
                let to = tap.offset + tap.from.y - position.y;
                if tap.moved && extent.scrolls() {
                    Self::scroll(state, extent.held(f64::from(to)), shell);
                }
                if extent.scrolls() {
                    shell.capture_event();
                }
                None
            }
            touch::Event::FingerLifted { id, .. } => {
                let tap = state.tap.take_if(|tap| tap.finger == id)?;
                (!tap.moved && self.enabled).then_some(Touched::Tapped(tap.at))
            }
            touch::Event::FingerLost { id, .. } => {
                state.tap.take_if(|tap| tap.finger == id);
                None
            }
        }
    }

    /// Brings the caret into sight when it moved, and tells the page around the field where it is.
    /// `top` is where iced sees it, which is right as long as nothing is marked.
    fn follow<M>(
        &self,
        state: &mut State,
        bounds: Rectangle,
        top: f32,
        renderer: &R,
        shell: &mut Shell<'_, M>,
    ) {
        let caret = self.text.cursor();
        let moved = state.caret != Some(caret);
        state.caret = Some(caret);
        let place = caret.position;
        let by_hand = state.marking || state.tap.is_some() || state.grip.is_some();
        let follows = (std::mem::take(&mut state.typed) || moved) && !by_hand;
        let top = if caret.selection.is_none() {
            top
        } else if follows {
            let broken = self.broken(state, renderer);
            let begin = Position { line: 0, column: 0 };
            let known = state.known.unwrap_or((begin, 0.0));
            broken.top(self.text, place, known, state.total)
        } else {
            return;
        };
        state.known = Some((place, top));
        if !follows {
            return;
        }
        let extent = self.extent(bounds, state);
        let (page, line) = (extent.page, f64::from(state.line));
        let top = f64::from(top);
        // Of a line that is higher than the field, the beginning counts.
        let to = extent.offset.max(top + line - page).min(top);
        Self::scroll(state, to.clamp(0.0, extent.farthest()), shell);
        let seen = self.seen(bounds, state);
        let y = seen.y + state.known.map_or(0.0, |(_, top)| top) - state.offset;
        state.spot = Some(Rectangle {
            y,
            height: state.line,
            ..seen
        });
    }
}

/// What a finger did that the editor of iced has to hear, because it knows only the mouse.
enum Touched {
    /// Here in the text.
    Tapped(Point),
    Elsewhere,
}

const BAR: Bar = Bar {
    width: 6.0,
    left: 3.0,
    right: 3.0,
    ends: 4.0,
    least: 16.0,
    jumps: false,
};

/// The way of the thumb in the room of the bar.
fn rail(track: Rectangle) -> Rectangle {
    Rectangle {
        x: track.x + BAR.left,
        y: track.y + BAR.ends,
        width: BAR.width,
        height: (track.height - 2.0 * BAR.ends).max(0.0),
    }
}

impl<Message, R> Lines<'_, Message, R>
where
    R: Renderer<Font = Font>,
{
    /// What the text does with an event.
    #[expect(clippy::too_many_arguments, reason = "as in `Widget::update`")]
    fn hear(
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
        let Self { content, frame, .. } = self;
        let (bounds, inside) = (layout.bounds(), layout.child(0));
        let focused = editor(tree).is_focused();
        let state = tree.state.downcast_mut::<State>();
        let child = &mut tree.children[0];
        let mut tell = |event: &Event, cursor, shell: &mut Shell<'_, Message>| {
            content.as_widget_mut().update(
                child, event, inside, cursor, renderer, clipboard, shell, viewport,
            );
        };
        let left = mouse::Button::Left;
        if frame.drag_bar(state, event, bounds, cursor, shell) {
            return;
        }
        match event {
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                // The editor of iced would keep each one, also where there is nothing to scroll.
                if cursor.is_over(bounds) {
                    let extent = frame.extent(bounds, state);
                    let by = state.wheel.turn(*delta, f64::from(NOTCH * state.line), 0.0);
                    if Frame::<R>::scroll(state, extent.held(extent.offset + by), shell) {
                        shell.capture_event();
                    }
                }
            }
            Event::Touch(touched) => {
                let pressed = Event::Mouse(mouse::Event::ButtonPressed(left));
                match frame.touch(state, *touched, bounds, cursor, shell) {
                    Some(Touched::Tapped(at)) => {
                        let at = mouse::Cursor::Available(at);
                        tell(&pressed, at, shell);
                        let released = Event::Mouse(mouse::Event::ButtonReleased(left));
                        tell(&released, at, shell);
                    }
                    Some(Touched::Elsewhere) if focused => {
                        tell(&pressed, mouse::Cursor::Unavailable, shell);
                    }
                    _ => {}
                }
            }
            // Nobody wants to send something thirty times a second.
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Enter),
                modifiers,
                repeat: true,
                ..
            }) if focused
                && (modifiers.command()
                    || (frame.sends && !modifiers.shift() && !modifiers.alt())) =>
            {
                shell.capture_event();
            }
            // Some systems tell of the key that ends a word of an input method, too.
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Enter),
                ..
            }) if focused && frame.sends && state.composes => shell.capture_event(),
            Event::Window(window::Event::RedrawRequested(now)) => {
                if state.marking
                    && let Some(at) = cursor.land().position()
                {
                    let seen = frame.seen(bounds, state);
                    let out = (at.y - seen.y).min(0.0) + (at.y - seen.y - seen.height).max(0.0);
                    let waits = state
                        .pulled
                        .is_some_and(|before| now.saturating_duration_since(before) < PULL);
                    let extent = frame.extent(bounds, state);
                    // The farther away the pointer is, the quicker.
                    let by = out.signum() * out.abs().clamp(state.line, 5.0 * state.line);
                    let to = extent.held(extent.offset + f64::from(by));
                    if out != 0.0 && !waits && Frame::<R>::scroll(state, to, shell) {
                        state.pulled = Some(*now);
                        let moved = Event::Mouse(mouse::Event::CursorMoved { position: at });
                        tell(&moved, frame.pointer(state, bounds, cursor), shell);
                    }
                    if out != 0.0 && (to - extent.offset).abs() > 0.0 {
                        shell.request_redraw_at(*now + PULL);
                    }
                }
                state.spot = None;
                let others = shell.input_method().is_enabled();
                tell(event, frame.pointer(state, bounds, cursor), shell);
                let caret = match shell.input_method() {
                    InputMethod::Enabled { cursor, .. } if !others => cursor.y,
                    _ => {
                        if !focused {
                            state.caret = None;
                        }
                        return;
                    }
                };
                let top = caret - inside.bounds().y - frame.padding.top;
                frame.follow(state, bounds, top, renderer, shell);
                if let InputMethod::Enabled { cursor, .. } = shell.input_method_mut() {
                    cursor.y -= state.offset;
                }
            }
            _ => {
                tell(event, frame.pointer(state, bounds, cursor), shell);
                match event {
                    Event::Mouse(mouse::Event::ButtonPressed(button)) if *button == left => {
                        state.marking = frame.enabled && cursor.is_over(bounds);
                        state.pulled = None;
                    }
                    Event::Mouse(mouse::Event::ButtonReleased(button)) if *button == left => {
                        state.marking = false;
                    }
                    Event::Mouse(mouse::Event::CursorMoved { .. }) if state.marking => {
                        shell.request_redraw();
                    }
                    Event::Keyboard(keyboard::Event::KeyPressed { .. }) => {
                        state.typed |= focused && shell.is_event_captured();
                    }
                    Event::InputMethod(event) => {
                        state.typed |= focused && matches!(event, input_method::Event::Commit(_));
                        state.composes = matches!(event, input_method::Event::Preedit(letters, _)
                            if !letters.is_empty());
                    }
                    _ => {}
                }
            }
        }
    }
}

impl<Message, R: Renderer<Font = Font>> Lines<'_, Message, R> {
    /// Keeps an Enter that sends, and the keys behind it, while the program has not answered to what came
    /// before in one go. Else Enter would do nothing for the first letter, and two of them would send twice.
    fn waits(&self, tree: &mut Tree, event: &Event, shell: &mut Shell<'_, Message>) -> bool {
        let is_focused = editor(tree).is_focused();
        let state = tree.state.downcast_mut::<State>();
        let sends = match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Enter),
                modifiers,
                repeat: false,
                ..
            }) => !modifiers.shift() && !modifiers.alt() && !state.composes,
            _ => false,
        };
        let is_key = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed { .. })
                | Event::InputMethod(input_method::Event::Commit(_))
        );
        let waits = is_key && !state.waits.is_empty() || sends && state.said;
        if !waits || !is_focused || shell.is_event_captured() {
            return false;
        }
        state.waits.push(event.clone());
        shell.capture_event();
        shell.request_redraw();
        true
    }
}

impl<Message, R> Widget<Message, Theme, R> for Lines<'_, Message, R>
where
    R: Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            who: self.frame.who,
            ..State::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        if state.who != self.frame.who {
            *state = State {
                who: self.frame.who,
                ..State::default()
            };
            tree.children = self.children();
        }
        tree.diff_children(std::slice::from_ref(&self.content));
        let state = tree.state.downcast_mut::<State>();
        state.said = false;
        let text = self.frame.text;
        // To read a long text costs time, so that is done only after a change. Another text shows itself with
        // the next key at the latest.
        if state.past.waits() || !state.past.is_idle() && text.is_empty() {
            state.past.sees(&text.text(), text.cursor());
        }
        if state.opened.list.open && self.menu(&state.told).is_none() {
            state.opened.list.close();
        }
        if !self.frame.enabled {
            // iced would leave the caret in it.
            editor(tree).unfocus();
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, self.frame.height.unwrap_or(Length::Shrink))
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let Self { content, frame, .. } = self;
        let state = tree.state.downcast_mut::<State>();
        let size = frame.size.unwrap_or_else(|| renderer.default_size());
        let line = frame.line.to_absolute(size).0;
        let around = frame.padding.y();
        let (width, most) = (limits.max().width, limits.max().height);
        let (few, many) = (*frame.lines.start(), *frame.lines.end());
        let grown = |total: f32| {
            let few = f32::from(few.max(1)) * line;
            let many = (f32::from(many) * line).max(few);
            (total.clamp(few, many) + around).min(most)
        };
        let fixed = match frame.height {
            Some(Length::Fixed(height)) => Some(limits.height(height).max().height),
            // Without an end there is nothing to fill.
            Some(_) if most.is_finite() => Some(most),
            _ => None,
        };
        // So much of the field is below the text that a click there counts, too.
        let least = fixed.map_or_else(|| grown(0.0) - around, |height| (height - around).max(0.0));
        let child = &mut tree.children[0];
        let mut lay = |barred: bool| {
            let width = if barred { width - BAR.room() } else { width };
            let room = Size::new(width.max(0.0), f32::INFINITY);
            let limits = layout::Limits::new(Size::new(0.0, least), room);
            let node = content.as_widget_mut().layout(child, renderer, &limits);
            let total = node.size().height - around;
            let height = fixed.unwrap_or_else(|| grown(total));
            let scrolls = total + around > height + 0.5;
            (node, total, height, scrolls)
        };
        // To break all lines anew costs time in a long text. So it begins as it was last.
        let mut barred = state.barred && frame.has_bar;
        let mut laid = lay(barred);
        if frame.has_bar && laid.3 != barred {
            barred = laid.3;
            laid = lay(barred);
        }
        let (node, total, height, _) = laid;
        let lines = node.size().width - frame.padding.x();
        if (lines - state.width).abs() > f32::EPSILON || (line - state.line).abs() > f32::EPSILON {
            state.known = None;
        }
        (state.barred, state.total, state.line, state.width) = (barred, total, line, lines);
        let bounds = Rectangle::with_size(Size::new(width, height));
        let extent = frame.extent(bounds, state);
        state.offset = state.offset.min(extent.farthest() as f32).max(0.0);
        let page = (extent.page as f32 / line).floor() - 1.0;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a window is not that high"
        )]
        frame.page.set(page.max(1.0) as usize);
        layout::Node::with_children(bounds.size(), vec![node])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &R,
        operation: &mut dyn Operation,
    ) {
        // The editor would tell the place of all lines, also of those that are out of sight.
        operation.focusable(self.frame.id.as_ref(), layout.bounds(), editor(tree));
        match Wants::of(operation, layout.bounds()) {
            Wants::Nothing => {}
            Wants::Here(_) => {
                let mut here = Here::default();
                let caret = self.frame.text.cursor();
                let (place, marked) = (caret.position, caret.selection);
                if self.frame.enabled
                    && editor(tree).is_focused()
                    && marked.is_none_or(|from| from == place)
                    && let Some(line) = self.frame.text.line(place.line)
                {
                    here.stands(place.line, &line.text, (0, place.column));
                    here.place = layout.bounds();
                }
                operation.custom(None, layout.bounds(), &mut here);
            }
            Wants::Put { typed, words } => {
                tree.state.downcast_mut::<State>().put = Some((typed, words));
            }
        }
        let state = tree.state.downcast_mut::<State>();
        operation.custom(None, layout.bounds(), &mut state.told);
        if let Some(spot) = state.spot {
            operation.custom(None, spot, &mut Spot::Part);
        }
        #[cfg(test)]
        operation.custom(None, layout.bounds(), &mut Scrolled(state.offset));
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
        if self.frame.sends {
            if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
                let state = tree.state.downcast_mut::<State>();
                state.said = false;
                for key in std::mem::take(&mut state.waits) {
                    let mut said = Vec::new();
                    let mut inner = Shell::new(&mut said);
                    self.update(
                        tree, &key, layout, cursor, renderer, clipboard, &mut inner, viewport,
                    );
                    for message in said {
                        shell.publish(message);
                    }
                    shell.request_redraw();
                }
            } else if self.waits(tree, event, shell) {
                return;
            }
        }
        let at = (layout, cursor, viewport);
        if self.takes(tree, event, at, renderer, clipboard, shell) {
            return;
        }
        let kind = Kind::of(event, true, false).filter(|_| editor(tree).is_focused());
        let Some(kind) = kind else {
            self.hear(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
            tree.state.downcast_mut::<State>().said |= !shell.is_empty();
            return;
        };
        let mut said = Vec::new();
        let mut inner = Shell::new(&mut said);
        if shell.is_event_captured() {
            inner.capture_event();
        }
        self.hear(
            tree, event, layout, cursor, renderer, clipboard, &mut inner, viewport,
        );
        if !inner.is_empty() {
            self.note(tree.state.downcast_mut(), kind);
            tree.state.downcast_mut::<State>().said = true;
        }
        shell.merge(inner, |message| message);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &R,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        let on_bar = state.barred && cursor.is_over(Frame::<R>::track(bounds));
        if !cursor.is_over(bounds) {
            mouse::Interaction::default()
        } else if on_bar || !self.frame.enabled {
            mouse::Interaction::Idle
        } else {
            mouse::Interaction::Text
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
        let Self { content, frame, .. } = self;
        let state = tree.state.downcast_ref::<State>();
        let child = &tree.children[0];
        let (bounds, is_hovered) = (layout.bounds(), cursor.is_over(layout.bounds()));
        let status = if !frame.enabled {
            Status::Disabled
        } else if child.state.downcast_ref::<Editor>().is_focused() {
            Status::Focused { is_hovered }
        } else if is_hovered {
            Status::Hovered
        } else {
            Status::Active
        };
        let look = frame.paint.style(theme, status);
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: look.border,
                ..renderer::Quad::default()
            },
            look.background,
        );
        let seen = frame.seen(bounds, state);
        if let Some(clip) = seen.intersection(viewport) {
            let moved = Vector::new(0.0, state.offset);
            let cursor = frame.pointer(state, bounds, cursor);
            renderer.with_layer(clip, |renderer| {
                renderer.with_translation(-moved, |renderer| {
                    content.as_widget().draw(
                        child,
                        renderer,
                        theme,
                        style,
                        layout.child(0),
                        cursor,
                        &(clip + moved),
                    );
                });
            });
        }
        if state.barred {
            let status = match (state.grip, state.over_bar) {
                (Some(_), _) => BarStatus::Dragged,
                (None, true) => BarStatus::Hovered,
                (None, false) => BarStatus::Resting,
            };
            let track = rail(Frame::<R>::track(bounds));
            let (start, length) = frame.extent(bounds, state).thumb(track.height);
            let thumb = Rectangle {
                y: track.y + start,
                height: length,
                ..track
            };
            let paint = List::usual(Density::default()).rail;
            renderer.with_layer(*viewport, |renderer| {
                draw_bar(renderer, &paint.style(theme, status), track, thumb);
            });
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _: &R,
        _: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        self.above(tree.state.downcast_mut(), layout.position() + moved)
    }
}

impl<'a, Message, R> From<Lines<'a, Message, R>> for Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(lines: Lines<'a, Message, R>) -> Self {
        Self::new(lines)
    }
}
