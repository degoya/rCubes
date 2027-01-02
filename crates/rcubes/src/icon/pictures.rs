//! Pictures of the program where an icon of a font would stand.

use std::convert::Infallible;
use std::rc::Rc;

use iced_core::layout::Limits;
use iced_core::widget::Tree;
use iced_core::{Layout, Rectangle, Size, Theme, Vector, mouse, renderer};
use iced_widget::Container;

use crate::Element;

/// How a program shows the pictures of its buttons and entries, such as the icons of other programs.
///
/// A [button](crate::input::Button::picture) and an [entry](crate::float::Entry::picture) only have the
/// number of one. The function makes it from that number and its size: mostly an image, which has to be
/// loaded already, or whatever else can be seen. It gets no events. It is the same function for a
/// [`Toolbar`](crate::toolbar::Toolbar::pictures), a [`Menu`](crate::float::Menu::pictures) and a button
/// [alone](crate::input::Button::pictured).
///
/// ```
/// # use rcubes::{Element, icon::Pictures};
/// # fn image<'a>(_: u64) -> iced_widget::Space { iced_widget::Space::new() }
/// // In a program `image(handles[&number].clone())`.
/// let pictures: Pictures = Pictures::new(|number, size| {
///     image(number).width(size).height(size).into()
/// });
/// ```
pub struct Pictures<'a, Renderer = iced_widget::Renderer>(Rc<Make<'a, Renderer>>);

type Make<'a, Renderer> = dyn Fn(u64, f32) -> Element<'a, Infallible, Renderer> + 'a;

impl<Renderer> Clone for Pictures<'_, Renderer> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<Renderer> std::fmt::Debug for Pictures<'_, Renderer> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Pictures")
    }
}

impl<'a, Renderer: iced_core::Renderer + 'a> Pictures<'a, Renderer> {
    /// The picture with this number, so many dots wide and high.
    pub fn new(make: impl Fn(u64, f32) -> Element<'a, Infallible, Renderer> + 'a) -> Self {
        Self(Rc::new(make))
    }

    /// In a square of this size.
    pub(crate) fn one<Message: 'a>(
        &self,
        number: u64,
        size: f32,
    ) -> Element<'a, Message, Renderer> {
        self.sized(number, Size::new(size, size))
    }

    /// In a room of this size. The function hears of its width.
    fn sized<Message: 'a>(&self, number: u64, size: Size) -> Element<'a, Message, Renderer> {
        let picture = Container::new((self.0)(number, size.width));
        let picture = picture
            .center_x(size.width)
            .center_y(size.height)
            .clip(true);
        Element::from(picture).map(|never: Infallible| match never {})
    }

    /// Draws it into this place, for what has no widgets inside.
    pub(crate) fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        (number, place): (u64, Rectangle),
        clip: &Rectangle,
    ) {
        let mut picture = self.sized::<Infallible>(number, place.size());
        let mut tree = Tree::new(&picture);
        let limits = Limits::new(Size::ZERO, place.size());
        let picture = picture.as_widget_mut();
        let node = picture.layout(&mut tree, renderer, &limits);
        let layout = Layout::with_offset(Vector::new(place.x, place.y), &node);
        let cursor = mouse::Cursor::Unavailable;
        picture.draw(&tree, renderer, theme, style, layout, cursor, clip);
    }
}
