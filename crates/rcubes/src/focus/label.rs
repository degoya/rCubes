//! A text that shows its letter.

use std::ops::Range;

use iced_core::alignment::Vertical;
use iced_core::text::{self, Alignment, Paragraph as _, Span, Text, Wrapping, paragraph::Plain};
use iced_core::widget::text::{Format, Style, draw, layout as lay_out};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Event, Font, Layout, Length, Pixels, Rectangle, Shell, Size, Theme, Vector,
    Widget, border, keyboard, layout, mouse, renderer, window,
};

use super::{Marked, letters};
use crate::Element;
use crate::text::Size as Step;
use crate::theme::{Colors, Role};

/// The text of a control with its letter, underlined while Alt is held. It has the colour of the
/// text around it and stays on one line, unless it may [`wrap`](Self::wrap).
#[derive(Debug, Clone)]
pub struct Label {
    marked: Marked,
    size: Option<Pixels>,
    font: Option<Font>,
    always: bool,
    step: Step,
    wrap: Option<Alignment>,
    breaks: Wrapping,
}

impl Label {
    /// Shows a text whose letter is read.
    pub fn new(marked: Marked) -> Self {
        Self {
            marked,
            size: None,
            font: None,
            always: false,
            step: Step::Body,
            wrap: None,
            breaks: Wrapping::WordOrGlyph,
        }
    }

    /// The size of the text, else that of the program.
    #[must_use]
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// The font of the text, else that of the program.
    #[must_use]
    pub fn font(mut self, font: impl Into<Option<Font>>) -> Self {
        self.font = font.into();
        self
    }

    /// Whether the letter is always underlined, not only while Alt is held.
    #[must_use]
    pub fn underlined(mut self, always: bool) -> Self {
        self.always = always;
        self
    }

    /// The size beside that of the program.
    pub(crate) fn step(mut self, step: Step) -> Self {
        self.step = step;
        self
    }

    /// Runs over several lines where the room is narrow, and breaks a word that is longer than a
    /// line. The lines are aligned like this.
    #[must_use]
    pub fn wrap(mut self, align: impl Into<Alignment>) -> Self {
        self.wrap = Some(align.into());
        self
    }

    /// Where a text that may [`wrap`](Self::wrap) is broken.
    pub(crate) fn breaks(mut self, breaks: Wrapping) -> Self {
        self.breaks = breaks;
        self
    }
}

struct State<P: text::Paragraph> {
    paragraph: Plain<P>,
    held: bool,
}

impl<Message, Renderer: text::Renderer<Font = Font>> Widget<Message, Theme, Renderer> for Label {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Renderer::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Renderer::Paragraph> {
            paragraph: Plain::default(),
            held: false,
        })
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();
        let size = self.size;
        let size = size.unwrap_or_else(|| self.step.of(renderer.default_size()));
        let format = Format {
            size: Some(size),
            font: self.font,
            align_x: self.wrap.unwrap_or_default(),
            align_y: Vertical::Center,
            wrapping: self.wrap.map_or(Wrapping::None, |_| self.breaks),
            ..Format::default()
        };
        lay_out(
            &mut state.paragraph,
            renderer,
            limits,
            &self.marked.text,
            format,
        )
    }

    fn operate(
        &mut self,
        _: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.text(None, layout.bounds(), &self.marked.text);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _: Layout<'_>,
        _: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) {
        let held = match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                letters::held(*modifiers)
            }
            // Alt+Tab: the window does not hear that Alt is let go.
            Event::Window(window::Event::Unfocused) => false,
            _ => return,
        };
        let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();
        if state.held != held {
            state.held = held;
            if self.marked.letter.is_some() {
                shell.request_redraw();
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State<Renderer::Paragraph>>();
        let (bounds, paragraph) = (layout.bounds(), state.paragraph.raw());
        for part in &self.marked.found {
            for part in place(paragraph, &self.marked.text, part.clone()) {
                mark(renderer, theme, part + Vector::new(bounds.x, bounds.y));
            }
        }
        draw(
            renderer,
            style,
            bounds,
            paragraph,
            Style::default(),
            viewport,
        );
        let Some(letter) = self.marked.at.filter(|_| state.held || self.always) else {
            return;
        };
        let parts = place(paragraph, &self.marked.text, letter..letter + 1);
        if let Some(letter) = parts.first() {
            // As iced underlines: a little below the foot of the letters.
            let line = Rectangle {
                x: bounds.x + letter.x,
                y: bounds.y + letter.center_y() + paragraph.size().0 * 0.42,
                width: letter.width,
                height: 1.0,
            };
            let quad = renderer::Quad {
                bounds: line,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, style.text_color);
        }
    }
}

/// The ground of what a search found, with an edge, so that it is not told by its colour alone.
pub(crate) fn mark<R: iced_core::Renderer>(renderer: &mut R, theme: &Theme, bounds: Rectangle) {
    let colors = Colors::of(theme);
    let quad = renderer::Quad {
        bounds,
        border: border::rounded(2).width(1).color(colors.accent_text()),
        ..renderer::Quad::default()
    };
    renderer.fill_quad(quad, Color::from(colors.get(Role::Selection)));
}

/// Where some letters lie, one place for each line. Only parts of a text tell their place, so it is
/// laid out once more in three parts. That happens only while Alt is held or a search is on.
pub(crate) fn place<P: text::Paragraph>(
    paragraph: &P,
    text: &str,
    letters: Range<usize>,
) -> Vec<Rectangle> {
    let byte = |at| {
        text.char_indices()
            .nth(at)
            .map_or(text.len(), |(byte, _)| byte)
    };
    let (rest, after) = text.split_at(byte(letters.end));
    let (before, letters) = rest.split_at(byte(letters.start));
    let parts = [before, letters, after].map(Span::<(), P::Font>::new);
    let parted = P::with_spans(Text {
        content: &parts[..],
        bounds: paragraph.bounds(),
        size: paragraph.size(),
        line_height: paragraph.line_height(),
        font: paragraph.font(),
        align_x: paragraph.align_x(),
        align_y: paragraph.align_y(),
        shaping: paragraph.shaping(),
        wrapping: paragraph.wrapping(),
    });
    parted.span_bounds(1)
}

impl<'a, Message, Renderer> From<Label> for Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    fn from(label: Label) -> Self {
        Self::new(label)
    }
}

#[cfg(test)]
mod tests {
    use iced_runtime::Task;
    use rcubes_test::Rig;

    use super::*;

    /// The rows of dots that change while Alt is held.
    fn underlined(width: f32) -> Vec<u32> {
        fn view((): &()) -> rcubes_test::Element<'_, ()> {
            let label =
                Label::new(Marked::parse("Empty the &folder")).wrap(text::Alignment::Center);
            label.into()
        }
        let mut rig = Rig::new((), view, |(), ()| Task::none(), (width, 60.0));
        let (size, before) = rig.picture(&Theme::Light, 1.0);
        let alt = keyboard::Event::ModifiersChanged(letters::HELD);
        rig.send(Event::Keyboard(alt));
        let (_, after) = rig.picture(&Theme::Light, 1.0);
        let rows = before.chunks(size.width as usize * 4);
        let rows = rows.zip(after.chunks(size.width as usize * 4)).zip(0..);
        rows.filter(|((before, after), _)| before != after)
            .map(|(_, row)| row)
            .collect()
    }

    #[test]
    fn the_letter_is_underlined_on_its_line() {
        for (width, line) in [(300.0, 0), (90.0, 1)] {
            let rows = underlined(width);
            assert!((1..=2).contains(&rows.len()), "{rows:?}");
            assert!(rows.iter().all(|row| row / 21 == line), "{rows:?}");
        }
    }
}
