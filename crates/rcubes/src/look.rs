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
#[cfg(feature = "board")]
mod board;
mod branches;
mod button;
mod calendar;
mod card;
mod cells;
#[cfg(feature = "chart")]
mod chart;
mod chat;
mod chips;
mod chooser;
#[cfg(feature = "code")]
mod code;
mod combo;
#[cfg(feature = "compare")]
mod compare;
mod dialog;
#[cfg(feature = "disc")]
mod disc;
mod dock;
mod drag;
mod drop;
mod field;
mod focus;
mod fonts;
mod grid;
mod head;
#[cfg(feature = "knob")]
mod knob;
mod list;
mod menu;
mod menu_bar;
mod month;
mod notice;
mod offers;
mod pads;
mod palette;
mod pane;
mod panels;
mod path;
mod popover;
mod progress;
mod radio;
mod rail;
mod range;
#[cfg(feature = "ribbon")]
mod ribbon;
#[cfg(feature = "rich")]
mod rich;
mod sections;
mod segments;
mod select;
mod signs;
mod slider;
#[cfg(feature = "ring")]
mod spinner;
mod split;
mod split_button;
mod status;
mod swipe;
mod tabs;
#[cfg(test)]
mod tests;
mod tick;
mod tiles;
#[cfg(feature = "timeline")]
mod timeline;
mod title;
mod toolbar;
mod tooltip;
mod tree;
#[cfg(feature = "image")]
mod viewer;
mod wizard;
mod zoom;

#[cfg(feature = "ribbon")]
pub use arranger::Arranger;
#[cfg(feature = "board")]
pub use board::{Board, BoardStyle};
pub use branches::Branches;
pub use button::Button;
pub use calendar::{Calendar, CalendarStyle, EventStyle};
pub use card::{Card, Divider};
pub use cells::{CellStatus, CellStyle, Cells};
#[cfg(feature = "chart")]
pub use chart::{Chart, ChartStyle};
pub use chat::Chat;
pub use chips::{ChipStatus, ChipStyle, Chips};
pub use chooser::Chooser;
#[cfg(feature = "code")]
pub use code::{Code, CodeStyle};
pub(crate) use combo::Arrow;
pub use combo::Combo;
#[cfg(feature = "compare")]
pub use compare::{Compare, CompareStatus, CompareStyle};
pub use dialog::Dialog;
#[cfg(feature = "disc")]
pub use disc::{Disc, DiscStatus, DiscStyle};
pub use dock::{Dock, DockStatus};
pub use drag::{Drag, DragStyle};
pub use drop::Drop;
pub use field::{Field, Place};
pub use focus::{Focus, Ring};
pub use fonts::Fonts;
pub(crate) use fonts::Listed;
pub use grid::{AreaStatus, Grid};
pub use head::{Head, HeadStyle};
#[cfg(feature = "knob")]
pub use knob::{Knob, KnobStatus, KnobStyle};
pub use list::{Bar, BarStatus, Line, List, RowStatus, RowStyle, thumb};
pub(crate) use list::{ICED_NOTCH, draw_bar};
pub(crate) use menu::Letters;
pub use menu::{Menu, MenuStyle};
pub use menu_bar::{MenuBar, TitleStatus, TitleStyle};
pub use month::{DayStatus, DayStyle, Month};
pub(crate) use notice::Says;
pub use notice::{MessageBar, Toasts};
pub use offers::Offers;
pub(crate) use offers::Opener;
pub use pads::{PadStatus, Pads};
pub use palette::{Palette, PaletteStyle};
pub use pane::Pane;
pub use panels::{PanelStatus, Panels};
pub use path::{PathBar, PathStyle, StepStatus, StepStyle};
pub use popover::Popover;
pub use progress::Progress;
pub use radio::Radio;
pub use rail::Rail;
pub use range::{Range, RangeStatus, RangeStyle};
#[cfg(feature = "ribbon")]
pub use ribbon::{CommandStatus, FieldStatus, Ribbon, RibbonStyle};
#[cfg(feature = "rich")]
pub use rich::{Rich, RichStyle};
pub use sections::Sections;
pub use segments::Segments;
pub use select::Select;
pub use signs::Signs;
pub use slider::Slider;
#[cfg(feature = "ring")]
pub use spinner::{Spinner, SpinnerStyle};
pub use split::{Split, SplitStatus};
pub use split_button::SplitButton;
pub use status::{Sign, SignStyle, StatusBar};
pub use swipe::{Swipe, SwipeStatus, SwipeStyle};
pub use tabs::{TabStatus, TabStyle, Tabs, TabsStyle};
pub use tick::Tick;
pub use tiles::Tiles;
#[cfg(feature = "timeline")]
pub use timeline::{Timeline, TimelineStyle};
pub use title::{TitleBar, WindowFrame, WindowStatus};
pub use toolbar::Toolbar;
pub use tooltip::Tooltip;
pub use tree::Tree;
#[cfg(feature = "image")]
pub use viewer::Viewer;
pub use wizard::Wizard;
pub use zoom::Zoom;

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
