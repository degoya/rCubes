//! Parts side by side where there is room, and below each other where there is not.

use iced_core::layout::Limits;
use iced_core::text::Renderer;
use iced_core::{Font, Length, Point, Size};

use super::Divider;
use super::placed::{Lay, Place, Placed};
use crate::Element;
use crate::theme::space;

/// Parts in columns, made by [`columns`].
pub struct Columns<'a, Message, Renderer = iced_widget::Renderer> {
    parts: Vec<Element<'a, Message, Renderer>>,
    keys: Vec<u64>,
    least: f32,
    most: usize,
    gap: f32,
}

/// Puts the parts into two columns, in turn: the first at the left, the second at the right, the third at the
/// left again. Each part is as high as it is, and the columns know nothing of each other. Where a column would
/// be narrower than `least` there is only one, and the parts stand in their order.
///
/// The keyboard goes through them in their order, however many columns there are. A part stays in its column
/// when another one gets higher, and it keeps its state when the number of the columns changes.
///
/// ```
/// # use rcubes::layout::{card, columns};
/// # fn view<'a>() -> rcubes::Element<'a, ()> {
/// # let (sound, screen, files) = ("", "", "");
/// columns([card(sound), card(screen), card(files)], 360.0).into()
/// # }
/// ```
pub fn columns<'a, Message, R>(
    parts: impl IntoIterator<Item = impl Into<Element<'a, Message, R>>>,
    least: f32,
) -> Columns<'a, Message, R> {
    let parts: Vec<_> = parts.into_iter().map(Into::into).collect();
    Columns {
        keys: (0..).take(parts.len()).collect(),
        parts,
        least,
        most: 2,
        gap: space::LARGE,
    }
}

impl<Message, R> Columns<'_, Message, R> {
    /// How many columns there are at most, else two.
    #[must_use]
    pub fn most(mut self, count: usize) -> Self {
        self.most = count.max(1);
        self
    }

    /// Between the columns, and between the parts in them.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// The names by which the parts keep their state when others come and go.
    pub(super) fn keys(mut self, keys: Vec<u64>) -> Self {
        self.keys = keys;
        self
    }
}

impl<'a, Message, R> From<Columns<'a, Message, R>> for Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    fn from(columns: Columns<'a, Message, R>) -> Self {
        let Columns {
            parts,
            keys,
            least,
            most,
            gap,
        } = columns;
        let count = parts.len();
        placed(
            parts,
            keys,
            Box::new(move |lay, room| {
                let fits = |many: &usize| width(room.width, *many, gap) >= least;
                let many = (2..=most).rev().find(fits).unwrap_or(1);
                in_columns(lay, room, (count, many), gap)
            }),
        )
    }
}

/// Parts below each other with a line between two of them, such as settings. Each says itself how far it is from
/// the line.
pub fn lines<'a, Message, R>(
    parts: impl IntoIterator<Item = impl Into<Element<'a, Message, R>>>,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    lined((0..).zip(parts.into_iter().map(Into::into)))
}

/// The same with the names by which the parts keep their state.
pub(super) fn lined<'a, Message, R>(
    parts: impl IntoIterator<Item = (u64, Element<'a, Message, R>)>,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    let (mut keys, mut all) = (Vec::new(), Vec::new());
    for (key, part) in parts {
        if !all.is_empty() {
            keys.push(crate::focus::key((key, "line")));
            all.push(Divider::new().into());
        }
        keys.push(key);
        all.push(part);
    }
    let count = all.len();
    let place: Place = Box::new(move |lay, room| in_columns(lay, room, (count, 1), 0.0));
    placed(all, keys, place)
}

fn placed<'a, Message, R>(
    parts: Vec<Element<'a, Message, R>>,
    keys: Vec<u64>,
    place: Place,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    Element::new(Placed {
        parts,
        place,
        keys,
        row: false,
        width: Length::Fill,
    })
}

/// How wide each of so many columns is.
#[expect(clippy::cast_precision_loss, reason = "a small number of columns")]
fn width(room: f32, many: usize, gap: f32) -> f32 {
    (room - gap * (many - 1) as f32) / many as f32
}

/// Each part as high as it is, the next one in the next column.
pub(super) fn in_columns(
    lay: Lay<'_>,
    room: Size,
    (count, many): (usize, usize),
    gap: f32,
) -> (Size, Vec<Point>) {
    // Whole dots, so that no edge lies between two of them.
    let width = if many > 1 {
        width(room.width, many, gap).floor().max(0.0)
    } else {
        room.width
    };
    let limits = Limits::with_compression(
        Size::ZERO,
        Size::new(width, room.height),
        Size::new(false, true),
    );
    let mut ends = vec![0.0; many];
    let place = |at: usize| {
        let column = at % many;
        #[expect(clippy::cast_precision_loss, reason = "a small number of columns")]
        // The last one ends at the edge.
        let x = if many > 1 && column + 1 == many {
            room.width - width
        } else {
            column as f32 * (width + gap)
        };
        let place = Point::new(x, ends[column]);
        ends[column] += lay(at, limits).height + gap;
        place
    };
    let places = (0..count).map(place).collect();
    let height = ends.into_iter().fold(0.0, f32::max);
    (Size::new(room.width, (height - gap).max(0.0)), places)
}
