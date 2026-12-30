//! rCommander's look of today: its colours, distances and habits, with the names and the values of
//! its own `theme`. The colours are those of the Fluent themes with the usual accent.

use iced::theme::Palette;
use iced::theme::palette::Extended;
use iced::widget::{button, checkbox, container, pick_list, text_input};
use iced::{Background, Border, Color, Shadow, Theme, Vector, border};
use rcubes::icon::Glyph;
use rcubes::look::{
    self, Bar, BarStatus, Focus, HeadStyle, MenuStyle, PaletteStyle, Place, Ring, RowStatus,
};
use rcubes::look::{RowStyle, TabStatus, TabStyle, TabsStyle, TitleStatus, TitleStyle};
use rcubes::text::Cut;

pub const TEXT_SIZE: f32 = 13.0;
pub const ROW_HEIGHT: f32 = 24.0;

/// Those of its colours that the blocks need.
#[derive(Debug, Clone, Copy)]
pub struct Tokens {
    dark: bool,
    window: Color,
    surface: Color,
    pub stroke: Color,
    text: Color,
    pub text_secondary: Color,
    pub accent: Color,
    /// How strong the accent is behind the entry that the pointer is on.
    pub cursor: f32,
    /// The cursor of the panel without the keyboard, a chosen row and every second one.
    cursor_inactive: Color,
    selected: Color,
    stripe: Color,
    field: Color,
    /// Behind a button of a bar.
    control: Color,
    success: Color,
    warning: Color,
    danger: Color,
}

// fixed-colour: another program's own
const fn hex(rgb: u32) -> Color {
    let [_, red, green, blue] = rgb.to_be_bytes();
    // fixed-colour: another program's own
    Color::from_rgb8(red, green, blue)
}

// fixed-colour: another program's own
const fn shade(rgb: u32, a: f32) -> Color {
    Color { a, ..hex(rgb) }
}

pub const LIGHT: Tokens = Tokens {
    dark: false,
    window: hex(0xF3_F3F3),
    surface: hex(0xFF_FFFF),
    stroke: hex(0xE5_E5E5),
    text: hex(0x1A_1A1A),
    text_secondary: hex(0x61_6161),
    accent: hex(0x00_5FB8),
    cursor: 0.12,
    cursor_inactive: shade(0x00_0000, 0.06),
    selected: shade(0x00_5FB8, 0.06),
    stripe: shade(0x00_0000, 0.03),
    field: hex(0x8A_8A8A),
    control: hex(0xFB_FBFB),
    success: hex(0x0F_7B0F),
    warning: hex(0x9D_5D00),
    danger: hex(0xC4_2B1C),
};

pub const DARK: Tokens = Tokens {
    dark: true,
    window: hex(0x20_2020),
    surface: hex(0x27_2727),
    stroke: hex(0x3A_3A3A),
    text: hex(0xFF_FFFF),
    text_secondary: hex(0xC5_C5C5),
    accent: hex(0x60_CDFF),
    cursor: 0.16,
    cursor_inactive: shade(0xFF_FFFF, 0.07),
    selected: shade(0x60_CDFF, 0.07),
    stripe: shade(0xFF_FFFF, 0.04),
    field: hex(0x9A_9A9A),
    control: hex(0x2D_2D2D),
    success: hex(0x6C_CB5F),
    warning: hex(0xFC_E100),
    danger: hex(0xFF_99A4),
};

/// The line below the titles of the columns.
pub fn head_line(tokens: Tokens) -> Color {
    tokens.stroke
}

/// The thumb of a bar that nobody touches.
pub fn resting_thumb(tokens: Tokens) -> Color {
    tokens.text_secondary.scale_alpha(0.5)
}

/// The theme that its iced widgets draw with.
pub fn theme(tokens: Tokens) -> Theme {
    let palette = Palette {
        background: tokens.window,
        text: tokens.text,
        primary: tokens.accent,
        success: tokens.success,
        warning: tokens.warning,
        danger: tokens.danger,
    };
    Theme::custom_with_fn("rCommander", palette, move |palette| {
        let mut extended = Extended::generate(palette);
        extended.background.strong.color = tokens.field;
        extended
    })
}

/// The card of its menus, tooltips and dialogs.
pub fn card(tokens: Tokens) -> container::Style {
    let strength = if tokens.dark { 0.5 } else { 0.2 };
    container::Style {
        background: Some(tokens.surface.into()),
        border: Border::default().rounded(8).width(1).color(tokens.stroke),
        shadow: Shadow {
            // fixed-colour: a shadow is black in every look
            color: Color::BLACK.scale_alpha(strength),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 24.0,
        },
        text_color: Some(tokens.text),
        snap: true,
    }
}

/// A button of a dialog: the first one `button::primary`, the others `button::secondary`.
pub fn dialog_button(style: fn(&Theme, button::Status) -> button::Style) -> look::Button {
    look::Button::new(style)
        .padding([6, 16])
        .text(TEXT_SIZE)
        .icon(16, 6.0)
}

/// iced's own, with an example that is easier to read.
pub fn text_field(theme: &Theme, state: text_input::Status) -> text_input::Style {
    let mut style = text_input::default(theme, state);
    if state != text_input::Status::Disabled {
        let palette = theme.extended_palette();
        let ground = palette.background.base.color;
        style.placeholder = readable(style.placeholder, palette.is_dark, ground);
    }
    style
}

/// Moved in twentieths towards white or black until it can be read.
fn readable(base: Color, dark: bool, ground: Color) -> Color {
    // fixed-colour: the ends of all shades
    let target = if dark { Color::WHITE } else { Color::BLACK };
    let mix = |from: f32, to: f32, share: f32| from + (to - from) * share;
    let shades = (0..=20u8).map(|step| {
        let share = f32::from(step) / 20.0;
        // fixed-colour: a shade of a given one
        Color::from_rgb(
            mix(base.r, target.r, share),
            mix(base.g, target.g, share),
            mix(base.b, target.b, share),
        )
    });
    let mut shades = shades.filter(|shade| shade.relative_contrast(ground) >= 4.5);
    shades.next().unwrap_or(target)
}

/// A text field with its caption above it.
pub fn captioned() -> look::Field {
    look::Field::new(text_field)
        .padding([5, 8])
        .text(TEXT_SIZE)
        .label(TEXT_SIZE)
        .place(Place::Above(6.0))
}

/// A checkbox of a dialog.
pub fn check() -> look::Tick {
    look::Tick::checkbox(checkbox::primary)
        .size(14.0)
        .gap(7.0)
        .text(TEXT_SIZE)
}

/// A choice among several values.
pub fn choice() -> look::Select {
    look::Select::new(pick_list::default, iced::overlay::menu::default).text(TEXT_SIZE)
}

/// Words below a control, on one line and at once.
pub fn tip(tokens: Tokens) -> look::Tooltip {
    look::Tooltip::new(move |_| card(tokens))
        .padding(6)
        .text(TEXT_SIZE)
        .widest(f32::INFINITY)
        .delay(std::time::Duration::ZERO)
        .pointer_only()
}

/// A menu that shows keys.
pub fn menu(tokens: Tokens) -> look::Menu {
    let style = move |theme: &Theme| MenuStyle {
        card: card(tokens),
        text: tokens.text,
        keys: tokens.text_secondary,
        tick: tokens.text,
        lit: tokens.accent.scale_alpha(tokens.cursor),
        lit_text: tokens.text,
        lit_border: Border::default().rounded(4),
        disabled: tokens.text_secondary,
        heading: tokens.text_secondary,
        line: tokens.stroke,
        ..MenuStyle::of(theme)
    };
    look::Menu::new(style)
        .row(ROW_HEIGHT, 10.0)
        .line(9.0, 6.0)
        .text(TEXT_SIZE)
        .heading(12, iced::Font::DEFAULT)
        .width(0.0, f32::INFINITY)
        .on_press()
        .right_click_stays()
        .first_letters()
}

/// `app/palette/menu_bar/view.rs`: the titles touch, and the menu stands right below. The window keeps 8 round
/// its content.
pub fn menu_bar(tokens: Tokens) -> look::MenuBar {
    let sign = |code| Glyph {
        code,
        font: iced::Font::DEFAULT,
    };
    // It draws the titles twice while a menu is open, so the ground is as strong as two.
    let twice = 1.0 - (1.0 - tokens.cursor).powi(2);
    let title = move |_: &Theme, status: TitleStatus| TitleStyle {
        ground: status.open.then(|| tokens.accent.scale_alpha(twice)),
        border: Border::default().rounded(4),
        text: if status.disabled {
            tokens.text_secondary
        } else {
            tokens.text
        },
    };
    let menu = menu(tokens)
        .letters_held()
        .folds(sign('\u{25b8}'), sign('\u{25be}'))
        .lit_stays()
        .any_click_closes();
    look::MenuBar::new(title, menu)
        .title(ROW_HEIGHT, 10.0)
        .spacing(0.0)
        .menu_at(0.0, 8.0)
        .text(TEXT_SIZE)
}

/// `app/palette/view.rs`: every command by its name. What was found is not marked.
pub fn palette(tokens: Tokens) -> look::Palette {
    let style = move |theme: &Theme| PaletteStyle {
        // fixed-colour: it dims in every look
        backdrop: Color::BLACK.scale_alpha(0.35),
        card: card(tokens),
        quiet: tokens.text_secondary,
        disabled: tokens.text_secondary,
        ..PaletteStyle::of(theme)
    };
    // The row is drawn as in the panel that has the keyboard.
    let row = move |_: &Theme, status| {
        let status = RowStatus {
            focused: true,
            chosen: false,
            odd: false,
            ..status
        };
        row_style(tokens, status)
    };
    let field = look::Field::new(text_field).padding([6, 8]).text(TEXT_SIZE);
    look::Palette::new(style, row, field)
        .margin(iced::Padding::ZERO.top(48))
        .spacing(6.0, 6.0)
        .row(TEXT_SIZE * 1.3 + 8.0, 8.0, 6.0)
        .text(TEXT_SIZE, None)
        .click_beside_stays()
        .still()
        .on_press()
}

/// The space between two columns.
const SPACING: f32 = 8.0;
/// The mark at the cursor's row stands before the cells.
pub const PILL: f32 = 3.0 + SPACING;

/// `theme::striped_row`: what is chosen, the cursor, every second row.
pub fn row_style(tokens: Tokens, status: RowStatus) -> RowStyle {
    let ground = match status {
        RowStatus {
            cursor: true,
            focused: true,
            ..
        }
        | RowStatus { naming: true, .. } => Some(tokens.accent.scale_alpha(tokens.cursor)),
        RowStatus { cursor: true, .. } => Some(tokens.cursor_inactive),
        RowStatus { chosen: true, .. } => Some(tokens.selected),
        RowStatus { odd: true, .. } => Some(tokens.stripe),
        _ => None,
    };
    RowStyle {
        ground: ground.map(Into::into),
        text: Some(if status.chosen {
            tokens.accent
        } else {
            tokens.text
        }),
        border: Border::default().rounded(4),
        pill: None,
    }
}

/// The files of a panel.
pub fn list(tokens: Tokens) -> look::List {
    let bar = Bar {
        width: 4.0,
        left: 1.0,
        right: 1.0,
        ends: 4.0,
        least: 16.0,
        jumps: false,
    };
    look::List::new(move |_, status| row_style(tokens, status))
        .row(ROW_HEIGHT, 6.0)
        .padding(2.0, 4.0)
        .bar(bar, move |_, status| {
            let color = match status {
                BarStatus::Resting => resting_thumb(tokens),
                BarStatus::Hovered => tokens.text_secondary.scale_alpha(0.75),
                BarStatus::Dragged => tokens.text_secondary,
            };
            look::thumb(color, 2.0)
        })
        .whole_rows()
}

/// The folders of a tree, `app/tree/view.rs`. It has no bar.
pub fn folders(tokens: Tokens) -> look::List {
    let bar = Bar {
        width: 0.0,
        left: 0.0,
        right: 0.0,
        ..Bar::default()
    };
    let none = look::thumb(Color::TRANSPARENT, 0.0);
    list(tokens).padding(0.0, 0.0).bar(bar, move |_, _| none)
}

/// Where the signs of the folders stand.
pub fn levels() -> look::Tree {
    look::Tree::new(16.0, 16.0).gaps(SPACING / 2.0, SPACING / 2.0)
}

/// `theme::header_cell`.
pub fn title_style(tokens: Tokens) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let lit = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: lit.then_some(tokens.cursor_inactive.into()),
            text_color: tokens.text_secondary,
            border: Border::default().rounded(4),
            ..button::Style::default()
        }
    }
}

/// The titles of the columns. Which one is sorted is said in the title.
pub fn head(tokens: Tokens) -> look::Head {
    let colours = HeadStyle {
        ground: None,
        line: head_line(tokens),
        grip: Color::TRANSPARENT,
        place: tokens.accent,
    };
    look::Head::new(move |_| colours, title_style(tokens))
        .height(TEXT_SIZE * 1.3 + 10.0)
        .inset(2.0)
        .gap(SPACING, 0.0)
        .text(TEXT_SIZE)
        .no_arrow()
}

/// A tab over the list of its folder. `tokens` are those of the theme of that folder.
pub fn folder_tab(tokens: Tokens, status: TabStatus) -> TabStyle {
    let ground = if status.chosen {
        Some(tokens.surface)
    } else {
        (status.hovered || status.pressed).then_some(tokens.cursor_inactive)
    };
    TabStyle {
        ground: ground.map(Background::Color),
        border: Border::default().rounded(border::top(6)),
        text: if status.chosen {
            tokens.text
        } else {
            tokens.text_secondary
        },
        ..TabStyle::default()
    }
}

/// The tabs over a list. They take no focus: Ctrl+Tab goes through them.
pub fn folder_tabs(tokens: Tokens) -> look::Tabs {
    let row = move |_: &Theme| TabsStyle {
        line: tokens.stroke,
        place: tokens.accent,
    };
    look::Tabs::new(move |_, status| folder_tab(tokens, status), row)
        .text(TEXT_SIZE - 1.0)
        .widest(160.0, Cut::Middle)
        .padding([5, 12])
        .mark(0.0)
        .line(0.0)
        .tip(tip(tokens))
        .focus(Focus::Program)
}

/// One of the tabs over a page.
pub fn page_tab(tokens: Tokens, status: TabStatus) -> TabStyle {
    let lit = (status.hovered || status.pressed) && !status.chosen;
    TabStyle {
        ground: lit.then_some(Background::Color(tokens.cursor_inactive)),
        border: Border::default().rounded(4),
        text: if status.chosen {
            tokens.text
        } else {
            tokens.text_secondary
        },
        mark: status.chosen.then_some(tokens.accent),
        ..TabStyle::default()
    }
}

/// The tabs over a page of the settings.
pub fn page_tabs(tokens: Tokens) -> look::Tabs {
    let row = move |_: &Theme| TabsStyle {
        line: tokens.stroke,
        place: tokens.accent,
    };
    let ring = Ring {
        gap: 2.0,
        width: 2.0,
        radius: 6.0,
        color: None,
    };
    look::Tabs::new(move |_, status| page_tab(tokens, status), row)
        .text(TEXT_SIZE)
        .widest(f32::INFINITY, Cut::End)
        .padding([6, 12])
        .focus(Focus::Ring(ring))
        .ring_round_all()
}

/// The text size of the bars with buttons, `app/drive_bar/view.rs`.
pub const SMALL: f32 = 12.0;

/// `button_style` of the bars with buttons: at the cursor of the keyboard, or not.
pub fn bar_button(tokens: Tokens, current: bool) -> container::Style {
    let edge = Border::default().rounded(4).width(1);
    let (ground, edge) = if current {
        let ground = tokens.accent.scale_alpha(tokens.cursor);
        (ground, edge.color(tokens.accent))
    } else {
        (tokens.control, edge.color(tokens.stroke))
    };
    container::Style {
        background: Some(ground.into()),
        border: edge,
        text_color: Some(tokens.text),
        ..container::Style::default()
    }
}

/// `card_style`: the hints of the bars.
pub fn bar_card(tokens: Tokens) -> container::Style {
    container::Style {
        border: Border::default().rounded(6).width(1).color(tokens.stroke),
        shadow: Shadow {
            // fixed-colour: a shadow is black in every look
            color: Color::BLACK.scale_alpha(if tokens.dark { 0.45 } else { 0.16 }),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 12.0,
        },
        ..card(tokens)
    }
}

/// `app/button_bar`: icons of this size with so much room round them. Flat ones have an edge only under the
/// pointer.
pub fn button_bar(tokens: Tokens, icon: f32, room: f32, flat: bool) -> look::Toolbar {
    let paint = move |status, flat: bool| {
        let lit = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let style = bar_button(tokens, false);
        let is_drawn = !flat || lit;
        button::Style {
            background: style.background.filter(|_| is_drawn),
            border: if is_drawn {
                style.border
            } else {
                Border::default().rounded(4)
            },
            text_color: tokens.text,
            ..button::Style::default()
        }
    };
    let ring = Ring {
        gap: -1.0,
        width: 1.0,
        radius: 4.0,
        color: Some(|theme| theme.palette().primary),
    };
    let sign = |code| Glyph {
        code,
        font: iced::Font::DEFAULT,
    };
    let one = look::Button::new(move |_, status| paint(status, flat))
        .padding(room)
        .text(SMALL)
        .icon(icon, 2.0)
        .whole_icon()
        .arrow(sign('\u{25be}'), SMALL)
        .focus(Focus::Ring(ring));
    let last = look::Button::new(move |_, status| paint(status, false))
        .padding([2, 7])
        .text(SMALL)
        .icon(SMALL, 0.0)
        .focus(Focus::Ring(ring));
    let tip = look::Tooltip::new(move |_| bar_card(tokens))
        // Its own room, and that of iced's tooltip round it.
        .padding([4 + 5, 8 + 5])
        .text(SMALL)
        .gap(4.0)
        .widest(f32::INFINITY)
        .delay(std::time::Duration::ZERO)
        .pointer_only()
        .stays();
    look::Toolbar::new(one.clone(), one, |_| Color::TRANSPARENT)
        .spacing(3.0)
        // Only a gap.
        .line(8.0, 0.0)
        .more(sign('\u{bb}'))
        .last(last)
        .tip(tip)
        .menu(menu(tokens))
}

/// Below the panel or the column that has the keyboard.
fn active_shadow(tokens: Tokens) -> Shadow {
    Shadow {
        // fixed-colour: a shadow is black in every look
        color: Color::BLACK.scale_alpha(if tokens.dark { 0.35 } else { 0.1 }),
        offset: Vector::new(0.0, 2.0),
        blur_radius: 8.0,
    }
}

/// The columns beside its two lists. That of the keyboard has the edge of the panel that has it.
pub fn columns(tokens: Tokens) -> look::Dock {
    look::Dock::new(move |_, status| {
        let edge = Border::default().rounded(6).width(1);
        container::Style {
            background: Some(tokens.surface.into()),
            border: edge.color(if status.focused {
                tokens.accent
            } else {
                tokens.stroke
            }),
            shadow: if status.focused {
                active_shadow(tokens)
            } else {
                Shadow::default()
            },
            text_color: Some(tokens.text),
            snap: true,
        }
    })
    .gap(SPACING)
    .padding(3)
    .inset(1.0)
    .border(divider())
}

/// The room between its two lists. Only the pointer shows that it can be dragged.
pub fn divider() -> look::Split {
    look::Split::new(|_, _| None).gap(8.0).focus(Focus::Program)
}

#[test]
fn the_shadow_of_the_active_column_is_softer_than_that_of_a_dialog() {
    for (tokens, strength) in [(LIGHT, 0.1), (DARK, 0.35)] {
        let soft = active_shadow(tokens).color;
        assert_eq!((soft.r, soft.a), (0.0, strength));
        assert!(soft.a < card(tokens).shadow.color.a);
    }
}
