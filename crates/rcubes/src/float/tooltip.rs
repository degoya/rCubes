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
    Clipboard, Event, Font, Layout, Overlay, Point, Rectangle, Shell, Size, Theme, Vector, Widget,
    keyboard, layout, mouse, overlay, renderer, window,
};

use super::place::{self, GAP, Side};
use super::{is_press, paint};
use crate::Element;
use crate::access::{self, Info, Role, State as Told};
use crate::look;
use crate::shortcut::caps::{Laid, plain};
use crate::text::{SHORTENED, Size as TextSize};
use crate::theme::{self, Colors};

/// The name under which operations see the words of a [`Tooltip`] while they show, for
/// `Operation::container` and the place of all of them.
pub const TOOLTIP: Id = Id::new("tooltip");
/// The name under which operations see each control that a [`Tooltip`] explains, also while no words
/// show.
pub const EXPLAINED: Id = Id::new("explained");

/// Goes round a control and explains it, when the pointer has rested on it or the keyboard has
/// brought the focus there. A finger does not show it. A click or a key takes the words away until the pointer or the focus
/// comes anew. Clicks go through them.
///
/// Where a text in the control is [shortened](crate::text::shortened), the whole text comes first.
pub struct Tooltip<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    words: Cow<'a, str>,
    side: Side,
    look: look::Tooltip,
    drawn: bool,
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
            look: look::Tooltip::default(),
            drawn: false,
        }
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Tooltip) -> Self {
        self.look = look;
        self
    }

    /// What stands between two `` ` `` in the words is drawn as keys: ``"Saves the letter `Ctrl+S`"``. The
    /// marks are those of [`shortcut::Keys`](crate::shortcut::Keys).
    #[must_use]
    pub fn drawn_keys(mut self) -> Self {
        self.drawn = true;
        self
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

    /// Stands at the right of the control instead, or at its left where there is no room, for controls
    /// below each other.
    #[must_use]
    pub fn beside(mut self) -> Self {
        self.side = Side::Beside;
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
    /// The last one was a finger. The pointer stays where it was, but rests on nothing.
    finger: bool,
    since: Option<Instant>,
    /// What shows now.
    shown: Option<String>,
    /// Kept here, because iced draws only paragraphs that somebody still has.
    paragraph: Plain<P>,
    /// The same with drawn keys.
    laid: Option<Laid<P>>,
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
    fn look(
        &mut self,
        focused: bool,
        words: String,
        now: Instant,
        delay: Duration,
    ) -> Option<Instant> {
        if focused && !self.focused && !self.clicked {
            self.begin();
        }
        self.focused = focused;
        if !(self.over || focused) || self.quiet || words.is_empty() {
            self.since = None;
            self.shown = None;
            return None;
        }
        let end = *self.since.get_or_insert(now) + delay;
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
    Renderer: text::Renderer<Font = Font>,
{
    pass_on!(children, size, layout, mouse_interaction, draw);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Renderer::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Renderer::Paragraph> {
            over: false,
            focused: false,
            quiet: false,
            clicked: false,
            finger: false,
            since: None,
            shown: None,
            paragraph: Plain::default(),
            laid: None,
        })
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(Some(&EXPLAINED), layout.bounds());
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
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
            if !self.look.stays {
                state.hide();
            }
        }
        match event {
            Event::Touch(_) => {
                state.finger = true;
                // The next frame takes the words away.
                if state.shown.is_some() {
                    shell.request_redraw();
                }
            }
            Event::Mouse(_) => state.finger = false,
            _ => {}
        }
        let mut now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => Some(*now),
            _ => None,
        };
        if now.is_some() || matches!(event, Event::Mouse(_)) {
            let over =
                !state.finger && cursor.is_over(layout.bounds()) && cursor.is_over(*viewport);
            if over != state.over {
                state.over = over;
                if over {
                    state.begin();
                }
                if now.is_none() {
                    // The next frame knows what time it is, which is no matter without a delay.
                    now = self.look.delay.is_zero().then(crate::clock::now);
                    shell.request_redraw();
                }
            }
        }
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        if let Some(now) = now {
            let mut look = Look::default();
            content.operate(child, layout, renderer, &mut look);
            let own = (!self.words.is_empty()).then(|| self.words.to_string());
            let words: Vec<_> = look.shortened.into_iter().chain(own).collect();
            let focused = look.focused && !self.look.pointer_only;
            let before = state.shown.clone();
            if let Some(again) = state.look(focused, words.join("\n"), now, self.look.delay) {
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
            laid: self.drawn.then_some(&mut state.laid),
            face: layout.bounds() + moved,
            side: self.side,
            look: &self.look,
        })))
    }
}

struct Shown<'b, P: Paragraph> {
    words: &'b str,
    paragraph: &'b mut Plain<P>,
    laid: Option<&'b mut Option<Laid<P>>>,
    face: Rectangle,
    side: Side,
    look: &'b look::Tooltip,
}

impl<Message, Renderer> Overlay<Message, Theme, Renderer> for Shown<'_, Renderer::Paragraph>
where
    Renderer: text::Renderer<Font = Font>,
{
    fn layout(&mut self, renderer: &Renderer, window: Size) -> layout::Node {
        let edge = self.look.edge.unwrap_or(GAP);
        let most = place::within(window, edge).width.min(self.look.widest);
        let most = most - self.look.padding.x();
        let bounds = Size::new(most.max(0.0), f32::INFINITY);
        let size = (self.look.text).unwrap_or_else(|| TextSize::Note.of(renderer.default_size()));
        let font = self.look.font.unwrap_or_else(|| renderer.default_font());
        let shaping = if self.look.usual {
            Shaping::Advanced
        } else {
            Shaping::default()
        };
        let text = if let Some(laid) = &mut self.laid {
            let set = (size, font, shaping);
            laid.insert(Laid::new(self.words, bounds, set, Alignment::Default))
                .size()
        } else {
            self.paragraph.update(text::Text {
                content: self.words,
                bounds,
                size,
                line_height: LineHeight::default(),
                font,
                align_x: Alignment::Default,
                align_y: Vertical::Top,
                shaping,
                wrapping: Wrapping::WordOrGlyph,
            });
            self.paragraph.min_bounds()
        };
        // A whole dot, so that rounding breaks no line.
        let width = if self.look.usual {
            text.width.ceil()
        } else {
            text.width
        };
        let size = Size::new(width, text.height).expand(self.look.padding);
        let side = (self.side, self.look.gap);
        let mut place = place::at_edge(self.face, size, window, side, true, edge);
        if self.look.edge.is_some() && place.height < size.height {
            place.height = size.height;
            place.y = match self.side {
                Side::Above => edge,
                Side::Below | Side::Beside => (window.height - size.height - edge).max(edge),
            };
        }
        let card = layout::Node::new(place.size()).move_to(place.position());
        layout::Node::with_children(window, vec![card])
    }

    fn operate(&mut self, layout: Layout<'_>, _: &Renderer, operation: &mut dyn Operation) {
        let bounds = layout.child(0).bounds();
        let words = if self.laid.is_some() {
            Cow::from(plain(self.words))
        } else {
            self.words.into()
        };
        let info = Info {
            role: Role::Tooltip,
            label: words.to_string(),
            description: None,
            state: Told::default(),
        };
        operation.container(Some(&TOOLTIP), bounds);
        access::report(operation, None, bounds, &info, false);
        operation.text(None, bounds, &words);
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
        let card = self.look.paint.style(theme, ());
        paint::card(renderer, bounds, &card);
        let padding = self.look.padding;
        let at = Point::new(bounds.x + padding.left, bounds.y + padding.top);
        let usual = || Colors::of(theme).get(theme::Role::Text).into();
        let color = card.text_color.unwrap_or_else(usual);
        match self.laid.as_deref() {
            Some(Some(laid)) => laid.draw(renderer, theme, (at, color), bounds),
            _ => renderer.fill_paragraph(self.paragraph.raw(), at, color, bounds),
        }
    }
}

impl<'a, Message, Renderer> From<Tooltip<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    fn from(tooltip: Tooltip<'a, Message, Renderer>) -> Self {
        Self::new(tooltip)
    }
}
