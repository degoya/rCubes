//! The look of cells that are chosen one by one.

use iced_core::{Background, Border, Color, Theme};

use super::Paint;
use crate::theme::{Colors, Role};

/// What a cell of a table is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct CellStatus {
    /// The cursor is there.
    pub cursor: bool,
    /// It is one of several that are chosen.
    pub chosen: bool,
    /// The table has the keyboard.
    pub focused: bool,
}

/// How it looks then.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CellStyle {
    /// Behind it.
    pub ground: Option<Background>,
    /// Round it, above what is in it.
    pub border: Border,
}

/// How a program draws the cells that are chosen, for [`Cells::look`](crate::table::Cells::look).
#[derive(Debug, Clone)]
pub struct Cells {
    pub(crate) paint: Paint<CellStatus, CellStyle>,
}

impl Cells {
    /// Painted like this.
    pub fn new(style: impl Fn(&Theme, CellStatus) -> CellStyle + 'static) -> Self {
        Self {
            paint: Paint::new(style),
        }
    }
}

impl Default for Cells {
    fn default() -> Self {
        Self::new(|theme, status| {
            let colors = Colors::of(theme);
            let color = |role| Color::from(colors.get(role));
            let border = Border::default();
            CellStyle {
                ground: status.chosen.then(|| color(Role::Selection).into()),
                border: match (status.cursor, status.focused) {
                    (true, true) => border.width(2.0).color(color(Role::Text)),
                    (true, false) => border.width(1.0).color(Color::from(colors.field_border())),
                    (false, _) => border,
                },
            }
        })
    }
}
