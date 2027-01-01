//! A row of a tree that does not exist yet.

use std::rc::Rc;

use iced_core::{Font, text};
use iced_widget::space;

use super::{Level, behind};
use crate::Element;
use crate::list::{Drafted, Rename, Renamed};
use crate::look;

type Content<'a, Message, R> = Rc<dyn Fn() -> Element<'a, Message, R> + 'a>;
type Own<'a, Message, R> = Box<dyn FnOnce() -> Renamed<'a, (), Message, R> + 'a>;

/// A row that does not exist yet, for [`Tree::draft`](super::Tree::draft): a new folder that gets its name
/// where it will stand. The program adds it when it hears of [`Naming::Take`](crate::list::Naming).
/// Tab and a press elsewhere come as `Naming::Left`: the program decides whether they add it, too.
///
/// The tree brings the field into sight, and it gets the keyboard at once. The row is not chosen, not
/// dragged and not counted in the numbers that the tree tells.
pub struct Draft<'a, Message, Renderer = iced_widget::Renderer> {
    at: usize,
    depth: usize,
    label: String,
    content: Content<'a, Message, Renderer>,
    renamed: Own<'a, Message, Renderer>,
}

impl<'a, Message, Renderer> Draft<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    /// It stands before the row that has the number `at` among those that are shown, or at the end when there
    /// is none, and is so deep. The first one in the row 3 has the number 4, and the depth of that row and
    /// one more. The field is one as for [renaming](super::Tree::rename), without a key: `Rename::new((), …)`.
    pub fn new(at: usize, depth: usize, field: Rename<'a, (), Message>) -> Self {
        Self {
            at,
            depth,
            label: field.label().to_owned(),
            content: Rc::new(|| space().into()),
            renamed: Box::new(move || Renamed::new(field)),
        }
    }
}

impl<'a, Message, Renderer> Draft<'a, Message, Renderer> {
    /// What stands in the row, such as an icon. [`Rename::after`] says how much of it stays in sight before
    /// the field.
    #[must_use]
    pub fn content(mut self, content: impl Fn() -> Element<'a, Message, Renderer> + 'a) -> Self {
        self.content = Rc::new(content);
        self
    }
}

impl<'a, Message, R> Draft<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    /// The same for the list, and where it stands.
    pub(super) fn drafted(self, shape: look::Tree) -> (usize, Drafted<'a, Message, R>) {
        let level = Level {
            depth: self.depth,
            open: None,
        };
        let Renamed { gone, wrap, .. } = (self.renamed)();
        let content = self.content;
        let build = move || {
            let row = behind(shape, level, None, content());
            wrap(row.into(), shape.places(level.depth).1, None)
        };
        let drafted = Drafted {
            label: self.label,
            level,
            build: Box::new(build),
            gone,
        };
        (self.at, drafted)
    }
}
