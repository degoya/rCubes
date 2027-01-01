//! The look of a list.

use iced_core::{
    Background, Border, Color, Padding, Point, Rectangle, Size, Theme, mouse, renderer,
};
use iced_widget::scrollable;

use super::{Drag, Focus, Paint, Swipe};
use crate::theme::{Colors, Density, RADIUS, Role, space};

/// How a row is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RowStatus {
    /// It is chosen.
    pub chosen: bool,
    /// The cursor is on it.
    pub cursor: bool,
    /// The list has the keyboard.
    pub focused: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// Every second one, counted through the whole list, so that a stripe stays with its row.
    pub odd: bool,
    /// It is the heading of a [section](crate::sections) that is held to be moved.
    pub held: bool,
    /// It is a heading, and the hand that holds one is on it, or a row of a [tree](crate::tree) that what is
    /// in the hand would go into.
    pub goal: bool,
    /// Another name for it is being typed, in a field on it. The list has not the keyboard then.
    pub naming: bool,
}

/// The colours of a row.
#[derive(Debug, Clone, Copy, Default)]
pub struct RowStyle {
    /// Behind its content.
    pub ground: Option<Background>,
    /// What has no colour of its own.
    pub text: Option<Color>,
    /// Round the ground.
    pub border: Border,
    /// A short upright line at its left.
    pub pill: Option<Color>,
}

/// The upright line at the left of a chosen row.
const PILL: Size = Size::new(3.0, 14.0);

impl RowStyle {
    /// Paints what lies behind the content of a row.
    pub(crate) fn draw<R: iced_core::Renderer>(&self, renderer: &mut R, bounds: Rectangle) {
        if self.ground.is_some() || self.border.width > 0.0 {
            let quad = renderer::Quad {
                bounds,
                border: self.border,
                ..renderer::Quad::default()
            };
            let none = Color::TRANSPARENT.into();
            renderer.fill_quad(quad, self.ground.unwrap_or(none));
        }
        if let Some(pill) = self.pill {
            let corner = Point::new(bounds.x, bounds.center_y() - PILL.height / 2.0);
            let quad = renderer::Quad {
                bounds: Rectangle::new(corner, PILL),
                border: Border::default().rounded(PILL.width / 2.0),
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, pill);
        }
    }
}

/// What the hand does with the thumb of a scroll bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarStatus {
    /// Nothing.
    Resting,
    /// The pointer is over it.
    Hovered,
    /// It is dragged.
    Dragged,
}

/// The measures of a scroll bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bar {
    /// How wide its thumb is.
    pub width: f32,
    /// The room at its left.
    pub left: f32,
    /// The room at its right.
    pub right: f32,
    /// The room above and below its track.
    pub ends: f32,
    /// The shortest that its thumb gets.
    pub least: f32,
    /// A press beside the thumb brings it there, else it goes a page on.
    pub jumps: bool,
}

impl Bar {
    /// All the room it takes from the rows.
    pub(crate) fn room(&self) -> f32 {
        self.left + self.width + self.right
    }
}

impl Default for Bar {
    fn default() -> Self {
        Self {
            width: 6.0,
            left: 3.0,
            right: 3.0,
            ends: 4.0,
            least: 16.0,
            jumps: false,
        }
    }
}

/// A line between two rows, with what it takes of their height.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Line {
    /// Between the ground of the row and the line.
    pub above: f32,
    /// How thick it is.
    pub height: f32,
    /// Between the line and the next row.
    pub below: f32,
}

impl Line {
    pub(crate) fn room(&self) -> f32 {
        self.above + self.height + self.below
    }
}

/// How a program draws its lists, for [`List::look`](crate::list::List::look).
#[derive(Debug, Clone)]
pub struct List {
    pub(crate) paint: Paint<RowStatus, RowStyle>,
    pub(crate) rail: Paint<BarStatus, scrollable::Rail>,
    pub(crate) line: Option<(Line, Paint<(), Color>)>,
    pub(crate) notch: Option<f32>,
    pub(crate) bar: Bar,
    pub(crate) padding: (f32, f32),
    pub(crate) around: (f64, f64),
    pub(crate) row: f32,
    pub(crate) sides: f32,
    pub(crate) begins: f32,
    pub(crate) heading: f32,
    pub(crate) whole_rows: bool,
    /// A row that has not all its room at the bottom is not shown.
    pub(crate) only_whole: bool,
    pub(crate) pointer: Option<mouse::Interaction>,
    /// With Shift the wheel goes sideways, which a list does not.
    pub(crate) sideways: bool,
    pub(crate) edge: Padding,
    pub(crate) on_release: bool,
    pub(crate) opens_held: bool,
    pub(crate) drag: Drag,
    pub(crate) swipe: Swipe,
    pub(crate) focus: Focus,
}

/// The rows of `rcubes`.
pub(crate) fn usual_row(theme: &Theme, status: RowStatus) -> RowStyle {
    let colors = Colors::of(theme);
    let color = |role| Color::from(colors.get(role));
    let ground = if status.chosen {
        Some(color(Role::Selection))
    } else if status.hovered {
        Some(color(Role::Selection).scale_alpha(0.5))
    } else {
        None
    };
    let border = Border::default().rounded(RADIUS);
    RowStyle {
        ground: ground.map(Background::Color),
        text: Some(color(Role::Text)),
        border: if status.cursor && status.focused {
            border.width(2.0).color(color(Role::Text))
        } else {
            border
        },
        // A chosen row is not told by its ground alone.
        pill: status.chosen.then(|| color(Role::Accent)),
    }
}

/// A bar that is only a thumb in this colour, with these corners.
pub fn thumb(color: Color, radius: f32) -> scrollable::Rail {
    scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: color.into(),
            border: Border::default().rounded(radius),
        },
    }
}

/// How far a `scrollable` of iced goes with a notch of the wheel.
pub(crate) const ICED_NOTCH: f32 = 60.0;

/// The bar of a `scrollable` of iced with this style.
pub(super) fn iced_bar(
    spacing: f32,
    style: impl Fn(&Theme, scrollable::Status) -> scrollable::Style + 'static,
) -> (Bar, Paint<BarStatus, scrollable::Rail>) {
    let bar = Bar {
        width: 10.0,
        left: spacing,
        right: 0.0,
        ends: 0.0,
        least: 2.0,
        jumps: true,
    };
    (
        bar,
        Paint::new(move |theme: &Theme, status| {
            let status = match status {
                BarStatus::Resting => scrollable::Status::Active {
                    is_horizontal_scrollbar_disabled: true,
                    is_vertical_scrollbar_disabled: false,
                },
                BarStatus::Hovered => scrollable::Status::Hovered {
                    is_horizontal_scrollbar_hovered: false,
                    is_vertical_scrollbar_hovered: true,
                    is_horizontal_scrollbar_disabled: true,
                    is_vertical_scrollbar_disabled: false,
                },
                BarStatus::Dragged => scrollable::Status::Dragged {
                    is_horizontal_scrollbar_dragged: false,
                    is_vertical_scrollbar_dragged: true,
                    is_horizontal_scrollbar_disabled: true,
                    is_vertical_scrollbar_disabled: false,
                },
            };
            style(theme, status).vertical_rail
        }),
    )
}

/// Draws a scroll bar.
pub(crate) fn draw_bar(
    renderer: &mut impl iced_core::Renderer,
    rail: &scrollable::Rail,
    track: Rectangle,
    thumb: Rectangle,
) {
    if rail.background.is_some() || rail.border.width > 0.0 {
        let quad = renderer::Quad {
            bounds: track,
            border: rail.border,
            ..renderer::Quad::default()
        };
        let none = Color::TRANSPARENT.into();
        renderer.fill_quad(quad, rail.background.unwrap_or(none));
    }
    let quad = renderer::Quad {
        bounds: thumb,
        border: rail.scroller.border,
        ..renderer::Quad::default()
    };
    renderer.fill_quad(quad, rail.scroller.background);
}

impl List {
    /// That of `rcubes`.
    pub(crate) fn usual(density: Density) -> Self {
        Self {
            row: density.row(),
            ..Self::new(usual_row)
        }
    }

    /// Rows painted like this.
    pub fn new(style: impl Fn(&Theme, RowStatus) -> RowStyle + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            rail: Paint::new(|theme, status| {
                let color: Color = Colors::of(theme).get(Role::TextMuted).into();
                let color = color.scale_alpha(match status {
                    BarStatus::Resting => 0.8,
                    BarStatus::Hovered | BarStatus::Dragged => 1.0,
                });
                thumb(color, 3.0)
            }),
            line: None,
            notch: None,
            bar: Bar::default(),
            padding: (0.0, 0.0),
            around: (0.0, 0.0),
            row: Density::default().row(),
            sides: space::SMALL,
            begins: 0.0,
            heading: Density::default().row(),
            whole_rows: false,
            only_whole: false,
            pointer: None,
            sideways: false,
            edge: Padding::ZERO,
            on_release: false,
            opens_held: false,
            drag: Drag::default(),
            swipe: Swipe::default(),
            focus: Focus::default(),
        }
    }

    /// How high a row is, and the room left and right of its content.
    #[must_use]
    pub fn row(mut self, height: f32, sides: f32) -> Self {
        (self.row, self.sides) = (height, sides);
        self
    }

    /// The colour of a row begins so far from its left, behind a box or an icon that stands before it.
    #[must_use]
    pub fn begins(mut self, dots: f32) -> Self {
        self.begins = dots;
        self
    }

    /// How high a heading is.
    #[must_use]
    pub fn heading(mut self, height: f32) -> Self {
        self.heading = height;
        self
    }

    /// Room above the first row and below the last one that scrolls along with them. What is dropped
    /// below goes to the last place, above there is none. Less than nothing below takes away the gap after the last row.
    /// Not with [`whole_rows`](Self::whole_rows).
    #[must_use]
    pub fn around(mut self, above: f32, below: f32) -> Self {
        self.around = (f64::from(above.max(0.0)), f64::from(below));
        self
    }

    /// The room above and below the rows, and at their left and right.
    #[must_use]
    pub fn padding(mut self, vertical: f32, horizontal: f32) -> Self {
        self.padding = (vertical, horizontal);
        self
    }

    /// The scroll bar with these measures and colours. [`thumb`] is one without a ground.
    #[must_use]
    pub fn bar(
        mut self,
        bar: Bar,
        style: impl Fn(&Theme, BarStatus) -> scrollable::Rail + 'static,
    ) -> Self {
        (self.bar, self.rail) = (bar, Paint::new(style));
        self
    }

    /// Scrolls and looks as a `scrollable` of iced with this style, its bar so far from the rows.
    #[must_use]
    pub fn scrollable(
        mut self,
        spacing: f32,
        style: impl Fn(&Theme, scrollable::Status) -> scrollable::Style + 'static,
    ) -> Self {
        self.notch = Some(ICED_NOTCH);
        self.sideways = true;
        (self.bar, self.rail) = iced_bar(spacing, style);
        self
    }

    /// How far a notch of the wheel goes, else three rows.
    #[must_use]
    pub fn notch(mut self, dots: f32) -> Self {
        self.notch = Some(dots);
        self
    }

    /// A line below each row, within its height.
    #[must_use]
    pub fn line(mut self, line: Line, color: impl Fn(&Theme) -> Color + 'static) -> Self {
        self.line = Some((line, Paint::new(move |theme, ()| color(theme))));
        self
    }

    /// How much of a row its line takes.
    pub(crate) fn below(&self) -> f32 {
        self.line.as_ref().map_or(0.0, |(line, _)| line.room())
    }

    /// It never stands in the middle of a row. For rows of one height without headings.
    #[must_use]
    pub fn whole_rows(mut self) -> Self {
        self.whole_rows = true;
        self
    }

    /// As [`whole_rows`](Self::whole_rows), and what is left of the room below the last whole row stays
    /// empty.
    #[must_use]
    pub fn only_whole_rows(mut self) -> Self {
        (self.whole_rows, self.only_whole) = (true, true);
        self
    }

    /// The pointer over a row, such as a hand. What is in the row says it first.
    #[must_use]
    pub fn pointer(mut self, pointer: mouse::Interaction) -> Self {
        self.pointer = Some(pointer);
        self
    }

    /// So much at the edges of a row belongs to it only for the eye: the pointer does nothing there.
    /// Only the sign that opens and closes a row of a tree still does. Not for tiles.
    #[must_use]
    pub fn edge(mut self, edge: impl Into<Padding>) -> Self {
        self.edge = edge.into();
        self
    }

    /// A click chooses a row when the button comes up over it, not when it goes down.
    #[must_use]
    pub fn on_release(mut self) -> Self {
        self.on_release = true;
        self
    }

    /// A double click opens a row also while Ctrl or Shift is held, after its second click has chosen
    /// as any other. Without it these are two clicks.
    #[must_use]
    pub fn opens_held(mut self) -> Self {
        self.opens_held = true;
        self
    }

    /// Rows that are dragged look like this.
    #[must_use]
    pub fn drag(mut self, drag: Drag) -> Self {
        self.drag = drag;
        self
    }

    /// Rows that are [swiped](crate::list::List::swipes) look like this.
    #[must_use]
    pub fn swipe(mut self, swipe: Swipe) -> Self {
        self.swipe = swipe;
        self
    }

    /// What it has to do with the keyboard. The ring is not drawn: the row of the cursor says where
    /// the keyboard is.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}
