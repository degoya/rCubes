//! One entry of a palette.

use iced_core::layout::{Limits, Node};
use iced_core::touch::{self, Finger};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Event as Input, Layout, Length, Point, Rectangle, Shell, Size, Theme, Vector,
    Widget, mouse, renderer,
};

use super::block::Tell;
use super::{Entry, Event, Finder};
use crate::Element;
use crate::access::{self, Info, Role, State};
use crate::float::REACH;
use crate::input::dots;
use crate::look::{self, RowStatus};
use crate::theme::{Colors, RADIUS};

/// Less room than this shows nothing of a group.
const LEAST: f32 = 32.0;

/// The name, the group, the note and the keys.
pub(super) struct Line<'a, Message, Renderer> {
    content: [Element<'a, Message, Renderer>; 4],
    look: look::Palette,
    on_event: Tell<'a, Message>,
    /// Which entry it is, and which of the found ones.
    entry: usize,
    at: usize,
    chosen: bool,
    info: Info,
}

impl<'a, Message, Renderer> Line<'a, Message, Renderer> {
    pub fn new(
        content: [Element<'a, Message, Renderer>; 4],
        look: &look::Palette,
        on_event: Tell<'a, Message>,
    ) -> Self {
        Self {
            content,
            look: look.clone(),
            on_event,
            entry: 0,
            at: 0,
            chosen: false,
            info: Info {
                role: Role::ListItem,
                label: String::new(),
                description: None,
                state: State::default(),
            },
        }
    }

    /// It shows this entry, which stands there among the found ones.
    pub fn of<Action>(mut self, finder: &Finder<Action>, at: usize, entry: &Entry<Action>) -> Self {
        (self.entry, self.at) = (finder.shown[at], at);
        self.chosen = finder.chosen == Some(at);
        self.info.label.clone_from(&entry.label);
        let more = [&entry.group, &entry.note, &entry.keys];
        let more: Vec<&str> = (more.into_iter().map(String::as_str))
            .filter(|words| !words.is_empty())
            .collect();
        self.info.description = (!more.is_empty()).then(|| more.join("\n"));
        self.info.state = State {
            checked: Some(self.chosen),
            disabled: entry.action.is_none(),
            position: Some((at + 1, finder.shown.len())),
            ..State::default()
        };
        self
    }
}

#[derive(Default)]
struct Hand {
    entry: usize,
    over: bool,
    /// A button or a finger went down on it, and where.
    pressed: Option<(Option<Finger>, Point)>,
}

/// How wide the parts get, of what they would like. The keys and the note go before the group, and
/// the name keeps half of the room.
fn share(wanted: [f32; 4], room: f32, gap: f32) -> [f32; 4] {
    let gaps = |parts: [f32; 4]| {
        let there = parts[1..].iter().filter(|width| **width > 0.0);
        there.map(|_| gap).sum::<f32>()
    };
    let [name, group, note, keys] = wanted;
    if wanted.iter().sum::<f32>() + gaps(wanted) <= room + 0.5 {
        return wanted;
    }
    let left = room - name.min(room / 2.0) - gaps(wanted);
    let group = group.min(left - note - keys);
    let group = if group < LEAST { 0.0 } else { group };
    let left = room - name.min(room / 2.0) - gaps([name, group, note, keys]) - group;
    let note = note.min(left).max(0.0);
    let keys = keys.min(left - note).max(0.0);
    let rest = room - gaps([name, group, note, keys]) - group - note - keys;
    [name.min(rest).max(0.0), group, note, keys]
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Line<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Hand>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Hand {
            entry: self.entry,
            ..Hand::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.content.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let hand = tree.state.downcast_mut::<Hand>();
        // A click belongs to the entry that it went down on.
        if std::mem::replace(&mut hand.entry, self.entry) != self.entry {
            hand.pressed = None;
        }
        tree.diff_children(&self.content);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &Limits) -> Node {
        let size = limits.max();
        let (sides, gap) = (self.look.row.1, self.look.columns);
        let room = (size.width - 2.0 * sides).max(0.0);
        let mut nodes: [Node; 4] = Default::default();
        let mut widths = [room; 4];
        // First to learn what each would like.
        for shared in [false, true] {
            for at in 0..4 {
                if shared && nodes[at].size().width <= widths[at] {
                    continue;
                }
                let limits = Limits::new(Size::ZERO, Size::new(widths[at], size.height));
                let part = self.content[at].as_widget_mut();
                nodes[at] = part.layout(&mut tree.children[at], renderer, &limits);
            }
            if !shared {
                widths = share(nodes.each_ref().map(|node| node.size().width), room, gap);
            }
        }
        let [name, _, note, keys] = nodes.each_ref().map(|node| node.size().width);
        let end = size.width - sides - keys;
        let starts = [sides, sides + name + gap, end - gap - note, end];
        for (node, x) in nodes.iter_mut().zip(starts) {
            let y = (size.height - node.size().height) / 2.0;
            node.move_to_mut(Point::new(x, y));
        }
        Node::with_children(size, nodes.into())
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        access::report(operation, None, layout.bounds(), &self.info, false);
        operation.traverse(&mut |operation| {
            let parts = self.content.iter_mut().zip(&mut tree.children);
            for ((part, tree), layout) in parts.zip(layout.children()) {
                // An empty one is nowhere, and one without room says nothing.
                if layout.bounds().width > 0.0 {
                    let part = part.as_widget_mut();
                    part.operate(tree, layout, renderer, operation);
                }
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Input,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let hand = tree.state.downcast_mut::<Hand>();
        let seen = layout.bounds().intersection(viewport);
        let over = seen.is_some_and(|seen| cursor.is_over(seen));
        if matches!(event, Input::Mouse(_)) && std::mem::replace(&mut hand.over, over) != over {
            shell.request_redraw();
        }
        let down = match event {
            Input::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => Some(None),
            Input::Touch(touch::Event::FingerPressed { id, .. }) => Some(Some(*id)),
            _ => None,
        };
        if let Some(finger) = down {
            hand.pressed = None;
            if let Some(at) = cursor.position().filter(|_| over) {
                if self.look.on_press {
                    shell.publish((self.on_event)(Event::Pick(self.at)));
                } else {
                    hand.pressed = Some((finger, at));
                }
                shell.capture_event();
            }
            return;
        }
        let up = match event {
            Input::Touch(touch::Event::FingerMoved { id, position }) => {
                let moved = |(finger, from): (Option<Finger>, Point)| {
                    finger == Some(*id) && from.distance(*position) > REACH
                };
                if hand.pressed.is_some_and(moved) {
                    hand.pressed = None;
                }
                return;
            }
            Input::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => None,
            Input::Touch(touch::Event::FingerLifted { id, .. }) => Some(*id),
            Input::Touch(touch::Event::FingerLost { .. }) => {
                hand.pressed = None;
                return;
            }
            _ => return,
        };
        if hand.pressed.take_if(|(finger, _)| *finger == up).is_some() && over {
            shell.publish((self.on_event)(Event::Pick(self.at)));
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        let hand = !self.look.on_press && !self.info.state.disabled;
        if hand && cursor.is_over(layout.bounds()) && cursor.is_over(*viewport) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let Some(seen) = bounds.intersection(viewport) else {
            return;
        };
        let status = RowStatus {
            chosen: self.chosen,
            cursor: self.chosen,
            // The field has it.
            focused: false,
            hovered: tree.state.downcast_ref::<Hand>().over && !self.info.state.disabled,
            odd: self.at % 2 == 1,
            ..RowStatus::default()
        };
        let row = self.look.rows.style(theme, status);
        row.draw(renderer, bounds);
        if self.look.signs && self.info.state.disabled {
            // A little smaller, so that two of them do not touch.
            dots::draw(renderer, &Colors::of(theme), bounds.shrink(1.0), RADIUS);
        }
        let style = renderer::Style {
            text_color: row.text.unwrap_or(style.text_color),
        };
        let parts = self.content.iter().zip(&tree.children);
        for ((part, tree), layout) in parts.zip(layout.children()) {
            let part = part.as_widget();
            part.draw(tree, renderer, theme, &style, layout, cursor, &seen);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        _: &'b mut Tree,
        _: Layout<'b>,
        _: &Renderer,
        _: &Rectangle,
        _: Vector,
    ) -> Option<iced_core::overlay::Element<'b, Message, Theme, Renderer>> {
        None
    }
}

impl<'a, Message, Renderer> From<Line<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(line: Line<'a, Message, Renderer>) -> Self {
        Self::new(line)
    }
}

#[cfg(test)]
mod tests {
    use super::share;

    #[test]
    fn the_name_keeps_half_and_the_group_goes_first() {
        let same = |parts: [f32; 4], room, wanted: [f32; 4]| {
            assert_eq!(share(parts, room, 10.0), wanted, "{parts:?} in {room}");
        };
        same([100.0, 50.0, 0.0, 60.0], 300.0, [100.0, 50.0, 0.0, 60.0]);
        same([100.0, 50.0, 0.0, 60.0], 215.0, [100.0, 35.0, 0.0, 60.0]);
        same([100.0, 50.0, 0.0, 60.0], 200.0, [100.0, 0.0, 0.0, 60.0]);
        same([100.0, 50.0, 0.0, 60.0], 120.0, [60.0, 0.0, 0.0, 50.0]);
        same([20.0, 0.0, 0.0, 200.0], 100.0, [20.0, 0.0, 0.0, 70.0]);
        same([500.0, 0.0, 0.0, 0.0], 100.0, [100.0, 0.0, 0.0, 0.0]);
        same([500.0, 90.0, 40.0, 40.0], 0.0, [0.0, 0.0, 0.0, 0.0]);
    }
}
