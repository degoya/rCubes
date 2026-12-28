//! What everything that opens is painted with.

use iced_core::alignment::Vertical;
use iced_core::text::{Alignment, LineHeight, Paragraph, Renderer, Shaping, Text, Wrapping};
use iced_core::{Border, Color, Pixels, Point, Rectangle, Shadow, Size, Theme, Vector, renderer};

use crate::theme::{Colors, Role};

/// The ground of what lies above the window, with its edge and its shadow.
pub(super) fn card<R: iced_core::Renderer>(
    renderer: &mut R,
    theme: &Theme,
    bounds: Rectangle,
    radius: f32,
) {
    let colors = Colors::of(theme);
    let quad = renderer::Quad {
        bounds,
        border: Border {
            color: colors.field_border().into(),
            width: 1.0,
            radius: radius.into(),
        },
        shadow: shadow(),
        ..renderer::Quad::default()
    };
    renderer.fill_quad(quad, Color::from(colors.get(Role::Surface)));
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
pub(super) fn fill<R: iced_core::Renderer>(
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

fn line<Content, Font>(
    content: Content,
    bounds: Size,
    (size, font): (Pixels, Font),
) -> Text<Content, Font> {
    Text {
        content,
        bounds,
        size,
        line_height: LineHeight::default(),
        font,
        align_x: Alignment::Default,
        align_y: Vertical::Center,
        shaping: Shaping::Advanced,
        wrapping: Wrapping::None,
    }
}

/// How wide some words are on one line.
pub(super) fn width<R: Renderer>(words: &str, size: Pixels, font: R::Font) -> f32 {
    if words.is_empty() {
        return 0.0;
    }
    R::Paragraph::with_text(line(words, Size::INFINITE, (size, font))).min_width()
}

/// Writes one line that has room in `clip`. `at` is its left edge and its middle.
pub(super) fn write<R: Renderer>(
    renderer: &mut R,
    words: String,
    style: (Pixels, R::Font),
    (at, color): (Point, Color),
    clip: Rectangle,
) {
    // Not less than the words need, or they break into lines.
    let room = Size::new(clip.x + clip.width - at.x + 1.0, clip.height);
    renderer.fill_text(line(words, room, style), at, color, clip);
}
