//! Text that shortens itself to its room. iced's own text only clips, in the middle of a letter.

use std::borrow::Cow;

use iced_core::alignment::Vertical;
use iced_core::text::paragraph::Plain;
use iced_core::text::{
    Alignment, Difference, IntoFragment, LineHeight, Paragraph, Renderer, Shaping, Text, Wrapping,
};
use iced_core::widget::text::{Style, StyleFn, draw};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{Layout, Length, Rectangle, Theme, Widget, layout, mouse, renderer};

use super::{Cut, Size, cut, hidden};
use crate::Element;

/// A [`Shortened`] that has too little room gives its text to [`Operation::text`] under this name,
/// and under none when all of it shows. The text is always the whole one, so whoever lies around
/// the block, or a program that asks its window, can show it: in a hint, for the pointer and for
/// the keyboard.
pub const SHORTENED: Id = Id::new("rcubes.text.shortened");

/// Text that ends in an ellipsis where its room is too small, made by [`shortened`].
pub struct Shortened<'a, R: Renderer> {
    words: Cow<'a, str>,
    cut: Cut,
    size: Size,
    font: Option<R::Font>,
    width: Length,
    style: StyleFn<'a, Theme>,
}

/// Text that shortens itself to its room, measured in its real font. It loses its end when
/// [`Shortened::cut`] says nothing else. What would hide in it is written out, as
/// [`reveal`](super::reveal) does.
pub fn shortened<'a, R: Renderer>(words: impl IntoFragment<'a>) -> Shortened<'a, R> {
    Shortened {
        words: words.into_fragment(),
        cut: Cut::End,
        size: Size::Body,
        font: None,
        width: Length::Shrink,
        style: Box::new(|_| Style::default()),
    }
}

impl<'a, R: Renderer> Shortened<'a, R> {
    /// Which part goes.
    #[must_use]
    pub fn cut(mut self, cut: Cut) -> Self {
        self.cut = cut;
        self
    }

    /// The size, from the default text size of the window.
    #[must_use]
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Another font than that of the window.
    #[must_use]
    pub fn font(mut self, font: impl Into<R::Font>) -> Self {
        self.font = Some(font.into());
        self
    }

    /// The width. Without this it is as wide as its text, and at most as wide as its room.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// The colour, such as [`muted`](super::muted). Without this it is that of the text around it.
    #[must_use]
    pub fn style(mut self, style: impl Fn(&Theme) -> Style + 'a) -> Self {
        self.style = Box::new(style);
        self
    }
}

/// What was measured last, so that a frame without a change measures nothing.
struct State<P: Paragraph> {
    words: String,
    cut: Cut,
    /// The words with everything written out that would hide.
    whole: String,
    short: bool,
    paragraph: Plain<P>,
}

#[cfg(test)]
thread_local! {
    static MEASURED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

impl<Message, R: Renderer> Widget<Message, Theme, R> for Shortened<'_, R> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<R::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<R::Paragraph> {
            words: String::new(),
            cut: Cut::End,
            whole: String::new(),
            short: false,
            paragraph: Plain::default(),
        })
    }

    fn size(&self) -> iced_core::Size<Length> {
        iced_core::Size::new(self.width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let state = tree.state.downcast_mut::<State<R::Paragraph>>();
        layout::sized(limits, self.width, Length::Shrink, |limits| {
            let room = limits.max().width;
            let wrapping = match self.cut {
                Cut::Lines(_) => Wrapping::WordOrGlyph,
                _ => Wrapping::None,
            };
            let format = Text {
                content: (),
                bounds: iced_core::Size::new(room, f32::INFINITY),
                size: self.size.of(renderer.default_size()),
                line_height: LineHeight::default(),
                font: self.font.unwrap_or_else(|| renderer.default_font()),
                align_x: Alignment::Default,
                align_y: Vertical::Top,
                shaping: Shaping::Advanced,
                wrapping,
            };
            let paragraph = &mut state.paragraph;
            let same_words = state.words == self.words && state.cut == self.cut;
            // This also sees a font that was loaded later.
            if same_words && paragraph.raw().compare(format) == Difference::None {
                return paragraph.min_bounds();
            }
            if !same_words {
                self.words.as_ref().clone_into(&mut state.words);
                state.cut = self.cut;
                state.whole = match self.cut {
                    Cut::Lines(_) => hidden::reveal_lines(&self.words),
                    _ => hidden::reveal(&self.words),
                }
                .into_owned();
            }
            let line = format.line_height.to_absolute(format.size).0;
            // Half a dot, so that rounding does not cut a text that has exactly its own width.
            let short = cut::shorten(&state.whole, self.cut, |part| {
                #[cfg(test)]
                MEASURED.set(MEASURED.get() + 1);
                paragraph.update(format.with_content(part));
                match self.cut {
                    Cut::Lines(lines) => {
                        paragraph.min_height() <= line * f32::from(lines.max(1)) + 0.5
                    }
                    _ => paragraph.min_width() <= room + 0.5,
                }
            });
            state.short = short.is_some();
            let shown = short.as_deref().unwrap_or(&state.whole);
            paragraph.update(format.with_content(shown));
            paragraph.min_bounds()
        })
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &R,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_ref::<State<R::Paragraph>>();
        let id = state.short.then_some(SHORTENED);
        operation.text(id.as_ref(), layout.bounds(), &state.whole);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        // Not even the ellipsis may lie on a neighbour.
        if let Some(seen) = bounds.intersection(viewport) {
            let state = tree.state.downcast_ref::<State<R::Paragraph>>();
            let paragraph = state.paragraph.raw();
            draw(
                renderer,
                style,
                bounds,
                paragraph,
                (self.style)(theme),
                &seen,
            );
        }
    }
}

impl<'a, Message, R: Renderer + 'a> From<Shortened<'a, R>> for Element<'a, Message, R> {
    fn from(text: Shortened<'a, R>) -> Self {
        Element::new(text)
    }
}

#[cfg(test)]
mod tests {
    use iced_runtime::Task;
    use rcubes_test::Rig;

    use super::*;

    struct App {
        words: String,
        cut: Cut,
        width: Length,
    }

    const LONG: &str = "The report of the third quarter lies in the folder of the department.docx";

    fn view(app: &App) -> rcubes_test::Element<'_, ()> {
        shortened(&*app.words).cut(app.cut).width(app.width).into()
    }

    fn rig(words: &str, cut: Cut, width: f32) -> Rig<App, ()> {
        let app = App {
            words: words.to_owned(),
            cut,
            width: Length::Shrink,
        };
        Rig::new(app, view, |_, ()| Task::none(), (width, 200.0))
    }

    /// What it tells: its text, its place, and whether it is shortened.
    #[derive(Default)]
    struct Told(Vec<(String, Rectangle, bool)>);

    impl Operation for Told {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
            visit(self);
        }
        fn text(&mut self, id: Option<&Id>, bounds: Rectangle, text: &str) {
            self.0
                .push((text.to_owned(), bounds, id == Some(&SHORTENED)));
        }
    }

    fn told(rig: &mut Rig<App, ()>) -> (String, Rectangle, bool) {
        let mut told = Told::default();
        rig.operate(&mut told);
        told.0.pop().expect("one text")
    }

    #[test]
    fn it_tells_the_whole_text_and_whether_it_is_shortened() {
        for cut in [Cut::End, Cut::Middle, Cut::Start, Cut::Lines(2)] {
            let mut rig = rig(LONG, cut, 1000.0);
            let (text, place, short) = told(&mut rig);
            assert_eq!((text.as_str(), short), (LONG, false), "{cut:?}");
            assert!(place.width < 1000.0);
            rig.resize((120.0, 200.0));
            let (text, place, short) = told(&mut rig);
            assert_eq!((text.as_str(), short), (LONG, true), "{cut:?}");
            assert!(place.width <= 120.0 && place.width > 60.0, "{place:?}");
            rig.resize((1000.0, 200.0));
            assert!(!told(&mut rig).2, "it grows again");
            rig.resize((120.0, 200.0));
            rig.app.words = "Short".to_owned();
            let (text, _, short) = told(&mut rig);
            assert_eq!((text.as_str(), short), ("Short", false));
        }
    }

    #[test]
    fn its_own_width_is_enough() {
        for words in [LONG, "Übersicht", "WAVE To", "👨\u{200d}👩\u{200d}👧 fi"] {
            let width = told(&mut rig(words, Cut::End, 1000.0)).1.width;
            assert!(!told(&mut rig(words, Cut::End, width)).2, "{words}");
            assert!(told(&mut rig(words, Cut::End, width - 2.0)).2, "{words}");
        }
    }

    #[test]
    fn it_takes_as_many_lines_as_it_may() {
        let height = |lines| told(&mut rig(LONG, Cut::Lines(lines), 120.0)).1.height;
        let one = height(1);
        assert!((height(2) - 2.0 * one).abs() < 0.1);
        assert!((height(3) - 3.0 * one).abs() < 0.1);
        assert!((height(0) - one).abs() < 0.1, "no line at all is one");
        assert!(!told(&mut rig(LONG, Cut::Lines(9), 120.0)).2);
        let breaks = told(&mut rig("one\ntwo\nthree", Cut::Lines(2), 500.0));
        assert_eq!((breaks.0.as_str(), breaks.2), ("one\ntwo\nthree", true));
    }

    #[test]
    fn it_measures_only_after_a_change() {
        let mut rig = rig(LONG, Cut::Middle, 150.0);
        let measured = |rig: &mut Rig<App, ()>| {
            MEASURED.set(0);
            rig.frame();
            MEASURED.get()
        };
        assert_eq!(measured(&mut rig), 0);
        rig.app.words.push('x');
        assert!(measured(&mut rig) > 0);
        assert_eq!(measured(&mut rig), 0);
        rig.app.cut = Cut::End;
        assert!(measured(&mut rig) > 0);
        assert_eq!(measured(&mut rig), 0);
    }

    #[test]
    fn a_name_cannot_hide_its_ending() {
        let mut rig = rig("photo\u{202e}gpj.exe", Cut::Middle, 500.0);
        assert_eq!(told(&mut rig).0, "photo\\u{202e}gpj.exe");
    }

    #[test]
    fn nothing_is_drawn_outside() {
        let theme = Theme::Light;
        let ground = theme.palette().background.into_rgba8();
        for (cut, width) in [(Cut::End, 4.0), (Cut::Start, 60.0), (Cut::Lines(2), 60.0)] {
            let mut rig = rig(LONG, cut, 200.0);
            rig.app.width = Length::Fixed(width);
            let (size, dots) = rig.picture(&theme, 1.0);
            let drawn: Vec<u32> = (0..size.width * size.height)
                .filter(|at| dots[*at as usize * 4..][..4] != ground)
                .map(|at| at % size.width)
                .collect();
            assert!(!drawn.is_empty());
            assert!(drawn.iter().all(|x| f64::from(*x) < f64::from(width)));
        }
    }
}
