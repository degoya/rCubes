//! The look of a ribbon.

use iced_core::text::Shaping;
use iced_core::{Background, Border, Color, Font, Pixels, Size, Theme};
use iced_widget::button::{Status, Style};
use iced_widget::container;

use super::tabs::usual_tab;
use super::{Focus, Menu, Paint, Popover, Ring, TabStatus, TabStyle, Tabs, Tick, Tooltip};
use crate::float::paint::usual_card;
use crate::icon::{Glyph, Icon};
use crate::theme::{Colors, Density, RADIUS, RADIUS_LARGE, Role, TEXT, space};

/// How a command of a ribbon is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct CommandStatus {
    /// Under the pointer, pressed, disabled or none of it.
    pub status: Status,
    /// It is on, for one that stays pressed.
    pub on: bool,
    /// Its menu is open. Of a command with two parts only the one with the arrow has it.
    pub open: bool,
}

/// How a field of a ribbon is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct FieldStatus {
    /// Under the pointer, pressed, disabled or none of it.
    pub status: Status,
    /// Its menu is open.
    pub open: bool,
    /// It shows its value and nothing else, see [`Command::plain_field`](crate::ribbon::Command::plain_field).
    pub plain: bool,
}

impl FieldStatus {
    /// That of one that can be typed in.
    pub(crate) fn typed(plain: bool) -> Self {
        Self {
            status: Status::Active,
            open: true,
            plain,
        }
    }
}

/// The colours of a ribbon round its commands.
///
/// A later version may add some, so end yours with `..RibbonStyle::of(theme)`.
#[derive(Debug, Clone, Copy)]
pub struct RibbonStyle {
    /// The band that the groups stand on.
    pub band: container::Style,
    /// The lines between the groups, also in the list of what has no room.
    pub line: Color,
    /// The names of the groups.
    pub caption: Color,
    /// The letters after Alt, with the colour of their text.
    pub letters: container::Style,
    /// The ground of a list in the band, see [`Group::gallery`](crate::ribbon::Group::gallery).
    pub gallery: container::Style,
    /// Behind what is chosen in a field that can be typed in.
    pub selection: Color,
}

impl RibbonStyle {
    /// Those of `rcubes`, for `..RibbonStyle::of(theme)`.
    pub fn of(theme: &Theme) -> Self {
        let colors = Colors::of(theme);
        let color = |role| Color::from(colors.get(role));
        let edge = Border::default().width(1).color(color(Role::Border));
        Self {
            band: container::Style {
                background: Some(color(Role::Surface).into()),
                border: edge.rounded(RADIUS_LARGE),
                text_color: Some(color(Role::Text)),
                ..container::Style::default()
            },
            line: color(Role::Border),
            // A theme of iced may have none that can be read there.
            caption: { colors.get(Role::TextMuted) }
                .readable(&[colors.get(Role::Surface)], TEXT)
                .into(),
            selection: color(Role::Selection),
            gallery: container::Style {
                background: Some(color(Role::Surface).into()),
                border: Border::default()
                    .width(1)
                    .color(Color::from(colors.field_border()))
                    .rounded(RADIUS),
                ..container::Style::default()
            },
            letters: container::Style {
                background: Some(color(Role::Text).into()),
                border: Border::default().rounded(3),
                text_color: Some(color(Role::Surface)),
                ..container::Style::default()
            },
        }
    }
}

/// How a program draws its ribbons, for [`Ribbon::look`](crate::ribbon::Ribbon::look).
#[derive(Debug, Clone)]
pub struct Ribbon {
    pub(crate) command: Paint<CommandStatus, Style>,
    pub(crate) field: Paint<FieldStatus, Style>,
    pub(crate) paint: Paint<(), RibbonStyle>,
    pub(crate) text: Option<Pixels>,
    pub(crate) caption: Option<Pixels>,
    pub(crate) letters: (Option<Pixels>, Option<Font>),
    pub(crate) shaping: Shaping,
    pub(crate) tabs: Tabs,
    pub(crate) tick: Option<Tick>,
    pub(crate) tip: Tooltip,
    pub(crate) menu: Menu,
    pub(crate) list: Popover,
    pub(crate) panel: Popover,
    /// The height of a quick access bar, and that of the band in one row.
    pub(crate) quick: f32,
    pub(crate) one_row: Option<f32>,
    /// The room beside the titles of the tabs in a row that is too narrow, one after the other, and
    /// before which of them the commands beside the tabs lose their words.
    pub(crate) closer: (Vec<f32>, f32),
    /// The commands of a bar in the row of the tabs: how large one is that shows its icon alone, and
    /// the room between two. Else as in the band.
    pub(crate) before: Option<(Size, f32)>,
    /// How large a command beside the tabs is that shows its icon alone.
    pub(crate) behind: Option<Size>,
    /// Tabs without room end at the edge, without a list of all.
    pub(crate) cuts_tabs: bool,
    pub(crate) arrow: Glyph,
    /// Hides the ribbon.
    pub(crate) less: Glyph,
    pub(crate) more: Glyph,
    pub(crate) launcher: Glyph,
    pub(crate) focus: Focus,
    /// Alt with a letter that no tab has shows the letters all the same.
    pub(crate) keeps_alt: bool,
    /// The letters of a disabled command send its message.
    pub(crate) letters_always: bool,
    /// In the list a field shows its label and not its value.
    pub(crate) labels_only: bool,
    /// A field acts when the button goes down.
    pub(crate) fields_on_press: bool,
    /// That of `rcubes`: nothing below 24, dots round what is disabled, and rows as high as the words
    /// need them.
    pub(crate) usual: bool,
}

/// A command. One that is on keeps its ground, and an edge says it without colours.
fn usual_command(theme: &Theme, now: CommandStatus) -> Style {
    let (status, on) = (now.status, now.on || now.open);
    let colors = Colors::of(theme);
    let color = |role| Color::from(colors.get(role));
    let ground: Background = color(Role::Selection).into();
    let (ground, edge) = match status {
        Status::Disabled => (None, on.then(|| colors.field_border())),
        Status::Pressed => (Some(ground), Some(colors.get(Role::Text))),
        _ if on => (Some(ground), Some(colors.field_border())),
        Status::Hovered => (Some(ground), None),
        Status::Active => (None, None),
    };
    let border = Border::default().rounded(RADIUS);
    Style {
        background: ground,
        text_color: color(if status == Status::Disabled {
            Role::TextMuted
        } else {
            Role::Text
        }),
        border: match edge {
            Some(edge) => border.width(1).color(Color::from(edge)),
            None => border,
        },
        ..Style::default()
    }
}

/// A field that opens a menu.
fn usual_field(theme: &Theme, now: FieldStatus) -> Style {
    let colors = Colors::of(theme);
    let color = |role| Color::from(colors.get(role));
    let (ink, edge) = match now.status {
        Status::Disabled => (Role::TextMuted, None),
        _ if now.open => (Role::Text, Some(colors.get(Role::Accent))),
        Status::Active => (Role::Text, Some(colors.field_border())),
        Status::Hovered | Status::Pressed => (Role::Text, Some(colors.get(Role::Text))),
    };
    let border = Border::default().rounded(RADIUS);
    Style {
        background: edge.map(|_| color(Role::Surface).into()),
        text_color: color(ink),
        border: match edge {
            Some(edge) => border.width(1).color(Color::from(edge)),
            None => border,
        },
        ..Style::default()
    }
}

/// A tab of a ribbon: the usual one, with a title that can be read where the tabs stand, also in a theme of
/// iced.
fn ribbon_tab(theme: &Theme, status: TabStatus) -> TabStyle {
    let colors = Colors::of(theme);
    let lit = status.hovered || status.pressed;
    let (ink, ground) = match (status.chosen, lit) {
        (true, _) => (Role::Text, Role::Background),
        (false, true) => (Role::Text, Role::Selection),
        (false, false) => (Role::TextMuted, Role::Background),
    };
    TabStyle {
        text: colors.get(ink).readable(&[colors.get(ground)], TEXT).into(),
        ..usual_tab(theme, status)
    }
}

/// The tabs of a ribbon where the program has none of its own.
fn ribbon_tabs() -> Tabs {
    let mut tabs = Tabs::usual(Density::Normal).line(0.0);
    tabs.tab = Paint::new(ribbon_tab);
    tabs
}

/// What a finger needs.
const TARGET: f32 = 24.0;
/// The largest that a height or a room can be.
const MOST: f32 = 1000.0;

/// A height or a room that can be drawn, and at least this one.
fn drawable(size: f32, least: f32) -> f32 {
    if size.is_nan() {
        least
    } else {
        size.clamp(least, MOST)
    }
}

impl Default for Ribbon {
    /// That of `rcubes`, for a program that changes only a part of it, such as `Ribbon::default().quick(28.0)`.
    /// Nothing in it gets smaller than 24, which a finger needs, and a disabled command keeps its dots.
    fn default() -> Self {
        Self::usual()
    }
}

impl Ribbon {
    /// The least height and width of what can be pressed.
    fn least(&self) -> f32 {
        if self.usual { TARGET } else { 0.0 }
    }

    /// The same for a whole button.
    fn pressable(&self, size: Size) -> Size {
        let least = self.least();
        Size::new(drawable(size.width, least), drawable(size.height, least))
    }

    /// That of `rcubes`.
    pub(crate) fn usual() -> Self {
        let list = Popover::new(|theme| usual_card(theme, RADIUS_LARGE));
        Self {
            shaping: Shaping::Advanced,
            usual: true,
            ..Self::new(usual_command, usual_field, RibbonStyle::of)
        }
        .list(list.padding(space::SMALL))
    }

    /// Painted like this: a command, a field that opens a menu, and what is round them. What it does
    /// stays as it is until [`takes_alt`](Self::takes_alt) and its neighbours change it.
    pub fn new(
        command: impl Fn(&Theme, CommandStatus) -> Style + 'static,
        field: impl Fn(&Theme, FieldStatus) -> Style + 'static,
        style: impl Fn(&Theme) -> RibbonStyle + 'static,
    ) -> Self {
        let inside = Ring {
            gap: -2.0,
            width: 2.0,
            radius: RADIUS,
            color: None,
        };
        Self {
            command: Paint::new(command),
            field: Paint::new(field),
            paint: Paint::new(move |theme, ()| style(theme)),
            text: None,
            caption: None,
            letters: (None, None),
            shaping: Shaping::default(),
            tabs: ribbon_tabs(),
            tick: None,
            tip: Tooltip::default(),
            menu: Menu::usual(Density::Normal),
            list: Popover::default().padding(space::SMALL).right(),
            panel: Popover::default(),
            quick: 32.0,
            one_row: None,
            closer: (Vec::new(), 0.0),
            before: None,
            behind: None,
            cuts_tabs: false,
            arrow: Icon::Expand.into(),
            less: Icon::Collapse.into(),
            more: Icon::More.into(),
            launcher: Icon::Settings.into(),
            focus: Focus::Ring(inside),
            keeps_alt: false,
            letters_always: false,
            labels_only: false,
            fields_on_press: false,
            usual: false,
        }
    }

    /// The size of the words of all commands, else that of a note.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// The size of the names of the groups, else as the words of the commands.
    #[must_use]
    pub fn caption(mut self, size: impl Into<Pixels>) -> Self {
        self.caption = Some(size.into());
        self
    }

    /// The size and the font of the letters after Alt, else as the names of the groups.
    #[must_use]
    pub fn letters(mut self, size: impl Into<Pixels>, font: Font) -> Self {
        self.letters = (Some(size.into()), Some(font));
        self
    }

    /// The tabs.
    #[must_use]
    pub fn tabs(mut self, look: Tabs) -> Self {
        self.tabs = look;
        self
    }

    /// The box of a command that is on or off.
    #[must_use]
    pub fn tick(mut self, look: Tick) -> Self {
        self.tick = Some(look);
        self
    }

    /// The hints. In the band they stand below the names of the groups.
    #[must_use]
    pub fn tip(mut self, look: Tooltip) -> Self {
        self.tip = look;
        self
    }

    /// The menus of the commands.
    #[must_use]
    pub fn menu(mut self, look: Menu) -> Self {
        self.menu = look;
        self
    }

    /// The list of the commands that have no room. It has the same right edge as its button.
    #[must_use]
    pub fn list(mut self, look: Popover) -> Self {
        self.list = look.right();
        self
    }

    /// The panels at the commands, see [`Command::panel`](crate::ribbon::Command::panel).
    #[must_use]
    pub fn panel(mut self, look: Popover) -> Self {
        self.panel = look;
        self
    }

    /// The height of a [quick access bar](crate::ribbon::Quick) above or below, else 32.
    #[must_use]
    pub fn quick(mut self, height: f32) -> Self {
        self.quick = drawable(height, self.least());
        self
    }

    /// The height of the band in [one row](crate::ribbon::Ribbon::one_row), else as its commands need it.
    #[must_use]
    pub fn one_row(mut self, height: f32) -> Self {
        self.one_row = Some(drawable(height, self.least()));
        self
    }

    /// Where the row of the tabs is too narrow, their titles get this room at each side, the first with
    /// which all fit, from wide to narrow. What stands [beside](crate::ribbon::Ribbon::beside) them loses
    /// its words before the tabs get closer than `words_until`.
    #[must_use]
    pub fn closer(mut self, room: impl Into<Vec<f32>>, words_until: f32) -> Self {
        let room = room.into().into_iter().map(|room| drawable(room, 0.0));
        self.closer = (room.collect(), drawable(words_until, 0.0));
        self
    }

    /// The commands of a bar [in the row of the tabs](crate::ribbon::Quick::in_row): how large one is, and
    /// the room between two, else as in the band.
    #[must_use]
    pub fn in_row(mut self, icon: Size, spacing: f32) -> Self {
        self.before = Some((self.pressable(icon), drawable(spacing, 0.0)));
        self
    }

    /// The commands [beside the tabs](crate::ribbon::Ribbon::beside): how large one is that shows its icon
    /// alone. One with words then shows them without its icon, in the size of the tabs.
    #[must_use]
    pub fn beside(mut self, icon: Size) -> Self {
        self.behind = Some(self.pressable(icon));
        self
    }

    /// Tabs that have no room all the same end at the edge of their row. Without this a button opens a
    /// list of all of them.
    #[must_use]
    pub fn cuts_tabs(mut self) -> Self {
        self.cuts_tabs = true;
        self
    }

    /// The signs: the arrow of a menu, the button of the list and the button in the corner of a group.
    #[must_use]
    pub fn signs(
        mut self,
        arrow: impl Into<Glyph>,
        more: impl Into<Glyph>,
        launcher: impl Into<Glyph>,
    ) -> Self {
        (self.arrow, self.more, self.launcher) = (arrow.into(), more.into(), launcher.into());
        self
    }

    /// The sign of the buttons that show less of the ribbon, and of the one that scrolls a list up.
    #[must_use]
    pub fn sign_less(mut self, sign: impl Into<Glyph>) -> Self {
        self.less = sign.into();
        self
    }

    /// Alt with a letter that no tab has shows the letters of the tabs, too. The ribbon then takes
    /// every letter with Alt, so the shortcuts of the program can have none.
    #[must_use]
    pub fn takes_alt(mut self) -> Self {
        self.keeps_alt = true;
        self
    }

    /// The letters of a disabled command send its message all the same, so that the program can say
    /// why it does nothing. For one with a message and [`enabled(false)`](crate::ribbon::Command::enabled).
    #[must_use]
    pub fn letters_always(mut self) -> Self {
        self.letters_always = true;
        self
    }

    /// In the list of what has no room a [field](crate::ribbon::Command::field) shows only its label,
    /// and not its value behind it.
    #[must_use]
    pub fn labels_only(mut self) -> Self {
        self.labels_only = true;
        self
    }

    /// A [field](crate::ribbon::Command::field) opens when the button goes down, on the whole height of
    /// its row, and looks the same under the pointer. A
    /// [plain one](crate::ribbon::Command::plain_field) stays a button.
    #[must_use]
    pub fn fields_on_press(mut self) -> Self {
        self.fields_on_press = true;
        self
    }

    /// The ring round the command that has the keyboard, or that the commands take none.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{EDGE, Rgb};

    fn rgb(color: Color) -> Rgb {
        let [red, green, blue, _] = color.into_rgba8();
        Rgb([red, green, blue])
    }

    /// The names of the groups and the tabs can be read in every theme of iced, and those of `rcubes` keep
    /// their colours.
    #[test]
    fn every_theme_can_be_read() {
        for theme in Theme::ALL {
            let colors = Colors::of(theme);
            let caption = rgb(RibbonStyle::of(theme).caption);
            let contrast = caption.contrast(colors.get(Role::Surface));
            assert!(contrast >= TEXT, "{theme} {contrast}");
            for (chosen, hovered) in [(false, false), (true, false), (false, true)] {
                let status = TabStatus {
                    chosen,
                    hovered,
                    ..TabStatus::default()
                };
                let look = Ribbon::usual().tabs.tab.style(theme, status);
                let ground = if hovered {
                    Role::Selection
                } else {
                    Role::Background
                };
                let contrast = rgb(look.text).contrast(colors.get(ground));
                assert!(contrast >= TEXT, "{theme} {chosen} {hovered} {contrast}");
            }
        }
        for colors in Colors::ALL {
            let theme = colors.theme("Ribbon");
            let muted = Color::from(colors.get(Role::TextMuted));
            assert_eq!(RibbonStyle::of(&theme).caption, muted);
            for chosen in [false, true] {
                let status = TabStatus {
                    chosen,
                    ..TabStatus::default()
                };
                let own = Ribbon::usual().tabs.tab.style(&theme, status);
                assert_eq!(own.text, usual_tab(&theme, status).text);
            }
        }
    }

    /// The words on every ground they can have, and what says that a command is on, in all looks.
    #[test]
    fn it_has_enough_contrast() {
        for colors in Colors::ALL {
            let theme = colors.theme("Ribbon");
            let style = RibbonStyle::of(&theme);
            let band = colors.get(Role::Surface);
            assert!(rgb(style.caption).contrast(band) >= TEXT);
            let letters = style.letters.text_color.expect("a colour");
            assert!(rgb(letters).contrast(colors.get(Role::Text)) >= TEXT);
            for status in [
                Status::Active,
                Status::Hovered,
                Status::Pressed,
                Status::Disabled,
            ] {
                for on in [false, true] {
                    let open = false;
                    let style = usual_command(&theme, CommandStatus { status, on, open });
                    let ground = style
                        .background
                        .map_or(band, |_| colors.get(Role::Selection));
                    let contrast = rgb(style.text_color).contrast(ground);
                    let wanted = if status == Status::Disabled {
                        EDGE
                    } else {
                        TEXT
                    };
                    assert!(contrast >= wanted, "{status:?} {on}: {contrast}");
                    if on {
                        let edge = rgb(style.border.color).contrast(band);
                        assert!(edge >= EDGE, "{status:?}: {edge}");
                    }
                }
                for open in [false, true] {
                    let plain = false;
                    let now = FieldStatus {
                        status,
                        open,
                        plain,
                    };
                    let field = usual_field(&theme, now);
                    assert!(rgb(field.text_color).contrast(band) >= EDGE);
                    if status != Status::Disabled {
                        assert!(rgb(field.border.color).contrast(band) >= EDGE);
                    }
                }
            }
        }
    }
}
