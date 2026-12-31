//! Links, alone and in a text.

use std::cell::RefCell;

use iced_core::text::{
    Alignment, LineHeight, Paragraph as _, Renderer, Shaping, Span, Text, Wrapping,
};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Event, Font, Layout, Length, Pixels, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, alignment::Vertical, layout, mouse, renderer,
};
use iced_widget::{Space, button};

use crate::Element;
use crate::access::Role;
use crate::focus::{Stop, holds_focus};
use crate::look::{self, Focus, Ring};
use crate::theme::{Colors, Density, RADIUS, RING_WIDTH, Role as Colour};

/// Nothing to click is smaller, also in the middle of a text.
const TARGET: f32 = Density::Compact.control();
/// Where the line below the words is, from the middle of their line, for the size of the text.
const FOOT: f32 = 0.42;
/// The line below a disabled one: so long a piece, and so far from one to the next.
const DOTS: (f32, f32) = (1.5, 4.0);

/// Words that lead somewhere, made by [`link`].
#[derive(Debug, Clone)]
pub struct Link<Message> {
    words: String,
    on_press: Option<Message>,
    id: Option<Id>,
    look: Option<look::Button>,
}

/// Leads somewhere: to an address, another page, a help text. What changes something is a
/// [`button`](fn@super::button). Without a message it is disabled.
///
/// It only says that it was pressed. Whether an address is safe and what opens it is up to the
/// program. Its line is always there, so it is not told by its colour alone, and no letter for Alt
/// could be underlined.
pub fn link<Message>(words: impl Into<String>, on_press: Option<Message>) -> Link<Message> {
    Link {
        words: words.into(),
        on_press,
        id: None,
        look: None,
    }
}

impl<Message> Link<Message> {
    /// Names it whatever its words say, and lets an operation find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Draws it as a button of the program. That counts only for a link that stands alone.
    #[must_use]
    pub fn look(mut self, look: look::Button) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<Link<Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(link: Link<Message>) -> Self {
        let Some(look) = link.look else {
            return Self::new(Lines::new(vec![Part::Link(link)], None, true));
        };
        let button = super::button(link.words, link.on_press).look(look);
        let stop = button.stop().role(Role::Link);
        match link.id {
            Some(id) => stop.id(id),
            None => stop,
        }
        .into()
    }
}

/// A piece of a [`linked_text`].
#[derive(Debug, Clone)]
pub enum Part<Message> {
    /// Words only.
    Words(String),
    /// Words that lead somewhere.
    Link(Link<Message>),
}

impl<Message> From<&str> for Part<Message> {
    fn from(words: &str) -> Self {
        Self::Words(words.to_owned())
    }
}

impl<Message> From<String> for Part<Message> {
    fn from(words: String) -> Self {
        Self::Words(words)
    }
}

impl<Message> From<Link<Message>> for Part<Message> {
    fn from(link: Link<Message>) -> Self {
        Self::Link(link)
    }
}

/// A text with links in it, made by [`linked_text`].
#[derive(Debug, Clone)]
pub struct LinkedText<Message> {
    parts: Vec<Part<Message>>,
    size: Option<Pixels>,
}

/// A text with links in it. The pieces follow each other without a space of their own, and break into
/// lines as one text. Each link is a stop for the keyboard. The words have the colour of the text round
/// them.
///
/// ```
/// # use rcubes::{Element, input::{link, linked_text}};
/// # #[derive(Clone)] enum Message { Terms }
/// # fn view<'a>() -> Element<'a, Message> {
/// linked_text(["Read the ".into(), link("terms", Some(Message::Terms)).into(), " first.".into()])
/// #   .into()
/// # }
/// ```
pub fn linked_text<Message>(parts: impl IntoIterator<Item = Part<Message>>) -> LinkedText<Message> {
    LinkedText {
        parts: parts.into_iter().collect(),
        size: None,
    }
}

impl<Message> LinkedText<Message> {
    /// The size of the words, else that of the program.
    #[must_use]
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = Some(size.into());
        self
    }
}

impl<'a, Message, R> From<LinkedText<Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(text: LinkedText<Message>) -> Self {
        Self::new(Lines::new(text.parts, text.size, false))
    }
}

/// All pieces as one paragraph. Over each link lies a button that shows nothing, in a stop.
struct Lines<'a, Message, R> {
    words: Vec<String>,
    links: Vec<Place<'a, Message, R>>,
    size: Option<Pixels>,
    /// A link that stands alone.
    alone: bool,
}

struct Place<'a, Message, R> {
    /// Which of the pieces it is.
    at: usize,
    enabled: bool,
    stop: Element<'a, Message, R>,
}

impl<'a, Message, R> Lines<'a, Message, R>
where
    Message: Clone + 'a,
    R: iced_core::Renderer + 'a,
{
    fn new(parts: Vec<Part<Message>>, size: Option<Pixels>, alone: bool) -> Self {
        let (mut words, mut links) = (Vec::new(), Vec::new());
        for (at, part) in parts.into_iter().enumerate() {
            let link = match part {
                Part::Words(text) => {
                    words.push(text);
                    continue;
                }
                Part::Link(link) => link,
            };
            words.push(link.words.clone());
            // no-keyboard: the stop goes round it
            let hit = button(Space::new())
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(0)
                .style(|_: &Theme, _| button::Style::default())
                .on_press_maybe(link.on_press.clone());
            let enabled = link.on_press.is_some();
            // The ring lies round the words, on each of their lines.
            let stop = Stop::button(hit, link.words, link.on_press)
                .role(Role::Link)
                .look(Focus::Ring(Ring {
                    width: 0.0,
                    ..Ring::default()
                }));
            let stop = match link.id {
                Some(id) => stop.id(id),
                None => stop,
            };
            links.push(Place {
                at,
                enabled,
                stop: stop.into(),
            });
        }
        Self {
            words,
            links,
            size,
            alone,
        }
    }

    /// The link at this place. Beside the words of one its room to click begins, so another one may be
    /// nearer.
    fn under(&self, places: &[Vec<Rectangle>], at: Point) -> Option<usize> {
        let over = |grow: fn(Rectangle) -> Rectangle| {
            places
                .iter()
                .position(|lines| lines.iter().any(|line| grow(*line).contains(at)))
        };
        over(|line| line).or_else(|| over(wide_enough))
    }

    fn over(&self, tree: &Tree, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize>
    where
        R: Renderer<Font = Font>,
    {
        let state = tree.state.downcast_ref::<State<R::Paragraph>>();
        let at = cursor.position()? - (layout.position() - Point::ORIGIN);
        self.under(&state.places, at)
    }
}

/// Large enough to be hit.
fn wide_enough(line: Rectangle) -> Rectangle {
    let more = |length: f32| (TARGET - length).max(0.0) / 2.0;
    line.expand([more(line.height), more(line.width)])
}

/// The colours of the links and of the disabled ones.
type Inks = [Color; 2];

struct State<P> {
    /// What it was laid out for.
    asked: Option<(Vec<String>, Size, Pixels, Font)>,
    /// iced takes the colour of a piece when it lays out the text, and only the view that is drawn
    /// knows the colours.
    drawn: RefCell<(Option<Inks>, P)>,
    /// Where the words of each link are, a place for each line.
    places: Vec<Vec<Rectangle>>,
}

impl<Message, R> Lines<'_, Message, R>
where
    R: Renderer<Font = Font>,
{
    fn paragraph(&self, room: Size, size: Pixels, font: Font, inks: Option<Inks>) -> R::Paragraph {
        let mut spans: Vec<Span<'_, (), Font>> =
            self.words.iter().map(|words| Span::new(&**words)).collect();
        for link in &self.links {
            spans[link.at].color =
                inks.map(|[usual, pale]| if link.enabled { usual } else { pale });
        }
        R::Paragraph::with_spans(Text {
            content: &spans[..],
            bounds: room,
            size,
            line_height: LineHeight::default(),
            font,
            align_x: Alignment::Default,
            align_y: Vertical::Top,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::WordOrGlyph,
        })
    }
}

impl<Message, R> Widget<Message, Theme, R> for Lines<'_, Message, R>
where
    Message: Clone,
    R: Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<R::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<R::Paragraph> {
            asked: None,
            drawn: RefCell::default(),
            places: Vec::new(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.links
            .iter()
            .map(|link| Tree::new(&link.stop))
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let stops: Vec<_> = self.links.iter().map(|link| &link.stop).collect();
        tree.diff_children(&stops);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let state = tree.state.downcast_mut::<State<R::Paragraph>>();
        let size = self.size.unwrap_or_else(|| renderer.default_size());
        let font = renderer.default_font();
        let asked = (self.words.clone(), limits.max(), size, font);
        if state.asked.as_ref() != Some(&asked) {
            state.drawn = RefCell::new((None, self.paragraph(limits.max(), size, font, None)));
            state.asked = Some(asked);
        }
        let (_, paragraph) = &*state.drawn.borrow();
        let words = paragraph.min_bounds();
        let least = if self.alone { TARGET } else { 0.0 };
        let all = Size::new(words.width.max(least), words.height.max(least));
        let down = Vector::new(0.0, (all.height - words.height) / 2.0);
        let lines = |link: &Place<'_, Message, R>| {
            let lines = paragraph.span_bounds(link.at).into_iter();
            lines.map(|line| line + down).collect::<Vec<_>>()
        };
        state.places = self.links.iter().map(lines).collect();
        let places = self.links.iter_mut().zip(&mut tree.children);
        let nodes = places.zip(&state.places).map(|((link, tree), lines)| {
            let around = lines.iter().copied().map(wide_enough);
            let around = around.reduce(|one, other| one.union(&other));
            let around = around.unwrap_or_default();
            let room = layout::Limits::new(around.size(), around.size());
            let node = link.stop.as_widget_mut().layout(tree, renderer, &room);
            node.move_to(around.position())
        });
        layout::Node::with_children(
            limits.resolve(Length::Shrink, Length::Shrink, all),
            nodes.collect(),
        )
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        operation.text(None, layout.bounds(), &self.words.concat());
        operation.traverse(&mut |operation| {
            let links = self.links.iter_mut().zip(&mut tree.children);
            for ((link, tree), layout) in links.zip(layout.children()) {
                let stop = link.stop.as_widget_mut();
                stop.operate(tree, layout, renderer, operation);
            }
        });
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
        let over = self.over(tree, layout, cursor);
        let links = self.links.iter_mut().zip(&mut tree.children);
        for (at, ((link, tree), layout)) in links.zip(layout.children()).enumerate() {
            let cursor = if over == Some(at) {
                cursor
            } else {
                mouse::Cursor::Unavailable
            };
            link.stop.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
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
        match self.over(tree, layout, cursor) {
            Some(at) if self.links[at].enabled => mouse::Interaction::Pointer,
            _ => mouse::Interaction::default(),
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
        let Some(seen) = bounds.intersection(viewport) else {
            return;
        };
        let colors = Colors::of(theme);
        let inks = [colors.accent_text(), colors.get(Colour::TextMuted)].map(Color::from);
        let state = tree.state.downcast_ref::<State<R::Paragraph>>();
        let mut drawn = state.drawn.borrow_mut();
        if let Some((_, room, size, font)) = &state.asked
            && drawn.0 != Some(inks)
        {
            *drawn = (Some(inks), self.paragraph(*room, *size, *font, Some(inks)));
        }
        let paragraph = &drawn.1;
        let least = paragraph.min_bounds();
        let at = bounds.position() + Vector::new(0.0, (bounds.height - least.height) / 2.0);
        renderer.fill_paragraph(paragraph, at, style.text_color, seen);
        let over = self.over(tree, layout, cursor);
        let foot = paragraph.size().0 * FOOT;
        for (nth, (link, lines)) in self.links.iter().zip(&state.places).enumerate() {
            let focused = holds_focus(&tree.children[nth]);
            for line in lines {
                let line = *line + (bounds.position() - Point::ORIGIN);
                let below = Rectangle {
                    y: line.center_y() + foot,
                    height: if over == Some(nth) { 2.0 } else { 1.0 },
                    ..line
                };
                if link.enabled {
                    fill(renderer, below, inks[0]);
                } else {
                    let (long, step) = DOTS;
                    let count = (line.width / step).ceil() as usize;
                    for x in (0..count).map(|dot| line.x + dot as f32 * step) {
                        let dot = Rectangle {
                            x,
                            width: long,
                            height: 1.0,
                            ..below
                        };
                        fill(renderer, dot, inks[1]);
                    }
                }
                if focused {
                    // Nearer than round other controls, or it would lie on the lines above and below.
                    let gap = if self.alone {
                        crate::theme::RING_GAP
                    } else {
                        0.0
                    };
                    let ring = renderer::Quad {
                        bounds: line.expand(gap + RING_WIDTH),
                        border: iced_core::border::rounded(RADIUS)
                            .width(RING_WIDTH)
                            .color(Color::from(colors.get(Colour::Text))),
                        ..renderer::Quad::default()
                    };
                    renderer.fill_quad(ring, Color::TRANSPARENT);
                }
            }
        }
    }
}

fn fill<R: iced_core::Renderer>(renderer: &mut R, bounds: Rectangle, color: Color) {
    let quad = renderer::Quad {
        bounds,
        ..renderer::Quad::default()
    };
    renderer.fill_quad(quad, color);
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use iced_core::renderer::Headless;
    use iced_widget::Renderer;

    use super::*;

    #[test]
    fn the_words_have_the_font_of_the_program() {
        let font = Font::with_name("Fira Sans");
        let made = <Renderer as Headless>::new(font, 16.0.into(), Some("tiny-skia"));
        let Poll::Ready(Some(renderer)) = pin!(made).poll(&mut Context::from_waker(Waker::noop()))
        else {
            panic!("tiny-skia always draws");
        };
        let mut lines: Lines<'_, (), Renderer> =
            Lines::new(vec![Part::Link(link("Help", Some(())))], None, true);
        let mut tree = Tree {
            tag: lines.tag(),
            state: lines.state(),
            children: lines.children(),
        };
        let limits = layout::Limits::new(Size::ZERO, Size::new(200.0, 100.0));
        lines.layout(&mut tree, &renderer, &limits);
        let state = tree
            .state
            .downcast_ref::<State<<Renderer as iced_core::text::Renderer>::Paragraph>>();
        assert_eq!(state.drawn.borrow().1.font(), font);
    }
}
