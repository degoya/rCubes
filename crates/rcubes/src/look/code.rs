//! The look of the editor for source code.

use iced_core::{Border, Color, Font, Pixels, Theme};
use iced_widget::text_input::Status;

use super::{Focus, List, Paint};
use crate::input::usual_field;
use crate::theme::{Colors, Role, TEXT};

/// The colours of the editor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CodeStyle {
    /// Behind all of it.
    pub ground: Color,
    /// Its edge.
    pub border: Border,
    /// Letters without a colour of their own.
    pub text: Color,
    /// The numbers of the lines.
    pub number: Color,
    /// The number of the line that the caret is in.
    pub own_number: Color,
    /// Behind the line that the caret is in.
    pub own_line: Color,
    /// Behind what is selected.
    pub selection: Color,
    /// Behind what was found.
    pub found: Color,
    /// Round the two brackets that belong together.
    pub bracket: Color,
    /// The signs for spaces and tabs.
    pub blank: Color,
    /// The caret.
    pub caret: Color,
}

impl CodeStyle {
    /// That of `rcubes`, for `..CodeStyle::of(theme, status)`.
    pub fn of(theme: &Theme, status: Status) -> Self {
        let colors = Colors::of(theme);
        let field = usual_field(theme, status);
        let ground = match status {
            Status::Disabled => colors.get(Role::Background),
            _ => colors.get(Role::Surface),
        };
        let own_line = ground.mix(colors.get(Role::Text), 6);
        let grounds = [ground, own_line];
        let muted = colors.get(Role::TextMuted).readable(&grounds, TEXT);
        Self {
            ground: ground.into(),
            border: field.border,
            text: field.value,
            number: muted.into(),
            own_number: colors.get(Role::Text).into(),
            own_line: own_line.into(),
            selection: field.selection,
            found: ground.mix(colors.get(Role::Warning), 35).into(),
            bracket: colors.accent_text().into(),
            blank: Color::from(muted).scale_alpha(0.6),
            caret: colors.get(Role::Text).into(),
        }
    }
}

/// How a program draws its editors, for [`Editor::look`](crate::code::Editor::look).
#[derive(Debug, Clone)]
pub struct Code {
    pub(crate) paint: Paint<Status, CodeStyle>,
    pub(crate) size: Pixels,
    pub(crate) font: Font,
    pub(crate) line: f32,
    pub(crate) bars: List,
    pub(crate) focus: Focus,
}

impl Code {
    /// That of `rcubes`.
    pub(crate) fn usual() -> Self {
        Self::new(CodeStyle::of)
    }

    /// Painted like this.
    pub fn new(style: impl Fn(&Theme, Status) -> CodeStyle + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            size: Pixels(13.0),
            font: Font::MONOSPACE,
            line: 20.0,
            bars: List::new(super::list::usual_row),
            focus: Focus::default(),
        }
    }

    /// The size and the font of the text, else 13 and the one with equally wide letters.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>, font: Font) -> Self {
        (self.size, self.font) = (size.into(), font);
        self
    }

    /// How high a line is, 20 without a call.
    #[must_use]
    pub fn line(mut self, height: f32) -> Self {
        self.line = height.max(1.0);
        self
    }

    /// The look of your lists, whose scroll bars it takes.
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
