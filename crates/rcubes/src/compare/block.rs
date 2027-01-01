//! The rows as a list.

use std::borrow::Cow;
use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;
use std::slice;

use iced_core::alignment::Vertical;
use iced_core::keyboard::{self, Key, key::Named};
use iced_core::layout::{Limits, Node};
use iced_core::mouse;
use iced_core::text::{self, Paragraph as _, Shaping, Span, Wrapping};
use iced_core::widget::operation::Focusable;
use iced_core::widget::operation::scrollable::{AbsoluteOffset, RelativeOffset, Scrollable};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Event, Font, Layout, Length, Pixels, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget,
};
use iced_core::{border, renderer};
use iced_widget::Row as Beside;

use super::{Compared, Ending, Form, Kind, Row, Side};
use crate::Element;
use crate::list::{self, Chosen, Keys, List};
use crate::look::{self, CompareStatus, CompareStyle, Paint};
use crate::side::{self, Room};
use crate::theme::space;

/// Not more characters of a line are drawn, however long it is.
pub(super) const MOST: usize = 2000;
/// What a tab is drawn as.
pub(super) const TAB: &str = "    ";

/// What a screen reader says of a row that is not the same in both. Nobody sees these words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// Such as "Changed".
    pub changed: String,
    /// Such as "Removed".
    pub removed: String,
    /// Such as "Added".
    pub added: String,
}

/// Two versions of a text, made by [`compare`].
pub struct Compare<'a, Message> {
    label: String,
    compared: &'a Compared,
    chosen: &'a Chosen<usize>,
    words: Words,
    id: Option<Id>,
    look: Option<look::Compare>,
    on_event: Option<Box<dyn Fn(list::Event<usize>) -> Message + 'a>>,
}

/// Two versions line by line, in the [form](Compared::form) that these have. A line that went has a
/// minus before it and one that came a plus, so nobody needs the colours.
///
/// It is a [`List`] with the numbers of the rows as keys, so `chosen` says where the reader is. Give
/// it the row of [`Compared::next`] or [`Compared::previous`] to go from difference to difference, and
/// the list follows. Nobody sees the label.
///
/// Lines longer than the room go to the side: with the arrows to the left and to the right, with Shift and
/// the wheel, and with a bar below them.
pub fn compare<'a, Message>(
    label: impl Into<String>,
    compared: &'a Compared,
    chosen: &'a Chosen<usize>,
    words: Words,
) -> Compare<'a, Message> {
    Compare {
        label: label.into(),
        compared,
        chosen,
        words,
        id: None,
        look: None,
        on_event: None,
    }
}

impl<'a, Message> Compare<'a, Message> {
    /// What is sent when somebody clicks a row or goes to one, see [`List::on_event`].
    #[must_use]
    pub fn on_event(mut self, on_event: impl Fn(list::Event<usize>) -> Message + 'a) -> Self {
        self.on_event = Some(Box::new(on_event));
        self
    }

    /// The name for iced's `focus`.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Compare) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<Compare<'a, Message>> for Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(compare: Compare<'a, Message>) -> Self {
        let Compare {
            label,
            compared,
            chosen,
            words,
            id,
            look,
            on_event,
        } = compare;
        let look = look.unwrap_or_else(look::Compare::usual);
        let most = compared.count(Side::Left).max(compared.count(Side::Right));
        let digits = most.max(1).ilog10() as usize + 1;
        let name = move |at: usize| said(compared, &compared.rows()[at], &words);
        let (list, bars) = (look.list.clone(), look.list.clone());
        let lines = Rc::new(Lines::default());
        let shared = Rc::clone(&lines);
        let cell = move |row: &Row, side: Side| {
            let number = match side {
                Side::Left => row.left,
                Side::Right => row.right,
            };
            let (text, parts) = match number {
                Some(number) => {
                    let mut parts = compared.parts(row, side);
                    let mut line = Cow::from(compared.line(side, number));
                    if let Some(ending) = other_ending(compared, row, side) {
                        let end = line.len();
                        line.to_mut().push_str(ending);
                        parts.push(end + 1..line.len());
                    }
                    drawn(&line, &parts)
                }
                None => (String::new(), Vec::new()),
            };
            Drawn {
                status: CompareStatus {
                    kind: row.kind,
                    side,
                    there: number.is_some(),
                },
                number: number.map_or_else(String::new, |number| (number + 1).to_string()),
                text,
                parts,
                digits,
                paint: look.paint.clone(),
                size: look.size,
                font: look.font,
                numbers: look.numbers,
                lines: Rc::clone(&shared),
            }
        };
        let row = move |at: usize| -> Self {
            let row = &compared.rows()[at];
            if compared.has_form() == Form::Below {
                let side = if row.left.is_some() {
                    Side::Left
                } else {
                    Side::Right
                };
                return Self::new(cell(row, side));
            }
            let sides = [Side::Left, Side::Right].map(|side| Self::new(cell(row, side)));
            Beside::with_children(sides).spacing(space::TINY).into()
        };
        let keys = Keys::new(compared.rows().len(), |row| row);
        let mut all = List::new(label, keys, chosen, name, row)
            .look(list)
            .single();
        if let Some(id) = id {
            all = all.id(id);
        }
        if let Some(on_event) = on_event {
            all = all.on_event(on_event);
        }
        Self::new(Block {
            list: all.into(),
            lines,
            bars,
            widest: compared.widest(),
        })
    }
}

/// How the lines in sight stand, for them and for the bar below them.
#[derive(Default)]
struct Lines {
    /// How far they go to the left.
    offset: Cell<f32>,
    /// The room for one.
    room: Cell<f32>,
    /// The width of a digit.
    digit: Cell<f32>,
    /// The widest one in sight.
    widest: Cell<f32>,
}

/// The list with a bar below it when its lines need one.
struct Block<'a, Message, R> {
    list: Element<'a, Message, R>,
    lines: Rc<Lines>,
    bars: look::List,
    widest: usize,
}

#[derive(Default)]
struct Moved {
    side: side::Side,
    /// There is a bar.
    bar: bool,
    shift: bool,
}

impl<Message, R> Block<'_, Message, R> {
    fn room(&self, bounds: Rectangle, bar: bool) -> Room {
        let kept = if bar { self.bars.bar.room() } else { 0.0 };
        let long = self.widest as f32 * self.lines.digit.get();
        Room {
            area: bounds,
            bar: Rectangle {
                y: bounds.y + bounds.height - kept,
                height: kept,
                ..bounds
            },
            page: self.lines.room.get().into(),
            total: long.max(self.lines.widest.get()).into(),
            down: false,
            notch: 60.0,
        }
    }
}

/// Whether the keyboard is in what is asked.
struct Focused(bool);

impl Operation for Focused {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        self.0 |= state.is_focused();
    }
}

impl<Message, R: text::Renderer<Font = Font>> Widget<Message, Theme, R> for Block<'_, Message, R> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Moved>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Moved::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.list)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(slice::from_ref(&self.list));
    }

    fn size(&self) -> Size<Length> {
        self.list.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let moved = tree.state.downcast_mut::<Moved>();
        loop {
            self.lines.widest.set(0.0);
            let kept = if moved.bar { self.bars.bar.room() } else { 0.0 };
            let inner = limits.shrink(Size::new(0.0, kept));
            let list = self.list.as_widget_mut();
            let node = list.layout(&mut tree.children[0], renderer, &inner);
            let size = node.size().expand(Size::new(0.0, kept));
            let room = self.room(Rectangle::with_size(size), moved.bar);
            // The bar comes once it is needed, and stays until a whole layout does without.
            if room.scrolls() && !moved.bar {
                moved.bar = true;
                continue;
            }
            moved.bar = room.scrolls();
            self.lines.offset.set(moved.side.offset(&room) as f32);
            return Node::with_children(size, vec![node]);
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let list = self.list.as_widget_mut();
        for inner in layout.children() {
            list.operate(&mut tree.children[0], inner, renderer, operation);
        }
        let moved = tree.state.downcast_mut::<Moved>();
        let room = self.room(layout.bounds(), moved.bar);
        moved.side.go(self.lines.offset.get().into(), &room);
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
        let moved = tree.state.downcast_mut::<Moved>();
        if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            moved.shift = modifiers.shift();
        }
        let room = self.room(layout.bounds(), moved.bar);
        let own = moved
            .side
            .update(event, cursor, moved.shift, &room, &self.bars.bar);
        if own {
            self.lines.offset.set(moved.side.offset(&room) as f32);
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        let Some(inner) = layout.children().next() else {
            return;
        };
        let list = self.list.as_widget_mut();
        let child = &mut tree.children[0];
        list.update(
            child, event, inner, cursor, renderer, clipboard, shell, viewport,
        );
        let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
            return;
        };
        let by = match key {
            Key::Named(Named::ArrowLeft) => -4.0,
            Key::Named(Named::ArrowRight) => 4.0,
            _ => return,
        };
        if shell.is_event_captured() || !modifiers.is_empty() || !room.scrolls() {
            return;
        }
        let mut focused = Focused(false);
        list.operate(child, inner, renderer, &mut focused);
        if focused.0 {
            let to = moved.side.offset(&room) + by * f64::from(self.lines.digit.get());
            moved.side.go(to, &room);
            self.lines.offset.set(moved.side.offset(&room) as f32);
            shell.capture_event();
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
        let list = self.list.as_widget();
        let over =
            |inner| list.mouse_interaction(&tree.children[0], inner, cursor, viewport, renderer);
        layout.children().next().map(over).unwrap_or_default()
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
        let list = self.list.as_widget();
        for inner in layout.children() {
            list.draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                inner,
                cursor,
                viewport,
            );
        }
        let moved = tree.state.downcast_ref::<Moved>();
        let room = self.room(layout.bounds(), moved.bar);
        moved.side.draw(renderer, theme, &room, &self.bars);
    }
}

/// What differs, the number and the line, and for a changed one the other line, too.
fn said(compared: &Compared, row: &Row, words: &Words) -> String {
    let line = |side, number: Option<usize>| {
        number.map(|number| format!("{} {}", number + 1, compared.line(side, number)))
    };
    let lines = [line(Side::Left, row.left), line(Side::Right, row.right)];
    let lines = lines.into_iter().flatten();
    let (word, lines): (Option<&String>, Vec<_>) = match row.kind {
        Kind::Same => (None, lines.take(1).collect()),
        Kind::Changed => (Some(&words.changed), lines.collect()),
        Kind::Removed => (Some(&words.removed), lines.collect()),
        Kind::Added => (Some(&words.added), lines.collect()),
    };
    word.cloned()
        .into_iter()
        .chain(lines)
        .collect::<Vec<_>>()
        .join(", ")
}

/// How a changed line ends, if that is all that differs. Else nobody could see why it is there.
fn other_ending(compared: &Compared, row: &Row, side: Side) -> Option<&'static str> {
    if row.kind != Kind::Changed {
        return None;
    }
    let left = row.left.or(row.other)?;
    let right = row.right.or(row.other)?;
    let same = compared.line(Side::Left, left) == compared.line(Side::Right, right);
    let own = match side {
        Side::Left => compared.ending(side, left),
        Side::Right => compared.ending(side, right),
    };
    match own {
        Ending::Lf if same => Some(" LF"),
        Ending::CrLf if same => Some(" CRLF"),
        Ending::Cr if same => Some(" CR"),
        _ => None,
    }
}

/// A line as it is drawn, and where its parts are then.
fn drawn(line: &str, parts: &[Range<usize>]) -> (String, Vec<Range<usize>>) {
    let mut text = String::new();
    let mut shown: Vec<Range<usize>> = Vec::new();
    let mut parts = parts.iter().peekable();
    for (at, one) in line.char_indices().take(MOST) {
        while parts.next_if(|part| part.end <= at).is_some() {}
        let begin = text.len();
        if one == '\t' {
            text.push_str(TAB);
        } else {
            text.push(one);
        }
        if parts.peek().is_some_and(|part| part.contains(&at)) {
            match shown.last_mut() {
                Some(last) if last.end == begin => last.end = text.len(),
                _ => shown.push(begin..text.len()),
            }
        }
    }
    (text, shown)
}

/// A line with its number and its sign.
struct Drawn {
    status: CompareStatus,
    number: String,
    text: String,
    parts: Vec<Range<usize>>,
    digits: usize,
    paint: Paint<CompareStatus, CompareStyle>,
    size: Pixels,
    font: Font,
    numbers: Option<f32>,
    lines: Rc<Lines>,
}

struct State<P> {
    text: String,
    parts: Vec<Range<usize>>,
    of: (Pixels, Font),
    line: P,
    /// The width of a digit.
    digit: f32,
}

impl Drawn {
    fn set<P: text::Paragraph<Font = Font>>(&self, content: &str) -> P {
        P::with_text(self.format(content))
    }

    fn format<C>(&self, content: C) -> text::Text<C, Font> {
        text::Text {
            content,
            bounds: Size::INFINITE,
            size: self.size,
            line_height: text::LineHeight::default(),
            font: self.font,
            align_x: text::Alignment::Default,
            align_y: Vertical::Center,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::None,
        }
    }

    fn numbers(&self, digit: f32) -> f32 {
        self.numbers.unwrap_or(self.digits as f32 * digit)
    }

    /// Where its text is.
    fn place(&self, bounds: Rectangle, digit: f32) -> Rectangle {
        let before = self.numbers(digit) + space::SMALL + 2.0 * digit;
        Rectangle {
            x: bounds.x + before,
            width: (bounds.width - before).max(0.0),
            ..bounds
        }
    }

    /// The text in pieces: those with an odd number are the parts.
    fn pieces(&self) -> Vec<Span<'_, (), Font>> {
        let mut pieces = Vec::with_capacity(self.parts.len() * 2 + 1);
        let mut at = 0;
        for part in &self.parts {
            pieces.push(Span::new(&self.text[at..part.start]));
            pieces.push(Span::new(&self.text[part.clone()]));
            at = part.end;
        }
        pieces.push(Span::new(&self.text[at..]));
        pieces
    }
}

impl<Message, R: text::Renderer<Font = Font>> Widget<Message, Theme, R> for Drawn {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<R::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            text: String::new(),
            parts: Vec::new(),
            of: (Pixels(0.0), self.font),
            line: R::Paragraph::default(),
            digit: 0.0,
        })
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, _: &R, limits: &Limits) -> Node {
        let state = tree.state.downcast_mut::<State<R::Paragraph>>();
        let of = (self.size, self.font);
        if state.of != of {
            state.digit = self.set::<R::Paragraph>("0").min_width();
        }
        if state.of != of || state.text != self.text || state.parts != self.parts {
            state.line = R::Paragraph::with_spans(self.format(self.pieces().as_slice()));
            state.text.clone_from(&self.text);
            state.parts.clone_from(&self.parts);
            state.of = of;
        }
        let size = limits.max();
        let lines = &self.lines;
        lines.digit.set(state.digit);
        lines
            .room
            .set(self.place(Rectangle::with_size(size), state.digit).width);
        // Room for the ring round a part at the end of the line.
        let wide = state.line.min_width() + state.digit;
        lines.widest.set(lines.widest.get().max(wide));
        Node::new(size)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &R,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_ref::<State<R::Paragraph>>();
        let bounds = layout.bounds();
        let place = self.place(bounds, state.digit);
        let content = Rectangle {
            width: self.lines.widest.get(),
            ..place
        };
        if content.width <= place.width {
            operation.text(None, bounds, &self.text);
            return;
        }
        // Each line is told as something that scrolls, though all of them go together.
        operation.scrollable(
            None,
            place,
            content,
            Vector::ZERO,
            &mut Together(&self.lines),
        );
        operation.traverse(&mut |operation| operation.text(None, content, &self.text));
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State<R::Paragraph>>();
        let bounds = layout.bounds();
        let Some(seen) = bounds.intersection(viewport) else {
            return;
        };
        let style = self.paint.style(theme, self.status);
        let numbers = self.numbers(state.digit);
        let left = bounds.x + numbers + space::SMALL;
        let middle = bounds.center_y();
        let place = Rectangle {
            x: left,
            width: (bounds.x + bounds.width - left).max(0.0),
            ..bounds
        };
        let mut fill = |bounds: Rectangle, radius: f32, color: Color| {
            let quad = renderer::Quad {
                bounds,
                border: border::rounded(radius),
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, color);
        };
        if let Some(ground) = style.ground {
            fill(place, 0.0, ground);
        }
        let text = self.place(bounds, state.digit);
        let begin = text.x - self.lines.offset.get();
        let clip = text.intersection(&seen);
        // A paragraph begins at its corner, whatever it is told about its middle.
        let top = middle - state.line.min_height() / 2.0;
        if let Some(clip) = clip {
            for nth in 0..self.parts.len() {
                for part in state.line.span_bounds(nth * 2 + 1) {
                    let part = part + Vector::new(begin, top);
                    if let Some(part) = part.intersection(&clip) {
                        fill(part, 2.0, style.part);
                    }
                }
            }
        }
        let small = |content: String, align_x| text::Text {
            align_x,
            ..self.format(content)
        };
        let number = text::Text {
            // At the right of endless room iced would break it.
            bounds: Size::new(bounds.width, bounds.height),
            ..small(self.number.clone(), text::Alignment::Right)
        };
        let at = Point::new(bounds.x + numbers, middle);
        renderer.fill_text(number, at, style.number, seen);
        let sign = match (self.status.there, self.status.kind, self.status.side) {
            (false, ..) | (_, Kind::Same, _) => None,
            (_, Kind::Removed, _) | (_, Kind::Changed, Side::Left) => Some("\u{2212}"),
            _ => Some("+"),
        };
        if let Some(sign) = sign {
            let sign = small(sign.into(), text::Alignment::Left);
            let at = Point::new(left + state.digit / 2.0, middle);
            renderer.fill_text(sign, at, style.text, seen);
        }
        if let Some(clip) = clip {
            renderer.fill_paragraph(&state.line, Point::new(begin, top), style.text, clip);
        }
    }
}

/// All lines, as an operation of iced moves them.
struct Together<'a>(&'a Lines);

impl Scrollable for Together<'_> {
    fn snap_to(&mut self, to: RelativeOffset<Option<f32>>) {
        if let Some(x) = to.x {
            self.0.offset.set(x * self.0.widest.get());
        }
    }

    fn scroll_to(&mut self, to: AbsoluteOffset<Option<f32>>) {
        if let Some(x) = to.x {
            self.0.offset.set(x);
        }
    }

    fn scroll_by(&mut self, by: AbsoluteOffset, _: Rectangle, _: Rectangle) {
        self.0.offset.set(self.0.offset.get() + by.x);
    }
}
