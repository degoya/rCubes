//! A dock as iced sees it.

use iced_core::layout::{Limits, Node};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event as Input, Layout, Length, Padding, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, mouse, overlay, renderer, window,
};
use iced_widget::{container, space};

use super::{Column, Dock, Event, Side, Wide, fit};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::focus::{Edge, has_focus};
use crate::look::{self, DockStatus};
use crate::split::{At, Split, is_moving};

/// The parts from the left to the right: a column, its border, the main part, a border, a column.
const PARTS: usize = 5;
const MAIN: usize = 2;
const COLUMNS: [usize; 2] = [0, 4];
const BORDERS: [usize; 2] = [1, 3];
const SIDES: [Side; 2] = [Side::Left, Side::Right];

type Parts<'a, Message, R> = [Option<Element<'a, Message, R>>; PARTS];

struct Docked<'a, Message, R> {
    parts: Parts<'a, Message, R>,
    labels: [String; 2],
    active: [bool; 2],
    on_end: [Option<Message>; 2],
    wanted: [Option<Wide>; 2],
    least: f32,
    first: Side,
    on_event: Option<Box<dyn Fn(Event) -> Message + 'a>>,
    look: look::Dock,
}

struct State<Message> {
    /// The parts that stand since the last layout. The others have no state, no place and no events.
    stands: [bool; PARTS],
    /// The names of the columns while they stand, for the window.
    ids: [Option<Id>; 2],
    /// Whether something opened from a column has the focus. The window says so.
    holds: [bool; 2],
    focus: Option<Side>,
    /// What the program knows.
    told: ([bool; 2], Option<Side>),
    /// The ends of the moves of now, and those that are due because their column went.
    on_end: [Option<Message>; 2],
    due: Vec<Message>,
}

impl<Message> State<Message> {
    /// This part is no longer there. It begins anew when it comes back. What it held would else miss
    /// that it is let go.
    fn drop(&mut self, at: usize, child: &mut Tree) {
        if let Some(side) = BORDERS.iter().position(|border| *border == at)
            && is_moving(child)
        {
            self.due.extend(self.on_end[side].take());
        }
        if let Some(side) = COLUMNS.iter().position(|column| *column == at) {
            self.ids[side] = None;
            self.holds[side] = false;
        }
        self.stands[at] = false;
        *child = Tree::empty();
    }
}

/// The parts that stand, with their numbers.
fn standing<'p, 'a, Message, R>(
    parts: &'p mut Parts<'a, Message, R>,
    stands: [bool; PARTS],
    trees: &'p mut [Tree],
    layout: Layout<'p>,
) -> impl Iterator<
    Item = (
        usize,
        &'p mut Element<'a, Message, R>,
        &'p mut Tree,
        Layout<'p>,
    ),
> {
    let all = parts.iter_mut().zip(trees).zip(layout.children());
    all.enumerate()
        .filter(move |(at, _)| stands[*at])
        .filter_map(|(at, ((part, tree), place))| Some((at, part.as_mut()?, tree, place)))
}

fn is_column(at: usize) -> bool {
    COLUMNS.contains(&at)
}

/// The content of a part. That of a column lies inside of its card.
fn content(at: usize, place: Layout<'_>) -> Layout<'_> {
    let inside = is_column(at).then(|| place.children().next()).flatten();
    inside.unwrap_or(place)
}

/// What of a part may be seen: that of a column only inside of its card.
fn clip(at: usize, place: Layout<'_>, inset: f32, viewport: &Rectangle) -> Rectangle {
    if !is_column(at) {
        return *viewport;
    }
    let card = place.bounds();
    let inside = (card.width.min(card.height) > 2.0 * inset).then(|| card.shrink(inset));
    let seen = inside.and_then(|inside| inside.intersection(viewport));
    seen.unwrap_or_default()
}

/// The pointer for a part: that of a column only where its content is drawn.
fn pointer(at: usize, clip: &Rectangle, cursor: mouse::Cursor) -> mouse::Cursor {
    if is_column(at) && !cursor.land().is_over(*clip) {
        // As in a scrollable of iced: what is dragged goes on outside.
        cursor.levitate()
    } else {
        cursor
    }
}

impl<Message, R> Widget<Message, Theme, R> for Docked<'_, Message, R>
where
    Message: Clone + 'static,
    R: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Message>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            stands: [false; PARTS],
            ids: [None, None],
            holds: [false; 2],
            focus: None,
            told: ([false; 2], None),
            on_end: self.on_end.clone(),
            due: Vec::new(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        // Which columns stand only the layout knows.
        (0..PARTS).map(|_| Tree::empty()).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State<Message>>();
        for (at, (part, child)) in self.parts.iter().zip(&mut tree.children).enumerate() {
            match part {
                Some(part) if state.stands[at] => child.diff(part),
                _ => state.drop(at, child),
            }
        }
        // Only now: the end of a move is that of the view in which it was made.
        state.on_end.clone_from(&self.on_end);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let size = limits.resolve(Length::Fill, Length::Fill, Size::ZERO);
        let gap = self.look.gap;
        let [left, right] = fit(size.width, (self.least, gap), self.wanted, self.first);
        let begin = left.map_or(0.0, |left| left + gap);
        let end = size.width - right.map_or(0.0, |right| right + gap);
        let place = |from: f32, to: f32| {
            let width = (to - from).max(0.0);
            Rectangle::new(Point::new(from, 0.0), Size::new(width, size.height))
        };
        let places = [
            left.map(|left| place(0.0, left)),
            // A border knows the column and the main part, so it lies over both.
            left.map(|_| place(0.0, end)),
            Some(place(begin, end)),
            right.map(|_| place(begin, size.width)),
            right.map(|right| place(size.width - right, size.width)),
        ];
        let state = tree.state.downcast_mut::<State<Message>>();
        let mut nodes = Vec::with_capacity(PARTS);
        for (at, place) in places.into_iter().enumerate() {
            let child = &mut tree.children[at];
            let (Some(part), Some(place)) = (&mut self.parts[at], place) else {
                state.drop(at, child);
                nodes.push(Node::default());
                continue;
            };
            if !std::mem::replace(&mut state.stands[at], true) {
                *child = Tree::new(&*part);
                if let Some(side) = COLUMNS.iter().position(|column| *column == at) {
                    state.ids[side] = Some(Id::unique());
                }
            }
            let padding = if is_column(at) {
                self.look.padding
            } else {
                Padding::ZERO
            };
            let inside = place.shrink(padding);
            let inside = Size::new(inside.width.max(0.0), inside.height.max(0.0));
            let limits = Limits::new(Size::ZERO, inside);
            let node = part.as_widget_mut().layout(child, renderer, &limits);
            let node = if is_column(at) {
                let node = node.move_to(Point::new(padding.left, padding.top));
                Node::with_children(place.size(), vec![node])
            } else {
                node
            };
            nodes.push(node.move_to(place.position()));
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
        let state = tree.state.downcast_mut::<State<Message>>();
        let stands = state.stands;
        let labels = &self.labels;
        for (at, part, child, place) in
            standing(&mut self.parts, stands, &mut tree.children, layout)
        {
            let bounds = place.bounds();
            if let Some(side) = COLUMNS.iter().position(|column| *column == at) {
                let info = Info::new(Role::Region, labels[side].clone());
                access::report(operation, None, bounds, &info, false);
            }
            // The column that it is or that it borders.
            let side = (at != MAIN).then_some(usize::from(at > MAIN));
            let id = side.and_then(|side| state.ids[side].as_ref());
            let mut begin = side.map_or(Edge::Main(true), |side| Edge::Docked {
                holds: state.holds[side],
            });
            operation.custom(id, bounds, &mut begin);
            if let (Some(side), Edge::Docked { holds }) = (side, begin) {
                state.holds[side] = holds;
            }
            operation.traverse(&mut |operation| {
                let part = part.as_widget_mut();
                part.operate(child, content(at, place), renderer, operation);
            });
            let mut end = side.map_or(Edge::Main(false), |_| Edge::Undocked);
            operation.custom(id, bounds, &mut end);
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
        let state = tree.state.downcast_mut::<State<Message>>();
        let stands = state.stands;
        let mut cursor = cursor;
        // The borders first: what they take of the pointer is not that of the parts. The one that is
        // held comes before the other. It has the pointer wherever that is.
        let mut borders: Vec<_> = standing(&mut self.parts, stands, &mut tree.children, layout)
            .filter(|(at, ..)| BORDERS.contains(at))
            .collect();
        borders.sort_by_key(|(_, part, child, place)| {
            let away = mouse::Cursor::Unavailable;
            let border = part.as_widget();
            let held = border.mouse_interaction(child, *place, away, viewport, renderer);
            held == mouse::Interaction::None
        });
        for (_, part, child, place) in borders {
            let border = part.as_widget_mut();
            border.update(
                child, event, place, cursor, renderer, clipboard, shell, viewport,
            );
            let taken = border.mouse_interaction(child, place, cursor, viewport, renderer);
            if taken != mouse::Interaction::None {
                cursor = mouse::Cursor::Unavailable;
            }
        }
        let clips: Vec<_> = layout
            .children()
            .enumerate()
            .map(|(at, place)| clip(at, place, self.look.inset, viewport))
            .collect();
        for (at, part, child, place) in
            standing(&mut self.parts, stands, &mut tree.children, layout)
        {
            if BORDERS.contains(&at) {
                continue;
            }
            let part = part.as_widget_mut();
            part.update(
                child,
                event,
                content(at, place),
                pointer(at, &clips[at], cursor),
                renderer,
                clipboard,
                shell,
                &clips[at],
            );
        }
        // The window moves the focus after its content saw an event, and draws then.
        if !matches!(event, Input::Window(window::Event::RedrawRequested(_))) {
            return;
        }
        for on_end in state.due.drain(..) {
            shell.publish(on_end);
        }
        // What a column opened counts only while nothing in here has the focus itself.
        let held = state.holds.iter().position(|holds| *holds);
        let mut focus = held.map(|side| SIDES[side]);
        for (at, part, child, place) in
            standing(&mut self.parts, stands, &mut tree.children, layout)
        {
            if let Some(side) = COLUMNS.iter().position(|column| *column == at)
                && has_focus(part, child, content(at, place), renderer)
            {
                focus = Some(SIDES[side]);
            }
        }
        state.focus = focus;
        let columns = COLUMNS.map(|at| stands[at]);
        let told = std::mem::replace(&mut state.told, (columns, focus));
        if let Some(on_event) = &self.on_event {
            let [left, right] = columns;
            if told.0 != columns {
                shell.publish(on_event(Event::Shown { left, right }));
            }
            if told.1 != focus {
                shell.publish(on_event(Event::Focus(focus)));
            }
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
        let of = |at: usize, place| {
            let part = self.parts[at].as_ref()?.as_widget();
            let clip = clip(at, place, self.look.inset, viewport);
            let place = content(at, place);
            let cursor = pointer(at, &clip, cursor);
            Some(part.mouse_interaction(&tree.children[at], place, cursor, &clip, renderer))
        };
        let stands = tree.state.downcast_ref::<State<Message>>().stands;
        let parts = || layout.children().enumerate().filter(|(at, _)| stands[*at]);
        let borders = parts().filter(|(at, _)| BORDERS.contains(at));
        let border = borders.filter_map(|(at, place)| of(at, place)).max();
        let taken = border.filter(|border| *border != mouse::Interaction::None);
        taken.unwrap_or_else(|| {
            let others = parts().filter(|(at, _)| !BORDERS.contains(at));
            let others = others.filter_map(|(at, place)| of(at, place));
            others.max().unwrap_or_default()
        })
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
        let state = tree.state.downcast_ref::<State<Message>>();
        let places: Vec<_> = layout.children().collect();
        // The columns after the main part, or it would lie over their shadow.
        for at in [MAIN, COLUMNS[0], COLUMNS[1], BORDERS[0], BORDERS[1]] {
            let (Some(part), true) = (&self.parts[at], state.stands[at]) else {
                continue;
            };
            let (part, child, place) = (part.as_widget(), &tree.children[at], places[at]);
            let Some(side) = COLUMNS.iter().position(|column| *column == at) else {
                part.draw(child, renderer, theme, style, place, cursor, viewport);
                continue;
            };
            let status = DockStatus {
                side: SIDES[side],
                focused: self.active[side] || state.focus == Some(SIDES[side]),
            };
            let card = self.look.paint.style(theme, status);
            container::draw_background(renderer, &card, place.bounds());
            let style = renderer::Style {
                text_color: card.text_color.unwrap_or(style.text_color),
            };
            let clip = clip(at, place, self.look.inset, viewport);
            if clip.width > 0.0 && clip.height > 0.0 {
                renderer.with_layer(clip, |renderer| {
                    let place = content(at, place);
                    let cursor = pointer(at, &clip, cursor);
                    part.draw(child, renderer, theme, &style, place, cursor, &clip);
                });
            }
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
        let stands = tree.state.downcast_ref::<State<Message>>().stands;
        let parts = standing(&mut self.parts, stands, &mut tree.children, layout);
        let above = parts.filter_map(|(at, part, child, place)| {
            let place = content(at, place);
            let part = part.as_widget_mut();
            part.overlay(child, place, renderer, viewport, moved)
        });
        let above: Vec<_> = above.collect();
        (!above.is_empty()).then(|| overlay::Group::with_children(above).overlay())
    }
}

/// A border is that of a [`Split`] without parts, which lies over the column and the main part.
fn border<'a, Message, R>(
    column: &mut Column<'a, Message, R>,
    side: Side,
    least: f32,
    look: look::Split,
) -> Option<Element<'a, Message, R>>
where
    Message: Clone + 'a,
    R: iced_core::Renderer + 'a,
{
    let (wide, movable) = (column.wide(), column.movable.take()?);
    let (label, on_width) = (movable.label, movable.on_width);
    let most = movable.range.end().max(wide.least);
    let at = |width| match side {
        Side::Left => At::First(width),
        Side::Right => At::Second(width),
    };
    let nothing = || space().width(Length::Fill).height(Length::Fill);
    let split = Split::new(label, nothing(), nothing(), at(wide.width), move |at| {
        on_width(at.value())
    });
    let split = match side {
        Side::Left => split.least(wide.least, least).most(most, f32::INFINITY),
        Side::Right => split.least(least, wide.least).most(f32::INFINITY, most),
    };
    let split = match column.usual {
        Some(width) => split.usual(at(width.min(most).max(wide.least))),
        None => split,
    };
    let split = match &column.on_end {
        Some(message) => split.on_end(message.clone()),
        None => split,
    };
    Some(split.look(look).into())
}

impl<'a, Message, R> From<Dock<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'static,
    R: iced_core::Renderer + 'a,
{
    fn from(dock: Dock<'a, Message, R>) -> Self {
        let Dock {
            main,
            least,
            columns: [mut left, mut right],
            first,
            on_event,
            look,
        } = dock;
        let wanted = [&left, &right].map(|column| column.as_ref().map(Column::wide));
        let line = look.border.clone().gap(look.gap);
        let borders = [(&mut left, Side::Left), (&mut right, Side::Right)];
        let [before, after] =
            borders.map(|(column, side)| border(column.as_mut()?, side, least, line.clone()));
        let label = |column: &Option<Column<'a, Message, R>>| {
            let label = column.as_ref().map(|column| column.label.clone());
            label.unwrap_or_default()
        };
        let active = [&left, &right].map(|column| column.as_ref().is_some_and(|it| it.active));
        let on_end = [&mut left, &mut right].map(|column| column.as_mut()?.on_end.take());
        Self::new(Docked {
            active,
            on_end,
            labels: [label(&left), label(&right)],
            parts: [
                left.map(|column| column.content),
                before,
                Some(main),
                after,
                right.map(|column| column.content),
            ],
            wanted,
            least,
            first,
            on_event,
            look,
        })
    }
}
