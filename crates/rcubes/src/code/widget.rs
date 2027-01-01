//! The lines in sight, the caret, and what the hand does with them.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ops::Range;
use std::time::Duration;

use iced_core::alignment::Vertical;
use iced_core::clipboard;
use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::layout::{Limits, Node};
use iced_core::mouse::{self, Button, click};
use iced_core::text::highlighter::{Format, Highlighter};
use iced_core::text::{self, Paragraph as _, Shaping, Span, Wrapping};
use iced_core::time::Instant;
use iced_core::widget::operation::scrollable::{AbsoluteOffset, RelativeOffset, Scrollable};
use iced_core::widget::operation::{Focusable, Operation};
use iced_core::widget::{Tree, tree};
use iced_core::{
    Border, Clipboard, Color, Event, Font, InputMethod, Layout, Length, Pixels, Point, Rectangle,
    Shell, Size, Theme, Vector, Widget, border, input_method, renderer, touch, window,
};
use iced_widget::text_input::Status;
use unicode_segmentation::UnicodeSegmentation;

use super::block::Editor;
use super::{Action, Motion, Place};
use crate::focus::Spot;
use crate::look::CodeStyle;
use crate::side::{Room, Side};
use crate::theme::space;

/// How wide a tab is, in letters.
const TAB: usize = 4;
/// The caret shows for so long, and then it does not.
const BLINK: Duration = Duration::from_millis(500);
/// While something is selected beyond the edge, the text goes on so often.
const PULL: Duration = Duration::from_millis(40);
/// So long it finds colours before a picture. What is left comes with the next ones.
const COLOURS: Duration = Duration::from_millis(6);
/// A finger that moves less than that only taps.
const REACH: f32 = 8.0;
/// A notch of the wheel goes so many lines.
const NOTCH: f64 = 3.0;

pub(super) struct Pane<'a, Message, H: Highlighter> {
    pub who: u64,
    pub editor: Editor<'a, Message, H>,
}

type Formats = Vec<(Range<usize>, Format<Font>)>;

/// A line as it is drawn.
struct Drawn<P> {
    text: String,
    formats: Formats,
    blanks: bool,
    shown: Shown,
    line: P,
}

/// The letters of a line with tabs as spaces, and where each one stands then.
#[derive(Default)]
struct Shown {
    text: String,
    /// The bytes in the line and in the drawn text at which something is of another length, behind it.
    jumps: Vec<(usize, usize)>,
    /// The parts of the drawn text that are signs for blanks.
    signs: Vec<Range<usize>>,
}

impl Shown {
    fn new(line: &str, blanks: bool) -> Self {
        let mut shown = Self {
            text: String::with_capacity(line.len()),
            ..Self::default()
        };
        let mut column = 0;
        for (at, one) in line.grapheme_indices(true) {
            let begin = shown.text.len();
            let wide = if one == "\t" { TAB - column % TAB } else { 1 };
            column += wide;
            match one {
                "\t" => {
                    let sign = if blanks { "\u{2192}" } else { " " };
                    shown.text.push_str(sign);
                    shown.text.extend(std::iter::repeat_n(' ', wide - 1));
                }
                " " if blanks => shown.text.push('\u{b7}'),
                _ => {
                    shown.text.push_str(one);
                    continue;
                }
            }
            shown.jumps.push((at + one.len(), shown.text.len()));
            if blanks {
                shown.signs.push(begin..shown.text.len());
            }
        }
        shown
    }

    /// Where a byte of the line stands in the drawn text.
    fn drawn(&self, byte: usize) -> usize {
        let jump = self.jumps.partition_point(|(own, _)| *own <= byte);
        let (own, drawn) = jump.checked_sub(1).map_or((0, 0), |at| self.jumps[at]);
        drawn + byte - own
    }

    /// The place in the line that is nearest to a byte of the drawn text.
    fn source(&self, byte: usize) -> usize {
        let jump = self.jumps.partition_point(|(_, drawn)| *drawn <= byte);
        let (own, drawn) = jump.checked_sub(1).map_or((0, 0), |at| self.jumps[at]);
        let to = own + byte - drawn;
        match self.jumps.get(jump) {
            // In the middle of a tab.
            Some((next, end)) if to >= *next => {
                if end - byte > (end - drawn) / 2 {
                    next - 1
                } else {
                    *next
                }
            }
            Some((next, _)) => to.min(next - 1),
            None => to,
        }
    }
}

impl<P: text::Paragraph<Font = Font>> Drawn<P> {
    fn x(&self, byte: usize) -> f32 {
        let byte = self.shown.drawn(byte).min(self.shown.text.len());
        if byte == 0 {
            return 0.0;
        }
        let letters = self.shown.text[..byte].graphemes(false).count();
        let place = self.line.grapheme_position(0, letters);
        place.map_or(0.0, |place| place.x)
    }

    fn byte(&self, x: f32) -> usize {
        if x <= 0.0 || self.text.is_empty() {
            return 0;
        }
        let hit = self
            .line
            .hit_test(Point::new(x, self.line.min_height() / 2.0));
        hit.map_or(self.text.len(), |hit| self.shown.source(hit.cursor()))
    }
}

/// The colours found so far, line for line.
struct Colours<H: Highlighter> {
    highlighter: H,
    settings: H::Settings,
    lines: Vec<Vec<(Range<usize>, H::Highlight)>>,
}

#[derive(Debug, Clone, Copy)]
struct Focus {
    /// When the caret last did something, from which on it blinks.
    since: Instant,
    now: Instant,
    /// The window has the keyboard, too.
    window: bool,
}

/// What a press has begun to select, and by what it goes on.
#[derive(Debug, Clone)]
struct Mark {
    by: click::Kind,
    first: Range<Place>,
    pulled: Option<Instant>,
}

#[derive(Debug, Clone, Copy)]
struct Tap {
    finger: touch::Finger,
    from: Point,
    last: Point,
    moved: bool,
}

struct State<P, H: Highlighter> {
    who: u64,
    focus: Option<Focus>,
    modifiers: Modifiers,
    down: Side,
    across: Side,
    /// The bars that there are: beside the lines and below them.
    bars: (bool, bool),
    /// The width of a digit, and of what.
    digit: f32,
    of: (Pixels, Font),
    lines: RefCell<BTreeMap<usize, Drawn<P>>>,
    colours: Option<Colours<H>>,
    /// The last change of the text that is known here, and how many letters its longest line has.
    seen: u64,
    longest: usize,
    caret: Place,
    /// Where the caret is on the page around, after it moved.
    spot: Option<Rectangle>,
    click: Option<crate::clock::Click>,
    mark: Option<Mark>,
    tap: Option<Tap>,
    preedit: Option<input_method::Preedit>,
    /// After Escape, Tab leads out of it.
    leaves: bool,
}

impl<P, H: Highlighter> Focusable for State<P, H> {
    fn is_focused(&self) -> bool {
        self.focus.is_some()
    }

    fn focus(&mut self) {
        let now = Instant::now();
        self.leaves = false;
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

impl<P, H: Highlighter> Scrollable for State<P, H> {
    fn snap_to(&mut self, _: RelativeOffset<Option<f32>>) {}

    fn scroll_to(&mut self, to: AbsoluteOffset<Option<f32>>) {
        for (side, to) in [(&mut self.across, to.x), (&mut self.down, to.y)] {
            if let Some(to) = to {
                side.put(to.into());
            }
        }
    }

    fn scroll_by(&mut self, by: AbsoluteOffset, _: Rectangle, _: Rectangle) {
        for (side, by) in [(&mut self.across, by.x), (&mut self.down, by.y)] {
            side.put(side.offset + f64::from(by));
        }
    }
}

/// Where the parts are.
struct Places {
    /// The numbers, with the room round them.
    numbers: Rectangle,
    text: Rectangle,
    down: Room,
    across: Room,
}

impl<Message, H: Highlighter> Pane<'_, Message, H> {
    fn enabled(&self) -> bool {
        self.editor.on_action.is_some()
    }

    fn writes(&self) -> bool {
        self.enabled() && !self.editor.fixed
    }

    fn places<P: text::Paragraph<Font = Font>>(
        &self,
        state: &State<P, H>,
        bounds: Rectangle,
    ) -> Places {
        let Editor { look, code, .. } = &self.editor;
        // Its edge.
        let inner = bounds.shrink(2.0);
        let bar = look.bars.bar.room();
        let (beside, below) = state.bars;
        let (beside, below) = (
            if beside { bar } else { 0.0 },
            if below { bar } else { 0.0 },
        );
        let numbers = if self.editor.numbers {
            let digits = code.count().ilog10().max(1) + 1;
            digits as f32 * state.digit + 2.0 * space::SMALL
        } else {
            space::TINY
        };
        let height = (inner.height - below).max(0.0);
        let text = Rectangle {
            x: inner.x + numbers,
            width: (inner.width - numbers - beside).max(0.0),
            height,
            ..inner
        };
        let widest = state.lines.borrow();
        let widest = widest.values().map(|one| one.line.min_width());
        let widest = widest.fold(state.longest as f32 * state.digit, f32::max);
        Places {
            numbers: Rectangle {
                width: numbers,
                height,
                ..inner
            },
            text,
            down: Room {
                area: bounds,
                bar: Rectangle {
                    x: inner.x + inner.width - beside,
                    width: beside,
                    height,
                    ..inner
                },
                page: height.into(),
                total: code.count() as f64 * f64::from(look.line),
                down: true,
                notch: NOTCH * f64::from(look.line),
            },
            across: Room {
                area: bounds,
                bar: Rectangle {
                    y: inner.y + height,
                    height: below,
                    ..inner
                },
                page: text.width.into(),
                // Room for the caret behind the last letter.
                total: f64::from(widest + 2.0 * state.digit),
                down: false,
                notch: 60.0,
            },
        }
    }
}

/// What a finger or the mouse is on.
enum On {
    Number,
    Text,
}

impl<Message, H: Highlighter> Pane<'_, Message, H> {
    fn line_text<C>(&self, content: C) -> text::Text<C, Font> {
        let look = &self.editor.look;
        text::Text {
            content,
            bounds: Size::INFINITE,
            size: look.size,
            line_height: text::LineHeight::default(),
            font: look.font,
            align_x: text::Alignment::Default,
            align_y: Vertical::Top,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::None,
        }
    }

    /// Makes a line ready to be drawn or measured. Without formats, any will do.
    fn ready<P: text::Paragraph<Font = Font>>(
        &self,
        lines: &mut BTreeMap<usize, Drawn<P>>,
        line: usize,
        formats: Option<Formats>,
    ) {
        let (text, blanks) = (self.editor.code.line(line), self.editor.blanks);
        let is_ready = lines.get(&line).is_some_and(|one| {
            one.text == text
                && one.blanks == blanks
                && one.line.size() == self.editor.look.size
                && one.line.font() == self.editor.look.font
                && formats
                    .as_ref()
                    .is_none_or(|formats| *formats == one.formats)
        });
        if is_ready {
            return;
        }
        let shown = Shown::new(text, blanks);
        let formats = formats.unwrap_or_default();
        let mut spans: Vec<Span<'_, (), Font>> = Vec::new();
        let mut from = 0;
        let whole = &shown.text;
        for (range, format) in &formats {
            let [start, end] = [range.start, range.end]
                .map(|at| whole.floor_char_boundary(shown.drawn(text.floor_char_boundary(at))));
            if start < from || end <= start {
                continue;
            }
            spans.push(Span::new(&whole[from..start]));
            let span = Span::new(&whole[start..end]);
            spans.push(span.color_maybe(format.color).font_maybe(format.font));
            from = end;
        }
        spans.push(Span::new(&whole[from..]));
        let paragraph = P::with_spans(self.line_text(spans.as_slice()));
        let drawn = Drawn {
            text: text.to_owned(),
            formats,
            blanks,
            line: paragraph,
            shown,
        };
        lines.insert(line, drawn);
    }

    /// How far a place is from the beginning of its line.
    fn x<P: text::Paragraph<Font = Font>>(&self, state: &State<P, H>, place: Place) -> f32 {
        let mut lines = state.lines.borrow_mut();
        self.ready(&mut lines, place.line, None);
        lines
            .get(&place.line)
            .map_or(0.0, |line| line.x(place.byte))
    }

    /// The lines of which something is in sight.
    fn in_sight(&self, room: &Room, side: &Side) -> Range<usize> {
        let (from, line) = (side.offset(room), f64::from(self.editor.look.line));
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "there are fewer lines than that"
        )]
        let at = |y: f64| (y / line).max(0.0) as usize;
        at(from)..(at(from + room.page - 1.0) + 1).min(self.editor.code.count())
    }

    fn top<P>(&self, state: &State<P, H>, places: &Places, line: usize) -> f32 {
        let down = line as f64 * f64::from(self.editor.look.line);
        places.text.y + (down - state.down.offset(&places.down)) as f32
    }

    fn left<P>(state: &State<P, H>, places: &Places) -> f32 {
        places.text.x + space::TINY - state.across.offset(&places.across) as f32
    }

    /// The nearest place to a point.
    fn place_at<P: text::Paragraph<Font = Font>>(
        &self,
        state: &State<P, H>,
        places: &Places,
        at: Point,
    ) -> Place {
        let y = f64::from(at.y - places.text.y) + state.down.offset(&places.down);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "there are fewer lines than that"
        )]
        let line = (y / f64::from(self.editor.look.line)).max(0.0) as usize;
        let code = self.editor.code;
        if line >= code.count() {
            return code.nearest(Place::new(line, 0));
        }
        let mut lines = state.lines.borrow_mut();
        self.ready(&mut lines, line, None);
        let byte = lines
            .get(&line)
            .map_or(0, |one| one.byte(at.x - Self::left(state, places)));
        code.nearest(Place::new(line, byte))
    }

    fn send(&self, action: Action, shell: &mut Shell<'_, Message>) {
        if (self.editor.fixed && action.edits()) || !self.enabled() {
            return;
        }
        if let Some(on_action) = &self.editor.on_action {
            shell.publish(on_action(action));
        }
    }

    /// The word or the line at a place, or the place alone.
    fn around(&self, by: click::Kind, place: Place) -> Range<Place> {
        let code = self.editor.code;
        match by {
            click::Kind::Single => place..place,
            click::Kind::Double => code.word_at(place),
            click::Kind::Triple => {
                let next = place.line + 1;
                let end = if next < code.count() {
                    Place::new(next, 0)
                } else {
                    Place::new(place.line, code.line(place.line).len())
                };
                Place::new(place.line, 0)..end
            }
        }
    }

    fn pressed<P: text::Paragraph<Font = Font>>(
        &self,
        state: &mut State<P, H>,
        places: &Places,
        at: Point,
        on: &On,
        shell: &mut Shell<'_, Message>,
    ) {
        state.focus();
        let place = self.place_at(state, places, at);
        let click = crate::clock::Click::new(at, Button::Left, state.click);
        let by = match on {
            On::Number => click::Kind::Triple,
            On::Text => click.kind(),
        };
        state.click = Some(click);
        let first = self.around(by, place);
        if state.modifiers.shift() && by == click::Kind::Single {
            let anchor = self.editor.code.anchor();
            self.send(Action::Select(anchor, place), shell);
            state.mark = Some(Mark {
                by,
                first: anchor..anchor,
                pulled: None,
            });
        } else {
            self.send(Action::Select(first.start, first.end), shell);
            state.mark = Some(Mark {
                by,
                first,
                pulled: None,
            });
        }
        shell.capture_event();
        shell.request_redraw();
    }

    /// The selection goes on to a point.
    fn marked<P: text::Paragraph<Font = Font>>(
        &self,
        state: &State<P, H>,
        places: &Places,
        at: Point,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(mark) = &state.mark else {
            return;
        };
        let last = self.around(mark.by, self.place_at(state, places, at));
        let (from, to) = if last.start < mark.first.start {
            (mark.first.end, last.start)
        } else {
            (mark.first.start, last.end)
        };
        let code = self.editor.code;
        if (code.anchor(), code.caret()) != (from, to) {
            self.send(Action::Select(from, to), shell);
        }
    }

    /// What a key does here. Whether it was for the editor.
    fn key<P>(
        &self,
        state: &mut State<P, H>,
        places: &Places,
        event: &keyboard::Event,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let keyboard::Event::KeyPressed {
            key,
            modified_key,
            physical_key,
            modifiers,
            text,
            ..
        } = event
        else {
            return false;
        };
        let modifiers = *modifiers;
        let left = std::mem::replace(&mut state.leaves, false);
        // With Alt it is AltGr of Windows, which writes.
        if let Some(letter) = key
            .to_latin(*physical_key)
            .filter(|_| modifiers.command() && !modifiers.alt())
        {
            let selected = || self.editor.code.selected();
            let action = match (letter, modifiers.shift()) {
                ('a', false) => Action::All,
                ('c' | 'x', false) => {
                    let text = selected();
                    if !text.is_empty() {
                        clipboard.write(clipboard::Kind::Standard, text);
                    }
                    if letter == 'c' || self.editor.code.selection().is_none() || !self.writes() {
                        return true;
                    }
                    Action::Delete(Motion::Left)
                }
                ('v', false) => {
                    let text = clipboard.read(clipboard::Kind::Standard);
                    let Some(text) = text.filter(|text| !text.is_empty()) else {
                        return true;
                    };
                    Action::Paste(text)
                }
                ('z', false) => Action::Undo,
                ('z', true) | ('y', false) => Action::Redo,
                _ => return false,
            };
            if action.edits() && !self.writes() {
                return false;
            }
            self.send(action, shell);
            return true;
        }
        let named = match modified_key {
            Key::Named(named) => Some(*named),
            _ => match key {
                Key::Named(named) => Some(*named),
                _ => None,
            },
        };
        let (shift, jump) = (modifiers.shift(), modifiers.jump());
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a window has not so many lines"
        )]
        let page = (places.down.page / f64::from(self.editor.look.line) - 1.0).max(1.0) as usize;
        let way = match named {
            Some(Named::ArrowLeft) if modifiers.macos_command() => Some(Motion::Home),
            Some(Named::ArrowRight) if modifiers.macos_command() => Some(Motion::End),
            Some(Named::ArrowUp) if modifiers.macos_command() => Some(Motion::First),
            Some(Named::ArrowDown) if modifiers.macos_command() => Some(Motion::Last),
            Some(Named::ArrowLeft) if jump => Some(Motion::WordLeft),
            Some(Named::ArrowRight) if jump => Some(Motion::WordRight),
            Some(Named::Home) if jump => Some(Motion::First),
            Some(Named::End) if jump => Some(Motion::Last),
            // Alt with an arrow is often a key of the program.
            _ if modifiers.alt() || jump || modifiers.command() => None,
            Some(Named::ArrowLeft) => Some(Motion::Left),
            Some(Named::ArrowRight) => Some(Motion::Right),
            Some(Named::ArrowUp) => Some(Motion::Up(1)),
            Some(Named::ArrowDown) => Some(Motion::Down(1)),
            Some(Named::Home) => Some(Motion::Home),
            Some(Named::End) => Some(Motion::End),
            Some(Named::PageUp) => Some(Motion::Up(page)),
            Some(Named::PageDown) => Some(Motion::Down(page)),
            _ => None,
        };
        if let Some(to) = way {
            self.send(Action::Go { to, select: shift }, shell);
            return true;
        }
        let writes = self.writes();
        let alone = !modifiers.alt() && !modifiers.command();
        let action = match named {
            Some(Named::Escape) if alone && !shift && writes && !left => {
                state.leaves = true;
                return true;
            }
            Some(Named::Tab) if alone && !jump && writes && !left => {
                if shift {
                    Action::Outdent
                } else {
                    Action::Indent
                }
            }
            // It leads out now, and so do more of them.
            Some(Named::Tab | Named::Escape | Named::Shift) => {
                state.leaves = left;
                return false;
            }
            Some(Named::Enter) if alone && !jump => Action::Enter,
            Some(Named::Backspace) if jump => Action::Delete(Motion::WordLeft),
            Some(Named::Delete) if jump => Action::Delete(Motion::WordRight),
            Some(Named::Backspace) => Action::Delete(Motion::Left),
            Some(Named::Delete) if text.as_deref().is_none_or(|text| text == "\u{7f}") => {
                Action::Delete(Motion::Right)
            }
            _ => {
                let text = text.as_deref().unwrap_or_default();
                let text: String = text.chars().filter(|one| !one.is_control()).collect();
                if text.is_empty() || (modifiers.command() && !modifiers.alt()) {
                    return false;
                }
                Action::Type(text)
            }
        };
        if !writes {
            return false;
        }
        self.send(action, shell);
        true
    }

    /// Finds the colours of the lines down to this one. Whether some are left for the next picture.
    fn find_colours<P>(&self, state: &mut State<P, H>, to: usize) -> bool {
        let Some(colours) = &mut state.colours else {
            return false;
        };
        if colours.highlighter.current_line() == usize::MAX {
            return false;
        }
        let begun = Instant::now();
        while colours.lines.len() < to {
            let line = self.editor.code.line(colours.lines.len());
            let found = colours.highlighter.highlight_line(line).collect();
            colours.lines.push(found);
            if begun.elapsed() > COLOURS {
                break;
            }
        }
        colours.lines.len() < to
    }

    /// Brings the caret into sight.
    fn follow<P: text::Paragraph<Font = Font>>(
        &self,
        state: &mut State<P, H>,
        bounds: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        let caret = self.editor.code.caret();
        let places = self.places(state, bounds);
        let x = f64::from(self.x(state, caret) + space::TINY);
        let line = f64::from(self.editor.look.line);
        let y = caret.line as f64 * line;
        let (top, page) = (state.down.offset(&places.down), places.down.page);
        // One that comes from far away gets some lines round it.
        let far = y + line < top - page || y > top + 2.0 * page;
        let to = if far {
            y - page / 3.0
        } else {
            top.max(y + line - page).min(y)
        };
        let digit = f64::from(state.digit);
        let (left, wide) = (state.across.offset(&places.across), places.across.page);
        let aside = if x + digit > wide {
            left.max(x + 2.0 * digit - wide)
                .min((x - 4.0 * digit).max(0.0))
        } else {
            // All of the beginning is in sight again as soon as it can be.
            0.0
        };
        let moved = state.down.go(to, &places.down) | state.across.go(aside, &places.across);
        if moved {
            shell.request_redraw();
        }
        let top = self.top(state, &places, caret.line);
        state.spot = Some(Rectangle {
            x: places.text.x,
            y: top.clamp(bounds.y, bounds.y + bounds.height),
            width: places.text.width,
            height: self.editor.look.line,
        });
    }

    fn status<P>(&self, state: &State<P, H>, bounds: Rectangle, cursor: mouse::Cursor) -> Status {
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
}

impl<Message, H, R> Widget<Message, Theme, R> for Pane<'_, Message, H>
where
    H: Highlighter,
    R: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<R::Paragraph, H>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<R::Paragraph, H> {
            who: self.who,
            focus: None,
            modifiers: Modifiers::empty(),
            down: Side::default(),
            across: Side::default(),
            bars: (false, false),
            digit: 0.0,
            of: (Pixels(0.0), Font::DEFAULT),
            lines: RefCell::default(),
            colours: None,
            seen: u64::MAX,
            longest: 0,
            caret: self.editor.code.caret(),
            spot: None,
            click: None,
            mark: None,
            tap: None,
            preedit: None,
            leaves: false,
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State<R::Paragraph, H>>();
        if state.who != self.who {
            tree.state = Widget::<Message, Theme, R>::state(self);
        } else if !self.enabled() {
            state.unfocus();
        }
    }

    fn size(&self) -> Size<Length> {
        let (width, height) = self.editor.size;
        Size::new(width, height)
    }

    fn layout(&mut self, tree: &mut Tree, _: &R, limits: &Limits) -> Node {
        let state = tree.state.downcast_mut::<State<R::Paragraph, H>>();
        let Editor {
            code,
            look,
            settings,
            size: (width, height),
            ..
        } = &self.editor;
        let of = (look.size, look.font);
        if state.of != of {
            state.digit = R::Paragraph::with_text(self.line_text("0")).min_width();
            state.of = of;
        }
        if let Some(first) = code.touched_since(state.seen) {
            state.seen = code.touched();
            let lines = (0..code.count()).map(|line| code.line(line).chars().count());
            state.longest = lines.max().unwrap_or(0);
            if let Some(colours) = &mut state.colours
                && first < colours.lines.len()
            {
                colours.lines.truncate(first);
                colours.highlighter.change_line(first);
            }
        }
        match &mut state.colours {
            Some(colours) if colours.settings == *settings => {}
            Some(colours) => {
                colours.highlighter.update(settings);
                colours.highlighter.change_line(0);
                colours.lines.clear();
                colours.settings = settings.clone();
            }
            None => {
                state.colours = Some(Colours {
                    highlighter: H::new(settings),
                    settings: settings.clone(),
                    lines: Vec::new(),
                });
            }
        }
        // Without an end there is no room to fill.
        let limits = limits.width(*width).height(*height);
        let most = limits.max();
        let fallback = Size::new(320.0, 10.0 * look.line);
        let size = Size::new(
            if most.width.is_finite() {
                most.width
            } else {
                fallback.width
            },
            if most.height.is_finite() {
                most.height
            } else {
                fallback.height
            },
        );
        let bounds = Rectangle::with_size(size);
        state.bars = (false, false);
        // Each bar takes room, so that the other one may be needed.
        for _ in 0..2 {
            let places = self.places(state, bounds);
            state.bars.0 |= places.down.scrolls();
            state.bars.1 |= places.across.scrolls();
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
        let state = tree.state.downcast_mut::<State<R::Paragraph, H>>();
        let bounds = layout.bounds();
        operation.focusable(self.editor.id.as_ref(), bounds, state);
        if let Some(spot) = state.spot {
            operation.custom(None, spot, &mut Spot::Part);
        }
        let places = self.places(state, bounds);
        let content = Rectangle {
            x: places.text.x - state.across.offset(&places.across) as f32,
            y: places.text.y - state.down.offset(&places.down) as f32,
            width: places.across.total as f32,
            height: places.down.total as f32,
        };
        // The lines stand where they are seen, so there is nothing to move.
        operation.scrollable(None, places.text, content, Vector::ZERO, state);
        operation.traverse(&mut |_| {});
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        let state = tree.state.downcast_mut::<State<R::Paragraph, H>>();
        let bounds = layout.bounds();
        let places = self.places(state, bounds);
        let (bar, shift) = (&self.editor.look.bars.bar, state.modifiers.shift());
        if state.mark.is_none()
            && (state.down.update(event, cursor, shift, &places.down, bar)
                || state
                    .across
                    .update(event, cursor, shift, &places.across, bar))
        {
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        let on = |at: Point| {
            if places.numbers.contains(at) {
                Some(On::Number)
            } else {
                // Also beside the lines and below them.
                bounds.contains(at).then_some(On::Text)
            }
        };
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
            }
            Event::Keyboard(event) if state.focus.is_some() && !shell.is_event_captured() => {
                if self.key(state, &places, event, clipboard, shell) {
                    if let Some(focus) = &mut state.focus {
                        focus.since = Instant::now();
                    }
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::InputMethod(event) if state.focus.is_some() && self.writes() => match event {
                input_method::Event::Opened => state.preedit = Some(input_method::Preedit::new()),
                input_method::Event::Closed => state.preedit = None,
                input_method::Event::Preedit(content, selection) => {
                    state.preedit = Some(input_method::Preedit {
                        content: content.clone(),
                        selection: selection.clone(),
                        text_size: Some(self.editor.look.size),
                    });
                    shell.request_redraw();
                }
                input_method::Event::Commit(text) => {
                    self.send(Action::Type(text.clone()), shell);
                    shell.capture_event();
                }
            },
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) if self.enabled() => {
                match cursor.position().and_then(|at| Some((at, on(at)?))) {
                    Some((at, on)) if cursor.is_over(bounds) => {
                        self.pressed(state, &places, at, &on, shell);
                    }
                    _ => {
                        if state.focus.is_some() {
                            state.unfocus();
                            shell.request_redraw();
                        }
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(Button::Right)) if self.enabled() => {
                // What is selected stays for the menu that opens there.
                if let Some(at) = cursor.position_over(bounds) {
                    state.focus();
                    let place = self.place_at(state, &places, at);
                    let chosen = self.editor.code.selection();
                    if chosen.is_none_or(|range| place < range.start || place > range.end) {
                        self.send(Action::Select(place, place), shell);
                    }
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if state.mark.is_some() => {
                if let Some(at) = cursor.land().position() {
                    self.marked(state, &places, at, shell);
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) => state.mark = None,
            Event::Touch(touch::Event::FingerPressed { id, position })
                if state.tap.is_none() && bounds.contains(*position) && self.enabled() =>
            {
                state.tap = Some(Tap {
                    finger: *id,
                    from: *position,
                    last: *position,
                    moved: false,
                });
                shell.capture_event();
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) => {
                let Some(tap) = state.tap.as_mut().filter(|tap| tap.finger == *id) else {
                    return;
                };
                tap.moved |= tap.from.distance(*position) > REACH;
                if tap.moved {
                    let by = tap.last - *position;
                    tap.last = *position;
                    state.down.by(by.y.into(), &places.down);
                    state.across.by(by.x.into(), &places.across);
                    shell.request_redraw();
                }
                shell.capture_event();
            }
            Event::Touch(touch::Event::FingerLifted { id, .. }) => {
                let Some(tap) = state.tap.take_if(|tap| tap.finger == *id) else {
                    return;
                };
                if let Some(on) = on(tap.from).filter(|_| !tap.moved) {
                    self.pressed(state, &places, tap.from, &on, shell);
                    state.mark = None;
                }
            }
            Event::Touch(touch::Event::FingerLost { id, .. }) => {
                state.tap.take_if(|tap| tap.finger == *id);
            }
            Event::Window(window::Event::Unfocused) => {
                state.mark = None;
                if let Some(focus) = &mut state.focus {
                    focus.window = false;
                }
            }
            Event::Window(window::Event::Focused) => {
                if let Some(focus) = &mut state.focus {
                    focus.window = true;
                    focus.since = Instant::now();
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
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
        let state = tree.state.downcast_ref::<State<R::Paragraph, H>>();
        let places = self.places(state, layout.bounds());
        if !cursor.is_over(layout.bounds()) {
            mouse::Interaction::default()
        } else if cursor.is_over(places.text) && self.enabled() {
            mouse::Interaction::Text
        } else {
            mouse::Interaction::Idle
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
        let state = tree.state.downcast_ref::<State<R::Paragraph, H>>();
        let bounds = layout.bounds();
        let look = &self.editor.look;
        let style = look.paint.style(theme, self.status(state, bounds, cursor));
        fill(renderer, bounds, style.border, style.ground);
        let places = self.places(state, bounds);
        let seen = self.in_sight(&places.down, &state.down);
        {
            let mut lines = state.lines.borrow_mut();
            let caret = self.editor.code.caret().line;
            lines.retain(|line, _| seen.contains(line) || *line == caret);
            for line in seen.clone() {
                let of = |(range, one): &(Range<usize>, H::Highlight)| {
                    (range.clone(), (self.editor.format)(one, theme))
                };
                let colours = state.colours.as_ref();
                let found = colours.and_then(|colours| colours.lines.get(line));
                let formats = found.map(|found| found.iter().map(of).collect());
                self.ready(&mut lines, line, Some(formats.unwrap_or_default()));
            }
        }
        if let Some(clip) = places.numbers.intersection(viewport) {
            renderer.with_layer(clip, |renderer| {
                self.draw_numbers(state, renderer, &style, &places, seen.clone(), clip);
            });
        }
        if let Some(clip) = places.text.intersection(viewport) {
            renderer.with_layer(clip, |renderer| {
                self.draw_lines(state, renderer, &style, &places, seen, clip);
            });
        }
        if state.bars != (false, false) {
            renderer.with_layer(*viewport, |renderer| {
                state.down.draw(renderer, theme, &places.down, &look.bars);
                state
                    .across
                    .draw(renderer, theme, &places.across, &look.bars);
            });
        }
    }
}

fn fill(renderer: &mut impl iced_core::Renderer, bounds: Rectangle, border: Border, color: Color) {
    let quad = renderer::Quad {
        bounds,
        border,
        ..renderer::Quad::default()
    };
    renderer.fill_quad(quad, color);
}

impl<Message, H: Highlighter> Pane<'_, Message, H> {
    /// What comes due before a picture: the caret in sight, the colours, and the next blink.
    fn before_picture<P: text::Paragraph<Font = Font>>(
        &self,
        state: &mut State<P, H>,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        now: Instant,
        shell: &mut Shell<'_, Message>,
    ) {
        let places = self.places(state, bounds);
        if let Some(mark) = &state.mark
            && let Some(at) = cursor.land().position()
        {
            let text = places.text;
            let below = at.y - text.y - text.height;
            let beyond = (at.y - text.y).min(0.0) + below.max(0.0);
            let waits = mark
                .pulled
                .is_some_and(|before| now.saturating_duration_since(before) < PULL);
            if beyond != 0.0 {
                let line = self.editor.look.line;
                // The farther away the pointer is, the quicker.
                let by = beyond.signum() * beyond.abs().clamp(line, 5.0 * line);
                let to = state.down.offset(&places.down) + f64::from(by);
                if !waits && state.down.go(to, &places.down) {
                    self.marked(state, &places, at, shell);
                    if let Some(mark) = &mut state.mark {
                        mark.pulled = Some(now);
                    }
                }
                shell.request_redraw_at(now + PULL);
            }
        }
        let caret = self.editor.code.caret();
        state.spot = None;
        if std::mem::replace(&mut state.caret, caret) != caret {
            if let Some(focus) = &mut state.focus {
                focus.since = now;
            }
            // While something is marked, the pointer says what is in sight.
            if state.mark.is_none() {
                self.follow(state, bounds, shell);
            }
        }
        let places = self.places(state, bounds);
        let to = self.in_sight(&places.down, &state.down).end;
        if self.find_colours(state, to) {
            shell.request_redraw();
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
        let position = Point::new(
            Self::left(state, &places) + self.x(state, caret),
            self.top(state, &places, caret.line),
        );
        shell.request_input_method(&InputMethod::Enabled {
            cursor: Rectangle::new(position, Size::new(1.0, self.editor.look.line)),
            purpose: input_method::Purpose::Normal,
            preedit: state.preedit.as_ref().map(input_method::Preedit::as_ref),
        });
    }

    fn draw_numbers<R: text::Renderer<Font = Font>>(
        &self,
        state: &State<R::Paragraph, H>,
        renderer: &mut R,
        style: &CodeStyle,
        places: &Places,
        seen: Range<usize>,
        clip: Rectangle,
    ) {
        if !self.editor.numbers {
            return;
        }
        let own = self.editor.code.caret().line;
        for line in seen {
            let number = text::Text {
                bounds: Size::new(places.numbers.width, self.editor.look.line),
                align_x: text::Alignment::Right,
                align_y: Vertical::Center,
                ..self.line_text((line + 1).to_string())
            };
            let at = Point::new(
                places.numbers.x + places.numbers.width - space::SMALL,
                self.top(state, places, line) + self.editor.look.line / 2.0,
            );
            let color = if line == own && self.enabled() {
                style.own_number
            } else {
                style.number
            };
            renderer.fill_text(number, at, color, clip);
        }
    }

    fn draw_lines<R: text::Renderer<Font = Font>>(
        &self,
        state: &State<R::Paragraph, H>,
        renderer: &mut R,
        style: &CodeStyle,
        places: &Places,
        seen: Range<usize>,
        clip: Rectangle,
    ) {
        let Editor { code, look, .. } = &self.editor;
        let lines = state.lines.borrow();
        let left = Self::left(state, places);
        let chosen = code.selection();
        let caret = code.caret();
        let focused = state.focus.filter(|focus| focus.window);
        let brackets = focused.and_then(|_| code.brackets());
        for line in seen {
            let Some(drawn) = lines.get(&line) else {
                continue;
            };
            let top = self.top(state, places, line);
            let part = |from: f32, to: f32| Rectangle {
                x: left + from,
                y: top,
                width: to - from,
                height: look.line,
            };
            if line == caret.line && chosen.is_none() && self.enabled() {
                let whole = Rectangle {
                    y: top,
                    height: look.line,
                    ..places.text
                };
                fill(renderer, whole, Border::default(), style.own_line);
            }
            if let Some(find) = self.editor.found {
                for found in find.places(&drawn.text) {
                    let place = part(drawn.x(found.start), drawn.x(found.end));
                    fill(renderer, place, border::rounded(2.0), style.found);
                }
            }
            if let Some(range) = &chosen
                && (range.start.line..=range.end.line).contains(&line)
            {
                let from = if line == range.start.line {
                    drawn.x(range.start.byte)
                } else {
                    0.0
                };
                let to = if line == range.end.line {
                    drawn.x(range.end.byte)
                } else {
                    // The end of the line is selected, too.
                    drawn.x(drawn.text.len()) + state.digit
                };
                fill(renderer, part(from, to), Border::default(), style.selection);
            }
            for place in brackets.iter().flat_map(|(one, other)| [one, other]) {
                if place.line == line {
                    let place = part(drawn.x(place.byte), drawn.x(place.byte + 1));
                    let edge = border::rounded(2.0).width(1.0).color(style.bracket);
                    fill(renderer, place, edge, Color::TRANSPARENT);
                }
            }
            let air = (look.line - drawn.line.min_height()) / 2.0;
            let at = Point::new(left, top + air);
            renderer.fill_paragraph(&drawn.line, at, style.text, clip);
        }
        let Some(focus) = focused.filter(|_| state.preedit.is_none() || self.editor.fixed) else {
            return;
        };
        let gone = focus.now.saturating_duration_since(focus.since).as_millis();
        let shows = !self.writes() || (gone / BLINK.as_millis()).is_multiple_of(2);
        if shows {
            let x = lines
                .get(&caret.line)
                .map_or(0.0, |line| line.x(caret.byte));
            let place = Rectangle {
                x: (left + x).round(),
                y: self.top(state, places, caret.line) + 1.0,
                width: 1.0,
                height: look.line - 2.0,
            };
            fill(renderer, place, Border::default(), style.caret);
        }
    }
}
