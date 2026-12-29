//! How a block looks and behaves where a program has a look of its own.
//!
//! Without a look, a block is as `rcubes` draws it. With one, the program says how it is painted, with
//! the same style functions that iced takes, how large its parts are, and how it treats the
//! keyboard. So a program can put a block in the place of its own control and nobody sees a
//! difference. The program keeps its looks as functions, one for each kind of control:
//!
//! ```
//! use iced_widget::button;
//! use rcubes::look;
//!
//! fn outlined() -> look::Button {
//!     look::Button::new(button::secondary).padding([6, 16]).text(13)
//! }
//! ```
//!
//! What the rules of `rcubes` promise, such as the contrast, is then up to the program.

#[cfg(feature = "ribbon")]
mod arranger;
mod button;
mod combo;
mod dock;
mod drag;
mod field;
mod focus;
mod head;
#[cfg(feature = "knob")]
mod knob;
mod list;
mod menu;
mod month;
mod offers;
mod palette;
mod path;
mod popover;
mod progress;
#[cfg(feature = "ribbon")]
mod ribbon;
mod sections;
mod select;
mod slider;
mod split;
mod tabs;
#[cfg(test)]
mod tests;
mod tick;
mod tiles;
mod tooltip;
mod tree;

#[cfg(feature = "ribbon")]
pub use arranger::Arranger;
pub use button::Button;
pub use combo::Combo;
pub use dock::{Dock, DockStatus};
pub use drag::{Drag, DragStyle};
pub use field::{Field, Place};
pub use focus::{Focus, Ring};
pub use head::{Head, HeadStyle};
#[cfg(feature = "knob")]
pub use knob::{Knob, KnobStatus, KnobStyle};
pub use list::{Bar, BarStatus, Line, List, RowStatus, RowStyle, thumb};
pub(crate) use list::{ICED_NOTCH, draw_bar};
pub(crate) use menu::Letters;
pub use menu::{Menu, MenuStyle};
pub use month::{DayStatus, DayStyle, Month};
pub use offers::Offers;
pub(crate) use offers::Opener;
pub use palette::{Palette, PaletteStyle};
pub use path::{PathBar, PathStyle, StepStatus, StepStyle};
pub use popover::Popover;
pub use progress::Progress;
#[cfg(feature = "ribbon")]
pub use ribbon::{CommandStatus, FieldStatus, Ribbon, RibbonStyle};
pub use sections::Sections;
pub use select::Select;
pub use slider::Slider;
pub use split::{Split, SplitStatus};
pub use tabs::{TabStatus, TabStyle, Tabs, TabsStyle};
pub use tick::Tick;
pub use tiles::Tiles;
pub use tooltip::Tooltip;
pub use tree::Tree;

use std::fmt;
use std::rc::Rc;

use iced_core::Theme;

type StyleFn<Status, Style> = dyn Fn(&Theme, Status) -> Style;

/// A style function of a program.
pub(crate) struct Paint<Status, Style>(Rc<StyleFn<Status, Style>>);

impl<Status, Style> Paint<Status, Style> {
    pub(crate) fn new(paint: impl Fn(&Theme, Status) -> Style + 'static) -> Self {
        Self(Rc::new(paint))
    }

    pub fn style(&self, theme: &Theme, status: Status) -> Style {
        (self.0)(theme, status)
    }
}

impl<Status, Style> Clone for Paint<Status, Style> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<Status, Style> fmt::Debug for Paint<Status, Style> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Paint")
    }
}
