//! The paragraphs in sight, the caret, and what the hand does with them.

mod draw;
mod frames;
mod hint;
mod told;

pub(crate) use told::Stand;

use std::time::Duration;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::layout::{Limits, Node};
use iced_core::mouse::{self, Button, click};
use iced_core::text;
use iced_core::time::Instant;
use iced_core::widget::operation::scrollable::{AbsoluteOffset, RelativeOffset, Scrollable};
use iced_core::widget::operation::{Focusable, Operation};
use iced_core::widget::{Tree, tree};
use iced_core::{
    Clipboard, Color, Font, InputMethod, Layout, Length, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, clipboard, input_method, renderer, touch, window,
};
use iced_widget::graphics::text::Paragraph;
use iced_widget::text_input::Status;

use super::block::{Editor, Event};
use super::doc::mentions::{self, key_of};
use super::doc::picture::{Picture, fitted};
use super::edit::{Move, Pos, TableChange};
use super::keys::{self, Input};
use super::view::{Grip, LinkAt, Look};
use super::{Action, Image, Link};
use crate::MAC;
use crate::access::{self, Hears};
use crate::float::{Here, Wants};
use crate::focus::Spot;
use crate::side::{Room, Side};
use crate::theme::{Colors, Rgb, Role, TEXT};

/// The caret shows for so long, and then it does not.
const BLINK: Duration = Duration::from_millis(500);
/// While something is selected beyond the edge, the text goes on so often.
const PULL: Duration = Duration::from_millis(40);
/// A finger that moves less than that only taps.
const REACH: f32 = 8.0;
/// What one notch of the wheel scrolls.
const NOTCH: f64 = 60.0;

pub(super) struct Pane<'a, Message, R> {
    pub who: u64,
    pub editor: Editor<'a, Message, R>,
}

#[derive(Debug, Clone, Copy)]
struct Focus {
    /// When the caret last did something, from which on it blinks.
    since: Instant,
    now: Instant,
    /// The window has the keyboard, too.
    window: bool,
}

impl Focus {
    /// The caret is on now.
    fn is_on(self) -> bool {
        let gone = self.now.saturating_duration_since(self.since).as_millis();
        self.window && (gone / BLINK.as_millis()).is_multiple_of(2)
    }
}

/// What the mouse is holding.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Held {
    Text,
    /// A table's columns, from the one that was pressed.
    Columns,
    /// What is made wider or narrower, from where in the text to where.
    Size {
        grab: Grab,
        from: Point,
        to: Point,
    },
}

/// What a hand makes wider or narrower.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Grab {
    /// The line between two columns.
    Line(Grip),
    /// The corner of the chosen picture.
    Corner,
}

/// How large the corner of a chosen picture is, in dots of the window.
const CORNER: f32 = 10.0;

/// How far a key makes something wider or narrower.
const STEP: f32 = 8.0;

/// The narrowest a picture is drawn to by hand.
const LEAST_PICTURE: f32 = 16.0;

impl Grab {
    fn pointer(self) -> mouse::Interaction {
        match self {
            Self::Line(_) => mouse::Interaction::ResizingHorizontally,
            Self::Corner => mouse::Interaction::ResizingDiagonallyDown,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Tap {
    finger: touch::Finger,
    from: Point,
    last: Point,
    moved: bool,
}

struct State {
    who: u64,
    focus: Option<Focus>,
    modifiers: Modifiers,
    down: Side,
    held: Option<Held>,
    /// When it was pulled beyond the edge last.
    pulled: Option<Instant>,
    click: Option<crate::clock::Click>,
    tap: Option<Tap>,
    preedit: Option<input_method::Preedit>,
    caret: Pos,
    /// Where the caret is on the page around, after it moved.
    spot: Option<Rectangle>,
    /// The column over whose upper edge the pointer is, by its first cell.
    column: Option<usize>,
    /// The link under the pointer that a hint stands beside.
    link: Option<Pos>,
    /// A hint stands beside the link that the caret is in, too: nobody writes there just now.
    hints: bool,
    /// After Escape, Tab leads out of it.
    leaves: bool,
}

impl Focusable for State {
    fn is_focused(&self) -> bool {
        self.focus.is_some()
    }

    fn focus(&mut self) {
        let now = Instant::now();
        self.leaves = false;
        self.hints = true;
        self.focus = Some(Focus {
            since: now,
            now,
            window: true,
        });
    }

    fn unfocus(&mut self) {
        self.focus = None;
        self.preedit = None;
    }
}

/// The way that a program or the keyboard scrolls it: the text itself keeps the place.
struct Scroll<'a>(&'a super::Rich);

impl Scrollable for Scroll<'_> {
    fn snap_to(&mut self, _: RelativeOffset<Option<f32>>) {}

    fn scroll_to(&mut self, to: AbsoluteOffset<Option<f32>>) {
        if let Some(to) = to.y {
            self.0.scroll_to(to);
        }
    }

    fn scroll_by(&mut self, by: AbsoluteOffset, _: Rectangle, _: Rectangle) {
        let from = self.0.view().scroll;
        self.0.scroll_to(from + by.y);
    }
}

impl<Message, R> Pane<'_, Message, R> {
    fn enabled(&self) -> bool {
        self.editor.on_event.is_some()
    }

    fn writes(&self) -> bool {
        self.enabled() && !self.editor.fixed
    }

    /// The text's place in the widget's.
    fn page(&self, bounds: Rectangle) -> Rectangle {
        bounds.shrink(self.editor.look.padding)
    }

    /// How the text is laid out in so much room, with a colour for its links and one behind it.
    fn laid(&self, size: Size, (link, surface): (Color, Color)) -> Look {
        let zoom = self.editor.zoom;
        let page = self.page(Rectangle::with_size(size)).size();
        Look {
            size: Size::new(page.width.max(1.0), page.height.max(1.0)),
            font: self.editor.look.font,
            link,
            surface,
            zoom: 1.0,
        }
        .zoomed(zoom)
    }

    /// The room that the bar moves in, in dots of the window.
    fn room(&self, bounds: Rectangle) -> Room {
        let view = self.editor.rich.view();
        let wide = self.editor.look.bars.bar.room();
        let inner = bounds.shrink(2.0);
        Room {
            area: bounds,
            bar: Rectangle {
                x: inner.x + inner.width - wide,
                width: wide,
                ..inner
            },
            page: f64::from(view.window() * self.editor.zoom),
            total: f64::from(view.height() * self.editor.zoom),
            down: true,
            notch: NOTCH,
        }
    }

    /// `point` of the window in the text's own coordinates.
    fn in_text(&self, bounds: Rectangle, point: Point) -> Point {
        let into = (point - self.page(bounds).position()) * (1.0 / self.editor.zoom);
        Point::new(into.x, into.y + self.editor.rich.view().scroll)
    }

    /// Where `place` of the text, not scrolled, stands in the window.
    fn on_screen(&self, place: Rectangle, bounds: Rectangle) -> Rectangle {
        let text = self.page(bounds);
        let place = place - Vector::new(0.0, self.editor.rich.view().scroll);
        place * self.editor.zoom + Vector::new(text.x, text.y)
    }

    /// The caret in the window.
    fn caret(&self, bounds: Rectangle) -> Rectangle {
        let rich = self.editor.rich;
        let caret = rich.view().caret(rich.editor().selection().caret);
        self.on_screen(caret, bounds)
    }

    /// What stands before the caret, for a list of names behind a sign.
    fn here(&self, state: &State, bounds: Rectangle, sign: char) -> Here {
        let mut here = Here::default();
        let editor = self.editor.rich.editor();
        let selection = editor.selection();
        if state.focus.is_none() || !self.writes() || !selection.is_empty() {
            return here;
        }
        let caret = selection.caret;
        let block = &editor.document().blocks()[caret.block];
        // What is mentioned already is no word that somebody types.
        let from = mentions::last(block, caret.offset).unwrap_or(0);
        here.stands(caret.block, block.text(), (from, caret.offset));
        let last = here.before.rfind(sign).unwrap_or(here.before.len());
        let at = Pos::new(caret.block, here.start + last);
        let place = self.on_screen(self.editor.rich.view().caret(at), bounds);
        let place = place.intersection(&bounds).unwrap_or(bounds);
        (here.place, here.narrow) = (place, true);
        here
    }

    fn link_under(&self, bounds: Rectangle, at: Point) -> Option<LinkAt> {
        let inside = self.page(bounds).contains(at);
        inside.then(|| self.editor.rich.link_at(self.in_text(bounds, at)))?
    }

    /// The link that the caret is in, and the piece of it that is there, if that is in sight.
    fn link_of_caret(&self, bounds: Rectangle) -> Option<LinkAt> {
        let rich = self.editor.rich;
        let (_, _, target) = rich.editor().link_here()?;
        let caret = rich.view().caret(rich.editor().selection().caret);
        // At its ends the caret is beside its letters.
        [1.0, -1.0].into_iter().find_map(|beside| {
            let link = rich.link_at(Point::new(caret.x + beside, caret.center_y()));
            let is_seen = |link: &LinkAt| self.on_screen(link.piece, bounds).intersects(&bounds);
            link.filter(|link| link.target == target && is_seen(link))
        })
    }

    /// The first cell of the column over whose upper edge `at` of the window is.
    fn column_under(&self, bounds: Rectangle, at: Point) -> Option<usize> {
        let room = self.room(bounds);
        if !self.writes() || (room.scrolls() && room.bar.contains(at)) {
            return None;
        }
        let rich = self.editor.rich;
        let at = self.in_text(bounds, at);
        rich.view().edge_at(rich.document().blocks(), at)
    }

    /// The picture that is chosen alone, and where it stands in the text.
    fn chosen_picture(&self) -> Option<(&Picture, Rectangle)> {
        let editor = self.editor.rich.editor();
        let (start, end) = editor.selection().ends();
        let at = editor.picture_place().filter(|_| start != end)?;
        let picture = editor.picture_here()?;
        let view = self.editor.rich.view();
        let mut places = view.rows().get(at.block)?.pictures();
        let place = places.find(|(offset, _)| *offset == at.offset);
        place.map(|(_, place)| (&**picture, place))
    }

    /// The corner that a picture at `place` of the text is taken by, in the window.
    fn corner(&self, place: Rectangle, bounds: Rectangle) -> Rectangle {
        let place = self.on_screen(place, bounds);
        let side = CORNER.min(place.width).min(place.height);
        Rectangle {
            x: place.x + place.width - side,
            y: place.y + place.height - side,
            width: side,
            height: side,
        }
    }

    /// The size the chosen picture has after a pull from `from` to `to`, in its own ratio.
    fn pulled(&self, from: Point, to: Point) -> Option<(Rectangle, (u16, u16))> {
        let (picture, place) = self.chosen_picture()?;
        let (by, wide, high) = (to - from, place.width, place.height);
        let more = (by.x * wide + by.y * high) / (wide * wide + high * high).max(1.0);
        let at = self.editor.rich.editor().picture_place()?.block;
        let room = self.editor.rich.view().rows().get(at)?.width;
        let least = LEAST_PICTURE.min(wide);
        let width = (wide * (1.0 + more)).min(room.max(wide)).max(least).round();
        let own = (u32::from(picture.width), u32::from(picture.height));
        // From the picture itself, so that many steps do not add up what each one rounds. One that
        // was given another ratio keeps that.
        let image = self.editor.rich.image(&picture.id).map(Image::size);
        let natural = image.filter(|size| {
            let (_, high) = fitted(*size, Some(picture.width), None);
            high.abs_diff(picture.height) <= 1
        });
        let natural = natural.unwrap_or(own);
        let size = fitted(natural, Some(width as u16), None);
        let new = Size::new(f32::from(size.0), f32::from(size.1));
        Some((Rectangle::new(place.position(), new), size))
    }

    /// What can be made wider or narrower at `at` of the window.
    fn grab_under(&self, bounds: Rectangle, at: Point) -> Option<Grab> {
        let room = self.room(bounds);
        if !self.writes() || (room.scrolls() && room.bar.contains(at)) {
            return None;
        }
        if let Some((_, place)) = self.chosen_picture()
            && self.corner(place, bounds).contains(at)
        {
            return Some(Grab::Corner);
        }
        self.grip_under(bounds, at).map(Grab::Line)
    }

    /// The line between two columns at `at` of the window.
    fn grip_under(&self, bounds: Rectangle, at: Point) -> Option<Grip> {
        let rich = self.editor.rich;
        let at = self.in_text(bounds, at);
        // The upper edge chooses the column.
        let edge = rich.view().edge_at(rich.document().blocks(), at);
        edge.is_none()
            .then(|| rich.view().grip_at(rich.editor(), at))?
    }

    /// The widths the columns have when `grip` stands at `x` of the page, and where that is.
    fn drawn(&self, bounds: Rectangle, grip: Grip, x: f32) -> Option<(Vec<u16>, f32)> {
        let rich = self.editor.rich;
        let page = self.page(bounds).width / self.editor.zoom;
        rich.view().drawn(rich.editor(), grip, x, page)
    }

    /// The chosen picture, or the column of the table here, a step wider or narrower.
    fn stepped(&self, bounds: Rectangle, larger: bool) -> Option<Action> {
        let step = if larger { STEP } else { -STEP };
        if let Some((_, place)) = self.chosen_picture() {
            let to = Point::new(step, step * place.height / place.width.max(1.0));
            return self.sized(bounds, Grab::Corner, Point::ORIGIN, to);
        }
        let rich = self.editor.rich;
        let (grip, x) = rich.view().grip_here(rich.editor())?;
        let to = Point::new(x + step, 0.0);
        self.sized(bounds, Grab::Line(grip), Point::ORIGIN, to)
    }

    /// What a pull at `grab` from `from` to `to` does.
    fn sized(&self, bounds: Rectangle, grab: Grab, from: Point, to: Point) -> Option<Action> {
        match grab {
            Grab::Line(grip) => {
                let (widths, _) = self.drawn(bounds, grip, to.x)?;
                let table = grip.table;
                Some(Action::Widths { table, widths })
            }
            Grab::Corner => {
                let (_, size) = self.pulled(from, to)?;
                let alt = self.chosen_picture()?.0.alt.clone();
                Some(Action::SetPicture { alt, size })
            }
        }
    }

    fn send(&self, event: Event, shell: &mut Shell<'_, Message>) {
        if let Some(on_event) = &self.editor.on_event {
            shell.publish(on_event(event));
        }
    }

    fn act(&self, action: Action, shell: &mut Shell<'_, Message>) {
        self.send(Event::Act(action), shell);
    }

    fn pressed(
        &self,
        state: &mut State,
        bounds: Rectangle,
        at: Point,
        shell: &mut Shell<'_, Message>,
    ) {
        state.focus();
        shell.capture_event();
        shell.request_redraw();
        if keys::command_held(state.modifiers, MAC)
            && let Some(link) = self.link_under(bounds, at)
        {
            self.send(
                Event::Follow(Link {
                    text: link.words,
                    target: link.target.to_string(),
                }),
                shell,
            );
            return;
        }
        let shift = state.modifiers.shift();
        let place = self.in_text(bounds, at);
        if let Some(cell) = self.column_under(bounds, at) {
            // Shift draws the chosen columns on in their own table.
            let table = self.editor.rich.editor().columns_here();
            let same = table.is_some_and(|(table, ..)| table.blocks().contains(&cell));
            state.held = Some(Held::Columns);
            state.click = None;
            let extend = shift && same;
            self.act(Action::Column { at: place, extend }, shell);
            return;
        }
        let click = crate::clock::Click::new(at, Button::Left, state.click);
        state.click = Some(click);
        let action = match click.kind() {
            click::Kind::Single => {
                state.held = Some(Held::Text);
                Action::Point {
                    at: place,
                    extend: shift,
                }
            }
            click::Kind::Double => Action::Word(place),
            click::Kind::Triple => Action::Block(place),
        };
        self.act(action, shell);
    }

    /// The selection goes on to a point.
    fn drag(&self, held: Held, bounds: Rectangle, at: Point, shell: &mut Shell<'_, Message>) {
        let at = self.in_text(bounds, at);
        let action = match held {
            Held::Text => Action::Point { at, extend: true },
            Held::Columns => Action::Column { at, extend: true },
            Held::Size { .. } => return,
        };
        self.act(action, shell);
    }

    /// Copies what is selected; whether there was something.
    fn copy(
        &self,
        clipboard: &mut dyn Clipboard,
        plain: bool,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let rich = self.editor.rich;
        let Some((text, document)) = rich.copy(plain).zip(rich.editor().chosen()) else {
            return false;
        };
        clipboard.write(clipboard::Kind::Standard, text.clone());
        let document = Box::new(document);
        let event = Event::Copied {
            document,
            text,
            plain,
        };
        self.send(event, shell);
        true
    }

    /// What a key does here. Whether it was for the editor.
    fn key(
        &self,
        state: &mut State,
        bounds: Rectangle,
        event: &keyboard::Event,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let keyboard::Event::KeyPressed { key, modifiers, .. } = event else {
            return false;
        };
        let left = std::mem::replace(&mut state.leaves, false);
        let writes = self.writes();
        if *key == Key::Named(Named::Escape) && std::mem::replace(&mut state.hints, false) {
            shell.request_redraw();
        }
        match key {
            // It goes back to how it was.
            Key::Named(Named::Escape) if matches!(state.held, Some(Held::Size { .. })) => {
                state.held = None;
                return true;
            }
            Key::Named(Named::Escape) if modifiers.is_empty() && writes && !left => {
                // The format painter goes first.
                if self.editor.rich.is_painting() {
                    self.act(Action::Painter, shell);
                } else {
                    state.leaves = true;
                    // A program that leads the keyboard has its own use for it.
                    return !matches!(self.editor.look.focus, crate::look::Focus::Program);
                }
                return true;
            }
            Key::Named(Named::Tab) if left || !writes => {
                state.leaves = left;
                return false;
            }
            Key::Named(Named::Escape | Named::Shift) => {
                state.leaves = left;
                return false;
            }
            _ => {}
        }
        let Some(input) = keys::of(event, MAC) else {
            return false;
        };
        let reads = match &input {
            Input::Act(action) => matches!(
                action,
                Action::Go { .. } | Action::Vertical { .. } | Action::SelectAll
            ),
            Input::Copy | Input::CopyText | Input::Find | Input::Menu | Input::Follow => true,
            Input::Cut
            | Input::Paste { .. }
            | Input::Link
            | Input::Font
            | Input::Size { .. }
            | Input::Column => false,
        };
        if !reads && !writes {
            return false;
        }
        match &input {
            Input::Act(Action::Go { .. } | Action::Vertical { .. }) => state.hints = true,
            Input::Act(_) | Input::Cut | Input::Paste { .. } => state.hints = false,
            _ => {}
        }
        match input {
            Input::Act(action) => self.act(action, shell),
            Input::Copy | Input::CopyText => {
                self.copy(clipboard, input == Input::CopyText, shell);
            }
            Input::Cut => {
                if self.copy(clipboard, false, shell) {
                    self.act(Action::Delete(Move::Right), shell);
                }
            }
            Input::Paste { plain } => {
                let text = clipboard.read(clipboard::Kind::Standard);
                // Without text there may be a picture, which only the program can read.
                let text = text.unwrap_or_default();
                let action = if plain {
                    Action::PasteText(text)
                } else {
                    Action::Paste(text)
                };
                self.act(action, shell);
            }
            // Plain text has neither.
            Input::Link | Input::Font if self.editor.rich.is_plain() => {}
            Input::Link => self.send(Event::Link, shell),
            Input::Font => self.send(Event::Font, shell),
            Input::Find => self.send(Event::Find, shell),
            Input::Follow => {
                let editor = self.editor.rich.editor();
                let here = editor.link_here().or_else(|| editor.mention_here());
                let Some((from, to, target)) = here else {
                    return false;
                };
                let text = editor.document().blocks()[from.block].text();
                let link = Link {
                    text: text[from.offset..to.offset].to_owned(),
                    target: target.to_string(),
                };
                self.send(Event::Follow(link), shell);
            }
            Input::Size { larger } => {
                let Some(action) = self.stepped(bounds, larger) else {
                    return false;
                };
                self.act(action, shell);
            }
            Input::Column => {
                if self.editor.rich.editor().table_here().is_none() {
                    return false;
                }
                self.act(Action::Table(TableChange::SelectColumn), shell);
            }
            Input::Menu => {
                let caret = self.caret(bounds);
                let at = Point::new(caret.x, caret.y + caret.height);
                self.send(Event::Menu(at), shell);
            }
        }
        true
    }

    fn status(&self, state: &State, bounds: Rectangle, cursor: mouse::Cursor) -> Status {
        let is_hovered = cursor.is_over(bounds);
        if !self.enabled() {
            Status::Disabled
        } else if state.focus.is_some() {
            Status::Focused { is_hovered }
        } else if is_hovered {
            Status::Hovered
        } else {
            Status::Active
        }
    }

    /// What comes due before a picture: a pull beyond the edge, and the next blink.
    fn before_picture(
        &self,
        state: &mut State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        now: Instant,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Some(held) = state.held
            && !matches!(held, Held::Size { .. })
            && let Some(at) = cursor.land().position()
            && (at.y < bounds.y || at.y > bounds.y + bounds.height)
        {
            let before = state.pulled;
            if before.is_none_or(|before| now.saturating_duration_since(before) >= PULL) {
                state.pulled = Some(now);
                self.drag(held, bounds, at, shell);
            }
            shell.request_redraw_at(now + PULL);
        }
        let caret = self.editor.rich.editor().selection().caret;
        state.spot = None;
        if std::mem::replace(&mut state.caret, caret) != caret {
            if let Some(focus) = &mut state.focus {
                focus.since = now;
            }
            if state.held.is_none() {
                let place = self.caret(bounds);
                state.spot = place.intersection(&bounds);
            }
        }
        let Some(focus) = &mut state.focus else {
            return;
        };
        focus.now = now;
        if !focus.window || !self.writes() {
            return;
        }
        let gone = now.saturating_duration_since(focus.since).as_millis();
        let left = BLINK.as_millis() - gone % BLINK.as_millis();
        shell.request_redraw_at(now + Duration::from_millis(left as u64));
        shell.request_input_method(&InputMethod::Enabled {
            cursor: self.caret(bounds),
            purpose: input_method::Purpose::Normal,
            preedit: state.preedit.as_ref().map(input_method::Preedit::as_ref),
        });
    }

    fn on_mouse(
        &self,
        state: &mut State,
        event: mouse::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        match event {
            mouse::Event::ButtonPressed(Button::Left) => {
                if let Some(at) = cursor.position_over(bounds) {
                    if let Some(grab) = self.grab_under(bounds, at) {
                        state.focus();
                        state.click = None;
                        let from = self.in_text(bounds, at);
                        let to = from;
                        state.held = Some(Held::Size { grab, from, to });
                        shell.capture_event();
                        shell.request_redraw();
                        return;
                    }
                    self.pressed(state, bounds, at, shell);
                } else if state.focus.is_some() {
                    state.unfocus();
                    shell.request_redraw();
                }
            }
            mouse::Event::ButtonPressed(Button::Right) => {
                if let Some(at) = cursor.position_over(bounds) {
                    state.focus();
                    // What is selected stays for the menu that opens there.
                    let place = self.in_text(bounds, at);
                    let rich = self.editor.rich;
                    let pos = rich.view().under(place);
                    if !rich.editor().holds(pos, pos) {
                        let extend = false;
                        self.act(Action::Point { at: place, extend }, shell);
                    }
                    self.send(Event::Menu(at), shell);
                    shell.capture_event();
                }
            }
            mouse::Event::ButtonReleased(Button::Left) => {
                let held = state.held.take();
                if let Some(Held::Size { grab, from, to }) = held {
                    shell.request_redraw();
                    if from.distance(to) >= 1.0
                        && let Some(action) = self.sized(bounds, grab, from, to)
                    {
                        self.act(action, shell);
                    }
                    return;
                }
                // The format painter's: a click, a drag, a double click.
                let chose = held.is_some() || cursor.is_over(bounds);
                if chose && self.editor.rich.is_painting() && state.focus.is_some() {
                    self.act(Action::Paint, shell);
                }
            }
            mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft => {
                if let Some(Held::Size { to, .. }) = &mut state.held {
                    if let Some(at) = cursor.land().position() {
                        *to = self.in_text(bounds, at);
                        shell.request_redraw();
                    }
                    return;
                }
                if let Some(held) = state.held {
                    if let Some(at) = cursor.land().position() {
                        self.drag(held, bounds, at, shell);
                    }
                    return;
                }
                let at = cursor.position_over(bounds);
                let column = at.and_then(|at| self.column_under(bounds, at));
                let link = at.filter(|_| self.editor.hint.is_some());
                let link = link.and_then(|at| self.link_under(bounds, at));
                let link = link.map(|link| link.from);
                if (column, link) != (state.column, state.link) {
                    (state.column, state.link) = (column, link);
                    shell.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn on_touch(
        &self,
        state: &mut State,
        event: touch::Event,
        bounds: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        match event {
            touch::Event::FingerPressed { id, position } => {
                if state.tap.is_none() && bounds.contains(position) {
                    state.tap = Some(Tap {
                        finger: id,
                        from: position,
                        last: position,
                        moved: false,
                    });
                    shell.capture_event();
                }
            }
            touch::Event::FingerMoved { id, position } => {
                let Some(tap) = state.tap.as_mut().filter(|tap| tap.finger == id) else {
                    return;
                };
                tap.moved |= tap.from.distance(position) > REACH;
                if tap.moved {
                    let by = (tap.last.y - position.y) / self.editor.zoom;
                    tap.last = position;
                    let from = self.editor.rich.view().scroll;
                    self.editor.rich.scroll_to(from + by);
                    shell.request_redraw();
                }
                shell.capture_event();
            }
            touch::Event::FingerLifted { id, .. } => {
                let Some(tap) = state.tap.take_if(|tap| tap.finger == id) else {
                    return;
                };
                if !tap.moved {
                    self.pressed(state, bounds, tap.from, shell);
                    state.held = None;
                }
            }
            touch::Event::FingerLost { id, .. } => {
                state.tap.take_if(|tap| tap.finger == id);
            }
        }
    }
}

impl<Message, R> Widget<Message, Theme, R> for Pane<'_, Message, R>
where
    R: text::Renderer<Font = Font, Paragraph = Paragraph>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            who: self.who,
            focus: None,
            modifiers: Modifiers::empty(),
            down: Side::default(),
            held: None,
            pulled: None,
            click: None,
            tap: None,
            preedit: None,
            caret: self.editor.rich.editor().selection().caret,
            spot: None,
            column: None,
            link: None,
            hints: false,
            leaves: false,
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        if state.who != self.who {
            tree.state = Widget::<Message, Theme, R>::state(self);
        } else if !self.enabled() {
            state.unfocus();
        }
    }

    fn size(&self) -> Size<Length> {
        let (width, height) = self.editor.size;
        let whole = self.editor.whole;
        Size::new(width, if whole { Length::Shrink } else { height })
    }

    fn layout(&mut self, _: &mut Tree, _: &R, limits: &Limits) -> Node {
        let (width, height) = self.editor.size;
        let most = limits.width(width).height(height).max();
        // Without an end there is no room to fill.
        let or = |side: f32, else_: f32| if side.is_finite() { side } else { else_ };
        let mut size = Size::new(or(most.width, 320.0), or(most.height, 200.0));
        if self.editor.whole {
            // The colours come with the first picture, and the height is the same in all of them.
            let last = self.editor.rich.last_look();
            let colors = last.map_or((Color::default(), Color::default()), |last| {
                (last.link, last.surface)
            });
            for _ in 0..2 {
                self.editor.rich.lay_out(self.laid(size, colors));
                let height = self.editor.rich.view().height() * self.editor.zoom;
                // A part of a dot is lost in the sum, and must not make it scroll.
                size.height = (height + 2.0 * self.editor.look.padding).ceil();
            }
            return Node::new(size);
        }
        // Before the first picture nobody knows the colours, and nothing is asked of the lines.
        if let Some(last) = self.editor.rich.last_look() {
            let look = self.laid(size, (last.link, last.surface));
            self.editor.rich.lay_out(look);
        }
        Node::new(size)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &R,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        operation.focusable(self.editor.id.as_ref(), bounds, state);
        if let Wants::Here(sign) = Wants::of(operation, bounds) {
            let mut here = self.here(state, bounds, sign);
            operation.custom(None, bounds, &mut here);
        }
        if let Some(spot) = state.spot {
            operation.custom(None, spot, &mut Spot::Part);
        }
        let page = self.page(bounds);
        let (scroll, height) = {
            let view = self.editor.rich.view();
            let zoom = self.editor.zoom;
            (view.scroll * zoom, view.height() * zoom)
        };
        let content = Rectangle {
            y: page.y - scroll,
            height,
            ..page
        };
        // The text stands where it is seen, so there is nothing to move.
        let mut way = Scroll(self.editor.rich);
        operation.scrollable(None, page, content, Vector::ZERO, &mut way);
        operation.traverse(&mut |operation| {
            let hears = access::hears_text(operation, bounds);
            let focused = state.focus.is_some();
            match hears {
                Hears::Parts => self.tell(operation, bounds, focused, false),
                Hears::Letters(before) => self.tell_new(operation, bounds, focused, &before),
                Hears::Nothing | Hears::Known(_) => {}
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &iced_core::Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        use iced_core::Event as On;

        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        if let On::Mouse(mouse::Event::WheelScrolled { delta }) = event
            && keys::command_held(state.modifiers, MAC)
            && self.enabled()
            && cursor.is_over(bounds)
        {
            let (mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. }) =
                *delta;
            if y != 0.0 {
                self.send(Event::Zoom { larger: y > 0.0 }, shell);
            }
            shell.capture_event();
            return;
        }
        if state.held.is_none() {
            let (room, zoom) = (self.room(bounds), f64::from(self.editor.zoom));
            state
                .down
                .put(f64::from(self.editor.rich.view().scroll) * zoom);
            let (bar, shift) = (&self.editor.look.bars.bar, state.modifiers.shift());
            if state.down.update(event, cursor, shift, &room, bar) {
                let to = state.down.offset(&room) / zoom;
                self.editor.rich.scroll_to(to as f32);
                shell.capture_event();
                shell.request_redraw();
                return;
            }
        }
        match event {
            On::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
                // The pointer over a link is another one.
                shell.request_redraw();
            }
            On::Keyboard(event) if state.focus.is_some() && !shell.is_event_captured() => {
                if self.key(state, bounds, event, clipboard, shell) {
                    if let Some(focus) = &mut state.focus {
                        focus.since = Instant::now();
                    }
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            On::InputMethod(event) if state.focus.is_some() && self.writes() => match event {
                input_method::Event::Opened => state.preedit = Some(input_method::Preedit::new()),
                input_method::Event::Closed => state.preedit = None,
                input_method::Event::Preedit(content, selection) => {
                    state.preedit = Some(input_method::Preedit {
                        content: content.clone(),
                        selection: selection.clone(),
                        text_size: None,
                    });
                    state.hints &= content.is_empty();
                    shell.request_redraw();
                }
                input_method::Event::Commit(text) => {
                    state.hints = false;
                    self.act(Action::Insert(text.clone()), shell);
                    shell.capture_event();
                }
            },
            On::Mouse(event) if self.enabled() => {
                self.on_mouse(state, *event, bounds, cursor, shell);
            }
            On::Touch(event) if self.enabled() => self.on_touch(state, *event, bounds, shell),
            On::Window(window::Event::Unfocused) => {
                state.held = None;
                if let Some(focus) = &mut state.focus {
                    focus.window = false;
                }
            }
            On::Window(window::Event::Focused) => {
                if let Some(focus) = &mut state.focus {
                    focus.window = true;
                    focus.since = Instant::now();
                    shell.request_redraw();
                }
            }
            On::Window(window::Event::RedrawRequested(now)) => {
                self.before_picture(state, bounds, cursor, *now, shell);
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &R,
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();
        if let Some(Held::Size { grab, .. }) = state.held {
            return grab.pointer();
        }
        let Some(at) = cursor.position_over(bounds) else {
            return mouse::Interaction::default();
        };
        let room = self.room(bounds);
        if !self.enabled() || (room.scrolls() && room.bar.contains(at)) {
            mouse::Interaction::Idle
        } else if self.column_under(bounds, at).is_some()
            || (keys::command_held(state.modifiers, MAC) && self.link_under(bounds, at).is_some())
        {
            mouse::Interaction::Pointer
        } else if let Some(grab) = self.grab_under(bounds, at) {
            grab.pointer()
        } else {
            mouse::Interaction::Text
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
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        let look = &self.editor.look;
        let style = look.paint.style(theme, self.status(state, bounds, cursor));
        let laid = self.laid(bounds.size(), (style.link, style.ground));
        self.editor.rich.lay_out(laid);
        self.editor.rich.stands_at(self.page(bounds).position());
        let [red, green, blue, _] = style.ground.into_rgba8();
        let danger = Colors::of(theme).get(Role::Danger);
        // fixed-colour: the ground of the look, as a colour of the theme
        let danger = danger.readable(&[Rgb([red, green, blue])], TEXT).into();
        self.paint(state, renderer, (&style, danger), bounds, viewport);
        match state.held {
            Some(Held::Size { grab, from, to }) => match grab {
                Grab::Line(grip) => self.paint_line(renderer, &style, bounds, grip, to.x),
                Grab::Corner => self.paint_size(renderer, &style, bounds, from, to),
            },
            _ if self.writes() => self.paint_corner(renderer, &style, bounds),
            _ => {}
        }
        let over = cursor.position_over(bounds);
        let over = over.filter(|_| state.held.is_none());
        if let Some(at) = over {
            self.paint_column(renderer, &style, bounds, at);
        }
        let has_keys = state.focus.is_some_and(|focus| focus.window) && state.held.is_none();
        let at_caret = has_keys && state.hints && self.editor.hint.is_some();
        // What the pointer is on comes first.
        let link = over
            .and_then(|at| self.link_under(bounds, at))
            .or_else(|| at_caret.then(|| self.link_of_caret(bounds)).flatten())
            .filter(|link| key_of(&link.target).is_none());
        if let Some(link) = link {
            self.paint_hint(renderer, &style, danger, bounds, link);
        }
        let room = self.room(bounds);
        if room.scrolls() {
            renderer.with_layer(*viewport, |renderer| {
                state.down.draw(renderer, theme, &room, &look.bars);
            });
        }
    }
}
