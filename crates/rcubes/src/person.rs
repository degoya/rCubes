//! The picture of a person: a round one, else the first letters of the name in a colour of its own.
//!
//! ```
//! use rcubes::Element;
//! use rcubes::person::person;
//!
//! fn view<'a, Message: 'a>() -> Element<'a, Message> {
//!     person("Mia Example").size(48.0).into()
//! }
//! ```
//!
//! With the feature `image` a person has a picture, too.

mod initials;
#[cfg(feature = "image")]
mod photo;
#[cfg(test)]
mod tests;

pub use initials::{color, initials};
#[cfg(feature = "image")]
pub use photo::{Pictured, photo};

use iced_core::text::paragraph::Plain;
use iced_core::text::{Alignment, LineHeight, Shaping, Wrapping};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Color, Font, Layout, Length, Pixels, Point, Rectangle, Size, Theme, Widget, alignment, border,
    layout, mouse, renderer, text,
};

use crate::Element;
use crate::access::{self, Info};
use crate::icon::{Glyph, Icon};
use crate::theme::{Colors, Rgb, Role};

/// What is written on the circle can be read at least as well as WCAG AAA asks for, in every look.
const READ: f32 = 7.0;

/// The picture of a person, made by [`person`].
#[derive(Debug, Clone)]
pub struct Person {
    name: String,
    size: f32,
    tint: Option<Rgb>,
    beside: bool,
}

/// A circle with the [`initials`] of this name, in the [`color`] that belongs to it. A name without any
/// letter, or none at all, has the sign of a person without a colour.
///
/// Give it the bare name, without titles and additions: they change the letters and the colour.
///
/// It is told as a picture with the name, or not at all without a name. It is nothing to press.
pub fn person(name: impl Into<String>) -> Person {
    Person {
        name: name.into(),
        size: 32.0,
        tint: None,
        beside: false,
    }
}

impl Person {
    /// How wide and high it is, else 32. The letters grow with it.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(1.0);
        self
    }

    /// Another colour than the one of the name, such as that of a group. It is made darker or lighter until
    /// the letters can be read on it.
    #[must_use]
    pub fn tint(mut self, tint: Rgb) -> Self {
        self.tint = Some(tint);
        self
    }

    /// The name stands beside it, so a screen reader hears it there and not twice.
    #[must_use]
    pub fn beside_name(mut self) -> Self {
        self.beside = true;
        self
    }

    /// Its ground, and what is written on it.
    fn colors(&self, colors: &Colors) -> [Rgb; 2] {
        match self.tint.or_else(|| color(&self.name)) {
            Some(tint) => on_ground(tint, colors),
            None => [Role::TextMuted, Role::Background].map(|role| colors.get(role)),
        }
    }

    /// The letters, else the sign of a person.
    fn letters(&self) -> String {
        let letters = initials(&self.name);
        if letters.is_empty() {
            Glyph::from(Icon::User).code.to_string()
        } else {
            letters
        }
    }

    /// The same as it is drawn in a circle of this size.
    fn sign<'a>(&self, content: &'a str, side: f32, font: Font) -> text::Text<&'a str, Font> {
        let (size, font) = if initials(&self.name).is_empty() {
            (side * 0.6, Glyph::from(Icon::User).font)
        } else {
            (side * 0.4, font)
        };
        text::Text {
            content,
            // More than the letters need. It must be finite for a script that begins at the right.
            bounds: Size::new(side * 4.0, side * 2.0),
            size: Pixels(size),
            line_height: LineHeight::Relative(1.0),
            font,
            // iced draws a single Arabic or Hebrew line beside its place when it is centred.
            align_x: Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::None,
        }
    }
}

/// The colour as a ground in these colours, and black or white for what is written on it. On a light window
/// the ground is dark, and on a dark one it is light, so it can be told from the window, too.
fn on_ground(tint: Rgb, colors: &Colors) -> [Rgb; 2] {
    // What can be read on the window, and its opposite.
    let ink = colors.get(Role::Background).on().on();
    [tint.readable(&[ink], READ), ink]
}

struct Face {
    person: Person,
    info: Option<Info>,
}

impl<'a, Message, R> From<Person> for Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(person: Person) -> Self {
        Self::new(Face::of(person))
    }
}

impl Face {
    fn of(person: Person) -> Self {
        let name = person.name.trim();
        let info = (!person.beside && !name.is_empty())
            .then(|| Info::new(access::Role::Image, name.to_owned()));
        Self { person, info }
    }

    fn tell(&self, bounds: Rectangle, operation: &mut dyn Operation) {
        if let Some(info) = &self.info {
            access::report(operation, None, bounds, info, false);
        }
    }

    /// Always a circle, also in a room that is too narrow.
    fn layout<R: text::Renderer<Font = Font>>(
        &self,
        tree: &mut Tree,
        renderer: &R,
        limits: &layout::Limits,
    ) -> layout::Node {
        let most = limits.max();
        let side = self.person.size.min(most.width).min(most.height);
        let letters = self.person.letters();
        let sign = self.person.sign(&letters, side, renderer.default_font());
        let state = tree.state.downcast_mut::<Plain<R::Paragraph>>();
        let _ = state.update(sign);
        layout::Node::new(Size::new(side, side))
    }

    fn draw<R: text::Renderer<Font = Font>>(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        bounds: Rectangle,
        viewport: &Rectangle,
    ) {
        let [ground, ink] = self.person.colors(&Colors::of(theme));
        let circle = renderer::Quad {
            bounds,
            border: border::rounded(bounds.width / 2.0),
            ..renderer::Quad::default()
        };
        renderer.fill_quad(circle, Color::from(ground));
        let sign = tree.state.downcast_ref::<Plain<R::Paragraph>>();
        let size = sign.min_bounds();
        let corner = Point::new(
            bounds.center_x() - size.width / 2.0,
            bounds.center_y() - size.height / 2.0,
        );
        renderer.fill_paragraph(sign.raw(), corner, Color::from(ink), *viewport);
    }
}

impl<Message, R> Widget<Message, Theme, R> for Face
where
    R: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Plain<R::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Plain::<R::Paragraph>::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.person.size.into(), self.person.size.into())
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        Self::layout(self, tree, renderer, limits)
    }

    fn operate(&mut self, _: &mut Tree, layout: Layout<'_>, _: &R, operation: &mut dyn Operation) {
        self.tell(layout.bounds(), operation);
        operation.text(None, layout.bounds(), &self.person.letters());
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        Self::draw(self, tree, renderer, theme, layout.bounds(), viewport);
    }
}
