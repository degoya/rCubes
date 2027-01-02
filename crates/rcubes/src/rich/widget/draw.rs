//! Draws the editor: the sheet, then of the blocks in sight the quote bars, the highlights, the
//! selection, the text, its lines, the pictures and the caret.

use iced_core::text::{Paragraph as _, Renderer};
use iced_core::{
    Border, Color, Font, Pixels, Point, Rectangle, Size, Transformation, Vector, alignment,
    renderer, text,
};
use iced_widget::graphics::text::Paragraph;

use super::{Pane, State, frames};
use crate::look::RichStyle;
use crate::rich::doc::{
    Block, DEFAULT_SIZE, Edges, Format, mentions::is_mention, picture::Picture,
};
use crate::rich::edit::{Pos, Selection};
use crate::rich::view::Grip;
use crate::rich::view::{
    MARK_GAP, Piece, QUOTE_INDENT, Row, SMALLER, View, colour, ink_on, is_raised, rise,
};

/// Whether a line goes below it. A mention has the colour of a link and its sign.
fn is_link(format: &Format) -> bool {
    format.link.is_some() && !is_mention(format)
}

/// How thick the line over a table's column is.
const COLUMN: f32 = 3.0;

pub(super) fn fill(
    renderer: &mut impl iced_core::Renderer,
    bounds: Rectangle,
    clip: Rectangle,
    color: Color,
) {
    if let Some(bounds) = bounds.intersection(&clip) {
        let quad = renderer::Quad {
            bounds,
            ..renderer::Quad::default()
        };
        renderer.fill_quad(quad, color);
    }
}

fn label(content: String, font: Font, size: f32, bounds: Size) -> text::Text<String> {
    text::Text {
        content,
        bounds,
        size: Pixels(size),
        line_height: text::LineHeight::default(),
        font,
        align_x: text::Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::None,
    }
}

impl<Message, R> Pane<'_, Message, R>
where
    R: Renderer<Font = Font, Paragraph = Paragraph>,
{
    /// The sheet in `bounds` and the text on it.
    pub(super) fn paint(
        &self,
        state: &State,
        renderer: &mut R,
        (style, danger): (&RichStyle, Color),
        bounds: Rectangle,
        viewport: &Rectangle,
    ) {
        let sheet = renderer::Quad {
            bounds,
            border: style.border,
            ..renderer::Quad::default()
        };
        renderer.fill_quad(sheet, style.ground);
        let page = self.page(bounds);
        // Where a page scrolls with the editor in it, what is out of sight is not drawn.
        let Some(clip) = page.intersection(viewport) else {
            return;
        };
        let zoom = self.editor.zoom;
        let focus = state.focus;
        let caret = focus.is_some_and(|focus| !self.writes() && focus.window || focus.is_on());
        let caret = caret && state.preedit.is_none();
        // It is laid out in its own size at every zoom, and only drawn larger.
        renderer.with_transformation(Transformation::scale(zoom), |renderer| {
            let scale = 1.0 / zoom;
            let (page, clip) = (page * scale, clip * scale);
            self.paint_text(renderer, style, (page, clip), focus.is_some(), caret);
            self.paint_waves(renderer, (page, clip), danger);
        });
    }

    /// The wavy lines under words that the program says.
    fn paint_waves(&self, renderer: &mut R, (page, clip): (Rectangle, Rectangle), color: Color) {
        let Some(waves) = &self.editor.waves else {
            return;
        };
        let view = self.editor.rich.view();
        let blocks = self.editor.rich.document().blocks();
        let shift = Vector::new(page.x, page.y - view.scroll);
        renderer.with_layer(clip, |renderer| {
            for at in view.seen() {
                let (Some(row), Some(block)) = (view.rows().get(at), blocks.get(at)) else {
                    continue;
                };
                for wave in waves(at) {
                    // What was found in another text may reach too far.
                    let to = wave.end.min(block.len());
                    if block.is_covered() || wave.start >= to {
                        continue;
                    }
                    let (first, last) = (view.scroll, view.scroll + page.height);
                    for piece in row.pieces(wave.start, to, first, last) {
                        wavy(renderer, piece, shift, clip, color);
                    }
                }
            }
        });
    }

    /// The text on `page`, what of it is in `clip`, both in the text's own size.
    fn paint_text(
        &self,
        renderer: &mut R,
        style: &RichStyle,
        (page, clip): (Rectangle, Rectangle),
        focused: bool,
        caret: bool,
    ) {
        let view = self.editor.rich.view();
        let editor = self.editor.rich.editor();
        let selected = style.selection.scale_alpha(if focused { 1.0 } else { 0.5 });
        let blocks = editor.document().blocks();
        let selection = editor.selection();
        let columns = editor.chosen_cells();
        let shift = Vector::new(page.x, page.y - view.scroll);
        renderer.with_layer(clip, |renderer| {
            for at in view.seen() {
                // Under the lines of every cell, its neighbours' too.
                let Some((block, color)) = blocks.get(at).and_then(|one| Some((one, one.fill()?)))
                else {
                    continue;
                };
                let place = match (block.cell(), view.rows().get(at)) {
                    (None, Some(row)) => frames::paper(row),
                    _ => self.cell(&view, at),
                };
                fill(renderer, place + shift, clip, colour(color));
            }
            for at in view.seen() {
                let (Some(row), Some(block)) = (view.rows().get(at), blocks.get(at)) else {
                    continue;
                };
                if block.is_covered() {
                    self.quote(renderer, style, (row, block), shift, clip);
                    continue;
                }
                self.block(renderer, style, &view, (row, block), page, clip);
                if block.is_rule() {
                    let (start, end) = selection.ends();
                    let picked =
                        (start.block..=end.block).contains(&at) && (focused || start != end);
                    self.rule(
                        renderer,
                        style,
                        row,
                        picked.then_some(selected),
                        shift,
                        clip,
                    );
                    continue;
                }
                let parts = match &columns {
                    Some(cells) => cells.binary_search(&at).ok().map(|_| (0, block.len())),
                    None => chosen(&selection, at, block),
                };
                // Cells chosen together are chosen whole, and so is a column.
                let together = selection.anchor.block != selection.caret.block;
                let whole =
                    block.cell().is_some() && (together || columns.is_some()) && parts.is_some();
                if whole {
                    fill(renderer, self.cell(&view, at) + shift, clip, selected);
                } else if let Some((from, to)) = parts {
                    let pieces = row.pieces(from, to, view.scroll, view.scroll + page.height);
                    for piece in pieces {
                        fill(renderer, piece.bounds + shift, clip, selected);
                    }
                    // The end of the block is chosen too: a narrow mark behind its text.
                    if selection.ends().1.block > at {
                        let mut end = view.caret(Pos::new(at, block.len()));
                        end.width = 5.0;
                        fill(renderer, end + shift, clip, selected);
                    }
                }
                for (offset, place) in row.pictures() {
                    let Some(picture) = block.picture_at(offset) else {
                        continue;
                    };
                    let picked = parts.is_some_and(|(from, to)| (from..to).contains(&offset));
                    self.picture(renderer, style, picture, place + shift, clip, picked);
                }
                for (place, paragraph) in row.paragraphs() {
                    renderer.fill_paragraph(paragraph, place + shift, style.text, clip);
                }
            }
            if blocks.len() == 1 && blocks[0] == Block::default() {
                let size = f32::from(DEFAULT_SIZE);
                let hint = label(
                    self.editor.placeholder.clone(),
                    self.editor.look.font,
                    size,
                    page.size(),
                );
                renderer.fill_text(hint, page.position(), style.placeholder, clip);
            }
            if caret && selection.is_empty() && !editor.on_rule() {
                let line = view.caret(selection.caret) + shift;
                // A layer of its own: beside a picture it stands on its edge.
                let under = blocks.get(selection.caret.block).and_then(Block::fill);
                let color = under.map_or(style.caret, ink_on);
                renderer.with_layer(clip, |renderer| fill(renderer, line, clip, color));
            }
        });
    }

    /// `picture` in `place`; `picked`: it is chosen.
    fn picture(
        &self,
        renderer: &mut R,
        style: &RichStyle,
        picture: &Picture,
        place: Rectangle,
        clip: Rectangle,
        picked: bool,
    ) {
        let image = self.editor.rich.image(&picture.id);
        if let (Some(image), Some(painter)) = (image, self.editor.painter) {
            painter(renderer, image.handle().clone(), place, clip);
        } else {
            self.words_of(renderer, style, picture, place, clip);
        }
        if !picked {
            return;
        }
        // Over the picture: images are drawn after the fills of their layer.
        renderer.with_layer(clip, |renderer| {
            let accent = style.accent;
            fill(renderer, place, clip, style.selection.scale_alpha(0.5));
            let frame = renderer::Quad {
                bounds: place,
                border: Border {
                    color: accent,
                    width: 2.0,
                    ..Border::default()
                },
                ..renderer::Quad::default()
            };
            renderer.fill_quad(frame, Color::TRANSPARENT);
        });
    }

    /// The cell `at` as it is drawn, its lines in it.
    fn cell(&self, view: &View, at: usize) -> Rectangle {
        let Some(row) = view.rows().get(at) else {
            return Rectangle::default();
        };
        Rectangle {
            x: row.start - row.pad,
            y: row.top,
            width: row.width + 2.0 * row.pad,
            height: row.tall,
        }
    }

    /// A cell's lines, in the theme's own: what is written into HTML is `html_out`'s.
    /// Where it has none a faint one, so the table can be seen here.
    fn lines(
        &self,
        renderer: &mut R,
        style: &RichStyle,
        row: &Row,
        edges: Edges,
        at: Vector,
        clip: Rectangle,
    ) {
        let stroke = style.line;
        // Whole pixels, so that two cells share the line between them.
        let pixel = |at: f32| (at + 0.01).floor();
        let (left, top) = (row.start - row.pad + at.x, row.top + at.y);
        let (x, y) = (pixel(left), pixel(top));
        let (right, bottom) = (
            pixel(left + row.width + 2.0 * row.pad),
            pixel(top + row.tall),
        );
        let line = |x: f32, y: f32, width: f32, height: f32| Rectangle {
            x,
            y,
            width,
            height,
        };
        for (edge, line) in [
            (Edges::TOP, line(x, y, right - x + 1.0, 1.0)),
            (Edges::BOTTOM, line(x, bottom, right - x + 1.0, 1.0)),
            (Edges::LEFT, line(x, y, 1.0, bottom - y)),
            (Edges::RIGHT, line(right, y, 1.0, bottom - y)),
        ] {
            let alpha = if edges.has(edge) { 0.9 } else { 0.25 };
            fill(renderer, line, clip, stroke.scale_alpha(alpha));
        }
    }

    /// The bars of a block's quotes.
    fn quote(
        &self,
        renderer: &mut R,
        style: &RichStyle,
        (row, block): (&Row, &Block),
        shift: Vector,
        clip: Rectangle,
    ) {
        let first = block.cell().is_none_or(|cell| cell.column == 0);
        for level in 0..if first { block.shape.quote } else { 0 } {
            let bar = Rectangle {
                x: f32::from(level) * QUOTE_INDENT + 2.0,
                y: row.top,
                width: 2.0,
                height: row.height,
            };
            let color = style.line.scale_alpha(0.5);
            fill(renderer, bar + shift, clip, color);
        }
    }

    /// What a block has besides its letters: the bars of its quotes, its list mark, the
    /// highlights and the lines of its runs.
    fn block(
        &self,
        renderer: &mut R,
        style: &RichStyle,
        view: &View,
        (row, block): (&Row, &Block),
        page: Rectangle,
        clip: Rectangle,
    ) {
        let shift = Vector::new(page.x, page.y - view.scroll);
        if let Some(cell) = block.cell() {
            self.lines(renderer, style, row, cell.edges, shift, clip);
        }
        self.frame(renderer, style, (row, block), shift, clip);
        self.quote(renderer, style, (row, block), shift, clip);
        let behind = block.fill();
        if let Some(mark) = &row.mark {
            let first = view.first_line(row);
            let taken = mark.paragraph.min_bounds();
            let x = row.frame().x - MARK_GAP - taken.width;
            let at = Point::new(x, first.center_y() - taken.height / 2.0) + shift;
            renderer.fill_paragraph(&mark.paragraph, at, style.text, clip);
        }
        let (first, last) = (view.scroll, view.scroll + page.height);
        for (run, format) in block.runs() {
            let lined = format.underline || is_link(format) || format.strike;
            if !lined && format.highlight.is_none() {
                continue;
            }
            let color = view.ink(format, behind).unwrap_or(style.text);
            let up = if is_raised(&block.text()[run.clone()], format) {
                rise(format)
            } else {
                0.0
            };
            let size = f32::from(format.size.unwrap_or(DEFAULT_SIZE));
            let size = if format.script.is_some() {
                size * SMALLER
            } else {
                size
            };
            for piece in row.pieces(run.start, run.end, first, last) {
                if let Some(highlight) = format.highlight {
                    fill(renderer, piece.bounds + shift, clip, colour(highlight));
                }
                let mut line = |y: f32| {
                    let line = Rectangle {
                        y: (piece.baseline - up + y).round(),
                        height: 1.0,
                        ..piece.bounds
                    };
                    fill(renderer, line + shift, clip, color);
                };
                if format.underline || is_link(format) {
                    line(2.0);
                }
                if format.strike {
                    line(-size * 0.3);
                }
            }
        }
    }

    /// What a picture that is not here shows: a frame and its words.
    fn words_of(
        &self,
        renderer: &mut R,
        style: &RichStyle,
        picture: &Picture,
        place: Rectangle,
        clip: Rectangle,
    ) {
        let frame = renderer::Quad {
            bounds: place,
            border: Border {
                color: style.line,
                width: 1.0,
                ..Border::default()
            },
            ..renderer::Quad::default()
        };
        renderer.fill_quad(frame, Color::TRANSPARENT);
        let Some(clip) = place.shrink(2.0).intersection(&clip) else {
            return;
        };
        let words = label(picture.words(), self.editor.look.font, 12.0, clip.size());
        renderer.fill_text(
            words,
            place.position() + Vector::new(4.0, 2.0),
            style.placeholder,
            clip,
        );
    }

    /// The horizontal line of `row`; `picked`: it is chosen, and how that shows.
    fn rule(
        &self,
        renderer: &mut R,
        style: &RichStyle,
        row: &Row,
        picked: Option<Color>,
        shift: Vector,
        clip: Rectangle,
    ) {
        let whole = Rectangle {
            x: row.start,
            y: row.top,
            width: row.width,
            height: row.height,
        };
        if let Some(color) = picked {
            fill(renderer, whole + shift, clip, color);
        }
        let line = whole + shift;
        let line = Rectangle {
            y: line.center_y().round(),
            height: 1.0,
            ..line
        };
        fill(renderer, line, clip, style.line);
    }

    /// Draws the corner that the chosen picture is taken by.
    pub(super) fn paint_corner(&self, renderer: &mut R, style: &RichStyle, bounds: Rectangle) {
        let Some((_, place)) = self.chosen_picture() else {
            return;
        };
        let corner = self.corner(place, bounds);
        let page = self.page(bounds);
        renderer.with_layer(page, |renderer| {
            // Its own ground around it, so that it is seen on every picture.
            fill(renderer, corner, page, style.ground);
            fill(renderer, corner.shrink(2.0), page, style.accent);
        });
    }

    /// Draws the frame that the chosen picture is pulled to.
    pub(super) fn paint_size(
        &self,
        renderer: &mut R,
        style: &RichStyle,
        bounds: Rectangle,
        from: Point,
        to: Point,
    ) {
        let Some((place, _)) = self.pulled(from, to) else {
            return;
        };
        let frame = renderer::Quad {
            bounds: self.on_screen(place, bounds),
            border: Border {
                color: style.accent,
                width: COLUMN,
                ..Border::default()
            },
            ..renderer::Quad::default()
        };
        renderer.with_layer(self.page(bounds), |renderer| {
            renderer.fill_quad(frame, Color::TRANSPARENT);
        });
    }

    /// Draws the line between two columns where it is moved to, over the whole page.
    pub(super) fn paint_line(
        &self,
        renderer: &mut R,
        style: &RichStyle,
        bounds: Rectangle,
        grip: Grip,
        x: f32,
    ) {
        let Some((_, x)) = self.drawn(bounds, grip, x) else {
            return;
        };
        let page = self.page(bounds);
        let line = Rectangle {
            x: page.x + x * self.editor.zoom - COLUMN / 2.0,
            width: COLUMN,
            ..page
        };
        renderer.with_layer(bounds, |renderer| {
            fill(renderer, line, bounds, style.accent);
        });
    }

    /// Draws the line over the column under `at`.
    pub(super) fn paint_column(
        &self,
        renderer: &mut R,
        style: &RichStyle,
        bounds: Rectangle,
        at: Point,
    ) {
        let Some(cell) = self.column_under(bounds, at) else {
            return;
        };
        let view = self.editor.rich.view();
        let blocks = self.editor.rich.editor().document().blocks();
        let Some(edge) = view.upper_edge(cell, blocks) else {
            return;
        };
        let edge = self.on_screen(edge, bounds);
        let line = Rectangle {
            y: edge.y - 1.0,
            height: COLUMN,
            ..edge
        };
        renderer.with_layer(bounds, |renderer| {
            fill(renderer, line, bounds, style.accent);
        });
    }
}

/// The bytes of block `at` that are chosen; none when it has no part in the selection.
fn chosen(selection: &Selection, at: usize, block: &Block) -> Option<(usize, usize)> {
    let (start, end) = selection.ends();
    if start == end || at < start.block || at > end.block {
        return None;
    }
    let from = if at == start.block { start.offset } else { 0 };
    let to = if at == end.block {
        end.offset
    } else {
        block.len()
    };
    Some((from, to))
}

/// A small wave under a word: two dots up, two dots down, as no line of the text itself looks.
fn wavy<R: renderer::Renderer>(
    renderer: &mut R,
    piece: Piece,
    shift: Vector,
    clip: Rectangle,
    color: Color,
) {
    let (left, right) = (piece.bounds.x, piece.bounds.x + piece.bounds.width);
    let mut x = left;
    let mut up = false;
    while x < right {
        let dash = Rectangle {
            x,
            // On a whole dot, however far the text is scrolled.
            y: (piece.baseline + shift.y).round() - shift.y + if up { 2.0 } else { 3.0 },
            width: 2.0_f32.min(right - x),
            height: 1.0,
        };
        fill(renderer, dash + shift, clip, color);
        x += 2.0;
        up = !up;
    }
}
