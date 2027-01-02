//! The sign at the pointer.

use iced_core::alignment::Vertical;
use iced_core::text::{self, Paragraph};
use iced_core::{
    Color, Font, Layout, Pixels, Point, Rectangle, Size, Theme, layout, mouse, overlay, renderer,
};

use super::watch::Shown;
use super::{Effect, Words};
use crate::icon::{Glyph, Icon};
use crate::look;
use crate::text::{Cut, shorten};
use crate::theme::{Colors, Role, space};

/// How far it is from the pointer.
const BESIDE: f32 = 18.0;
/// The widest line in it.
const WIDEST: f32 = 320.0;
/// How large its picture is.
const PICTURE: f32 = 16.0;
/// How high a line is, as a part of the size of its letters.
const LINE: f32 = 1.4;
/// The second line is a little smaller.
const SMALL: f32 = 0.9;

/// The sign above everything in the window. It hears nothing and is never in the way of the pointer.
pub(crate) struct Sign<'a> {
    pub shown: &'a Shown,
    pub words: Option<&'a Words>,
    /// That of the block it comes from.
    pub look: Option<&'a look::Drag>,
    /// What the pointer shows over what is below it.
    pub looks: mouse::Interaction,
}

/// What stands in it.
struct Face {
    picture: Option<Icon>,
    what: String,
    /// What happens, or why nothing does.
    does: Option<String>,
}

impl Sign<'_> {
    fn face(&self) -> Face {
        let Shown {
            hand, effect, here, ..
        } = self.shown;
        let goes = self.shown.goes();
        let name = here.as_ref().and_then(|here| here.name.as_deref());
        let does = if goes {
            match (effect, self.words) {
                (Some(effect), Some(words)) => Some(words.does(*effect, name)),
                _ => name.map(str::to_owned),
            }
        } else {
            let reason = here.as_ref().and_then(|here| here.refused.clone());
            let nowhere = || self.words.map(|words| words.nowhere.clone());
            reason.flatten().or_else(nowhere)
        };
        let picture = if goes {
            effect.map(Effect::icon).or(hand.picture())
        } else {
            Some(Icon::Forbidden)
        };
        let own = here.as_ref().filter(|_| goes);
        let own = own.and_then(|here| here.words.clone());
        let what = match (self.words, hand.how_many()) {
            _ if own.is_some() => own.unwrap_or_default(),
            (Some(words), _) => words.what(hand),
            (None, 0 | 1) => hand.name().to_owned(),
            (None, count) => {
                // A list has it in the name already.
                let more = format!(" +{}", count - 1);
                let name = hand.name();
                format!("{}{more}", name.strip_suffix(&more).unwrap_or(name))
            }
        };
        Face {
            picture,
            what,
            does,
        }
    }

    /// The size and the font of the words.
    fn letters<R: text::Renderer<Font = Font>>(&self, renderer: &R) -> (Pixels, Font) {
        let size = self.look.and_then(|look| look.text);
        let font = self.look.and_then(|look| look.font);
        (
            size.unwrap_or_else(|| renderer.default_size()),
            font.unwrap_or_else(|| renderer.default_font()),
        )
    }

    /// The same in words, for whoever cannot see it.
    pub fn told(&self) -> String {
        let Face { what, does, .. } = self.face();
        match does {
            Some(does) => format!("{what}, {does}"),
            None => what,
        }
    }
}

fn line<Words>(content: Words, size: Pixels, font: Font) -> text::Text<Words, Font> {
    text::Text {
        content,
        bounds: Size::new(f32::INFINITY, size.0 * LINE),
        size,
        line_height: text::LineHeight::Relative(LINE),
        font,
        align_x: text::Alignment::Left,
        align_y: Vertical::Top,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::None,
    }
}

/// A line that is no wider than it may be, and how wide it is.
fn fitted<R: text::Renderer<Font = Font>>(words: &str, size: Pixels, font: Font) -> (String, f32) {
    let wide = |words: &str| R::Paragraph::with_text(line(words, size, font)).min_width();
    let words = crate::text::reveal(words);
    let short = shorten(&words, Cut::Middle, |part| wide(part) <= WIDEST);
    let words = short.unwrap_or_else(|| words.into_owned());
    let width = wide(&words).ceil();
    (words, width)
}

/// Where a sign of this size lies for a pointer at `at`: below it at its right, and at its other side where the
/// window ends.
pub(super) fn place(at: Point, size: Size, window: Size) -> Rectangle {
    let beside = |at: f32, long: f32, room: f32| {
        if at + BESIDE + long <= room {
            at + BESIDE
        } else {
            (at - BESIDE / 2.0 - long).clamp(0.0, (room - long).max(0.0))
        }
    };
    let corner = Point::new(
        beside(at.x, size.width, window.width),
        beside(at.y, size.height, window.height),
    );
    Rectangle::new(corner, size)
}

impl<Message, R> overlay::Overlay<Message, Theme, R> for Sign<'_>
where
    R: text::Renderer<Font = Font>,
{
    fn layout(&mut self, renderer: &R, window: Size) -> layout::Node {
        let face = self.face();
        let (size, font) = self.letters(renderer);
        let (_, what) = fitted::<R>(&face.what, size, font);
        let small = Pixels(size.0 * SMALL);
        let does = face.does.map(|does| fitted::<R>(&does, small, font).1);
        let picture = face.picture.map_or(0.0, |_| PICTURE + space::SMALL);
        let lines = size.0 * LINE + does.map_or(0.0, |_| small.0 * LINE);
        let all = Size::new(
            what.max(does.unwrap_or(0.0)) + picture + 2.0 * space::SMALL,
            lines + 2.0 * space::TINY,
        );
        let place = place(self.shown.at, all, window);
        layout::Node::new(all).move_to(place.position())
    }

    fn mouse_interaction(&self, _: Layout<'_>, _: mouse::Cursor, _: &R) -> mouse::Interaction {
        self.looks
    }

    fn draw(
        &self,
        renderer: &mut R,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
    ) {
        let (face, bounds) = (self.face(), layout.bounds());
        let usual = look::Drag::default();
        let style = self.look.unwrap_or(&usual).paint.style(theme, ()).words;
        let colors = Colors::of(theme);
        let ink = style
            .text_color
            .unwrap_or_else(|| colors.get(Role::Text).into());
        let mut border = style.border;
        let moves =
            self.shown.effect.is_some() || self.shown.here.as_ref().is_some_and(|here| !here.rests);
        if !(self.shown.goes() && moves) {
            border.color = colors.get(Role::Border).into();
        }
        // Without a shadow: some renderers lay it over itself again with each move.
        let card = renderer::Quad {
            bounds,
            border,
            ..renderer::Quad::default()
        };
        let ground = Color::from(colors.get(Role::Surface));
        let ground = style.background.unwrap_or(ground.into());
        renderer.fill_quad(card, ground);
        let mut x = bounds.x + space::SMALL;
        if let Some(picture) = face.picture {
            let Glyph { code, font } = picture.into();
            let size = Pixels(PICTURE);
            let picture = text::Text {
                line_height: text::LineHeight::Relative(1.0),
                align_y: Vertical::Center,
                ..line(code.to_string(), size, font)
            };
            let at = Point::new(x, bounds.center_y());
            renderer.fill_text(picture, at, ink, bounds);
            x += PICTURE + space::SMALL;
        }
        let (size, font) = self.letters(renderer);
        let (what, _) = fitted::<R>(&face.what, size, font);
        let at = Point::new(x, bounds.y + space::TINY);
        renderer.fill_text(line(what, size, font), at, ink, bounds);
        if let Some(does) = face.does {
            let small = Pixels(size.0 * SMALL);
            let (does, _) = fitted::<R>(&does, small, font);
            let at = Point::new(x, at.y + size.0 * LINE);
            renderer.fill_text(line(does, small, font), at, ink, bounds);
        }
    }
}
