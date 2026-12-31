//! The look of the editor for text with formats.

use iced_core::{Border, Color, Font, Theme};
use iced_widget::text_input::Status;

use super::{Focus, List, Paint};
use crate::input::usual_field;
use crate::theme::{Colors, Role, TEXT};

/// The colours of the editor. Those the text itself has are drawn as they are, or in a shade of
/// them that reads on this ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RichStyle {
    /// Behind all of it.
    pub ground: Color,
    /// Its edge.
    pub border: Border,
    /// Letters without a colour of their own.
    pub text: Color,
    /// What stands there while nothing is written.
    pub placeholder: Color,
    /// Links.
    pub link: Color,
    /// Over what is selected; it lets the text through.
    pub selection: Color,
    /// The lines of tables and frames, and the bars beside a quote.
    pub line: Color,
    /// Round a selected picture and over the column of a table that a press would choose.
    pub accent: Color,
    /// The caret.
    pub caret: Color,
}

impl RichStyle {
    /// That of `rcubes`, for `..RichStyle::of(theme, status)`.
    pub fn of(theme: &Theme, status: Status) -> Self {
        let colors = Colors::of(theme);
        let field = usual_field(theme, status);
        let ground = match status {
            Status::Disabled => colors.get(Role::Background),
            _ => colors.get(Role::Surface),
        };
        let muted = colors.get(Role::TextMuted).readable(&[ground], TEXT);
        let accent = Color::from(colors.get(Role::Accent));
        Self {
            ground: ground.into(),
            border: field.border,
            text: field.value,
            placeholder: field.placeholder,
            link: colors.accent_text().into(),
            selection: accent.scale_alpha(0.3),
            line: muted.into(),
            accent,
            caret: colors.get(Role::Text).into(),
        }
    }
}

/// How a program draws its editors, for [`Editor::look`](crate::rich::Editor::look).
#[derive(Debug, Clone)]
pub struct Rich {
    pub(crate) paint: Paint<Status, RichStyle>,
    pub(crate) font: Font,
    pub(crate) padding: f32,
    pub(crate) bars: List,
    pub(crate) focus: Focus,
}

impl Rich {
    /// That of `rcubes`.
    pub(crate) fn usual() -> Self {
        Self::new(RichStyle::of)
    }

    /// Painted like this.
    pub fn new(style: impl Fn(&Theme, Status) -> RichStyle + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            font: Font::DEFAULT,
            padding: 12.0,
            bars: List::new(super::list::usual_row),
            focus: Focus::default(),
        }
    }

    /// The font of letters without one of their own.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = font;
        self
    }

    /// The room round the text, 12 without a call.
    #[must_use]
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding.max(0.0);
        self
    }

    /// The look of your lists, whose scroll bar it takes.
    #[must_use]
    pub fn bars(mut self, list: List) -> Self {
        self.bars = list;
        self
    }

    /// How it shows that the keyboard is in it.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}
