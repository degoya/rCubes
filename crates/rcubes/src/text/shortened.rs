//! Text that shortens itself to its room. iced's own text only clips, in the middle of a letter.

use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;

use iced_core::alignment::Vertical;
use iced_core::text::paragraph::Plain;
use iced_core::text::{
    Alignment, Difference, IntoFragment, LineHeight, Paragraph, Renderer, Shaping, Text, Wrapping,
};
use iced_core::widget::text::{Style, StyleFn, draw};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Layout, Length, Pixels, Rectangle, Theme, Vector, Widget, layout, mouse, renderer,
};

use super::{Cut, Size, cut, hidden};
use crate::Element;
use crate::focus::{mark, place};
use crate::search::Query;

/// A [`Shortened`] that has too little room gives its text to [`Operation::text`] under this name,
/// and under none when all of it shows. The text is the whole one, so whoever lies around
/// the block, or a program that asks its window, can show it: in a hint, for the pointer and for
/// the keyboard. With [`Shortened::tells_shown`] it is what shows.
pub const SHORTENED: Id = Id::new("rcubes.text.shortened");

/// Text that ends in an ellipsis where its room is too small, made by [`shortened`].
pub struct Shortened<'a, R: Renderer> {
    words: Cow<'a, str>,
    /// What is told in their place when they are short.
    long: Option<String>,
    silent: bool,
    /// Another font whose room it takes, too.
    also: Option<Option<R::Font>>,
    shown: bool,
    as_is: bool,
    noted: Option<Rc<Cell<bool>>>,
    cut: Cut,
    size: Size,
    points: Option<Pixels>,
    shaping: Shaping,
    font: Option<R::Font>,
    width: Length,
    style: StyleFn<'a, Theme>,
    found: Option<Query>,
}

/// Text that shortens itself to its room, measured in its real font. It loses its end when
/// [`Shortened::cut`] says nothing else. What would hide in it is written out, as
/// [`reveal`](super::reveal) does.
pub fn shortened<'a, R: Renderer>(words: impl IntoFragment<'a>) -> Shortened<'a, R> {
    Shortened {
        words: words.into_fragment(),
        long: None,
        silent: false,
        also: None,
        shown: false,
        as_is: false,
        noted: None,
        cut: Cut::End,
        size: Size::Body,
        points: None,
        shaping: Shaping::Advanced,
        font: None,
        width: Length::Shrink,
        style: Box::new(|_| Style::default()),
        found: None,
    }
}

impl<'a, R: Renderer> Shortened<'a, R> {
    /// Which part goes.
    #[must_use]
    pub fn cut(mut self, cut: Cut) -> Self {
        self.cut = cut;
        self
    }

    /// Tells these words and not its own when it is short, such as the path of a name.
    pub(crate) fn told(mut self, words: String) -> Self {
        self.long = Some(words);
        self
    }

    /// Tells only what is left of the words, and not the whole of them. That is for a program whose
    /// tests compare the texts of a page with the room they have. A hint and a screen reader do not
    /// get the whole text then.
    #[must_use]
    pub fn tells_shown(mut self) -> Self {
        self.shown = true;
        self
    }

    /// Writes into this whether it is short, each time it is laid out. A program that needs that in its
    /// view keeps the cell, and one that builds what stands beside it later gives a new one.
    #[must_use]
    pub fn notes_short(mut self, is_short: Rc<Cell<bool>>) -> Self {
        self.noted = Some(is_short);
        self
    }

    /// Leaves the words as they are instead of [writing out](super::reveal) what hides in them. Only for
    /// words that nobody else can choose: a name of a file may pass for another one then.
    #[must_use]
    pub fn as_is(mut self) -> Self {
        self.as_is = true;
        self
    }

    /// Tells nothing, because it only makes room.
    pub(crate) fn silent(mut self) -> Self {
        self.silent = true;
        self
    }

    /// At least as large as its words are in this font, too, or in that of the window.
    pub(crate) fn also_in(mut self, font: Option<R::Font>) -> Self {
        self.also = Some(font);
        self
    }

    /// The size, from the default text size of the window.
    #[must_use]
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Exactly so large, whatever the size of the window.
    #[must_use]
    pub fn points(mut self, points: impl Into<Pixels>) -> Self {
        self.points = Some(points.into());
        self
    }

    /// How the letters are set, for a program that sets all its texts this way.
    pub(crate) fn shaping(mut self, shaping: Shaping) -> Self {
        self.shaping = shaping;
        self
    }

    /// Marks what a search found, in what is left of the words.
    pub fn found(mut self, query: Option<&Query>) -> Self {
        self.found = query.cloned();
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

/// How much room `words` take in this format, at most so many lines.
fn taken<P: Paragraph>(
    to: &mut Plain<P>,
    format: Text<(), P::Font>,
    words: &str,
    cut: Cut,
) -> iced_core::Size {
    to.update(format.with_content(words));
    let line = format.line_height.to_absolute(format.size).0;
    let most = match cut {
        Cut::Lines(lines) => line * f32::from(lines.max(1)),
        _ => line,
    };
    iced_core::Size::new(to.min_width(), to.min_height().min(most))
}

fn larger(size: iced_core::Size, other: Option<iced_core::Size>) -> iced_core::Size {
    other.map_or(size, |other| {
        iced_core::Size::new(size.width.max(other.width), size.height.max(other.height))
    })
}

/// What was measured last, so that a frame without a change measures nothing.
struct State<P: Paragraph> {
    words: String,
    cut: Cut,
    as_is: bool,
    /// The words with everything written out that would hide, unless they are to stay as they are.
    whole: String,
    short: bool,
    room: f32,
    paragraph: Plain<P>,
    /// The words in the other font whose room it takes, too.
    other: Plain<P>,
}

#[cfg(test)]
thread_local! {
    static MEASURED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// How often texts were measured since this was asked last.
#[cfg(test)]
pub(crate) fn measured() -> u32 {
    MEASURED.replace(0)
}

impl<Message, R: Renderer> Widget<Message, Theme, R> for Shortened<'_, R> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<R::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<R::Paragraph> {
            words: String::new(),
            cut: Cut::End,
            as_is: false,
            whole: String::new(),
            short: false,
            room: 0.0,
            paragraph: Plain::default(),
            other: Plain::default(),
        })
    }

    fn size(&self) -> iced_core::Size<Length> {
        iced_core::Size::new(self.width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let state = tree.state.downcast_mut::<State<R::Paragraph>>();
        let node = layout::sized(limits, self.width, Length::Shrink, |limits| {
            let room = limits.max().width;
            state.room = room;
            let wrapping = match self.cut {
                Cut::Lines(_) => Wrapping::WordOrGlyph,
                _ => Wrapping::None,
            };
            let format = Text {
                content: (),
                bounds: iced_core::Size::new(room, f32::INFINITY),
                size: (self.points).unwrap_or_else(|| self.size.of(renderer.default_size())),
                line_height: LineHeight::default(),
                font: self.font.unwrap_or_else(|| renderer.default_font()),
                align_x: Alignment::Default,
                align_y: Vertical::Top,
                shaping: self.shaping,
                wrapping,
            };
            let also = self.also.map(|font| Text {
                font: font.unwrap_or_else(|| renderer.default_font()),
                ..format
            });
            let paragraph = &mut state.paragraph;
            let same_words =
                state.words == self.words && (state.cut, state.as_is) == (self.cut, self.as_is);
            // This also sees a font that was loaded later.
            if same_words && paragraph.raw().compare(format) == Difference::None {
                let other =
                    also.map(|other| taken(&mut state.other, other, &state.whole, self.cut));
                return larger(paragraph.min_bounds(), other);
            }
            if !same_words {
                self.words.as_ref().clone_into(&mut state.words);
                (state.cut, state.as_is) = (self.cut, self.as_is);
                state.whole = match self.cut {
                    _ if self.as_is => Cow::Borrowed(&*self.words),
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
            let other = also.map(|other| taken(&mut state.other, other, &state.whole, self.cut));
            larger(paragraph.min_bounds(), other)
        });
        if let Some(noted) = &self.noted {
            noted.set(state.short);
        }
        node
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &R,
        operation: &mut dyn Operation,
    ) {
        if self.silent {
            return;
        }
        let state = tree.state.downcast_ref::<State<R::Paragraph>>();
        let id = state.short.then_some(SHORTENED);
        let long = self.long.as_ref().filter(|_| state.short);
        let words = if self.shown {
            state.paragraph.content()
        } else {
            long.unwrap_or(&state.whole)
        };
        operation.text(id.as_ref(), layout.bounds(), words);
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
        let state = tree.state.downcast_ref::<State<R::Paragraph>>();
        // Not even the ellipsis may lie on a neighbour. The last letter may reach a little over its own
        // width, where there is room, and the first one a little before its place.
        let width = (bounds.width + 1.0).min(state.room).max(bounds.width);
        let whole = Rectangle {
            x: bounds.x - 1.0,
            width: width + 1.0,
            ..bounds
        };
        if let Some(seen) = whole.intersection(viewport) {
            let paragraph = state.paragraph.raw();
            if let Some(query) = &self.found {
                let words = state.paragraph.content();
                for part in query.marks(words) {
                    for part in place(paragraph, words, part) {
                        let part = part + Vector::new(bounds.x, bounds.y);
                        if let Some(part) = part.intersection(&seen) {
                            mark(renderer, theme, part);
                        }
                    }
                }
            }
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
        rcubes_test::load_font(crate::icon::FONT);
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
    fn a_program_can_hear_what_shows() {
        let view = |_: &()| -> rcubes_test::Element<'_, ()> {
            shortened(LONG).cut(Cut::Middle).tells_shown().into()
        };
        for (width, short) in [(1000.0, false), (120.0, true)] {
            let mut rig = Rig::new((), view, |(), ()| Task::none(), (width, 200.0));
            let mut told = Told::default();
            rig.operate(&mut told);
            let (words, _, id) = told.0.pop().expect("one text");
            assert_eq!(
                (words.contains('…'), words == LONG, id),
                (short, !short, short)
            );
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
            // Another test may do that at any time, and then every text is measured again.
            let loads = std::thread::spawn(|| rcubes_test::load_font(crate::icon::FONT));
            loads.join().expect("a font");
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
    fn a_program_can_learn_that_it_is_short_and_leave_the_words_as_they_are() {
        type Own = (Rc<Cell<bool>>, bool);
        const NAME: &str = "One\u{ad}     two\u{200b} and what else belongs to it";
        let view = |(is_short, as_is): &Own| -> rcubes_test::Element<'_, ()> {
            let text = shortened(NAME).notes_short(Rc::clone(is_short));
            if *as_is { text.as_is() } else { text }.into()
        };
        let own = (Rc::default(), false);
        let mut rig = Rig::new(own, view, |_, ()| Task::none(), (1000.0, 200.0));
        for (width, is_short) in [(1000.0, false), (60.0, true), (1000.0, false)] {
            rig.resize((width, 200.0));
            assert_eq!(rig.app.0.get(), is_short, "{width}");
            // Also where nothing is measured anew.
            rig.app.0 = Rc::default();
            rig.frame();
            assert_eq!(rig.app.0.get(), is_short, "{width}");
        }
        assert!(rig.texts()[0].0.contains("\\u{20}"));
        rig.app.1 = true;
        assert_eq!(rig.texts()[0].0, NAME);
        rig.app.1 = false;
        assert!(rig.texts()[0].0.contains("\\u{200b}"));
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
