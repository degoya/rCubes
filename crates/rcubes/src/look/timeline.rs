//! The look of a timeline.

use iced_core::{Color, Font, Theme};

use super::{Focus, Paint};
use crate::theme::{Colors, Role};

/// The colours of a timeline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimelineStyle {
    /// What it lies on. It draws none itself, but its colours are mixed with this one.
    pub ground: Color,
    /// The names, and the edge of a chosen block.
    pub text: Color,
    /// The names of a track that is quiet, and of its blocks.
    pub quiet: [Color; 2],
    /// The ground of a track.
    pub track: Color,
    /// The names on the ruler.
    pub ruler: Color,
    /// The marks of the ruler, those with a name and those without.
    pub marks: [Color; 2],
    /// A block without a colour of its own.
    pub block: Color,
    /// How much of its colour is in the ground of a block: on a quiet track, usually, and while it is
    /// chosen.
    pub shares: [f32; 3],
    /// The mark for now, and the frame that chooses.
    pub now: Color,
    /// A switch that is on, and what stands on it.
    pub on: [Color; 2],
    /// The same for a switch that warns.
    pub warns: [Color; 2],
    /// A name over a picture, and its ground.
    pub over: [Color; 2],
    /// Whether the colour of a block and its name are moved until both can be seen.
    pub readable: bool,
}

impl TimelineStyle {
    /// Those of `rcubes`, for `..TimelineStyle::of(theme)`.
    pub fn of(theme: &Theme) -> Self {
        let colors = Colors::of(theme);
        let color = |role| Color::from(colors.get(role));
        let muted = color(Role::TextMuted);
        let on = |role| {
            let ground = colors.get(role);
            [ground.into(), ground.on().into()]
        };
        Self {
            ground: color(Role::Background),
            text: color(Role::Text),
            quiet: [muted; 2],
            track: color(Role::Surface),
            ruler: muted,
            marks: [muted, colors.field_border().into()],
            block: color(Role::Accent),
            shares: [0.08, 0.3, 0.5],
            now: colors.accent_text().into(),
            on: on(Role::Accent),
            warns: on(Role::Danger),
            over: [color(Role::Text), color(Role::Background)],
            readable: true,
        }
    }
}

/// How a program draws its timelines, for [`Timeline::look`](crate::timeline::Timeline::look).
#[derive(Debug, Clone)]
pub struct Timeline {
    pub(crate) paint: Paint<(), TimelineStyle>,
    pub(crate) strip: f32,
    pub(crate) row: (f32, f32),
    pub(crate) fonts: Option<[Font; 2]>,
    pub(crate) text: f32,
    pub(crate) letter: Option<f32>,
    pub(crate) focus: Focus,
}

impl Timeline {
    /// That of `rcubes`.
    pub(crate) fn usual() -> Self {
        Self {
            row: (28.0, 44.0),
            text: 13.0,
            ..Self::new(TimelineStyle::of)
        }
    }

    /// Painted like this.
    pub fn new(style: impl Fn(&Theme) -> TimelineStyle + 'static) -> Self {
        Self {
            paint: Paint::new(move |theme, ()| style(theme)),
            strip: 0.0,
            row: (17.0, f32::INFINITY),
            fonts: None,
            text: 12.0,
            letter: None,
            focus: Focus::default(),
        }
    }

    /// Room above the marks of the ruler, for what the program draws there.
    #[must_use]
    pub fn strip(mut self, height: f32) -> Self {
        self.strip = height;
        self
    }

    /// How high a track is at least and at most, when its share is 1. In between the tracks fill the
    /// timeline; else they scroll.
    #[must_use]
    pub fn row(mut self, least: f32, most: f32) -> Self {
        self.row = (least, most.max(least));
        self
    }

    /// The fonts of the usual names and of those on the blocks, else that of the program, and bold.
    #[must_use]
    pub fn fonts(mut self, usual: Font, bold: Font) -> Self {
        self.fonts = Some([usual, bold]);
        self
    }

    /// How large the names are, else 12.
    #[must_use]
    pub fn text(mut self, size: f32) -> Self {
        self.text = size;
        self
    }

    /// The sign beside the hand gets so much room for each letter, else as much as its words need.
    #[must_use]
    pub fn letter(mut self, width: f32) -> Self {
        self.letter = Some(width);
        self
    }

    /// What it has to do with the keyboard.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}
