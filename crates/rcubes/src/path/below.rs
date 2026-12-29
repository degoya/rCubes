//! The line below the steps: the longest of several texts that has room.

use iced_core::layout::{Limits, Node};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Element, Font, Layout, Length, Rectangle, Size, Theme, Widget, mouse, renderer, text,
};

use crate::access::{self, Info, Role};
use crate::look;
use crate::text::{Cut, SHORTENED, Shortened, Size as TextSize, reveal, shortened};

pub(super) struct Below<R: text::Renderer> {
    /// From long to short.
    words: Vec<String>,
    /// The same, and the last one once more for when it is shortened: a text remembers only what it
    /// measured last, and that is its whole width.
    texts: Vec<Shortened<'static, R>>,
}

/// Which text shows, and whether it is all there is to say.
#[derive(Default)]
struct State {
    shown: usize,
    whole: bool,
}

impl<R: text::Renderer<Font = Font>> Below<R> {
    pub fn new(words: Vec<String>, look: &look::PathBar) -> Self {
        let (_, size, font) = look.below;
        let texts = words.iter().chain(words.last()).map(|words| {
            let text = shortened(words.clone())
                .cut(Cut::Middle)
                .size(TextSize::Note)
                .shaping(look.shaping);
            let text = match size {
                Some(size) => text.points(size),
                None => text,
            };
            match font {
                Some(font) => text.font(font),
                None => text,
            }
        });
        Self {
            texts: texts.collect(),
            words,
        }
    }
}

impl<Message, R: text::Renderer<Font = Font>> Widget<Message, Theme, R> for Below<R> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        let new = |text| Tree::new(text as &dyn Widget<Message, Theme, R>);
        self.texts.iter().map(new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let texts = self.texts.iter();
        let texts: Vec<_> = texts
            .map(|text| text as &dyn Widget<Message, Theme, R>)
            .collect();
        tree.diff_children(&texts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let room = limits.max().width;
        let last = self.words.len() - 1;
        let mut nodes = vec![Node::new(Size::ZERO); self.texts.len()];
        let mut state = State::default();
        for (at, text) in self.texts.iter_mut().enumerate() {
            let text: &mut dyn Widget<Message, Theme, R> = text;
            let is_short = at > last;
            let width = if is_short { room } else { f32::INFINITY };
            let limits = Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
            let node = text.layout(&mut tree.children[at], renderer, &limits);
            if is_short || node.size().width <= room + 0.5 {
                state = State {
                    shown: at,
                    whole: at == 0,
                };
                nodes[at] = node;
                break;
            }
        }
        let height = nodes[state.shown].size().height;
        *tree.state.downcast_mut::<State>() = state;
        Node::with_children(Size::new(room, height), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &R,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let place = layout.child(state.shown).bounds();
        let info = Info::new(Role::Status, self.words[0].clone());
        access::report(operation, None, place, &info, false);
        let short = (!state.whole).then_some(SHORTENED);
        operation.text(short.as_ref(), place, &reveal(&self.words[0]));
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
        let at = tree.state.downcast_ref::<State>().shown;
        let text: &dyn Widget<Message, Theme, R> = &self.texts[at];
        let (tree, layout) = (&tree.children[at], layout.child(at));
        text.draw(tree, renderer, theme, style, layout, cursor, viewport);
    }
}

impl<'a, Message, R: text::Renderer<Font = Font> + 'a> From<Below<R>>
    for Element<'a, Message, Theme, R>
{
    fn from(below: Below<R>) -> Self {
        Self::new(below)
    }
}
