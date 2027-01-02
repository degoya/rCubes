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
    /// It cannot go here. The reason is not cut before it has two lines.
    refused: bool,
}

impl Face {
    /// The smaller lines below the first one, and how wide each is.
    fn below<R: text::Renderer<Font = Font>>(
        &self,
        size: Pixels,
        font: Font,
    ) -> Vec<(String, f32)> {
        let Some(does) = &self.does else {
            return Vec::new();
        };
        let fits = |part: &str| {
            let part = crate::text::reveal(part);
            R::Paragraph::with_text(line(&*part, size, font)).min_width() <= WIDEST
        };
        if !self.refused || fits(does) {
            return vec![fitted::<R>(does, size, font)];
        }
        let blanks = does.match_indices(' ').map(|(at, _)| does.split_at(at));
        let broken = blanks.take_while(|(first, _)| fits(first)).last();
        let parts = broken.map_or(vec![does.as_str()], |(first, rest)| vec![first, rest]);
        let parts = parts.into_iter().map(str::trim);
        parts.map(|part| fitted::<R>(part, size, font)).collect()
    }
}

impl Sign<'_> {
    fn face(&self) -> Face {
        let Shown {
            hand, effect, here, ..
        } = self.shown;
        let goes = self.shown.goes();
        let name = here.as_ref().and_then(|here| here.name.as_deref());
        let says = here.as_ref().filter(|_| goes);
        let says = says.and_then(|here| here.says.as_ref());
        let does = if let Some((_, words)) = says {
            Some(words.clone())
        } else if goes {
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
            let own = says.map(|(icon, _)| *icon);
            own.or(effect.map(Effect::icon)).or(hand.picture())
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
            refused: !goes,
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
        let below = face.below::<R>(small, font);
        let picture = face.picture.map_or(0.0, |_| PICTURE + space::SMALL);
        let lines = (0..below.len()).fold(size.0 * LINE, |high, _| high + small.0 * LINE);
        let widest = below.iter().fold(what, |most, (_, wide)| most.max(*wide));
        let all = Size::new(
            widest + picture + 2.0 * space::SMALL,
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
        let small = Pixels(size.0 * SMALL);
        let mut y = at.y + size.0 * LINE;
        for (below, _) in face.below::<R>(small, font) {
            renderer.fill_text(line(below, small, font), Point::new(x, y), ink, bounds);
            y += small.0 * LINE;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn below(does: &str, refused: bool) -> Vec<String> {
        let face = Face {
            picture: None,
            what: String::new(),
            does: Some(does.to_owned()),
            refused,
        };
        let lines = face.below::<iced_widget::Renderer>(Pixels(13.0), Font::DEFAULT);
        assert!(lines.iter().all(|(_, wide)| *wide <= WIDEST + 1.0));
        lines.into_iter().map(|(line, _)| line).collect()
    }

    #[test]
    fn a_reason_has_two_lines_before_it_is_cut() {
        let reason = "You may not take it out of its folder: hold the key for a copy instead";
        let lines = below(reason, true);
        assert_eq!((lines.len(), lines.join(" ").as_str()), (2, reason));
        // What happens stays in one line, and a short reason, too.
        assert_eq!(below(reason, false).len(), 1);
        assert_eq!(below("Full", true), ["Full"]);
        // Too long for both, and without a blank.
        let long = below(&reason.repeat(3), true);
        assert!(long.len() == 2 && long[0].starts_with("You may") && long[1].contains('\u{2026}'));
        assert_eq!(below(&"m".repeat(200), true).len(), 1);
    }
}
