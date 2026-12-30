//! Marks beside a line, each with or without words.

use iced_core::text::Renderer;
use iced_core::widget::{Operation, Tree};
use iced_core::{
    Color, Font, Layout, Length, Point, Rectangle, Size, Theme, Vector, Widget, layout, mouse,
    renderer,
};

use super::steps::Steps;
use super::tick::MARK;
use crate::Element;
use crate::text::{Size as TextSize, muted, shortened};
use crate::theme::{Colors, space};

/// How far a mark goes away from the line.
const TICK: f32 = 8.0;
/// The same without words.
const SHORT: f32 = 4.0;
/// Between the words of two marks beside each other. Below each other they may come closer, because a
/// line has room above and below its letters.
const APART: Vector = Vector::new(4.0, -2.0);

/// Stands at the right of an upright line, else below it, and is as long as the line.
pub(crate) struct Scale<'a, Message, R> {
    /// Which part of the way each mark is, from 0 to 1, and how long it is.
    parts: Vec<(f32, f32)>,
    words: Vec<Element<'a, Message, R>>,
    upright: Option<Length>,
}

impl<'a, Message, R> Scale<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// Those of the marks that are between the ends, if there are any.
    pub fn of(
        marks: Vec<(f64, String)>,
        steps: Steps,
        reversed: bool,
        upright: Option<Length>,
    ) -> Option<Element<'a, Message, R>> {
        let marks: Vec<_> = marks
            .into_iter()
            .filter(|(value, _)| (steps.low..=steps.high).contains(value))
            .map(|(value, words)| {
                let part = steps.part(value) as f32;
                (if reversed { 1.0 - part } else { part }, words)
            })
            .collect();
        (!marks.is_empty()).then(|| Element::new(Self::new(marks, upright)))
    }

    fn new(marks: Vec<(f32, String)>, upright: Option<Length>) -> Self {
        let (parts, words) = marks
            .into_iter()
            .map(|(part, words)| {
                let long = if words.is_empty() { SHORT } else { TICK };
                let words = shortened(words).size(TextSize::Note).style(muted);
                ((part, long), words.into())
            })
            .unzip();
        Self {
            parts,
            words,
            upright,
        }
    }
}

fn apart(one: &Rectangle, other: &Rectangle) -> bool {
    let away = |from: f32, long: f32, to: f32, wide: f32, least: f32| {
        from + long + least <= to || to + wide + least <= from
    };
    away(one.x, one.width, other.x, other.width, APART.x)
        || away(one.y, one.height, other.y, other.height, APART.y)
}

/// Where a mark is on a line of this length, the knob in its middle.
fn along(part: f32, length: f32) -> f32 {
    MARK / 2.0 + part * (length - MARK).max(0.0)
}

impl<Message, R: iced_core::Renderer> Widget<Message, Theme, R> for Scale<'_, Message, R> {
    fn children(&self) -> Vec<Tree> {
        self.words.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.words);
    }

    fn size(&self) -> Size<Length> {
        match self.upright {
            Some(height) => Size::new(Length::Shrink, height),
            None => Size::new(Length::Fill, Length::Shrink),
        }
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let most = limits.max();
        let loose = layout::Limits::new(Size::ZERO, most);
        let upright = self.upright.is_some();
        let nodes: Vec<_> = self
            .words
            .iter_mut()
            .zip(&mut tree.children)
            .map(|(words, tree)| words.as_widget_mut().layout(tree, renderer, &loose))
            .collect();
        let beside = nodes.iter().fold(0.0_f32, |most, node| {
            let Size { width, height } = node.size();
            // A mark without words takes no room for them.
            let side = if upright { width } else { height };
            most.max(if width > 0.0 { side } else { 0.0 })
        });
        let wide = TICK
            + if beside > 0.0 {
                space::TINY + beside
            } else {
                0.0
            };
        let size = match self.upright {
            Some(height) => limits.resolve(Length::Shrink, height, Size::new(wide, 0.0)),
            None => limits.resolve(Length::Fill, Length::Shrink, Size::new(0.0, wide)),
        };
        let mut shown: Vec<Rectangle> = Vec::new();
        let nodes = nodes.into_iter().zip(&self.parts).map(|(node, (part, _))| {
            let own = node.size();
            let within =
                |middle: f32, own: f32, whole: f32| (middle - own / 2.0).min(whole - own).max(0.0);
            let at = if upright {
                let middle = size.height - along(*part, size.height);
                Point::new(TICK + space::TINY, within(middle, own.height, size.height))
            } else {
                let middle = along(*part, size.width);
                Point::new(within(middle, own.width, size.width), TICK + space::TINY)
            };
            let place = Rectangle::new(at, own);
            // Words without room are left out, and their mark stays.
            let fits = own.width > 0.0 && shown.iter().all(|other| apart(&place, other));
            if fits {
                shown.push(place);
                node.move_to(at)
            } else {
                layout::Node::new(Size::ZERO)
            }
        });
        layout::Node::with_children(size, nodes.collect())
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let words = self.words.iter_mut().zip(&mut tree.children);
        for ((words, tree), layout) in words.zip(layout.children()) {
            if layout.bounds().width > 0.0 {
                words
                    .as_widget_mut()
                    .operate(tree, layout, renderer, operation);
            }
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
        let color = Color::from(Colors::of(theme).field_border());
        for (part, long) in &self.parts {
            let place = if self.upright.is_some() {
                let y = bounds.height - along(*part, bounds.height) - 0.5;
                Rectangle::new(Point::new(0.0, y.round()), Size::new(*long, 1.0))
            } else {
                let x = along(*part, bounds.width) - 0.5;
                Rectangle::new(Point::new(x.round(), 0.0), Size::new(1.0, *long))
            };
            let mark = renderer::Quad {
                bounds: place + Vector::new(bounds.x, bounds.y),
                ..renderer::Quad::default()
            };
            renderer.fill_quad(mark, color);
        }
        for ((words, tree), layout) in self.words.iter().zip(&tree.children).zip(layout.children())
        {
            if layout.bounds().width > 0.0 {
                words
                    .as_widget()
                    .draw(tree, renderer, theme, style, layout, cursor, viewport);
            }
        }
    }
}

/// Where a part of a line is that stands at this place, from where it is when the line lies.
pub(crate) fn stands(laid: Rectangle, stands: Rectangle) -> Rectangle {
    Rectangle {
        x: stands.x + laid.y,
        y: stands.y + stands.height - laid.x - laid.width,
        width: laid.height,
        height: laid.width,
    }
}
