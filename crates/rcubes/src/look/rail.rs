//! The look of the places of a program.

use iced_core::border::rounded;
use iced_core::{Color, Padding, Pixels, Point, Size, Theme};
use iced_widget::container::{self, Style};

use super::{Button, Focus, Menu, Paint, Ring, Tooltip};
use crate::icon::{Glyph, Icon};
use crate::input;
use crate::theme::{Colors, Density, Role, space};

/// How a program draws its places, for [`Rail::look`](crate::rail::Rail::look).
///
/// Of the two buttons it takes how they are painted, their icon with its distance to a name below it, the
/// size and the font of that name, the colour of the icon, and the ring.
#[derive(Debug, Clone)]
pub struct Rail {
    pub(crate) one: Button,
    pub(crate) chosen: Button,
    pub(crate) aimed: Option<Button>,
    pub(crate) ring: Ring,
    pub(crate) size: Size,
    pub(crate) named_size: Size,
    pub(crate) spacing: f32,
    pub(crate) apart_spacing: Option<f32>,
    pub(crate) fills: bool,
    pub(crate) padding: Padding,
    pub(crate) ground: Paint<(), Style>,
    pub(crate) marked: Paint<(), Color>,
    pub(crate) dot: f32,
    pub(crate) dot_at: Point,
    pub(crate) dot_color: Paint<(), Color>,
    pub(crate) more: Glyph,
    pub(crate) tip: Tooltip,
    pub(crate) tips_below: bool,
    pub(crate) menu: Menu,
}

impl Rail {
    /// A place, the one that shows, and what all of them lie on.
    pub fn new(one: Button, chosen: Button, ground: impl Fn(&Theme) -> Style + 'static) -> Self {
        let accent = |theme: &Theme, ()| theme.palette().primary;
        Self {
            one,
            chosen,
            aimed: None,
            ring: input::ring_inside(),
            size: Size::new(44.0, 44.0),
            named_size: Size::new(76.0, 56.0),
            spacing: space::TINY,
            apart_spacing: None,
            fills: false,
            padding: Padding::new(space::TINY),
            ground: Paint::new(move |theme, ()| ground(theme)),
            marked: Paint::new(accent),
            dot: 8.0,
            dot_at: Point::new(12.0, -4.0),
            dot_color: Paint::new(accent),
            more: Icon::More.into(),
            tip: Tooltip::default(),
            tips_below: false,
            menu: Menu::usual(Density::default()),
        }
    }

    /// That of `rcubes`.
    pub(crate) fn usual(density: Density) -> Self {
        let high = density.control() + space::MEDIUM;
        let one = |on, aimed: bool| {
            // no-keyboard: only the look, the rail has the stops
            let paint = move |theme: &Theme, status| {
                let mut style = input::in_rail(theme, on, status);
                if aimed {
                    let edge = Colors::of(theme).accent_text();
                    style.border = style.border.width(3).color(edge);
                }
                style
            };
            // no-keyboard: the same
            Button::new(paint)
                .padding(space::TINY)
                .text(Pixels::from(11))
                .icon(20, 2.0)
                .focus(Focus::Ring(input::ring_inside()))
        };
        Self {
            size: Size::new(high, high),
            named_size: Size::new(80.0, high + space::LARGE),
            dot_at: Point::new(14.0, -2.0),
            menu: Menu::usual(density),
            marked: Paint::new(|theme, ()| Colors::of(theme).accent_text().into()),
            dot_color: Paint::new(|theme, ()| Colors::of(theme).accent_text().into()),
            aimed: Some(one(true, true)),
            ..Self::new(one(false, false), one(true, false), |theme| {
                let color = Color::from(Colors::of(theme).get(Role::Surface));
                container::background(color).border(rounded(0))
            })
        }
    }

    /// A place under something that it takes, else as the chosen one.
    #[must_use]
    pub fn aimed(mut self, aimed: Button) -> Self {
        self.aimed = Some(aimed);
        self
    }

    /// The ring round the place that a program with the keyboard has [lit](crate::rail::Place::lit), else one
    /// inside of its edge. For the keyboard of the rail itself there is that of the button.
    #[must_use]
    pub fn ring(mut self, ring: Ring) -> Self {
        self.ring = ring;
        self
    }

    /// How large each place is. Nothing that a finger has to find should be below 24.
    #[must_use]
    pub fn size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }

    /// The same when the names stand below the icons. A name that needs more lines makes its place higher.
    #[must_use]
    pub fn named_size(mut self, size: impl Into<Size>) -> Self {
        self.named_size = size.into();
        self
    }

    /// Between two places, and round all of them.
    #[must_use]
    pub fn spacing(mut self, spacing: f32, padding: impl Into<Padding>) -> Self {
        (self.spacing, self.padding) = (spacing, padding.into());
        self
    }

    /// Between two of those that stand [apart](crate::rail::Rail::apart), else as between the others.
    #[must_use]
    pub fn apart_spacing(mut self, spacing: f32) -> Self {
        self.apart_spacing = Some(spacing);
        self
    }

    /// The places share the whole height, each of them at least as high as its size.
    #[must_use]
    pub fn fills(mut self) -> Self {
        self.fills = true;
        self
    }

    /// The colour of an icon that is [marked](crate::rail::Place::marked), else that of the accent.
    #[must_use]
    pub fn marked(mut self, color: impl Fn(&Theme) -> Color + 'static) -> Self {
        self.marked = Paint::new(move |theme, ()| color(theme));
        self
    }

    /// How large the dot is, where it stands from the upper left corner of the icon, and its colour.
    #[must_use]
    pub fn dot(
        mut self,
        size: f32,
        at: impl Into<Point>,
        color: impl Fn(&Theme) -> Color + 'static,
    ) -> Self {
        (self.dot, self.dot_at) = (size, at.into());
        self.dot_color = Paint::new(move |theme, ()| color(theme));
        self
    }

    /// The sign of the place behind which those without room are.
    #[must_use]
    pub fn more(mut self, sign: impl Into<Glyph>) -> Self {
        self.more = sign.into();
        self
    }

    /// The hints. They stand beside the places.
    #[must_use]
    pub fn tip(mut self, tip: Tooltip) -> Self {
        self.tip = tip;
        self
    }

    /// The hints stand below the places.
    #[must_use]
    pub fn tips_below(mut self) -> Self {
        self.tips_below = true;
        self
    }

    /// The menus.
    #[must_use]
    pub fn menu(mut self, menu: Menu) -> Self {
        self.menu = menu;
        self
    }
}
