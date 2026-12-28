//! Words that explain a control.

use std::borrow::Cow;
use std::time::Duration;

use iced_core::alignment::Vertical;
use iced_core::text::paragraph::Plain;
use iced_core::text::{self, Alignment, IntoFragment, LineHeight, Paragraph, Shaping, Wrapping};
use iced_core::time::Instant;
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Layout, Overlay, Point, Rectangle, Shell, Size, Theme, Vector, Widget,
    keyboard, layout, mouse, overlay, renderer, window,
};

use super::place::{self, Side, room};
use super::{is_press, paint};
use crate::Element;
use crate::access::{self, Info, Role, State as Told};
use crate::text::{SHORTENED, Size as TextSize};
use crate::theme::{self, Colors, RADIUS, space};

/// So long the pointer or the focus rests on a control before its words show.
const DELAY: Duration = Duration::from_millis(500);
const PADDING: Size = Size::new(space::SMALL, space::TINY);
/// Longer texts break into lines.
const WIDEST: f32 = 340.0;

/// Goes round a control and explains it, when the pointer has rested on it or the keyboard has
/// brought the focus there. A click or a key takes the words away until the pointer or the focus
/// comes anew. Clicks go through them.
///
/// Where a text in the control is [shortened](crate::text::shortened), the whole text comes first.
pub struct Tooltip<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    words: Cow<'a, str>,
    side: Side,
}

impl<'a, Message, Renderer> Tooltip<'a, Message, Renderer> {
    /// Explains the control with these words, right below it.
    pub fn new(
        content: impl Into<Element<'a, Message, Renderer>>,
        words: impl IntoFragment<'a>,
    ) -> Self {
        Self {
            content: content.into(),
            words: words.into_fragment(),
            side: Side::Below,
        }
    }

    /// Shows only what is shortened in the content, and nothing when all of it has room.
    pub fn whole(content: impl Into<Element<'a, Message, Renderer>>) -> Self {
        Self::new(content, "")
    }

    /// Stands above the control instead.
    #[must_use]
    pub fn above(mut self) -> Self {
        self.side = Side::Above;
        self
    }
}

struct State<P: Paragraph> {
    over: bool,
    focused: bool,
    /// Taken away by a click or a key.
    quiet: bool,
    /// The last thing that went down was a button or a finger, so a focus is none of the keyboard.
    clicked: bool,
    since: Option<Instant>,
    /// What shows now.
    shown: Option<String>,
    /// Kept here, because iced draws only paragraphs that somebody still has.
    paragraph: Plain<P>,
}

impl<P: Paragraph> State<P> {
    fn begin(&mut self) {
        self.quiet = false;
        self.since = None;
    }

    fn hide(&mut self) {
        self.quiet = self.over || self.focused;
        self.since = None;
        self.shown = None;
    }

    /// Looks what belongs there now, once for each frame. Returns when to look again.
    fn look(&mut self, focused: bool, words: String, now: Instant) -> Option<Instant> {
        if focused && !self.focused && !self.clicked {
            self.begin();
        }
        self.focused = focused;
        if !(self.over || focused) || self.quiet || words.is_empty() {
            self.since = None;
            self.shown = None;
            return None;
        }
        let end = *self.since.get_or_insert(now) + DELAY;
        if self.shown.is_none() && now < end {
            return Some(end);
        }
        self.shown = Some(words);
        None
    }
}

/// What the content says about itself.
#[derive(Default)]
struct Look {
    focused: bool,
    shortened: Vec<String>,
}

impl Operation for Look {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        self.focused |= state.is_focused();
    }

    fn text(&mut self, id: Option<&Id>, _: Rectangle, text: &str) {
        if id == Some(&SHORTENED) {
            self.shortened.push(text.to_owned());
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Tooltip<'_, Message, Renderer>
where
    Renderer: text::Renderer,
{
    pass_on!(children, size, layout, operate, mouse_interaction, draw);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Renderer::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Renderer::Paragraph> {
            over: false,
            focused: false,
            quiet: false,
            clicked: false,
            since: None,
            shown: None,
            paragraph: Plain::default(),
        })
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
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
        let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();
        let (child, content) = (&mut tree.children[0], self.content.as_widget_mut());
        let had = state.shown.is_some();
        let key = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
        let press = is_press(event);
        if key || press {
            state.clicked = press;
            state.hide();
        }
        let frame = match event {
            Event::Window(window::Event::RedrawRequested(now)) => Some(*now),
            _ => None,
        };
        if frame.is_some() || matches!(event, Event::Mouse(_)) {
            let over = cursor.is_over(layout.bounds()) && cursor.is_over(*viewport);
            if over != state.over {
                state.over = over;
                if over {
                    state.begin();
                }
                // The next frame knows what time it is.
                if frame.is_none() {
                    shell.request_redraw();
                }
            }
        }
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        if let Some(now) = frame {
            let mut look = Look::default();
            content.operate(child, layout, renderer, &mut look);
            let own = (!self.words.is_empty()).then(|| self.words.to_string());
            let words: Vec<_> = look.shortened.into_iter().chain(own).collect();
            let before = state.shown.clone();
            if let Some(again) = state.look(look.focused, words.join("\n"), now) {
                shell.request_redraw_at(again);
            }
            if state.shown != before {
                shell.invalidate_layout();
            }
        } else if had && state.shown.is_none() {
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }

    /// What the control opens has the place for itself.
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();
        let content = self.content.as_widget_mut();
        let opened = content.overlay(&mut tree.children[0], layout, renderer, viewport, moved);
        if opened.is_some() {
            return opened;
        }
        Some(overlay::Element::new(Box::new(Shown {
            words: state.shown.as_deref()?,
            paragraph: &mut state.paragraph,
            face: layout.bounds() + moved,
            side: self.side,
        })))
    }
}

struct Shown<'b, P: Paragraph> {
    words: &'b str,
    paragraph: &'b mut Plain<P>,
    face: Rectangle,
    side: Side,
}

impl<Message, Renderer> Overlay<Message, Theme, Renderer> for Shown<'_, Renderer::Paragraph>
where
    Renderer: text::Renderer,
{
    fn layout(&mut self, renderer: &Renderer, window: Size) -> layout::Node {
        let most = room(window).width.min(WIDEST) - 2.0 * PADDING.width;
        self.paragraph.update(text::Text {
            content: self.words,
            bounds: Size::new(most.max(0.0), f32::INFINITY),
            size: TextSize::Note.of(renderer.default_size()),
            line_height: LineHeight::default(),
            font: renderer.default_font(),
            align_x: Alignment::Default,
            align_y: Vertical::Top,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::WordOrGlyph,
        });
        let text = self.paragraph.min_bounds();
        // A whole dot, so that rounding breaks no line.
        let size = Size::new(text.width.ceil(), text.height) + PADDING * 2.0;
        let place = place::at(self.face, size, window, self.side, true);
        let card = layout::Node::new(place.size()).move_to(place.position());
        layout::Node::with_children(window, vec![card])
    }

    fn operate(&mut self, layout: Layout<'_>, _: &Renderer, operation: &mut dyn Operation) {
        let bounds = layout.child(0).bounds();
        let info = Info {
            role: Role::Tooltip,
            label: self.words.to_owned(),
            description: None,
            state: Told::default(),
        };
        access::report(operation, None, bounds, &info, false);
        operation.text(None, bounds, self.words);
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
    ) {
        let bounds = layout.child(0).bounds();
        paint::card(renderer, theme, bounds, RADIUS);
        let at = Point::new(bounds.x + PADDING.width, bounds.y + PADDING.height);
        let color = Colors::of(theme).get(theme::Role::Text).into();
        renderer.fill_paragraph(self.paragraph.raw(), at, color, bounds);
    }
}

impl<'a, Message, Renderer> From<Tooltip<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer + 'a,
{
    fn from(tooltip: Tooltip<'a, Message, Renderer>) -> Self {
        Self::new(tooltip)
    }
}
