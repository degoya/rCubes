//! Several parts at places that a function finds.

use iced_core::layout::{Limits, Node};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Layout, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget, mouse,
    overlay, renderer,
};

use crate::Element;
use crate::focus::{Edge, Unfocus};

/// Lays out one part and says how large it is. One that gets no room at all is not there: it is not
/// drawn, nobody hears of it, and it loses the focus.
pub(crate) type Lay<'a> = &'a mut dyn FnMut(usize, Limits) -> Size;
/// Gets the largest size there is, and finds the size of all and the place of each part.
pub(crate) type Place = Box<dyn Fn(Lay<'_>, Size) -> (Size, Vec<Point>)>;

/// Parts in the order of the keyboard, wherever they stand.
pub(crate) struct Placed<'a, Message, Renderer> {
    pub parts: Vec<Element<'a, Message, Renderer>>,
    pub place: Place,
    /// The name of each part, by which it keeps its state when others come and go. None when the
    /// parts are always the same.
    pub keys: Vec<u64>,
    /// They are buttons, and the arrows go from one to the next.
    pub row: bool,
    pub width: Length,
}

/// Gives each part the state that it had under its name. iced's own column with keys knows only parts
/// that come or go at one place.
pub(crate) fn follow<Message, Renderer: iced_core::Renderer>(
    trees: &mut Vec<Tree>,
    names: Vec<u64>,
    keys: &[u64],
    parts: &[Element<'_, Message, Renderer>],
) {
    let mut old: Vec<_> = names.into_iter().zip(trees.drain(..)).collect();
    let new = keys.iter().zip(parts).map(|(key, part)| {
        let at = old.iter().position(|(other, _)| other == key);
        let mut tree = at.map_or_else(|| Tree::new(part), |at| old.swap_remove(at).1);
        tree.diff(part);
        tree
    });
    *trees = new.collect();
}

/// The names of the parts that the state belongs to.
struct Keys(Vec<u64>);

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Placed<'_, Message, Renderer>
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Keys>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Keys(self.keys.clone()))
    }

    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let Keys(old) = tree.state.downcast_mut::<Keys>();
        if *old == self.keys {
            tree.diff_children(&self.parts);
            return;
        }
        let names = std::mem::replace(old, self.keys.clone());
        follow(&mut tree.children, names, &self.keys, &self.parts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &Limits) -> Node {
        let mut nodes = vec![Node::default(); self.parts.len()];
        let mut lay = |at: usize, limits: Limits| {
            let part = self.parts[at].as_widget_mut();
            nodes[at] = part.layout(&mut tree.children[at], renderer, &limits);
            if limits.max() == Size::ZERO {
                // Padding would still count.
                nodes[at] = Node::with_children(Size::ZERO, nodes[at].children().to_vec());
            }
            nodes[at].size()
        };
        let limits = limits.width(self.width);
        let (size, places) = (self.place)(&mut lay, limits.max());
        for (node, place) in nodes.iter_mut().zip(places) {
            node.move_to_mut(place);
        }
        Node::with_children(limits.resolve(self.width, Length::Shrink, size), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        if self.row {
            operation.custom(None, bounds, &mut Edge::Buttons(true));
        }
        operation.container(None, bounds);
        operation.traverse(&mut |operation| {
            let parts = self.parts.iter_mut().zip(&mut tree.children);
            for ((part, tree), layout) in parts.zip(layout.children()) {
                let part = part.as_widget_mut();
                if layout.bounds().size() == Size::ZERO {
                    part.operate(tree, layout, renderer, &mut Unfocus);
                    continue;
                }
                part.operate(tree, layout, renderer, operation);
            }
        });
        if self.row {
            operation.custom(None, bounds, &mut Edge::Buttons(false));
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let parts = self.parts.iter_mut().zip(&mut tree.children);
        for ((part, tree), layout) in parts.zip(layout.children()) {
            part.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let parts = self.parts.iter().zip(&tree.children);
        let all = parts.zip(layout.children()).map(|((part, tree), layout)| {
            let part = part.as_widget();
            part.mouse_interaction(tree, layout, cursor, viewport, renderer)
        });
        all.max().unwrap_or_default()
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
        let parts = self.parts.iter().zip(&tree.children);
        for ((part, tree), layout) in parts.zip(layout.children()) {
            if layout.bounds().size() == Size::ZERO {
                continue;
            }
            let part = part.as_widget();
            part.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        overlay::from_children(&mut self.parts, tree, layout, renderer, viewport, moved)
    }
}
