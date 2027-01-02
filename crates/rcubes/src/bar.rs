//! Buttons in a line that is one stop for Tab. Those without room go behind the last button.
//!
//! What has room is known only when it is laid out, so the parts are made then. Each keeps its state
//! under its name.

mod goal;

use std::cell::Cell;
use std::rc::Rc;

use iced_core::layout::{Limits, Node};
use iced_core::text::Renderer;
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget,
    mouse, overlay, renderer, touch, window,
};

use crate::Element;
use crate::access::{self, Info, Role};
use crate::float::Item;
use crate::focus::{self, Edge};
use crate::layout::follow;
use crate::relay::{Above, relay};

pub(crate) use goal::{Goal, Held};

/// What a part says.
#[derive(Debug, Clone)]
pub(crate) enum Act<Message> {
    Say(Message),
    /// The menu of the part with this name opens.
    Open(u64),
    Close,
}

pub(crate) type Face<'a, Message, R> = Element<'a, Act<Message>, R>;
pub(crate) type Items<Message> = Vec<Item<Act<Message>>>;

/// How a part is to be made now.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Now {
    /// Its menu is open.
    pub open: bool,
    /// The menu about it is open, which has the name [`about`] gives.
    pub about: bool,
    /// Something is held over it that it takes.
    pub aimed: bool,
    /// How long it is at least.
    pub least: f32,
}

/// One part of the line.
pub(crate) struct One<'a, Message, R> {
    pub name: u64,
    /// It only separates others.
    pub is_line: bool,
    pub enabled: bool,
    pub on: bool,
    /// The program has the keyboard, and it is here.
    pub lit: bool,
    /// What to say when the pointer comes and when it goes.
    pub hover: Option<(Message, Message)>,
    /// What its dot means.
    pub dot: Option<String>,
    pub make: Box<dyn Fn(Now) -> Face<'a, Message, R> + 'a>,
    /// What it is in the menu of the last button.
    pub items: Box<dyn Fn() -> Items<Message> + 'a>,
    /// It takes what is dragged onto it.
    pub goal: Option<Goal<Message>>,
}

/// What the last button hides.
pub(crate) struct Behind<Message> {
    /// All of it, while it is open.
    pub items: Option<Items<Message>>,
    /// Something of it is on.
    pub on: bool,
    /// The program has the keyboard on something of it.
    pub lit: bool,
    /// What the dots there mean.
    pub dot: Option<String>,
    /// So long is the button at least.
    pub least: f32,
    /// The places of it among all parts.
    pub places: Rc<[usize]>,
}

/// What the menu of the last button does, for a program that leads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Does {
    /// These have no room, by their place among all.
    Hides(Vec<usize>),
    Open(bool),
}

/// The program says whether the menu of the last button is open.
pub(crate) struct Led<'a, Message> {
    pub open: bool,
    pub say: Box<dyn Fn(Does) -> Message + 'a>,
}

/// The last button.
type More<'a, Message, R> = Box<dyn Fn(Behind<Message>) -> Face<'a, Message, R> + 'a>;

pub(crate) struct Line<'a, Message, R> {
    pub label: String,
    pub ones: Vec<One<'a, Message, R>>,
    /// So many of them stand at the far end and stay for longest.
    pub apart: usize,
    pub more: More<'a, Message, R>,
    pub upright: bool,
    pub spacing: f32,
    /// The same between those at the far end.
    pub apart_spacing: f32,
    /// They share all the room there is.
    pub fills: bool,
    /// Something is on its way.
    pub held: Option<Held<Message>>,
    pub led: Option<Led<'a, Message>>,
    /// One for each, and the last button behind them.
    parts: Vec<Face<'a, Message, R>>,
}

/// The name of the last button.
pub(crate) fn more_name() -> u64 {
    focus::key("more of a bar")
}

/// The name of the menu about the part with this name, beside the one that it opens itself.
pub(crate) fn about(name: u64) -> u64 {
    focus::key(("about", name))
}

/// Names for parts with these labels. Several with one label are told apart by their order.
pub(crate) fn names<'l>(labels: impl IntoIterator<Item = &'l str>) -> Vec<u64> {
    let mut seen: Vec<&str> = Vec::new();
    let mut names = Vec::new();
    for label in labels {
        let nth = seen.iter().filter(|one| **one == label).count();
        seen.push(label);
        names.push(focus::key((label, nth)));
    }
    names
}

#[derive(Default)]
struct Kept {
    names: Vec<u64>,
    /// Whose menu is open.
    open: Cell<Option<u64>>,
    /// The places among the parts of what shows, in the order of the arrows.
    shown: Vec<usize>,
    way: goal::Way,
    /// The part that the pointer is on, if that wants to say so.
    over: Cell<Option<u64>>,
    /// The places of what has no room, and what the program was told of that.
    out: Rc<[usize]>,
    told: Option<Vec<usize>>,
    /// The program knows that the menu it wants open has nothing to show.
    told_closed: bool,
}

/// So many of the first ones have room, each as long as `lengths` says, with `spacing` between them: all
/// when they fit. Else as many as leave room for the button behind them, which is `more` long. None of them
/// is left out for a later one that is shorter.
pub(crate) fn room_for(lengths: &[f32], more: f32, spacing: f32, room: f32) -> usize {
    // Half a dot, so that rounding does not send away one that just fits.
    let room = room + 0.5;
    if joined(lengths, spacing) <= room {
        return lengths.len();
    }
    let mut end = more;
    lengths
        .iter()
        .take_while(|length| {
            end += **length + spacing;
            end <= room
        })
        .count()
}

/// How long all of them are together.
fn joined(lengths: &[f32], spacing: f32) -> f32 {
    lengths.iter().sum::<f32>() + spacing * lengths.len().saturating_sub(1) as f32
}

/// How many of the first ones show, and whether those at the far end do.
fn fit(
    lengths: &[f32],
    apart: usize,
    more: f32,
    (spacing, apart_spacing): (f32, f32),
    room: f32,
) -> (usize, bool) {
    let first = lengths.len() - apart;
    // As if the first of those at the far end took what lies between them less or more.
    let room = room + (spacing - apart_spacing) * apart.saturating_sub(1) as f32;
    let shown = room_for(lengths, more, spacing, room);
    if shown == lengths.len() {
        return (first, true);
    }
    if apart > 0 {
        let left = room - joined(&lengths[first..], spacing) - spacing;
        if left + 0.5 >= more {
            return (room_for(&lengths[..first], more, spacing, left), true);
        }
    }
    (shown.min(first), false)
}

/// Gives the keyboard to the first that takes it, or takes it from all.
struct Hand(bool);

impl Operation for Hand {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        if std::mem::take(&mut self.0) {
            state.focus();
        } else {
            state.unfocus();
        }
    }
}

impl<'a, Message, R> Line<'a, Message, R> {
    pub fn new(
        label: String,
        ones: Vec<One<'a, Message, R>>,
        apart: usize,
        more: More<'a, Message, R>,
        (upright, spacing): (bool, f32),
    ) -> Self {
        Self {
            label,
            ones,
            apart,
            more,
            upright,
            spacing,
            apart_spacing: spacing,
            fills: false,
            held: None,
            led: None,
            parts: Vec::new(),
        }
    }

    fn along(&self, size: Size) -> f32 {
        if self.upright {
            size.height
        } else {
            size.width
        }
    }

    fn across(&self, size: Size) -> f32 {
        if self.upright {
            size.width
        } else {
            size.height
        }
    }
}

impl<Message: Clone, R> Line<'_, Message, R> {
    /// Says when the pointer or a finger comes over a part and when it leaves it.
    fn hover(
        &self,
        kept: &Kept,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        let to = match event {
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerPressed { .. } | touch::Event::FingerMoved { .. }) =>
            {
                let mut shown = kept.shown.iter().filter(|at| **at < self.ones.len());
                let at = shown.find(|at| cursor.is_over(layout.child(**at).bounds()));
                let one = at.map(|at| &self.ones[*at]);
                one.filter(|one| one.hover.is_some()).map(|one| one.name)
            }
            // A finger that is gone is nowhere.
            Event::Mouse(mouse::Event::CursorLeft)
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                None
            }
            _ => return,
        };
        let from = kept.over.replace(to);
        if from == to {
            return;
        }
        let says = |name: Option<u64>| {
            let one = self.ones.iter().find(|one| Some(one.name) == name)?;
            one.hover.clone()
        };
        if let Some((_, left)) = says(from) {
            shell.publish(left);
        }
        if let Some((over, _)) = says(to) {
            shell.publish(over);
        }
    }
}

impl<Message, R> Line<'_, Message, R> {
    /// Tells a program that leads the last menu what is in it, when that is not what it knows.
    fn tell(&self, kept: &mut Kept, shell: &mut Shell<'_, Message>) {
        let Some(led) = &self.led else {
            return;
        };
        // Also at first when it hides nothing: the program may remember what an earlier bar said.
        if kept.told.as_deref() != Some(&kept.out[..]) {
            kept.told = Some(kept.out.to_vec());
            shell.publish((led.say)(Does::Hides(kept.out.to_vec())));
        }
        let is_empty = led.open && kept.out.is_empty();
        if is_empty && !kept.told_closed {
            shell.publish((led.say)(Does::Open(false)));
        }
        kept.told_closed = is_empty;
    }
}

/// Whether the menu with this name is one of the part with that name.
fn belongs(open: u64, name: u64) -> bool {
    open == name || open == about(name)
}

/// What a part said, for the program or for the line itself.
fn hear<Message>(
    open: &Cell<Option<u64>>,
    led: Option<&Led<'_, Message>>,
    act: Act<Message>,
    shell: &mut Shell<'_, Message>,
) {
    let now = match act {
        Act::Say(message) => {
            shell.publish(message);
            return;
        }
        Act::Open(name) => Some(name),
        Act::Close => None,
    };
    if let Some(led) = led
        && (now == Some(more_name()) || open.get() == Some(more_name()))
    {
        shell.publish((led.say)(Does::Open(now.is_some())));
        return;
    }
    if open.replace(now) != now {
        shell.invalidate_layout();
        shell.request_redraw();
    }
}

impl<'a, Message, R> Widget<Message, Theme, R> for Line<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept::default())
    }

    /// The parts follow when they are laid out.
    fn diff(&self, _: &mut Tree) {}

    fn size(&self) -> Size<Length> {
        let along = if self.apart > 0 {
            Length::Fill
        } else {
            Length::Shrink
        };
        if self.upright {
            Size::new(Length::Shrink, along)
        } else {
            Size::new(along, Length::Shrink)
        }
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let kept = tree.state.downcast_mut::<Kept>();
        let trees = &mut tree.children;
        let count = self.ones.len();
        let first = count - self.apart;
        if let Some(led) = &self.led {
            let other = kept.open.get().filter(|open| *open != more_name());
            kept.open
                .set(if led.open { Some(more_name()) } else { other });
        }
        let open = kept.open.get();
        let is_open = |one: &One<'a, Message, R>| open.is_some_and(|open| belongs(open, one.name));
        let aim = self.held.as_ref().and(kept.way.aim.get());
        let now = |one: &One<'a, Message, R>, open: Option<u64>, least| Now {
            open: open == Some(one.name),
            about: open == Some(about(one.name)),
            aimed: aim == Some(one.name),
            least,
        };
        self.parts = { self.ones.iter() }
            .map(|one| (one.make)(now(one, open, 0.0)))
            .chain([(self.more)(Behind {
                items: None,
                on: false,
                lit: false,
                dot: None,
                least: 0.0,
                places: Rc::default(),
            })])
            .collect();
        let names: Vec<_> = { self.ones.iter().map(|one| one.name) }
            .chain([more_name()])
            .collect();
        let old = std::mem::replace(&mut kept.names, names);
        let had: Vec<_> = { old.iter().zip(trees.iter()) }
            .filter(|(_, tree)| focus::holds_focus(tree))
            .map(|(name, _)| *name)
            .collect();
        let before: Vec<_> = kept.shown.iter().filter_map(|at| old.get(*at)).collect();
        let before: Vec<_> = before.into_iter().copied().collect();
        // It is measured as an empty one, which must not forget what the real one keeps.
        let more_tree = { old.iter().position(|name| *name == more_name()) }
            .map(|at| std::mem::replace(&mut trees[at], Tree::new(&self.parts[count])));
        follow(trees, old, &kept.names, &self.parts);

        let most = limits.max();
        let loose = Limits::new(Size::ZERO, most);
        let mut nodes: Vec<_> = { self.parts.iter_mut().zip(trees.iter_mut()) }
            .map(|(part, tree)| part.as_widget_mut().layout(tree, renderer, &loose))
            .collect();
        let lengths: Vec<_> = nodes.iter().map(|node| self.along(node.size())).collect();
        let (mut shown, stays) = fit(
            &lengths[..count],
            self.apart,
            lengths[count],
            (self.spacing, self.apart_spacing),
            self.along(most),
        );
        if shown < first || !stays {
            while shown > 0 && self.ones[shown - 1].is_line {
                shown -= 1;
            }
        }
        let end = if stays { first..count } else { count..count };
        let is_out = |at: usize| at >= shown && at < end.start.min(count);
        let out = || (0..count).filter(|at| is_out(*at));
        let hides = out().any(|at| !self.ones[at].is_line);
        let places: Rc<[usize]> = out().collect();
        let behind = |least: f32| {
            let dots: Vec<_> = out().filter_map(|at| self.ones[at].dot.clone()).collect();
            let is_open = open == Some(more_name());
            (self.more)(Behind {
                items: is_open.then(|| out().flat_map(|at| (self.ones[at].items)()).collect()),
                on: out().any(|at| self.ones[at].on),
                lit: out().any(|at| self.ones[at].lit),
                dot: (!dots.is_empty()).then(|| dots.join(", ")),
                least,
                places: Rc::clone(&places),
            })
        };
        if hides {
            if let Some(tree) = more_tree {
                trees[count] = tree;
            }
            self.parts[count] = behind(0.0);
            trees[count].diff(&self.parts[count]);
            let more = self.parts[count].as_widget_mut();
            nodes[count] = more.layout(&mut trees[count], renderer, &loose);
        }
        let mut order: Vec<_> = (0..shown).collect();
        if hides {
            order.push(count);
        }
        order.extend(end.clone());
        // What does not stand there has nothing open.
        let gone = |name: u64| !order.iter().any(|at| belongs(name, kept.names[*at]));
        if open.is_some_and(gone) {
            kept.open.set(None);
            if let Some(at) = self.ones.iter().position(is_open) {
                self.parts[at] = (self.ones[at].make)(now(&self.ones[at], None, 0.0));
                trees[at].diff(&self.parts[at]);
                nodes[at] =
                    { self.parts[at].as_widget_mut() }.layout(&mut trees[at], renderer, &loose);
            }
        }

        if self.fills && !order.is_empty() {
            let gaps = joined(&vec![0.0; order.len()], self.spacing);
            let share = (self.along(most) - gaps) / order.len() as f32;
            let fits = |at: &usize| self.along(nodes[*at].size()) < share;
            if share.is_finite() && order.iter().all(fits) {
                for at in order.iter().copied() {
                    self.parts[at] = if at == count {
                        behind(share)
                    } else {
                        let one = &self.ones[at];
                        (one.make)(now(one, kept.open.get(), share))
                    };
                    trees[at].diff(&self.parts[at]);
                    let part = self.parts[at].as_widget_mut();
                    nodes[at] = part.layout(&mut trees[at], renderer, &loose);
                }
            }
        }

        // The keyboard goes with what has no room, and comes back with it.
        let mut hand = |at: usize, gives: bool| {
            let (part, layout) = (self.parts[at].as_widget_mut(), Layout::new(&nodes[at]));
            part.operate(&mut trees[at], layout, renderer, &mut Hand(gives));
        };
        let had = had
            .iter()
            .find_map(|had| kept.names.iter().position(|name| name == had));
        if let Some(had) = had.filter(|had| !order.contains(had)) {
            hand(had, false);
            let takes = |at: &usize| *at < count && self.ones[*at].enabled;
            let is_new = |at: &usize| !before.contains(&kept.names[*at]);
            let to = if had == count {
                let mut usable = order.iter().copied().filter(takes);
                let new = usable.clone().find(is_new);
                new.or_else(|| usable.next_back())
            } else {
                hides.then_some(count)
            };
            if let Some(to) = to {
                hand(to, true);
            }
        }

        let sizes = order.iter().map(|at| nodes[*at].size());
        let wide = sizes.map(|size| self.across(size)).fold(0.0, f32::max);
        let lengths: Vec<_> = nodes.iter().map(|node| self.along(node.size())).collect();
        let of = |ones: &[usize]| ones.iter().map(|at| lengths[*at]).collect::<Vec<_>>();
        let less = (self.spacing - self.apart_spacing) * end.len().saturating_sub(1) as f32;
        let own = joined(&of(&order), self.spacing) - less;
        let own = if self.upright {
            Size::new(wide, own)
        } else {
            Size::new(own, wide)
        };
        let Size { width, height } = Widget::<Message, Theme, R>::size(self);
        let size = limits.resolve(width, height, own);
        let mut x = 0.0;
        for (nth, at) in order.iter().enumerate() {
            if end.start == *at {
                x = (self.along(size) - joined(&of(&order[nth..]), self.apart_spacing)).max(x);
            }
            let y = (wide - self.across(nodes[*at].size())) / 2.0;
            nodes[*at].move_to_mut(if self.upright {
                Point::new(y, x)
            } else {
                Point::new(x, y)
            });
            let is_apart = end.contains(at) && *at != count;
            x += lengths[*at];
            x += if is_apart {
                self.apart_spacing
            } else {
                self.spacing
            };
        }
        kept.shown = order;
        kept.out = places;
        Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        let info = Info::new(Role::Group, self.label.as_str());
        access::report(operation, None, bounds, &info, false);
        operation.custom(None, bounds, &mut Edge::Tools(true));
        operation.container(None, bounds);
        let kept = tree.state.downcast_ref::<Kept>();
        self.tell_drag(kept, layout, operation);
        operation.traverse(&mut |operation| {
            for at in &kept.shown {
                let part = self.parts[*at].as_widget_mut();
                let (tree, place) = (&mut tree.children[*at], layout.child(*at));
                part.operate(tree, place, renderer, operation);
            }
        });
        operation.custom(None, bounds, &mut Edge::Tools(false));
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
        self.dragged(tree, event, layout, cursor, shell);
        if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            self.tell(tree.state.downcast_mut::<Kept>(), shell);
        }
        let kept = tree.state.downcast_ref::<Kept>();
        self.hover(kept, event, layout, cursor, shell);
        for at in &kept.shown {
            let part = self.parts[*at].as_widget_mut();
            let (tree, place) = (&mut tree.children[*at], layout.child(*at));
            let run = |shell: &mut Shell<'_, Act<Message>>| {
                part.update(
                    tree, event, place, cursor, renderer, clipboard, shell, viewport,
                );
            };
            let led = self.led.as_ref();
            relay(shell, run, |act, shell| hear(&kept.open, led, act, shell));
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
        let kept = tree.state.downcast_ref::<Kept>();
        if let Some(shows) = self.grabbing(kept, layout, cursor) {
            return shows;
        }
        let all = kept.shown.iter().map(|at| {
            let (part, tree) = (self.parts[*at].as_widget(), &tree.children[*at]);
            part.mouse_interaction(tree, layout.child(*at), cursor, viewport, renderer)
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
        for at in &tree.state.downcast_ref::<Kept>().shown {
            let (part, tree) = (self.parts[*at].as_widget(), &tree.children[*at]);
            let place = layout.child(*at);
            part.draw(tree, renderer, theme, style, place, cursor, viewport);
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
        let kept = tree.state.downcast_ref::<Kept>();
        let led = self.led.as_ref();
        let parts = self.parts.iter_mut().zip(&mut tree.children);
        let parts = parts.zip(layout.children()).enumerate();
        let above: Vec<_> = parts
            .filter(|(at, _)| kept.shown.contains(at))
            .filter_map(|(_, ((part, child), place))| {
                let part = part.as_widget_mut();
                part.overlay(child, place, renderer, viewport, moved)
            })
            .map(|above| {
                let say = Rc::new(move |act, shell: &mut Shell<'_, Message>| {
                    hear(&kept.open, led, act, shell);
                });
                overlay::Element::new(Box::new(Above { above, say }))
            })
            .collect();
        (!above.is_empty()).then(|| overlay::Group::with_children(above).overlay())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPACING: f32 = 4.0;

    #[test]
    fn as_many_as_there_is_room_for_and_in_their_order() {
        let of = |room| room_for(&[40.0, 60.0, 20.0], 24.0, SPACING, room);
        assert_eq!(of(128.0), 3, "all, without the button");
        assert_eq!(of(127.6), 3, "rounding");
        assert_eq!(of(127.0), 1, "the short one does not pass the long one");
        assert_eq!(of(132.0 - 4.0), 3);
        assert_eq!(of(68.0), 1);
        assert_eq!(of(67.0), 0);
        assert_eq!(of(0.0), 0);
        assert_eq!(room_for(&[], 24.0, SPACING, 0.0), 0);
        assert_eq!(room_for(&[40.0], 24.0, SPACING, f32::INFINITY), 1);
    }

    /// The cases of rCommander, whose bars estimate how long a button is and stand 3 dots apart.
    #[test]
    fn the_cases_of_a_program_that_estimates() {
        let of = |lengths: &[f32], room| room_for(lengths, 20.0, 3.0, room);
        let (three, four) = ([40.0; 3], [40.0; 4]);
        assert_eq!(of(&three, 126.0), 3);
        assert_eq!(of(&three, 500.0), 3);
        assert_eq!(of(&[], 0.0), 0);
        // 40 + 3 + 40 = 83, then 3 and the last button of 20: 106.
        assert_eq!(of(&four, 106.0), 2);
        assert_eq!(of(&four, 105.0), 1);
        assert_eq!(of(&four, 150.0), 3);
        assert_eq!(of(&four, 10.0), 0);
        assert_eq!(of(&[30.0; 3], 100.0), 3);
        assert_eq!(of(&[30.0; 3], 90.0), 2);
        assert_eq!(of(&[30.0; 3], 10.0), 0);
        assert_eq!(of(&[], 10.0), 0);
    }

    /// For each width: what shows fits, one more would not, and a wider one never shows less.
    #[test]
    fn no_width_shows_too_much_or_too_little() {
        let lengths = [
            28.0, 28.0, 9.0, 91.0, 40.0, 9.0, 28.0, 133.0, 64.0, 28.0, 250.0, 28.0,
        ];
        for apart in [0, 1, 3] {
            let first = lengths.len() - apart;
            let mut before = (0, false);
            for width in 100_u16..=2000 {
                let room = f32::from(width);
                let (shown, stays) = fit(&lengths, apart, 28.0, (SPACING, SPACING), room);
                let all = shown == first && stays;
                let of = |shown: usize, more: bool| {
                    let end = if stays { &lengths[first..] } else { &[] };
                    let more = more.then_some(28.0);
                    let parts = lengths[..shown].iter().copied().chain(more);
                    joined(
                        &parts.chain(end.iter().copied()).collect::<Vec<_>>(),
                        SPACING,
                    )
                };
                assert!(
                    of(shown, !all) <= room + 0.5,
                    "{width}: {shown} are too many"
                );
                if shown < first {
                    let next = of(shown + 1, true);
                    assert!(next > room, "{width}: one more than {shown} fits");
                }
                assert!((stays, shown) >= (before.1, before.0), "{width}");
                before = (shown, stays);
            }
            assert_eq!(before, (first, true));
        }
    }
}
