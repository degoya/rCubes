//! The look of sections that fold.

use iced_core::text::Shaping;
use iced_core::{Border, Color, Font, Pixels, Theme};

use super::list::usual_row;
use super::{Button, List, Paint, RowStatus, RowStyle, Tooltip};
use crate::icon::{Glyph, Icon};
use crate::theme::{Colors, Density, RADIUS, RING_WIDTH, Role, TEXT, space};

/// How a program draws its sections, for [`Sections::look`](crate::sections::Sections::look).
///
/// Bar, padding, wheel and keyboard are those of the [`List`] it is made of, and so are the height of a
/// row and the room at its sides.
#[derive(Debug, Clone)]
pub struct Sections {
    pub(crate) list: List,
    pub(crate) heading: Paint<RowStatus, RowStyle>,
    pub(crate) heading_text: Text,
    pub(crate) signs: (Glyph, Glyph),
    /// The signs are letters before the title, and not pictures.
    pub(crate) sign_letters: Option<(char, char)>,
    pub(crate) sign_size: Option<Pixels>,
    pub(crate) sign_color: Option<Paint<(), Color>>,
    /// The room of the sign, as wide as the sign itself if there is none, and what is behind it.
    pub(crate) sign_room: (Option<f32>, f32),
    pub(crate) text: Option<Pixels>,
    pub(crate) note: Option<Pixels>,
    pub(crate) icon: (Option<Pixels>, f32),
    pub(crate) gap: f32,
    pub(crate) bar_gap: f32,
    pub(crate) shaping: Shaping,
    pub(crate) indent: f32,
    pub(crate) label: (f32, f32),
    pub(crate) label_stays: bool,
    pub(crate) clipped: bool,
    pub(crate) quiet: Paint<(), Color>,
    pub(crate) button: Option<Button>,
    pub(crate) button_on_press: bool,
    pub(crate) tip: Tooltip,
    /// For what is shortened, else as `tip`.
    pub(crate) whole: Option<Tooltip>,
    pub(crate) tip_on_name: bool,
}

/// The words of a heading.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Text {
    /// In the size of a note, if no other is given.
    pub small: bool,
    pub size: Option<Pixels>,
    pub font: Option<Font>,
}

/// What a place looks like.
fn place(theme: &Theme, status: RowStatus) -> RowStyle {
    // Nothing changes under the pointer but the pointer itself.
    let hovered = false;
    let row = usual_row(theme, RowStatus { hovered, ..status });
    let has_ring = status.cursor && status.focused;
    RowStyle {
        pill: None,
        border: if status.chosen && !has_ring {
            let accent = Colors::of(theme).get(Role::Accent);
            row.border.width(1.0).color(Color::from(accent))
        } else {
            row.border
        },
        ..row
    }
}

/// What a heading looks like whose words have this colour.
fn heading(ink: Role) -> impl Fn(&Theme, RowStatus) -> RowStyle {
    move |theme, status| {
        let colors = Colors::of(theme);
        let marked = colors.get(Role::Selection);
        let grounds = [
            colors.get(Role::Background),
            colors.get(Role::Surface),
            marked,
        ];
        let text = if status.held || status.goal {
            colors.get(Role::Accent).readable(&grounds, TEXT)
        } else {
            colors.get(ink)
        };
        let border = Border::default().rounded(RADIUS);
        RowStyle {
            ground: status.goal.then(|| Color::from(marked).into()),
            text: Some(text.into()),
            border: if status.cursor && status.focused {
                border
                    .width(RING_WIDTH)
                    .color(Color::from(colors.get(Role::Text)))
            } else {
                border
            },
            pill: None,
        }
    }
}

impl Sections {
    /// The places of a side bar, with small and quiet headings.
    pub(crate) fn places(density: Density) -> Self {
        let list = List::new(place)
            .row(density.row(), space::SMALL)
            .heading(density.row())
            .padding(space::TINY, space::TINY);
        Self::new(list, heading(Role::TextMuted)).kerning()
    }

    /// Facts about something, with headings as large as the rest.
    pub(crate) fn facts(density: Density) -> Self {
        // Nothing to click, so the lines are closer. The last two dots are the gap below each part.
        let gap = super::Line {
            below: 2.0,
            ..super::Line::default()
        };
        let list = List::new(place)
            .row(density.row() - 5.0, space::SMALL)
            .heading(density.row() + gap.below)
            .around(space::TINY, space::TINY - gap.below)
            .line(gap, |_| Color::TRANSPARENT);
        Self {
            heading_text: Text {
                small: false,
                size: None,
                font: None,
            },
            ..Self::new(list, heading(Role::Text))
        }
        .kerning()
        .sign_room(16.0, space::TINY)
        .sign_color(|theme| Colors::of(theme).accent_text().into())
    }

    /// Rows and all around them as in this list, and headings painted like this. A heading hears in its
    /// [`RowStatus`] when it is `held` and when it is the `goal` of one that is held; a row is `chosen`
    /// when it is current.
    pub fn new(list: List, heading: impl Fn(&Theme, RowStatus) -> RowStyle + 'static) -> Self {
        Self {
            list,
            heading: Paint::new(heading),
            heading_text: Text {
                small: true,
                size: None,
                font: None,
            },
            signs: (Icon::Expand.into(), Icon::Unfold.into()),
            sign_letters: None,
            sign_size: None,
            sign_color: None,
            sign_room: (None, space::TINY),
            text: None,
            note: None,
            icon: (None, 22.0),
            gap: 6.0,
            bar_gap: space::SMALL,
            shaping: Shaping::default(),
            indent: space::LARGE,
            label: (112.0, space::SMALL),
            label_stays: false,
            clipped: false,
            quiet: Paint::new(|theme, ()| Colors::of(theme).get(Role::TextMuted).into()),
            button: None,
            button_on_press: false,
            tip: Tooltip::default(),
            whole: None,
            tip_on_name: false,
        }
    }

    /// The size of the names, and of what is written small. Else they follow the size of the program.
    #[must_use]
    pub fn text(mut self, name: impl Into<Pixels>, note: impl Into<Pixels>) -> Self {
        (self.text, self.note) = (Some(name.into()), Some(note.into()));
        self
    }

    /// The size and the font of the headings.
    #[must_use]
    pub fn heading_text(mut self, size: impl Into<Pixels>, font: Option<Font>) -> Self {
        (self.heading_text.size, self.heading_text.font) = (Some(size.into()), font);
        self
    }

    /// What stands before the title of an open section and of a closed one, and how large.
    #[must_use]
    pub fn signs(
        mut self,
        open: impl Into<Glyph>,
        closed: impl Into<Glyph>,
        size: impl Into<Pixels>,
    ) -> Self {
        self.signs = (open.into(), closed.into());
        self.sign_size = Some(size.into());
        self
    }

    /// The signs are letters of the heading's own font, with one space before the title, in its size and
    /// colour.
    #[must_use]
    pub fn sign_letters(mut self, open: char, closed: char) -> Self {
        self.sign_letters = Some((open, closed));
        self
    }

    /// The colour of the signs, else that of the heading.
    #[must_use]
    pub fn sign_color(mut self, color: impl Fn(&Theme) -> Color + 'static) -> Self {
        self.sign_color = Some(Paint::new(move |theme, ()| color(theme)));
        self
    }

    /// How wide the place of a sign is, and the gap behind it.
    #[must_use]
    pub fn sign_room(mut self, width: f32, gap: f32) -> Self {
        self.sign_room = (Some(width), gap);
        self
    }

    /// The size of the icon before a name, and how wide its place is.
    #[must_use]
    pub fn icon(mut self, size: impl Into<Pixels>, room: f32) -> Self {
        self.icon = (Some(size.into()), room);
        self
    }

    /// Between the parts of a row.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// How far an [inner](crate::sections::Row::inner) row is moved in.
    #[must_use]
    pub fn indent(mut self, indent: f32) -> Self {
        self.indent = indent;
        self
    }

    /// How wide the label of a fact is, and the gap behind it.
    #[must_use]
    pub fn label(mut self, width: f32, gap: f32) -> Self {
        self.label = (width, gap);
        self
    }

    /// So far a value, a note or a button ends before the scroll bar, while there is one. It counts where that
    /// lies over the rows or close to them.
    #[must_use]
    pub fn bar_gap(mut self, dots: f32) -> Self {
        self.bar_gap = dots;
        self
    }

    /// Sets the words with kerning, as [`Tabs::kerning`](super::Tabs::kerning).
    #[must_use]
    pub fn kerning(mut self) -> Self {
        self.shaping = Shaping::Advanced;
        self
    }

    /// The label keeps its width also in a narrow column. Else it leaves at least half to the value.
    #[must_use]
    pub fn label_stays(mut self) -> Self {
        self.label_stays = true;
        self
    }

    /// A name that is too long is cut at the edge of its room, without an ellipsis and without a hint. A row
    /// with a [`cut`](crate::sections::Row::cut) of its own keeps that.
    #[must_use]
    pub fn clipped(mut self) -> Self {
        self.clipped = true;
        self
    }

    /// The colour of what is quiet: notes, rows that are labels, the labels of facts and the words for
    /// nothing. Else that of explanations.
    #[must_use]
    pub fn quiet(mut self, color: impl Fn(&Theme) -> Color + 'static) -> Self {
        self.quiet = Paint::new(move |theme, ()| color(theme));
        self
    }

    /// The same as a style of a text.
    pub(crate) fn quiet_text(&self) -> impl Fn(&Theme) -> iced_widget::text::Style + 'static {
        let quiet = self.quiet.clone();
        move |theme| iced_widget::text::Style {
            color: Some(quiet.style(theme, ())),
        }
    }

    /// The button at the end of a row acts when the mouse goes down on it. Else, and always for a finger and
    /// the keyboard, it acts as other buttons do.
    #[must_use]
    pub fn button_on_press(mut self) -> Self {
        self.button_on_press = true;
        self
    }

    /// The button at the end of a row. It is painted as `Disabled` while it has no message; a look that
    /// gives the same for every status, and the same `icon_color`, leaves it unchanged then.
    #[must_use]
    pub fn button(mut self, button: Button) -> Self {
        self.button = Some(button);
        self
    }

    /// The hints of rows, buttons and shortened values.
    #[must_use]
    pub fn tip(mut self, tip: Tooltip) -> Self {
        self.tip = tip;
        self
    }

    /// The hint that shows all of what is shortened: the words of a fact, and the name of a row with a
    /// [`cut`](crate::sections::Row::cut) of its own. Else it is as the others.
    #[must_use]
    pub fn whole_tip(mut self, tip: Tooltip) -> Self {
        self.whole = Some(tip);
        self
    }

    /// The hint of a row belongs to its name alone: it stands at the line of the name and shows only while
    /// the pointer is there. Else it belongs to all of the row but its button.
    #[must_use]
    pub fn tip_on_name(mut self) -> Self {
        self.tip_on_name = true;
        self
    }

    /// The hint for what is shortened.
    pub(crate) fn for_whole(&self) -> &Tooltip {
        self.whole.as_ref().unwrap_or(&self.tip)
    }
}
