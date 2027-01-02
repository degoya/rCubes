//! The look of tabs.

use iced_core::gradient::Linear;
use iced_core::text::Shaping;
use iced_core::{Background, Border, Color, Font, Padding, Pixels, Radians, Shadow, Theme};

use super::{Focus, Menu, Paint, Ring, Tooltip};
use crate::text::Cut;
use crate::theme::{Colors, Density, RADIUS, Role, TEXT, space};

/// How a tab is now, or the button behind them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TabStatus {
    /// Its page shows.
    pub chosen: bool,
    /// The pointer is on it.
    pub hovered: bool,
    /// It is held.
    pub pressed: bool,
    /// The pointer is on its cross.
    pub on_close: bool,
}

/// The colours of a tab.
#[derive(Debug, Clone, Copy, Default)]
pub struct TabStyle {
    /// Behind it, without the mark.
    pub ground: Option<Background>,
    /// The edge and the corners of that ground.
    pub border: Border,
    /// The shadow of that ground.
    pub shadow: Shadow,
    /// Its title and its cross.
    pub text: Color,
    /// Its icon, else as the title.
    pub icon: Option<Color>,
    /// The bar below it.
    pub mark: Option<Color>,
    /// Behind its cross.
    pub close: Option<Background>,
}

/// The colours of the row that the tabs stand in.
#[derive(Debug, Clone, Copy)]
pub struct TabsStyle {
    /// The line below all tabs.
    pub line: Color,
    /// Where a dragged tab would go.
    pub place: Color,
}

/// How a program draws its tabs, for [`Tabs::look`](crate::tabs::Tabs::look).
#[derive(Debug, Clone)]
pub struct Tabs {
    pub(crate) tab: Paint<TabStatus, TabStyle>,
    pub(crate) row: Paint<(), TabsStyle>,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) chosen: Option<Font>,
    pub(crate) shaping: Shaping,
    pub(crate) cut: Cut,
    pub(crate) widest: f32,
    pub(crate) padding: Padding,
    pub(crate) height: Option<f32>,
    pub(crate) icon: (Pixels, f32),
    pub(crate) spacing: f32,
    /// How thick, and how much shorter at each side.
    pub(crate) mark: (f32, f32),
    /// Between the face and the bar, and the corners of the bar.
    pub(crate) mark_gap: f32,
    pub(crate) mark_radius: f32,
    /// The bar is as wide as the title in this size and so much more.
    pub(crate) mark_words: Option<(Pixels, f32)>,
    pub(crate) steady: bool,
    pub(crate) line: f32,
    pub(crate) focus: Focus,
    pub(crate) whole: bool,
    pub(crate) on_press: bool,
    pub(crate) tip: Tooltip,
    pub(crate) list: Menu,
}

/// The chosen one in the colour of the text with a bar below it, the others pale.
pub(super) fn usual_tab(theme: &Theme, status: TabStatus) -> TabStyle {
    let colors = Colors::of(theme);
    let color = |role| Color::from(colors.get(role));
    let lit = status.hovered || status.pressed;
    let ink = if status.chosen || lit {
        Role::Text
    } else {
        Role::TextMuted
    };
    let ground = Background::from(color(Role::Selection));
    TabStyle {
        ground: (lit && !status.chosen).then_some(ground),
        border: Border::default().rounded(RADIUS),
        text: color(ink),
        mark: status.chosen.then(|| color(Role::Accent)),
        // On the ground of a tab under the pointer it is the edge that shows it.
        close: status
            .on_close
            .then(|| colors.get(Role::Border))
            .map(|ground| Color::from(ground).into()),
        ..TabStyle::default()
    }
}

impl Tabs {
    /// That of `rcubes`.
    pub(crate) fn usual(density: Density) -> Self {
        let ring = Ring {
            gap: -2.0,
            width: 2.0,
            radius: RADIUS,
            color: None,
        };
        Self {
            shaping: Shaping::Advanced,
            height: Some(density.control()),
            padding: Padding::from([0.0, space::MEDIUM]),
            tip: Tooltip::default(),
            list: Menu::usual(density),
            focus: Focus::Ring(ring),
            ..Self::new(usual_tab, |theme| {
                let color = |role| Color::from(Colors::of(theme).get(role));
                TabsStyle {
                    line: color(Role::Border),
                    place: color(Role::Accent),
                }
            })
        }
    }

    /// For the areas of a window in its header, such as "Look" and "Keys" of its settings: higher than tabs, and the
    /// chosen one is in the accent colour, with a strong bar below it and a ground that gets stronger towards it.
    /// Give the tabs [icons](crate::tabs::Tab::icon), and [`more`](crate::tabs::Tabs::more) for a narrow window.
    pub fn areas() -> Self {
        let tab = |theme: &Theme, status: TabStatus| {
            let usual = usual_tab(theme, status);
            if !status.chosen {
                return usual;
            }
            let colors = Colors::of(theme);
            let accent = colors.get(Role::Accent);
            let ground = colors.get(Role::Background);
            let strong = ground.mix(accent, 20);
            let ink = accent.readable(&[ground, strong], TEXT);
            let fade = Linear::new(Radians(std::f32::consts::PI))
                .add_stop(0.0, ground.into())
                .add_stop(1.0, strong.into());
            TabStyle {
                ground: Some(Background::Gradient(fade.into())),
                border: Border::default(),
                text: ink.into(),
                ..usual
            }
        };
        let row = |theme: &Theme| TabsStyle {
            line: Color::TRANSPARENT,
            place: Colors::of(theme).get(Role::Accent).into(),
        };
        Self {
            padding: Padding::from([space::LARGE, space::LARGE]),
            shaping: Shaping::Advanced,
            line: 0.0,
            ..Self::usual(Density::Comfortable)
        }
        .painted(tab, row)
        .icon(20.0, space::SMALL)
        .mark(3.0)
    }

    fn painted(
        self,
        tab: impl Fn(&Theme, TabStatus) -> TabStyle + 'static,
        row: impl Fn(&Theme) -> TabsStyle + 'static,
    ) -> Self {
        Self {
            tab: Paint::new(tab),
            row: Paint::new(move |theme, ()| row(theme)),
            height: None,
            ..self
        }
    }

    /// Painted like this: a tab, which is also the button of the list behind them, and the row that
    /// they stand in.
    pub fn new(
        tab: impl Fn(&Theme, TabStatus) -> TabStyle + 'static,
        row: impl Fn(&Theme) -> TabsStyle + 'static,
    ) -> Self {
        Self {
            tab: Paint::new(tab),
            row: Paint::new(move |theme, ()| row(theme)),
            text: None,
            font: None,
            chosen: None,
            shaping: Shaping::default(),
            cut: Cut::End,
            widest: 200.0,
            padding: Padding::from([6.0, space::MEDIUM]),
            height: None,
            icon: (Pixels(16.0), space::SMALL),
            spacing: 2.0,
            mark: (2.0, 0.0),
            mark_gap: 0.0,
            mark_radius: 0.0,
            mark_words: None,
            steady: false,
            line: 1.0,
            focus: Focus::default(),
            whole: false,
            on_press: false,
            tip: Tooltip::default(),
            list: Menu::usual(Density::default()),
        }
    }

    /// The size of the titles, else that of the program.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// The font of the titles, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// The font of the title of the chosen tab, else as the others.
    #[must_use]
    pub fn chosen_font(mut self, font: Font) -> Self {
        self.chosen = Some(font);
        self
    }

    /// Sets the titles with kerning. Else they are set as iced does it by default, which leaves it
    /// out where it can.
    #[must_use]
    pub fn kerning(mut self) -> Self {
        self.shaping = Shaping::Advanced;
        self
    }

    /// A title that is wider than this is shortened, and which part goes.
    #[must_use]
    pub fn widest(mut self, width: f32, cut: Cut) -> Self {
        (self.widest, self.cut) = (width, cut);
        self
    }

    /// Between the edge of a tab and its title.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// The size of an icon, and the room between it and the title.
    #[must_use]
    pub fn icon(mut self, size: impl Into<Pixels>, gap: f32) -> Self {
        self.icon = (size.into(), gap);
        self
    }

    /// Between two tabs.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// How thick the bar below a tab is, 0 for none.
    #[must_use]
    pub fn mark(mut self, height: f32) -> Self {
        self.mark.0 = height;
        self
    }

    /// How much shorter than its tab that bar is at each side.
    #[must_use]
    pub fn mark_inset(mut self, inset: f32) -> Self {
        self.mark.1 = inset;
        self
    }

    /// Between the face of a tab and that bar, and how round the corners of the bar are.
    #[must_use]
    pub fn mark_apart(mut self, gap: f32, radius: f32) -> Self {
        (self.mark_gap, self.mark_radius) = (gap, radius);
        self
    }

    /// That bar is as wide as the title would be in this size, in whole dots, and `more` in all. It
    /// stands in the middle of its tab.
    #[must_use]
    pub fn mark_as_words(mut self, size: impl Into<Pixels>, more: f32) -> Self {
        self.mark_words = Some((size.into(), more));
        self
    }

    /// Every tab has room for its title in the font of the chosen one and in that of the others, so
    /// nothing moves when another one is chosen.
    #[must_use]
    pub fn steady(mut self) -> Self {
        self.steady = true;
        self
    }

    /// How thick the line below all tabs is, 0 for none.
    #[must_use]
    pub fn line(mut self, height: f32) -> Self {
        self.line = height;
        self
    }

    /// The ring round the chosen tab while the tabs have the keyboard, or that they take none.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }

    /// The ring lies round all tabs together.
    #[must_use]
    pub fn ring_round_all(mut self) -> Self {
        self.whole = true;
        self
    }

    /// A tab is chosen when the button goes down, not when it comes up again. That is not for tabs
    /// that can be moved.
    #[must_use]
    pub fn on_press(mut self) -> Self {
        self.on_press = true;
        self
    }

    /// The hint of a tab.
    #[must_use]
    pub fn tip(mut self, look: Tooltip) -> Self {
        self.tip = look;
        self
    }

    /// The list of all tabs, when not all of them have room.
    #[must_use]
    pub fn list(mut self, look: Menu) -> Self {
        self.list = look;
        self
    }
}
