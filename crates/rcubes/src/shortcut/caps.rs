//! Keys that are drawn as keys: in words, in a tooltip and in a menu.

use iced_core::alignment::Vertical;
use iced_core::text::{Alignment, LineHeight, Paragraph, Renderer, Shaping, Span, Text, Wrapping};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Border, Color, Font, Layout, Length, Pixels, Point, Rectangle, Shadow, Size, Theme, Vector,
    Widget, layout, mouse, renderer,
};

use crate::Element;
use crate::float::paint::{self, Set};
use crate::text::Size as Step;
use crate::theme::{Colors, Role};

/// Stands on both sides of the name of a key. No line breaks there.
const SIDE: char = '\u{a0}';
/// From the edge of that room to the key.
const GAP: f32 = 1.0;
/// What a Mac holds down. Each is a key of its own, with nothing between them.
const HELD: [char; 4] = ['\u{2303}', '\u{2325}', '\u{21e7}', '\u{2318}'];

/// The keys of a shortcut as it is [shown](super::Chord::shown), those of each step together:
/// `Ctrl+K, S` are Ctrl and K, and then S.
fn apart(shown: &str) -> impl Iterator<Item = Vec<&str>> {
    shown.split(", ").map(|step| {
        let mut keys = Vec::new();
        let mut rest = step.trim();
        while let Some(sign) = rest.chars().next().filter(|sign| HELD.contains(sign)) {
            let (one, after) = rest.split_at(sign.len_utf8());
            keys.push(one);
            rest = after;
        }
        // The last key may be the plus itself, or one with a plus in its name, as `Num +`.
        while let Some(at) = rest.find('+').filter(|at| *at > 0) {
            let (one, after) = (&rest[..at], &rest[at + 1..]);
            if after.is_empty() {
                break;
            }
            keys.push(one);
            rest = after;
        }
        if !rest.is_empty() {
            keys.push(rest);
        }
        keys
    })
}

/// One name of a key with its room.
fn face(key: &str) -> String {
    format!("{SIDE}{key}{SIDE}")
}

/// The key itself, behind the room that its name takes.
fn draw_key<R: iced_core::Renderer>(renderer: &mut R, theme: &Theme, room: Rectangle, ink: Color) {
    let colors = Colors::of(theme);
    let faint = |color: Color| color.scale_alpha(ink.a);
    let edge = faint(colors.field_border().into());
    let bounds = Rectangle {
        x: room.x + GAP,
        width: room.width - 2.0 * GAP,
        ..room
    };
    let border = Border::default().rounded(4).width(1).color(edge);
    let quad = |bounds, border, shadow| renderer::Quad {
        bounds,
        border,
        shadow,
        ..renderer::Quad::default()
    };
    // Its lower edge is thicker, as that of a key seen from the front.
    renderer.fill_quad(quad(bounds, border, Shadow::default()), edge);
    let top = Rectangle {
        height: bounds.height - 1.0,
        ..bounds
    };
    let ground = Color::from(colors.get(Role::Surface));
    renderer.fill_quad(quad(top, border, Shadow::default()), ground);
}

/// Each key with its place from the left, and how wide all are.
fn line<R: Renderer>(shown: &str, set: Set<R::Font>) -> (Vec<(String, f32, f32)>, f32) {
    let mut keys = Vec::new();
    let mut x = 0.0;
    for step in apart(shown) {
        if x > 0.0 {
            x += set.0.0 * 0.4;
        }
        for key in step {
            let key = face(key);
            let width = paint::width::<R>(&key, set).ceil();
            keys.push((key, x, width));
            x += width;
        }
    }
    (keys, x)
}

/// How wide the drawn keys of a shortcut are on one line.
pub(crate) fn width<R: Renderer>(shown: &str, set: Set<R::Font>) -> f32 {
    line::<R>(shown, set).1
}

/// Draws the keys of a shortcut on one line. `at` is its left edge and its middle.
pub(crate) fn draw<R: Renderer>(
    renderer: &mut R,
    theme: &Theme,
    shown: &str,
    set: Set<R::Font>,
    (at, ink): (Point, Color),
    clip: Rectangle,
) {
    let high = high(set.0).min(clip.height);
    for (key, x, width) in line::<R>(shown, set).0 {
        let corner = Point::new(at.x + x, (at.y - high / 2.0).round());
        let room = Rectangle::new(corner, Size::new(width, high));
        draw_key(renderer, theme, room, ink);
        paint::write(renderer, key, set, (Point::new(corner.x, at.y), ink), clip);
    }
}

/// How high a key with letters of this size is.
fn high(size: Pixels) -> f32 {
    (size.0 * 1.4).round()
}

/// A part of words that have keys in them.
#[derive(Debug, PartialEq, Eq)]
enum Part {
    Words(String),
    Keys(String),
}

/// Reads the marks: `` `Ctrl+S` `` are keys. Two marks beside each other are one ` that is meant.
fn read(text: &str) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut now = String::new();
    let mut in_keys = false;
    let mut rest = text.chars().peekable();
    while let Some(char) = rest.next() {
        if char != '`' || rest.next_if_eq(&'`').is_some() {
            now.push(char);
            continue;
        }
        let part = std::mem::take(&mut now);
        if !part.is_empty() {
            let kind = if in_keys { Part::Keys } else { Part::Words };
            parts.push(kind(part));
        }
        in_keys = !in_keys;
    }
    if in_keys {
        // The second mark is missing, so the first one was none.
        now.insert(0, '`');
    }
    if !now.is_empty() {
        parts.push(Part::Words(now));
    }
    parts
}

/// The words without the marks.
pub(crate) fn plain(text: &str) -> String {
    let parts = read(text).into_iter().map(|part| match part {
        Part::Words(words) | Part::Keys(words) => words,
    });
    parts.collect()
}

/// Words with keys in them, laid out.
pub(crate) struct Laid<P> {
    paragraph: P,
    /// Which parts of it are keys.
    keys: Vec<usize>,
}

impl<P: Paragraph> Laid<P> {
    /// `bounds` is the room for them, and with it the lines break.
    pub fn new(
        text: &str,
        bounds: Size,
        (size, font, shaping): Set<P::Font>,
        align_x: Alignment,
    ) -> Self {
        let mut spans: Vec<Span<'_, (), P::Font>> = Vec::new();
        let mut keys = Vec::new();
        for part in read(text) {
            match part {
                Part::Words(words) => spans.push(Span::new(words)),
                Part::Keys(shown) => {
                    for (at, step) in apart(&shown).enumerate() {
                        if at > 0 {
                            spans.push(Span::new(" "));
                        }
                        for key in step {
                            keys.push(spans.len());
                            spans.push(Span::new(face(key)).size(Step::Note.of(size)));
                        }
                    }
                }
            }
        }
        let paragraph = P::with_spans(Text {
            content: &spans[..],
            bounds,
            size,
            line_height: LineHeight::Relative(1.5),
            font,
            align_x,
            align_y: Vertical::Top,
            shaping,
            wrapping: Wrapping::WordOrGlyph,
        });
        Self { paragraph, keys }
    }

    pub fn size(&self) -> Size {
        self.paragraph.min_bounds()
    }

    /// Draws them with this corner.
    pub fn draw<R: Renderer<Paragraph = P, Font = P::Font>>(
        &self,
        renderer: &mut R,
        theme: &Theme,
        (at, ink): (Point, Color),
        clip: Rectangle,
    ) {
        let high = high(Step::Note.of(self.paragraph.size()));
        for key in &self.keys {
            for room in self.paragraph.span_bounds(*key) {
                let room = Rectangle {
                    x: at.x + room.x,
                    y: (at.y + room.center_y() - high / 2.0).round(),
                    width: room.width,
                    height: high,
                };
                draw_key(renderer, theme, room, ink);
            }
        }
        renderer.fill_paragraph(&self.paragraph, at, ink, clip);
    }
}

/// Words with keys in them that are drawn as keys: ``"Press `Ctrl+S` to save."``. What stands between two
/// `` ` `` is a shortcut as [`Chord::shown`](super::Chord::shown) gives it, in words or with the signs of a
/// Mac, and with `, ` between the steps of one that has several: `` `Ctrl+K, S` ``. Two `` ` `` beside each
/// other are one that is meant.
///
/// The words have the colour of the text around them and break into lines. Whoever cannot see them hears them
/// without the marks.
#[derive(Debug, Clone)]
pub struct Keys {
    text: String,
    size: Option<Pixels>,
    font: Option<Font>,
}

impl Keys {
    /// Shows these words.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: None,
            font: None,
        }
    }

    /// The size of the words, else that of the program. The keys are a little smaller.
    #[must_use]
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// The font of the words, else that of the program.
    #[must_use]
    pub fn font(mut self, font: impl Into<Font>) -> Self {
        self.font = Some(font.into());
        self
    }
}

struct State<P>(Option<Laid<P>>);

impl<Message, R: Renderer<Font = Font>> Widget<Message, Theme, R> for Keys {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<R::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<R::Paragraph>(None))
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let State(laid) = tree.state.downcast_mut::<State<R::Paragraph>>();
        let set = (
            self.size.unwrap_or_else(|| renderer.default_size()),
            self.font.unwrap_or_else(|| renderer.default_font()),
            Shaping::Advanced,
        );
        let laid = laid.insert(Laid::new(&self.text, limits.max(), set, Alignment::Default));
        let size = limits.resolve(Length::Shrink, Length::Shrink, laid.size());
        layout::Node::new(size)
    }

    fn operate(&mut self, _: &mut Tree, layout: Layout<'_>, _: &R, operation: &mut dyn Operation) {
        operation.text(None, layout.bounds(), &plain(&self.text));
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
        let State(laid) = tree.state.downcast_ref::<State<R::Paragraph>>();
        let at = Point::ORIGIN + Vector::new(layout.bounds().x, layout.bounds().y);
        if let Some(laid) = laid {
            laid.draw(renderer, theme, (at, style.text_color), *viewport);
        }
    }
}

impl<'a, Message: 'a, R: Renderer<Font = Font> + 'a> From<Keys> for Element<'a, Message, R> {
    fn from(keys: Keys) -> Self {
        Self::new(keys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shortcut::Chord;

    fn all(shown: &str) -> Vec<Vec<&str>> {
        apart(shown).collect()
    }

    #[test]
    fn the_keys_of_a_shortcut_are_found() {
        for (shown, keys) in [
            ("F2", &["F2"][..]),
            ("Strg+Umschalt+Entf", &["Strg", "Umschalt", "Entf"]),
            ("Ctrl++", &["Ctrl", "+"]),
            ("+", &["+"]),
            ("Strg+Num +", &["Strg", "Num +"]),
            ("Ctrl+Page Up", &["Ctrl", "Page Up"]),
            ("\u{21e7}\u{2318}F", &["\u{21e7}", "\u{2318}", "F"]),
            ("\u{2318}+", &["\u{2318}", "+"]),
            ("\u{2325}Space", &["\u{2325}", "Space"]),
            ("Ctrl+,", &["Ctrl", ","]),
        ] {
            assert_eq!(all(shown), [keys], "{shown}");
        }
        assert_eq!(all("Ctrl+K, S"), [&["Ctrl", "K"][..], &["S"]]);
        assert!(all("").concat().is_empty());
    }

    /// What a chord says on each system comes apart into as many keys as somebody presses.
    #[test]
    fn a_chord_has_as_many_keys_in_words_and_with_signs() {
        let name = |key: &str| match key {
            "Ctrl" => Some("Strg".to_owned()),
            "NumAdd" => Some("Num +".to_owned()),
            "PageUp" => Some("Bild auf".to_owned()),
            _ => None,
        };
        for (chord, count) in [
            ("Ctrl+Shift+F", 3),
            ("Ctrl+Plus", 2),
            ("Ctrl+NumAdd", 2),
            ("Alt+PageUp", 2),
            ("Ctrl+Alt+Shift+Delete", 4),
            ("Space", 1),
        ] {
            let chord: Chord = chord.parse().unwrap();
            for shown in [
                chord.words(name),
                chord.signs(true, name),
                chord.signs(false, name),
            ] {
                assert_eq!(all(&shown).concat().len(), count, "{shown}");
            }
        }
    }

    #[test]
    fn the_marks_are_read() {
        let words = |words: &str| Part::Words(words.to_owned());
        let keys = |keys: &str| Part::Keys(keys.to_owned());
        assert_eq!(
            read("Press `Ctrl+S` now"),
            [words("Press "), keys("Ctrl+S"), words(" now")]
        );
        assert_eq!(read("`F1`"), [keys("F1")]);
        assert_eq!(read("`Ctrl+```"), [keys("Ctrl+`")]);
        assert_eq!(read("a `` b"), [words("a ` b")]);
        assert_eq!(read("it`s"), [words("it"), words("`s")]);
        assert_eq!(read(""), []);
        assert_eq!(plain("Press `Ctrl+S` now"), "Press Ctrl+S now");
        assert_eq!(plain("it`s"), "it`s");
    }
}
