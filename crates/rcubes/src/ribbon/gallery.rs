//! A list of any length in the band: three rows in sight, and the buttons beside them.
//!
//! It always stands at a whole row. How far it is scrolled the ribbon keeps, so it is still there after
//! another tab or a narrow window.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::layout::{Limits, Node};
use iced_core::text::{LineHeight, Renderer, Shaping};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Alignment, Clipboard, Color, Event, Font, Layout, Length, Padding, Point, Rectangle, Shell,
    Size, Theme, Vector, Widget, mouse, overlay, renderer, touch, window,
};
use iced_widget::{Row, container};

use super::band::{Band, Kept, Kind, Parts, rectangle};
use super::command::{Command, Opens};
use super::face::{Act, Lit, Made, Maker, act, square};
use super::fit::{Form, GALLERY_DRAWN, ROWS};
use super::relay::{Above, relay};
use crate::access::{self, Info, Role};
use crate::float::{Entry, paint};
use crate::focus::{self, Stop};
use crate::icon::Glyph;
use crate::layout::follow;
use crate::look::{Paint, RibbonStyle};
use crate::text::shortened;

/// Between the rows and the buttons.
const BESIDE: f32 = 2.0;
/// The edge round the rows.
const EDGE: f32 = 1.0;
/// How wide the buttons are, and how wide where nothing says otherwise.
const NARROW: f32 = 20.0;
const TARGET: f32 = 24.0;
const ICON: f32 = 16.0;
const ARROW: f32 = 10.0;
/// Above and below the words of a row.
const INNER: f32 = 4.0;
/// How far a finger goes before it is no tap any more.
const FAR: f32 = 10.0;

/// The button of the whole list. Without a menu or a panel of its own it gets a menu of the rows.
pub(super) fn opened<'a, Message: Clone + 'a>(
    mut all: Command<'a, Message>,
    rows: &[Command<'a, Message>],
) -> Command<'a, Message> {
    if all.opens.is_none() && !rows.is_empty() {
        let rows: Vec<_> = rows
            .iter()
            .map(|row| {
                let press = row.on_press.clone().filter(|_| row.enabled);
                (row.label.clone(), row.icon, press)
            })
            .collect();
        let entries = move || {
            let entry = |(label, icon, press): &(String, _, Option<Message>)| {
                // A row has no marked letter.
                let label = label.replace('&', "&&");
                Entry::new(label, press.clone()).icon(*icon).into()
            };
            rows.iter().map(entry).collect()
        };
        all.opens = Some(Opens::Menu {
            label: all.label.clone(),
            entries: Rc::new(entries),
        });
    }
    all
}

/// What the buttons beside the rows say: whether it goes down.
type Turn<'a, R> = Made<'a, (), bool, R>;

impl<'a, T, Message, R> Band<'a, T, Message, R>
where
    T: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// The list at this corner. `below` is what lies between the lowest row and its hint.
    pub(super) fn make_gallery(
        &self,
        maker: &Maker<'_>,
        parts: &mut Parts<'a, T, Message, R>,
        (all, rows): (usize, &[usize]),
        (corner, below): (Point, f32),
        (kept, seen): (&mut Kept, &mut [bool]),
    ) {
        let (look, small) = (maker.look, maker.sizes.small);
        let wide = if look.usual { TARGET } else { NARROW };
        let button = Size::new(wide, small);
        let list = Size::new(GALLERY_DRAWN - BESIDE - wide, maker.sizes.large());
        let command = &self.commands[all];
        let scrolled = Rc::clone(kept.scrolled.entry(command.key()).or_default());
        let last = rows.len().saturating_sub(ROWS);
        let first = scrolled.get().min(last);
        let made = rows.iter().enumerate().map(|(number, at)| {
            let is_seen = (first..first + ROWS).contains(&number);
            seen[*at] |= is_seen;
            let row = &self.commands[*at];
            let open = is_seen && self.open == Some(*at);
            let panel = self.panel_of(row).filter(|_| open);
            // Its hint stands clear of the rows below it and of the name of the group.
            let under = (first + ROWS).saturating_sub(number + 1) as f32;
            let place = (number + 1, rows.len());
            let mut inner = Padding::from([if look.usual { 0.0 } else { INNER }, 8.0]);
            if !look.usual && number + 1 == first + ROWS {
                // The lowest one is less high. Its words are not: they take it from the space below.
                let line = LineHeight::default().to_absolute(maker.sizes.words);
                inner.bottom = (small - 2.0 * EDGE - INNER - line.0).max(0.0);
            }
            let under = below + under * small;
            maker.gallery_row(row, panel, place, (inner, under), (is_seen, open))
        });
        let words = &self.ribbon.words;
        let turn = |sign: Glyph, words: &str, down: bool, can: bool| {
            let act = can.then_some(Act::Keep(down));
            let face = maker.sign_face((sign, ICON), button, Lit::default(), act.clone());
            let stop = Stop::button(face, words, act).look(look.focus);
            maker.hint(stop, words, 0.0)
        };
        let gallery = Gallery {
            names: rows.iter().map(|at| self.commands[*at].key()).collect(),
            rows: made.collect(),
            enabled: rows
                .iter()
                .map(|at| self.commands[*at].is_enabled())
                .collect(),
            turns: [
                turn(look.less, &words.up, false, first > 0),
                turn(look.arrow, &words.down, true, first < last),
            ],
            first,
            scrolled,
            label: command.label.clone(),
            list,
            button,
            usual: look.usual,
            paint: look.paint.clone(),
        };
        let size = Size::new(GALLERY_DRAWN, list.height);
        let place = Rectangle::new(corner, size);
        let name = ("list", command.key());
        parts.add(Kind::Command(false), name, gallery.into(), place);
        seen[all] = true;
        // As the arrow of a command with two parts it has the name of what it opens.
        let title = command.opens.as_ref().map_or("", Opens::label);
        let title = if title.is_empty() {
            &command.label
        } else {
            title
        };
        let open = self.open == Some(all);
        let act = act(command);
        let face = maker.sign_face((look.more, ICON), button, Lit::default(), act);
        let mut stop = maker.stop(face, command, open);
        title.clone_into(&mut stop.info.label);
        let more = maker.hint(stop, title, 0.0);
        let more = maker.hung(more, Some((command, self.panel_of(command))), open);
        let x = corner.x + list.width + BESIDE;
        let place = rectangle(x, corner.y + 2.0 * small, button);
        parts.add(Kind::Command(false), command.key(), more, place);
    }
}

impl Maker<'_> {
    /// A row with its number of how many. It is as large as its place.
    fn gallery_row<'a, T, Message, R>(
        &self,
        command: &Command<'a, Message>,
        panel: Option<Made<'a, T, Message, R>>,
        place: (usize, usize),
        (inner, under): (Padding, f32),
        (is_seen, open): (bool, bool),
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        // Out of sight it needs no face, only what the keyboard and a reader find.
        let face = is_seen.then(|| {
            let words = shortened(command.label.clone()).points(self.sizes.words);
            Row::new()
                .push(square(command.icon, ICON))
                .push(words.shaping(Shaping::Advanced).width(Length::Fill))
                .push(command.has_arrow().then(|| square(self.look.arrow, ARROW)))
                .spacing(6)
                .align_y(Alignment::Center)
        });
        let face = container(face.unwrap_or_else(Row::new)).center_y(Length::Fill);
        let fill = Size::new(Length::Fill, Length::Fill);
        let lit = Lit::of(command, open);
        let face = self.pressed(face, fill, inner, lit, act(command));
        let mut stop = self.stop(face, command, open);
        stop.info.state.position = Some(place);
        let face = self.hint(stop, &command.words(Form::Small), under);
        self.hung(face, Some((command, panel)), open)
    }
}

/// The rows with the two buttons that scroll them.
struct Gallery<'a, T, Message, R> {
    names: Vec<u64>,
    rows: Vec<Made<'a, T, Message, R>>,
    enabled: Vec<bool>,
    turns: [Turn<'a, R>; 2],
    /// The first row in sight, and where the ribbon keeps it.
    first: usize,
    scrolled: Rc<Cell<usize>>,
    label: String,
    list: Size,
    button: Size,
    usual: bool,
    paint: Paint<(), RibbonStyle>,
}

#[derive(Default)]
struct State {
    names: Vec<u64>,
    /// The row that had the keyboard with the last frame.
    focused: Option<usize>,
    /// Scrolled by less than a row.
    rest: f32,
    finger: Option<Finger>,
}

struct Finger {
    from: f32,
    last: f32,
    /// It scrolls and taps nothing any more.
    scrolls: bool,
}

/// Gives the keyboard, or takes it away.
struct Give(bool);

impl Operation for Give {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        if self.0 {
            state.focus();
        } else {
            state.unfocus();
        }
    }
}

/// Goes to a row that is out of sight. Such a one is there for whoever cannot see it, and for the keyboard
/// only while it is in the list: else the arrows would lead from other commands to where nothing is.
struct OutOfSight<'o> {
    operation: &'o mut dyn Operation,
    /// How far it is from where the arrows look for it. Without this they do not find it.
    stops: Option<Vector>,
}

impl Operation for OutOfSight<'_> {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if let Some(moved) = self.stops {
            self.operation.focusable(id, bounds + moved, state);
        }
    }

    fn custom(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn std::any::Any) {
        if state.is::<access::Node>() {
            self.operation.custom(id, bounds, state);
        } else if let Some(moved) = self.stops {
            self.operation.custom(id, bounds + moved, state);
        }
    }
}

impl<T, Message, R> Gallery<'_, T, Message, R>
where
    T: Clone,
    Message: Clone,
    R: Renderer<Font = Font>,
{
    fn is_seen(&self, row: usize) -> bool {
        (self.first..self.first + ROWS).contains(&row)
    }

    fn last(&self) -> usize {
        self.rows.len().saturating_sub(ROWS)
    }

    /// Where it stands after all that came since it was laid out.
    fn now(&self) -> usize {
        self.scrolled.get().min(self.last())
    }

    /// Scrolls to this row. Says whether that is another one.
    fn scroll<Any>(&self, to: usize, shell: &mut Shell<'_, Any>) -> bool {
        let to = to.min(self.last());
        let moves = to != self.now();
        if moves {
            self.scrolled.set(to);
            shell.invalidate_layout();
            shell.request_redraw();
        }
        moves
    }

    /// Scrolls by so much. Less than a row waits for more.
    fn scroll_by<Any>(&self, state: &mut State, by: f32, shell: &mut Shell<'_, Any>) -> bool {
        let all = state.rest + by;
        if !all.is_finite() {
            return false;
        }
        let rows = (all / self.button.height).trunc();
        state.rest = all - rows * self.button.height;
        let to = self.now().saturating_add_signed(rows as isize);
        let moves = self.scroll(to, shell);
        if self.now() == 0 && all < 0.0 || self.now() == self.last() && all > 0.0 {
            // At its end nothing waits.
            state.rest = 0.0;
        }
        moves
    }

    /// The row that can be used and is nearest to this one.
    fn nearest(&self, row: usize) -> Option<usize> {
        let rows = (0..self.rows.len()).filter(|row| self.enabled[*row]);
        rows.min_by_key(|one| one.abs_diff(row))
    }

    /// Gives the keyboard to a row. The next frame brings it into sight.
    fn lead(&mut self, to: usize, trees: &mut [Tree], layout: Layout<'_>, renderer: &R) {
        let (rows, turns) = trees.split_at_mut(self.rows.len());
        let mut places = layout.children();
        for (number, (row, tree)) in self.rows.iter_mut().zip(rows).enumerate() {
            let Some(layout) = places.next() else { return };
            let mut give = Give(number == to);
            row.as_widget_mut()
                .operate(tree, layout, renderer, &mut give);
        }
        for ((turn, tree), layout) in self.turns.iter_mut().zip(turns).zip(places) {
            turn.as_widget_mut()
                .operate(tree, layout, renderer, &mut Give(false));
        }
    }

    fn list(&self, layout: Layout<'_>) -> Rectangle {
        Rectangle::new(layout.position(), self.list)
    }
}

impl<T, Message, R> Widget<Act<T, Message>, Theme, R> for Gallery<'_, T, Message, R>
where
    T: Clone,
    Message: Clone,
    R: Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            names: self.names.clone(),
            ..State::default()
        })
    }

    /// First the rows, then the buttons.
    fn children(&self) -> Vec<Tree> {
        let rows = self.rows.iter().map(Tree::new);
        rows.chain(self.turns.iter().map(Tree::new)).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let names = &mut tree.state.downcast_mut::<State>().names;
        let turns = tree.children.split_off(names.len());
        let old = std::mem::replace(names, self.names.clone());
        follow(&mut tree.children, old, &self.names, &self.rows);
        for (mut own, turn) in turns.into_iter().zip(&self.turns) {
            own.diff(turn);
            tree.children.push(own);
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, _: &Limits) -> Node {
        let small = self.button.height;
        // Between its edges the last row has a little less. In the look of `rcubes` the edge lies over the
        // rows, so that each can be hit as well as the others.
        let edge = if self.usual { 0.0 } else { EDGE };
        let width = self.list.width - 2.0 * EDGE;
        let mut trees = tree.children.iter_mut();
        let mut nodes = Vec::with_capacity(self.rows.len() + 2);
        for (number, (row, tree)) in self.rows.iter_mut().zip(&mut trees).enumerate() {
            let y = edge + (number as f32 - self.first as f32) * small;
            let height = if number + 1 == self.first + ROWS {
                small - 2.0 * edge
            } else {
                small
            };
            let limits = Limits::new(Size::ZERO, Size::new(width, height));
            let node = row.as_widget_mut().layout(tree, renderer, &limits);
            nodes.push(node.move_to(Point::new(EDGE, y)));
        }
        for (number, (turn, tree)) in self.turns.iter_mut().zip(trees).enumerate() {
            let limits = Limits::new(Size::ZERO, self.button);
            let node = turn.as_widget_mut().layout(tree, renderer, &limits);
            let x = self.list.width + BESIDE;
            nodes.push(node.move_to(Point::new(x, number as f32 * small)));
        }
        let width = self.list.width + BESIDE + self.button.width;
        Node::with_children(Size::new(width, self.list.height), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let list = self.list(layout);
        let info = Info::new(Role::List, self.label.clone());
        access::report(operation, None, list, &info, false);
        let stops = tree.state.downcast_ref::<State>().focused.is_some();
        let sight = self.first..self.first + ROWS;
        let small = self.button.height;
        // The next one that can be used follows at once, or a command below the list would be nearer.
        let skipped = |number: usize| {
            let (between, way) = if number < sight.start {
                (number + 1..sight.start, 1.0)
            } else {
                (sight.end..number, -1.0)
            };
            let rows = between.filter(|row| !self.enabled[*row]).count();
            Vector::new(0.0, way * rows as f32 * small)
        };
        let (rows, turns) = tree.children.split_at_mut(self.rows.len());
        let mut places = layout.children();
        let rows = self.rows.iter_mut().zip(rows).zip(&mut places);
        for (number, ((row, tree), layout)) in rows.enumerate() {
            let row = row.as_widget_mut();
            if sight.contains(&number) {
                row.operate(tree, layout, renderer, operation);
            } else {
                let stops = stops.then(|| skipped(number));
                let mut operation = OutOfSight { operation, stops };
                row.operate(tree, layout, renderer, &mut operation);
            }
        }
        for ((turn, tree), layout) in self.turns.iter_mut().zip(turns).zip(places) {
            let turn = turn.as_widget_mut();
            turn.operate(tree, layout, renderer, operation);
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
        shell: &mut Shell<'_, Act<T, Message>>,
        viewport: &Rectangle,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        let count = self.rows.len();
        let state = tree.state.downcast_mut::<State>();
        let mut lost = None;
        match *event {
            Event::Window(window::Event::RedrawRequested(_)) => {
                let mut rows = tree.children[..count].iter();
                let focused = rows.position(focus::holds_focus);
                // Only when it comes there: the wheel may lead away from it.
                if focused != state.focused {
                    state.focused = focused;
                    if let Some(row) = focused {
                        let from = (row + 1).saturating_sub(ROWS);
                        self.scroll(self.now().clamp(from, row), shell);
                    }
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta })
                if cursor.is_over(layout.bounds()) =>
            {
                let by = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => -y * self.button.height,
                    mouse::ScrollDelta::Pixels { y, .. } => -y,
                };
                if self.scroll_by(state, by, shell) {
                    shell.capture_event();
                    return;
                }
            }
            Event::Touch(touch::Event::FingerPressed { position, .. }) => {
                let is_over = self.last() > 0 && cursor.is_over(self.list(layout));
                state.rest = 0.0;
                state.finger = is_over.then_some(Finger {
                    from: position.y,
                    last: position.y,
                    scrolls: false,
                });
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) => {
                if let Some(finger) = &mut state.finger {
                    if !finger.scrolls && (position.y - finger.from).abs() >= FAR {
                        finger.scrolls = true;
                        // What it lies on is not pressed.
                        lost = Some(Event::Touch(touch::Event::FingerLost { id, position }));
                    }
                    let by = finger.last - position.y;
                    if finger.scrolls {
                        finger.last = position.y;
                        self.scroll_by(state, by, shell);
                        shell.capture_event();
                        if lost.is_none() {
                            return;
                        }
                    }
                }
            }
            Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
                if state.finger.take().is_some_and(|finger| finger.scrolls) =>
            {
                shell.capture_event();
                return;
            }
            Event::Window(window::Event::Unfocused) => state.finger = None,
            _ => {}
        }
        let event = lost.as_ref().unwrap_or(event);
        let sight = self.first..self.first + ROWS;
        let (rows, turns) = tree.children.split_at_mut(count);
        let mut places = layout.children();
        let parts = self.rows.iter_mut().zip(&mut *rows).zip(&mut places);
        for (number, ((row, tree), layout)) in parts.enumerate() {
            let cursor = if sight.contains(&number) {
                cursor
            } else {
                mouse::Cursor::Unavailable
            };
            row.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let mut turned = None;
        let parts = self.turns.iter_mut().zip(&mut *turns).zip(places);
        let run = |shell: &mut Shell<'_, Act<(), bool>>| {
            for ((turn, tree), layout) in parts {
                turn.as_widget_mut().update(
                    tree, event, layout, cursor, renderer, clipboard, shell, viewport,
                );
            }
        };
        relay(shell, run, |act, _| {
            if let Act::Keep(down) = act {
                turned = Some(down);
            }
        });
        let mut to = None;
        if let Some(down) = turned {
            let next = self.now().saturating_add_signed(if down { 1 } else { -1 });
            self.scroll(next, shell);
            let is_end = self.now() == if down { self.last() } else { 0 };
            // The button can do no more, and the keyboard must not be lost with it.
            if is_end && focus::holds_focus(&turns[usize::from(down)]) {
                to = self.nearest(if down { count - 1 } else { 0 });
            }
        } else if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(key),
            modifiers,
            ..
        }) = event
            && modifiers.is_empty()
            && !shell.is_event_captured()
            && let Some(row) = rows.iter().position(focus::holds_focus)
        {
            let wanted = match key {
                Named::PageUp => Some(row.saturating_sub(ROWS)),
                Named::PageDown => Some(row + ROWS),
                Named::Home => Some(0),
                Named::End => Some(count),
                _ => None,
            };
            to = wanted.and_then(|row| self.nearest(row));
            if to.is_some() {
                shell.capture_event();
            }
        }
        if let Some(to) = to {
            self.lead(to, &mut tree.children, layout, renderer);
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
        let (rows, turns) = tree.children.split_at(self.rows.len());
        let mut places = layout.children();
        let rows = self.rows.iter().zip(rows).zip(&mut places).enumerate();
        let rows = rows.filter(|(number, _)| self.is_seen(*number));
        let rows = rows.map(|(_, ((row, tree), layout))| {
            let row = row.as_widget();
            row.mouse_interaction(tree, layout, cursor, viewport, renderer)
        });
        let rows = rows.max().unwrap_or_default();
        let turns = self.turns.iter().zip(turns).zip(places);
        let turns = turns.map(|((turn, tree), layout)| {
            let turn = turn.as_widget();
            turn.mouse_interaction(tree, layout, cursor, viewport, renderer)
        });
        turns.max().unwrap_or_default().max(rows)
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
        let list = self.list(layout);
        let ground = self.paint.style(theme, ()).gallery;
        paint::card(renderer, list, &ground);
        let (rows, turns) = tree.children.split_at(self.rows.len());
        let mut places = layout.children();
        let rows = self.rows.iter().zip(rows).zip(&mut places).enumerate();
        for (number, ((row, tree), layout)) in rows {
            if self.is_seen(number) {
                let row = row.as_widget();
                row.draw(tree, renderer, theme, style, layout, cursor, viewport);
            }
        }
        if self.usual {
            let edge = renderer::Quad {
                bounds: list,
                border: ground.border,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(edge, Color::TRANSPARENT);
        }
        for ((turn, tree), layout) in self.turns.iter().zip(turns).zip(places) {
            let turn = turn.as_widget();
            turn.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Act<T, Message>, Theme, R>> {
        let sight = self.first..self.first + ROWS;
        let (rows, turns) = tree.children.split_at_mut(self.rows.len());
        let mut places = layout.children();
        let rows = self.rows.iter_mut().zip(rows).zip(&mut places).enumerate();
        let rows = rows.filter(|(number, _)| sight.contains(number));
        let rows = rows.filter_map(|(_, ((row, tree), layout))| {
            let row = row.as_widget_mut();
            row.overlay(tree, layout, renderer, viewport, moved)
        });
        let mut above: Vec<_> = rows.collect();
        for ((turn, tree), layout) in self.turns.iter_mut().zip(turns).zip(places) {
            let turn = turn.as_widget_mut();
            if let Some(hint) = turn.overlay(tree, layout, renderer, viewport, moved) {
                // A hint says nothing to the program.
                let hint = Above {
                    above: hint,
                    say: Rc::new(|_, _| {}),
                };
                above.push(overlay::Element::new(Box::new(hint)));
            }
        }
        (!above.is_empty()).then(|| overlay::Group::with_children(above).overlay())
    }
}

impl<'a, T, Message, R> From<Gallery<'a, T, Message, R>> for Made<'a, T, Message, R>
where
    T: Clone + 'a,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(gallery: Gallery<'a, T, Message, R>) -> Self {
        Self::new(gallery)
    }
}
