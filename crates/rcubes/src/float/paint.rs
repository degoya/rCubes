//! What everything that opens is painted with.

use iced_core::alignment::Vertical;
use iced_core::text::{Alignment, LineHeight, Paragraph, Renderer, Shaping, Text, Wrapping};
use iced_core::{Border, Color, Pixels, Point, Rectangle, Shadow, Size, Theme, Vector, renderer};

use iced_widget::container::Style;

use crate::text::{Cut, shorten};
use crate::theme::{Colors, Role};

/// The ground of what lies above the window, with its edge and its shadow.
pub(crate) fn card<R: iced_core::Renderer>(renderer: &mut R, bounds: Rectangle, style: &Style) {
    let quad = renderer::Quad {
        bounds,
        border: style.border,
        shadow: style.shadow,
        snap: style.snap,
    };
    let ground = style.background.unwrap_or(Color::TRANSPARENT.into());
    renderer.fill_quad(quad, ground);
}

/// The one of `rcubes` itself.
pub(crate) fn usual_card(theme: &Theme, radius: f32) -> Style {
    let colors = Colors::of(theme);
    Style {
        text_color: Some(colors.get(Role::Text).into()),
        background: Some(Color::from(colors.get(Role::Surface)).into()),
        border: Border {
            color: colors.field_border().into(),
            width: 1.0,
            radius: radius.into(),
        },
        shadow: shadow(),
        ..Style::default()
    }
}

/// Below what lies above the window.
pub(crate) fn shadow() -> Shadow {
    Shadow {
        // fixed-colour: a shadow is black in every look
        color: Color::BLACK.scale_alpha(0.3),
        offset: Vector::new(0.0, 2.0),
        blur_radius: 8.0,
    }
}

/// An area in one colour.
pub(crate) fn fill<R: iced_core::Renderer>(
    renderer: &mut R,
    bounds: Rectangle,
    radius: f32,
    color: Color,
) {
    let quad = renderer::Quad {
        bounds,
        border: Border::default().rounded(radius),
        ..renderer::Quad::default()
    };
    renderer.fill_quad(quad, color);
}

/// How words are set: their size, their font, and whether with kerning.
pub(crate) type Set<Font> = (Pixels, Font, Shaping);

fn line<Content, Font>(
    content: Content,
    bounds: Size,
    (size, font, shaping): Set<Font>,
) -> Text<Content, Font> {
    Text {
        content,
        bounds,
        size,
        line_height: LineHeight::default(),
        font,
        align_x: Alignment::Default,
        align_y: Vertical::Center,
        shaping,
        wrapping: Wrapping::None,
    }
}

/// How wide some words are on one line.
pub(crate) fn width<R: Renderer>(words: &str, set: Set<R::Font>) -> f32 {
    if words.is_empty() {
        return 0.0;
    }
    #[cfg(test)]
    MEASURED.with_borrow_mut(|all| all.insert(words.to_owned()));
    laid::<R>(words, set).min_width()
}

#[cfg(test)]
thread_local! {
    /// The words that were measured.
    pub(crate) static MEASURED: std::cell::RefCell<std::collections::BTreeSet<String>> =
        const { std::cell::RefCell::new(std::collections::BTreeSet::new()) };
}

/// One line with all the room it needs.
pub(super) fn laid<R: Renderer>(words: &str, set: Set<R::Font>) -> R::Paragraph {
    R::Paragraph::with_text(line(words, Size::INFINITE, set))
}

/// The words, shortened where they have too little room.
pub(crate) fn fitted<R: Renderer>(words: &str, set: Set<R::Font>, room: f32) -> String {
    let fits = |part: &str| width::<R>(part, set) <= room + 0.5;
    shorten(words, Cut::End, fits).unwrap_or_else(|| words.to_owned())
}

/// Writes one line that has room in `clip`. `at` is its left edge and its middle.
pub(crate) fn write<R: Renderer>(
    renderer: &mut R,
    words: String,
    set: Set<R::Font>,
    (at, color): (Point, Color),
    clip: Rectangle,
) {
    // Not less than the words need, or they break into lines.
    let room = Size::new(clip.x + clip.width - at.x + 1.0, clip.height);
    renderer.fill_text(line(words, room, set), at, color, clip);
}
