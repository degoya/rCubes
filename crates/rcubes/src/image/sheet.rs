//! What lies in the scrolled part: the picture, and round it the room that it leaves.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::image::{FilterMethod, Handle, Image, Renderer};
use iced_core::layout::{Limits, Node};
use iced_core::renderer::Style;
use iced_core::widget::Tree;
use iced_core::{
    ContentFit, Layout, Length, Point, Rectangle, Rotation, Size, Theme, Vector, Widget, mouse,
};

use super::View;

pub(super) struct Sheet {
    pub picture: Handle,
    pub view: View,
    pub filter: FilterMethod,
    /// How much of it can be seen at once.
    pub room: Rc<Cell<Size>>,
    /// A smaller one stands in the upper left corner.
    pub corner: bool,
}

/// How large the picture is.
pub(super) fn size_of<R: Renderer<Handle = Handle>>(renderer: &R, picture: &Handle) -> Size {
    let size = renderer.measure_image(picture).unwrap_or_default();
    #[expect(clippy::cast_precision_loss, reason = "no picture is that large")]
    let side = |dots: u32| dots as f32;
    Size::new(side(size.width), side(size.height))
}

/// How large the picture is drawn, and how large the sheet is for that.
pub(super) fn sizes(view: View, size: Size, room: Size, corner: bool) -> (Size, Size) {
    let lying = view.lying(size);
    let drawn = lying * view.shown(lying, room);
    let sheet = if corner && !view.fit {
        drawn
    } else {
        Size::new(drawn.width.max(room.width), drawn.height.max(room.height))
    };
    (drawn, sheet)
}

impl<Message, R: Renderer<Handle = Handle>> Widget<Message, Theme, R> for Sheet {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, _: &mut Tree, renderer: &R, _: &Limits) -> Node {
        let size = size_of(renderer, &self.picture);
        Node::new(sizes(self.view, size, self.room.get(), self.corner).1)
    }

    fn draw(
        &self,
        _: &Tree,
        renderer: &mut R,
        _: &Theme,
        _: &Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let size = size_of(renderer, &self.picture);
        if size.width <= 0.0 || size.height <= 0.0 {
            return;
        }
        let (drawn, _) = sizes(self.view, size, self.room.get(), self.corner);
        // iced turns it round its middle, so it gets the place of one that is not turned. This is reckoned as
        // its own picture does it, or a turned one would be another one by less than a dot.
        let turn = Rotation::Solid(self.view.angle().into());
        let turned = turn.apply(size);
        let drawn = if self.view.fit {
            ContentFit::ScaleDown.fit(turned, bounds.size())
        } else {
            drawn
        };
        let scale = Vector::new(drawn.width / turned.width, drawn.height / turned.height);
        let unturned = size * scale;
        let corner = bounds.center() - Vector::new(unturned.width, unturned.height) / 2.0;
        let image = Image {
            handle: self.picture.clone(),
            filter_method: self.filter,
            rotation: turn.radians(),
            border_radius: 0.0.into(),
            opacity: 1.0,
            snap: true,
        };
        let place = Rectangle::new(Point::new(corner.x, corner.y), unturned);
        renderer.draw_image(image, place, bounds);
    }
}
