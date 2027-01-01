//! A picture as a circle.

use iced_core::image::{self, FilterMethod, Handle, Image};
use iced_core::text::paragraph::Plain;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Font, Layout, Length, Point, Rectangle, Size, Theme, Widget, border, layout, mouse, renderer,
    text,
};

use super::{Face, Person};
use crate::Element;

/// A [`Person`] with a picture, made by [`Person::picture`].
#[derive(Debug, Clone)]
pub struct Pictured {
    person: Person,
    picture: Option<Handle>,
}

impl Person {
    /// The picture, if there is one. Of one that is not square the middle shows. The letters stand there as long
    /// as it is not loaded, and also when it cannot be read. This is the last call for a person.
    ///
    /// A picture that [`photo`] has made is round everywhere. Any other one is round only where a graphics card
    /// draws the window: the software renderer of iced draws the whole square.
    ///
    /// Make the handle once and keep it, or it is loaded with every view.
    #[must_use]
    pub fn picture(self, picture: impl Into<Option<Handle>>) -> Pictured {
        Pictured {
            person: self,
            picture: picture.into(),
        }
    }
}

impl<'a, Message, R> From<Pictured> for Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + image::Renderer<Handle = Handle> + 'a,
{
    fn from(Pictured { person, picture }: Pictured) -> Self {
        let face = Face::of(person);
        Self::new(Over { face, picture })
    }
}

/// The picture where the letters are.
struct Over {
    face: Face,
    picture: Option<Handle>,
}

impl<Message, R> Widget<Message, Theme, R> for Over
where
    R: text::Renderer<Font = Font> + image::Renderer<Handle = Handle>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Plain<R::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Plain::<R::Paragraph>::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.face.person.size.into(), self.face.person.size.into())
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        self.face.layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        _: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        self.face.tell(layout.bounds(), operation);
        let picture = self.picture.as_ref();
        if picture
            .and_then(|picture| measured(picture, renderer))
            .is_none()
        {
            operation.text(None, layout.bounds(), &self.face.person.letters());
        }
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
        let bounds = layout.bounds();
        let picture = self.picture.as_ref();
        let picture = picture.and_then(|one| Some((one, measured(one, renderer)?)));
        match picture {
            Some((picture, size)) => draw(picture, size, bounds, renderer),
            None => self.face.draw(tree, renderer, theme, bounds, viewport),
        }
    }
}

/// The dots of a picture that a program has read, as a round one for [`Person::picture`]: the
/// middle of it, `side` dots wide and high, with nothing in the corners. `dots` are those of `width` and
/// `height`, line by line, each red, green, blue and how opaque it is.
///
/// Take a `side` of twice the size it is shown at, for windows at 200 percent. A picture that is smaller stays
/// as small. Make it once when the picture is read, because it goes over all its dots, and keep the handle.
/// A large picture, such as one from a camera, takes so long that it belongs into a task in the background, where
/// it was read.
///
/// `None` when the dots are too few for that size, or there are none.
///
/// ```
/// let dots = [200, 120, 40, 255].repeat(300 * 200);
/// assert!(rcubes::person::photo(300, 200, &dots, 96).is_some());
/// ```
pub fn photo(width: u32, height: u32, dots: &[u8], side: u32) -> Option<Handle> {
    let from = width.min(height);
    let side = side.min(from);
    let long = (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(4)?;
    if side == 0 || dots.len() < long {
        return None;
    }
    let (left, top) = ((width - from) / 2, (height - from) / 2);
    let mut round = Vec::with_capacity(side as usize * side as usize * 4);
    // Which dots of the picture one of the circle stands for.
    let part = |at: u32| {
        let edge = |at: u32| (u64::from(at) * u64::from(from) / u64::from(side)) as u32;
        edge(at)..edge(at + 1)
    };
    for y in 0..side {
        for x in 0..side {
            let mut sums = [0_u64; 4];
            let mut count = 0;
            for row in part(y) {
                for column in part(x) {
                    let line = (top + row) as usize * width as usize;
                    let at = (line + (left + column) as usize) * 4;
                    let [red, green, blue, opaque] = [0, 1, 2, 3].map(|n| u64::from(dots[at + n]));
                    // What cannot be seen must not give its colour.
                    for (sum, value) in sums.iter_mut().zip([red, green, blue, 255]) {
                        *sum += value * opaque;
                    }
                    count += 1;
                }
            }
            let [red, green, blue, opaque] = sums;
            let whole = (opaque / 255).max(1);
            let seen = opaque as f32 / 255.0 / count as f32 * inside(x, y, side);
            round.extend([red, green, blue].map(|sum| (sum / whole).min(255) as u8));
            round.push(seen.round() as u8);
        }
    }
    Some(Handle::from_rgba(side, side, round))
}

/// How much of a dot lies in the circle, from 0 to 1, so that its edge is smooth.
fn inside(x: u32, y: u32, side: u32) -> f32 {
    let radius = side as f32 / 2.0;
    let middle = Point::new(radius, radius);
    let far = middle.distance(Point::new(x as f32 + 0.5, y as f32 + 0.5));
    (radius - far + 0.5).clamp(0.0, 1.0)
}

/// How large it is, or `None` as long as it is not loaded, and also when it cannot be.
fn measured<R: image::Renderer<Handle = Handle>>(picture: &Handle, renderer: &R) -> Option<Size> {
    let size = renderer.measure_image(picture)?;
    let size = Size::new(size.width as f32, size.height as f32);
    (size.width > 0.0 && size.height > 0.0).then_some(size)
}

/// Draws it as a circle that is filled.
fn draw<R: image::Renderer<Handle = Handle>>(
    picture: &Handle,
    size: Size,
    bounds: Rectangle,
    renderer: &mut R,
) {
    let scale = bounds.width / size.width.min(size.height);
    let all = Size::new(size.width * scale, size.height * scale);
    let corner = Point::new(
        bounds.center_x() - all.width / 2.0,
        bounds.center_y() - all.height / 2.0,
    );
    let image = Image {
        filter_method: FilterMethod::Linear,
        border_radius: border::radius(bounds.width / 2.0),
        ..Image::new(picture.clone())
    };
    let place = Rectangle::new(corner, all);
    // The software renderer keeps a picture in its layer only, not in the part that shows.
    if place.is_within(&bounds) {
        renderer.draw_image(image, place, bounds);
    } else {
        renderer.with_layer(bounds, |renderer| renderer.draw_image(image, place, bounds));
    }
}
