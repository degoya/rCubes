//! The look of a field that chooses from a tree.

use iced_core::{Color, Theme};

use super::combo::Arrow;
use super::{Combo, Field, List, Paint, Popover, Tree};
use crate::theme::{Colors, Density, Role, space};

/// How a program draws its fields that choose from a tree, for
/// [`BranchField::look`](crate::branch::BranchField::look).
#[derive(Debug, Clone)]
pub struct Branches {
    /// A disabled one has a dotted edge.
    pub(crate) usual: bool,
    pub(crate) face: Field,
    pub(crate) arrow: Arrow,
    pub(crate) field: Field,
    pub(crate) list: List,
    pub(crate) tree: Tree,
    pub(crate) popover: Popover,
    pub(crate) height: f32,
    pub(crate) least: f32,
    pub(crate) spacing: f32,
    pub(crate) quiet: Paint<(), Color>,
}

impl Branches {
    /// That of `rcubes`.
    pub(crate) fn usual(density: Density) -> Self {
        let Combo { field, arrow, .. } = Combo::usual(density);
        Self {
            usual: true,
            face: field,
            arrow,
            field: Field::inside(Some(density.control())),
            list: List::usual(density),
            tree: Tree::default(),
            popover: Popover::default(),
            height: 280.0,
            least: 240.0,
            spacing: space::SMALL,
            quiet: Paint::new(|theme, ()| Colors::of(theme).get(Role::TextMuted).into()),
        }
    }

    /// The closed field, the field of the search and the rows painted like this. What the look of the list
    /// says about the keyboard has no meaning here.
    pub fn new(face: Field, search: Field, rows: List) -> Self {
        Self {
            usual: false,
            face,
            field: search.place(super::Place::Hidden),
            list: rows,
            ..Self::usual(Density::default())
        }
    }

    /// Where the arrows and the names of the rows stand.
    #[must_use]
    pub fn tree(mut self, tree: Tree) -> Self {
        self.tree = tree;
        self
    }

    /// What the search and the tree stand in.
    #[must_use]
    pub fn popover(mut self, popover: Popover) -> Self {
        self.popover = popover;
        self
    }

    /// The tree is at most this high. In a low window it is less.
    #[must_use]
    pub fn highest(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// What opens is at least this wide, and as wide as the field.
    #[must_use]
    pub fn least(mut self, width: f32) -> Self {
        self.least = width;
        self
    }

    /// Between the search and the tree.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// The colour of the arrow, of what the closed field says while nothing is chosen, of rows that only
    /// lead to one that was found, and of the words that something is loading or that nothing was found.
    #[must_use]
    pub fn quiet(mut self, color: impl Fn(&Theme) -> Color + 'static) -> Self {
        self.quiet = Paint::new(move |theme, ()| color(theme));
        self.arrow.color = self.quiet.clone();
        self
    }
}
