//! What the renderer was told to draw.

use iced_core::text::Paragraph as _;
use iced_core::{Background, Color, Gradient, Point, Rectangle, Size, Transformation, Vector};
use iced_core::{alignment, text};
use iced_renderer::fallback;
use iced_renderer::graphics::text::cosmic_text::Buffer;
use iced_renderer::graphics::text::{Text, cache, font_system};
use iced_tiny_skia::Layer;

use super::{Pane, SLACK, place};

/// Reaches the layers of the software renderer, whether the program also has the other one or not.
pub trait Layers {
    fn layers(&mut self) -> &[Layer];
}

impl Layers for iced_tiny_skia::Renderer {
    fn layers(&mut self) -> &[Layer] {
        iced_tiny_skia::Renderer::layers(self)
    }
}

impl<A, B: Layers> Layers for fallback::Renderer<A, B> {
    fn layers(&mut self) -> &[Layer] {
        match self {
            Self::Primary(_) => unreachable!("the rig asks for the software renderer"),
            Self::Secondary(renderer) => renderer.layers(),
        }
    }
}

/// A text as it was drawn.
pub struct Drawn {
    pub text: String,
    /// All of its letters.
    pub place: Rectangle,
    /// How bold its first letter is wanted, 400 for the usual.
    pub weight: u16,
    /// The letters of each line, without the air between lines.
    lines: Vec<Rectangle>,
    /// What is not cut off.
    clip: Rectangle,
    /// Later layers lie above.
    layer: usize,
    /// What is wrong with the lines themselves.
    fault: Option<String>,
}

/// An opaque area and its layer.
pub type Cover = (usize, Rectangle);

/// All texts in the order in which they are drawn, and what may cover them.
pub fn read(renderer: &mut impl Layers) -> (Vec<Drawn>, Vec<Cover>) {
    let (mut texts, mut covers) = (Vec::new(), Vec::new());
    let mut cache = cache::Cache::new();
    for (at, layer) in renderer.layers().iter().enumerate() {
        for (quad, ground) in &layer.quads {
            if is_opaque(ground) {
                covers.extend(
                    quad.bounds
                        .intersection(&layer.bounds)
                        .map(|area| (at, area)),
                );
            }
        }
        for item in &layer.text {
            // The renderer leaves the bounds of a group out here, too.
            for text in item.as_slice() {
                let one = one(text, item.transformation(), &mut cache);
                texts.extend(one.map(|one| Drawn {
                    clip: one.clip.intersection(&layer.bounds).unwrap_or_default(),
                    layer: at,
                    ..one
                }));
            }
        }
    }
    (texts, covers)
}

fn is_opaque(ground: &Background) -> bool {
    let solid = |color: Color| color.a > 0.99;
    match ground {
        Background::Color(color) => solid(*color),
        Background::Gradient(Gradient::Linear(linear)) => {
            linear.stops.iter().flatten().all(|stop| solid(stop.color))
        }
    }
}

fn one(text: &Text, outer: Transformation, cache: &mut cache::Cache) -> Option<Drawn> {
    match text {
        Text::Paragraph {
            paragraph,
            position,
            color,
            clip_bounds,
            transformation,
        } if color.a > 0.0 => {
            let paragraph = paragraph.upgrade()?;
            let all = outer * *transformation;
            Drawn::new(
                paragraph.buffer(),
                paragraph.bounds(),
                *position,
                *clip_bounds,
                all,
            )
        }
        Text::Cached {
            content,
            bounds,
            color,
            size,
            line_height,
            font,
            align_x,
            align_y,
            shaping,
            clip_bounds,
        } if color.a > 0.0 => {
            let key = cache::Key {
                content,
                size: size.0,
                line_height: line_height.0,
                font: *font,
                bounds: bounds.size(),
                shaping: *shaping,
                align_x: *align_x,
            };
            // The same way that the renderer takes, so the lines are the same.
            let mut fonts = font_system().write().expect("the fonts");
            let (_, entry) = cache.allocate(fonts.raw(), key);
            let Size { width, height } = entry.min_bounds;
            let x = match align_x {
                text::Alignment::Center => width / 2.0,
                text::Alignment::Right => width,
                _ => 0.0,
            };
            let y = match align_y {
                alignment::Vertical::Top => 0.0,
                alignment::Vertical::Center => height / 2.0,
                alignment::Vertical::Bottom => height,
            };
            let start = bounds.position() - Vector::new(x, y);
            let room = Size::new(bounds.width, bounds.height.max(line_height.0));
            Drawn::new(&entry.buffer, room, start, *clip_bounds, outer)
        }
        _ => None,
    }
}

impl Drawn {
    fn new(
        buffer: &Buffer,
        room: Size,
        start: Point,
        clip: Rectangle,
        transformation: Transformation,
    ) -> Option<Self> {
        let text: Vec<&str> = buffer.lines.iter().map(|line| line.text()).collect();
        let text = text.join("\n");
        if text.trim().is_empty() {
            return None;
        }
        let shift = Vector::new(start.x, start.y);
        let lines: Vec<Rectangle> = buffer
            .layout_runs()
            .filter_map(|run| {
                let written = |start, end| !run.text[start..end].trim().is_empty();
                let letters = run
                    .glyphs
                    .iter()
                    .filter(|glyph| written(glyph.start, glyph.end));
                let areas = letters.map(|glyph| {
                    let air = (run.line_height - glyph.font_size).max(0.0) / 2.0;
                    let corner = Point::new(glyph.x, run.line_top + air);
                    let size = Size::new(glyph.w, run.line_height - 2.0 * air);
                    Rectangle::new(corner, size) + shift
                });
                areas.reduce(|all, one| all.union(&one))
            })
            .collect();
        let whole = lines.iter().copied().reduce(|all, one| all.union(&one));
        let whole = whole.unwrap_or(Rectangle::new(start, Size::ZERO));
        Some(Self {
            weight: buffer.lines[0].attrs_list().get_span(0).weight.0,
            fault: squeezed(buffer, room, whole.size()),
            text,
            place: whole * transformation,
            lines: lines
                .into_iter()
                .map(|line| line * transformation)
                .collect(),
            clip: clip * transformation,
            layer: 0,
        })
    }

    /// What is wrong with this text alone.
    pub fn fault(&self, panes: &[Pane]) -> Option<String> {
        let wrong = self.fault.clone().or_else(|| {
            let cut = self.is_cut(panes);
            cut.then(|| format!("is cut off, only {} shows", place(self.clip)))
        });
        wrong.map(|what| format!("{what}, it is {}", place(self.place)))
    }

    /// Whether an edge cuts letters off that no scrolling brings into sight.
    fn is_cut(&self, panes: &[Pane]) -> bool {
        let (at, clip) = (self.place, self.clip);
        let near = |one: f32, two: f32| (one - two).abs() < SLACK;
        let end = |area: Rectangle| (area.x + area.width, area.y + area.height);
        let scrolls = |is_edge: &dyn Fn(&Pane) -> bool| panes.iter().any(is_edge);
        let ((right, bottom), (clip_right, clip_bottom)) = (end(at), end(clip));
        (at.x < clip.x - SLACK && !scrolls(&|pane| pane.sideways && near(pane.place.x, clip.x)))
            || (right > clip_right + SLACK
                && !scrolls(&|pane| pane.sideways && near(end(pane.place).0, clip_right)))
            || (at.y < clip.y - SLACK && !scrolls(&|pane| pane.down && near(pane.place.y, clip.y)))
            || (bottom > clip_bottom + SLACK
                && !scrolls(&|pane| pane.down && near(end(pane.place).1, clip_bottom)))
    }

    /// Whether letters of another text lie on letters of this one, with nothing opaque between.
    pub fn is_below(&self, other: &Self, covers: &[Cover]) -> bool {
        let clip = self.clip.intersection(&other.clip);
        let mut pairs = self
            .lines
            .iter()
            .flat_map(|one| other.lines.iter().filter_map(|two| one.intersection(two)));
        pairs.any(|both| {
            let Some(both) = clip.and_then(|clip| clip.intersection(&both)) else {
                return false;
            };
            // In one layer, the areas lie below all texts.
            let covered = covers.iter().any(|(layer, area)| {
                (self.layer + 1..=other.layer).contains(layer) && both.is_within(area)
            });
            both.width > 2.0 && both.height > 2.0 && !covered
        })
    }
}

/// Whether the letters need more room than there is.
fn squeezed(buffer: &Buffer, room: Size, letters: Size) -> Option<String> {
    let shown = buffer.layout_runs().count();
    let mut all = 0;
    for line in &buffer.lines {
        // Lines without a layout lie below the room.
        let lines = line.layout_opt().map_or(&[][..], |lines| lines);
        all += lines.len().max(1);
        for pair in lines.windows(2) {
            let end = pair[0]
                .glyphs
                .iter()
                .map(|glyph| glyph.end)
                .max()
                .unwrap_or(0);
            let (before, after) = line.text().split_at(end);
            let is_letter = |letter: char| letter.is_alphanumeric() && !breaks_anywhere(letter);
            if before.ends_with(is_letter) && after.starts_with(is_letter) {
                return Some(format!("breaks inside a word after {before:?}"));
            }
        }
    }
    if shown < all {
        return Some(format!("shows only {shown} of its {all} lines"));
    }
    let more = |needed: f32, there: f32| needed > there + SLACK;
    (more(letters.width, room.width) || more(letters.height, room.height))
        .then(|| format!("has only {:.0} x {:.0}", room.width, room.height))
}

/// Chinese and Japanese lines may end after every sign.
fn breaks_anywhere(letter: char) -> bool {
    matches!(letter, '\u{2e80}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{3ffff}')
}
