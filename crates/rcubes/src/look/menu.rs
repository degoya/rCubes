//! The look of a menu.

use std::time::Duration;

use iced_core::text::Shaping;
use iced_core::{Border, Color, Font, Pixels, Size, Theme};
use iced_widget::container;

use super::{Focus, Paint};
use crate::float::paint::usual_card;
use crate::icon::{Glyph, Icon};
use crate::theme::{Colors, Density, RADIUS, RADIUS_LARGE, Role, space};

/// The colours of a menu.
#[derive(Debug, Clone, Copy)]
pub struct MenuStyle {
    /// Its ground, its edge and its shadow.
    pub card: container::Style,
    /// The words and the icon of an entry.
    pub text: Color,
    /// The keys behind the words.
    pub keys: Color,
    /// The tick of an entry that is on.
    pub tick: Color,
    /// The ground of an entry that is on, in a menu [without ticks](Menu::without_ticks). It lies below
    /// `lit`, and it may be transparent.
    pub on: Color,
    /// The words on that ground.
    pub on_text: Color,
    /// The ground of the entry that the pointer or the keyboard is on.
    pub lit: Color,
    /// The words on that ground.
    pub lit_text: Color,
    /// The edge of that ground.
    pub lit_border: Border,
    /// An entry that cannot be chosen, with its icon and its keys.
    pub disabled: Color,
    /// The words above a part.
    pub heading: Color,
    /// The line between two parts.
    pub line: Color,
    /// The mark at the right of a menu that scrolls.
    pub thumb: Color,
}

impl MenuStyle {
    /// Those of `rcubes`, for `..MenuStyle::of(theme)`.
    pub fn of(theme: &Theme) -> Self {
        let colors = Colors::of(theme);
        let color = |role| colors.get(role).into();
        let (text, muted): (Color, Color) = (color(Role::Text), color(Role::TextMuted));
        Self {
            card: usual_card(theme, RADIUS_LARGE),
            text,
            keys: muted,
            tick: text,
            on: color(Role::Background),
            on_text: text,
            lit: color(Role::Selection),
            lit_text: text,
            lit_border: Border::default().rounded(RADIUS),
            disabled: muted.scale_alpha(0.7),
            heading: muted,
            line: color(Role::Border),
            thumb: muted,
        }
    }
}

/// When the letters of the entries are underlined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Letters {
    Keyboard,
    Always,
    /// While Alt is held.
    Held,
    /// Entries have no letters. The first one of the words counts instead.
    Never,
}

/// How a program draws its menus, for [`float::Menu::look`](crate::float::Menu::look).
#[derive(Debug, Clone)]
pub struct Menu {
    pub(crate) paint: Paint<(), MenuStyle>,
    pub(crate) row: f32,
    pub(crate) padding: f32,
    pub(crate) sides: f32,
    pub(crate) line: (f32, f32),
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) heading: (Option<Pixels>, Option<Font>),
    pub(crate) heading_height: Option<f32>,
    pub(crate) foot: (Option<f32>, Option<Pixels>),
    pub(crate) hovered: Option<Paint<(), Color>>,
    pub(crate) icon: (Option<Pixels>, f32),
    /// How large the pictures of the program are, else like the icons.
    pub(crate) pictures: Option<Size>,
    pub(crate) keys: f32,
    pub(crate) keys_text: Option<Pixels>,
    pub(crate) width: (f32, f32),
    pub(crate) highest: f32,
    pub(crate) rest: Duration,
    pub(crate) letters: Letters,
    pub(crate) ring: bool,
    pub(crate) dots: bool,
    pub(crate) on_press: bool,
    pub(crate) right_passes: bool,
    pub(crate) ticked_stays: bool,
    pub(crate) keyboard: bool,
    pub(crate) reasons: bool,
    pub(crate) at_ticked: bool,
    pub(crate) spot_edge: bool,
    pub(crate) underline: Option<f32>,
    pub(crate) heading_down: f32,
    pub(crate) thumb: f32,
    pub(crate) keys_column: bool,
    pub(crate) drawn_keys: bool,
    pub(crate) lit_stays: bool,
    pub(crate) idle_closes: bool,
    /// An entry that is on has a tick, else a ground of its own.
    pub(crate) ticks: bool,
    /// Beside that ground there is a bar at its left edge.
    pub(crate) bar: bool,
    pub(crate) tick: Glyph,
    /// Behind an entry that opens a menu of its own, else a letter.
    pub(crate) deeper: Option<Glyph>,
    /// Behind an entry whose submenu opens in place, closed and open.
    pub(crate) folds: (Glyph, Glyph),
    pub(crate) shaping: Shaping,
}

impl Menu {
    /// That of `rcubes`.
    pub(crate) fn usual(density: Density) -> Self {
        Self {
            paint: Paint::new(|theme, ()| MenuStyle::of(theme)),
            row: density.row(),
            padding: space::TINY,
            sides: space::SMALL,
            line: (9.0, 0.0),
            text: None,
            font: None,
            heading: (None, None),
            heading_height: None,
            foot: (None, None),
            hovered: None,
            icon: (None, space::SMALL),
            pictures: None,
            keys: space::LARGE,
            keys_text: None,
            width: (160.0, f32::INFINITY),
            highest: f32::INFINITY,
            rest: Duration::from_millis(250),
            letters: Letters::Keyboard,
            ring: true,
            dots: true,
            on_press: false,
            right_passes: true,
            ticked_stays: false,
            keyboard: true,
            reasons: true,
            at_ticked: false,
            spot_edge: true,
            underline: None,
            heading_down: 0.0,
            thumb: 1.0,
            keys_column: false,
            drawn_keys: false,
            lit_stays: false,
            idle_closes: false,
            ticks: true,
            bar: true,
            tick: Icon::Confirm.into(),
            deeper: None,
            folds: (Icon::Unfold.into(), Icon::Expand.into()),
            shaping: Shaping::Advanced,
        }
    }

    /// Painted like this. Nothing but the colours tells where the keyboard is and what is
    /// disabled: the ring, the dots and the bar of `rcubes` are off.
    pub fn new(style: impl Fn(&Theme) -> MenuStyle + 'static) -> Self {
        Self {
            paint: Paint::new(move |theme, ()| style(theme)),
            ring: false,
            dots: false,
            spot_edge: false,
            bar: false,
            shaping: Shaping::default(),
            ..Self::usual(Density::default())
        }
    }

    /// How high an entry is, and the room left and right of its words.
    #[must_use]
    pub fn row(mut self, height: f32, sides: f32) -> Self {
        (self.row, self.sides) = (height, sides);
        self
    }

    /// Between the edge of the menu and its entries.
    #[must_use]
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// How much height a line between two parts takes, and the room left and right of it.
    #[must_use]
    pub fn line(mut self, height: f32, sides: f32) -> Self {
        self.line = (height, sides);
        self
    }

    /// The size of the words, else that of the program.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// The font of the words, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// Sets the words with kerning. Else they are set as iced does it by default, which leaves it
    /// out where it can.
    #[must_use]
    pub fn kerning(mut self) -> Self {
        self.shaping = Shaping::Advanced;
        self
    }

    /// The size and the font of the words above a part, else those of the entries.
    #[must_use]
    pub fn heading(mut self, size: impl Into<Pixels>, font: Font) -> Self {
        self.heading = (Some(size.into()), Some(font));
        self
    }

    /// How high the words above a part are, else as an entry. Larger words make it higher.
    #[must_use]
    pub fn heading_height(mut self, height: f32) -> Self {
        self.heading_height = Some(height);
        self
    }

    /// How high the [foot](crate::float::Menu::foot) is, else as an entry, and the size of its words, else a
    /// little smaller than those of the entries. Larger words make it higher. It has the colours of the line
    /// and of the keys.
    #[must_use]
    pub fn foot(mut self, height: f32, text: impl Into<Pixels>) -> Self {
        self.foot = (Some(height), Some(text.into()));
        self
    }

    /// The ground of the entry that the pointer is on, to tell it from the one that the keyboard is on, such
    /// as a paler one. Its words are those of any other entry, so they have to be read on it. Without this
    /// both have the same ground, [`MenuStyle::lit`].
    #[must_use]
    pub fn hovered(mut self, ground: impl Fn(&Theme) -> Color + 'static) -> Self {
        self.hovered = Some(Paint::new(move |theme, ()| ground(theme)));
        self
    }

    /// The size of ticks and icons, else that of the words, and the room behind each.
    #[must_use]
    pub fn icon(mut self, size: impl Into<Pixels>, gap: f32) -> Self {
        self.icon = (Some(size.into()), gap);
        self
    }

    /// The size of the [pictures](crate::float::Entry::picture), else that of the icons. A row with one is as high as
    /// it needs, and a menu without any keeps no room for them. Ticks and icons stay as they are.
    #[must_use]
    pub fn pictures(mut self, size: impl Into<Size>) -> Self {
        self.pictures = Some(size.into());
        self
    }

    /// Between the words and the keys.
    #[must_use]
    pub fn keys_gap(mut self, gap: f32) -> Self {
        self.keys = gap;
        self
    }

    /// The size of the keys, else that of the words.
    #[must_use]
    pub fn keys_text(mut self, size: impl Into<Pixels>) -> Self {
        self.keys_text = Some(size.into());
        self
    }

    /// At least and at most this wide. Longer words are shortened. Twice the same is a fixed width.
    #[must_use]
    pub fn width(mut self, least: f32, most: f32) -> Self {
        self.width = (least, most.max(least));
        self
    }

    /// At most this high, then it scrolls.
    #[must_use]
    pub fn highest(mut self, height: f32) -> Self {
        self.highest = height;
        self
    }

    /// How long the pointer rests before a submenu opens.
    #[must_use]
    pub fn rest(mut self, rest: Duration) -> Self {
        self.rest = rest;
        self
    }

    /// The letters of the entries are always underlined, not only for the keyboard.
    #[must_use]
    pub fn letters(mut self) -> Self {
        self.letters = Letters::Always;
        self
    }

    /// The letters of the entries are underlined while Alt is held, not for the keyboard. Only a
    /// [menu bar](crate::menu_bar::MenuBar) knows of Alt.
    #[must_use]
    pub fn letters_held(mut self) -> Self {
        self.letters = Letters::Held;
        self
    }

    pub(crate) fn is_held(&self) -> bool {
        matches!(self.letters, Letters::Held)
    }

    /// The line under a letter lies this far below the middle of the entry, on a whole point, for
    /// words of every size. A shortened entry has it too, as long as its letter is there. Else the
    /// line follows the size of the words, and shortened words have none.
    #[must_use]
    pub fn underline(mut self, below: f32) -> Self {
        self.underline = Some(below);
        self
    }

    /// The words above a part stand this much lower than in the middle, nearer to their entries.
    #[must_use]
    pub fn heading_down(mut self, by: f32) -> Self {
        self.heading_down = by;
        self
    }

    /// Between the mark of a menu that scrolls and the right edge of the menu.
    #[must_use]
    pub fn thumb_gap(mut self, gap: f32) -> Self {
        self.thumb = gap;
        self
    }

    /// In a menu that is too narrow, the words of an entry with keys end before the widest keys of
    /// the menu. Else they end before their own keys.
    #[must_use]
    pub fn keys_column(mut self) -> Self {
        self.keys_column = true;
        self
    }

    /// The keys of the entries are drawn as keys. Else they are words.
    #[must_use]
    pub fn drawn_keys(mut self) -> Self {
        self.drawn_keys = true;
        self
    }

    /// The entries have no letters of their own. The first letter of the words chooses an entry
    /// that is the only one with it, and else goes from one to the next.
    #[must_use]
    pub fn first_letters(mut self) -> Self {
        self.letters = Letters::Never;
        self
    }

    /// An entry acts when the button goes down, not when it comes up again.
    #[must_use]
    pub fn on_press(mut self) -> Self {
        self.on_press = true;
        self
    }

    /// A right click beside the menu only closes it. Else it also reaches what lies there.
    #[must_use]
    pub fn right_click_stays(mut self) -> Self {
        self.right_passes = false;
        self
    }

    /// Choosing the entry that is on already only closes the menu.
    #[must_use]
    pub fn ticked_stays(mut self) -> Self {
        self.ticked_stays = true;
        self
    }

    /// The keyboard begins on the first entry that is on, and Enter there only closes the menu. Of
    /// values none of which is on it begins on none. Else it begins on the first entry.
    #[must_use]
    pub fn at_ticked(mut self) -> Self {
        self.at_ticked = true;
        self
    }

    /// An entry that is on has a ground of its own, `MenuStyle::on`, and no tick or dot, and there is no
    /// column for them. For a menu of places, tabs or views, one of which holds now. With
    /// [`at_ticked`](Self::at_ticked) the keyboard begins on it, and Enter there sends as on any other entry.
    #[must_use]
    pub fn without_ticks(mut self) -> Self {
        self.ticks = false;
        self
    }

    /// [Reasons](crate::float::Entry::reason) are only told to whoever cannot see the menu, because the
    /// program shows them in its own way.
    #[must_use]
    pub fn reasons_unseen(mut self) -> Self {
        self.reasons = false;
        self
    }

    /// The signs: the tick of an entry that is on, and the arrow of one that opens a menu of its own.
    #[must_use]
    pub fn signs(mut self, tick: impl Into<Glyph>, deeper: impl Into<Glyph>) -> Self {
        (self.tick, self.deeper) = (tick.into(), Some(deeper.into()));
        self
    }

    /// The signs of an entry whose submenu opens [in place](crate::menu_bar::MenuBar::in_place), closed and
    /// open.
    #[must_use]
    pub fn folds(mut self, closed: impl Into<Glyph>, open: impl Into<Glyph>) -> Self {
        self.folds = (closed.into(), open.into());
        self
    }

    /// The entry that the pointer was on stays lit until it is on another one, also while it is on a line, on
    /// words above a part or on an entry that cannot be chosen.
    #[must_use]
    pub fn lit_stays(mut self) -> Self {
        self.lit_stays = true;
        self
    }

    /// Every click closes the menu but one with the left button on an entry that can be chosen: also one on a
    /// line, on a disabled entry or with another button, unless the entry has
    /// [something for that](crate::float::Entry::on_right_click). A finger still has to be beside the menu.
    #[must_use]
    pub fn any_click_closes(mut self) -> Self {
        self.idle_closes = true;
        self
    }

    /// With [`Focus::Program`] all keys go on to the program while the menu is open.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.keyboard = !matches!(focus, Focus::Program);
        self
    }
}
