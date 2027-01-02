//! The text as a screen reader hears of it: every paragraph with what it is, and behind it its
//! parts, line by line, each with its look and its place.
//!
//! Nothing here is kept: it is worked out when somebody asks, and never for a picture.

use std::ops::Range;
use std::sync::Arc;

use iced_core::Rectangle;
use iced_core::widget::Operation;

use super::Pane;
use crate::access::{self, Hears, Info, Letters, Looks, Role, State};
use crate::rich::doc::{
    Block, Document, Format, Kind, Picture, Script, links,
    mentions::{is_mention, key_of},
    para::Style,
    picture::MARK,
    table::Table,
};
use crate::rich::edit::{Pos, Selection};
use crate::rich::view::{Line, Look, Version};

/// What of a format is told.
fn looks(format: &Format) -> Looks {
    Looks {
        bold: format.bold,
        italic: format.italic,
        underline: format.underline,
        strike: format.strike,
        superscript: format.script == Some(Script::Super),
        subscript: format.script == Some(Script::Sub),
    }
}

/// The parts of `block` between `from` and `to`, which is a line: words that are told the same way
/// are one, and every picture is one of its own.
fn parts<'a>(
    runs: &[(Range<usize>, &'a Format)],
    from: usize,
    to: usize,
) -> Vec<(Range<usize>, &'a Format)> {
    let mut found: Vec<(Range<usize>, &Format)> = Vec::new();
    let first = runs.partition_point(|(run, _)| run.end <= from);
    for (run, format) in runs[first..].iter().take_while(|(run, _)| run.start < to) {
        let (start, end) = (run.start.max(from), run.end.min(to));
        if format.picture.is_some() {
            let each = (start..end).step_by(MARK.len_utf8());
            found.extend(each.map(|at| (at..at + MARK.len_utf8(), *format)));
            continue;
        }
        match found.last_mut() {
            Some((last, before))
                if before.picture.is_none()
                    && before.link == format.link
                    && looks(before) == looks(format) =>
            {
                last.end = end;
            }
            _ => found.push((start..end, format)),
        }
    }
    found
}

/// The part `bytes` of `block` in one format; `None`: there is nothing to hear.
fn part(block: &Block, bytes: Range<usize>, format: &Format) -> Option<Info> {
    let (role, label) = match (&format.picture, &format.link) {
        (Some(picture), _) => (Role::Image, picture.alt.as_str()),
        (None, link) => {
            let words = block.text()[bytes].trim_end_matches('\n');
            if words.is_empty() {
                return None;
            }
            (link.as_ref().map_or(Role::Text, |_| Role::Link), words)
        }
    };
    let mut info = Info::new(role, label);
    let target = format.link.as_deref().filter(|_| !is_mention(format));
    info.state.value = target.map(str::to_owned);
    info.state.looks = looks(format);
    Some(info)
}

/// The paragraph, item, cell or line `block`; `mark`: what stands before an item.
fn whole(block: &Block, mark: Option<&str>) -> Info {
    let shape = &block.shape;
    let mut state = State {
        quoted: usize::from(shape.quote),
        ..State::default()
    };
    let role = match shape.kind {
        Kind::Rule => Role::Separator,
        Kind::Item { level, .. } => {
            state.level = Some(usize::from(level) + 1);
            state.value = mark.map(str::to_owned);
            Role::ListItem
        }
        Kind::Cell(cell) => {
            state.position = Some((usize::from(cell.column) + 1, usize::from(cell.columns)));
            Role::GridCell
        }
        Kind::Paragraph => {
            let style = shape.para.style;
            state.level = style.level().map(usize::from);
            if state.level.is_some() || style == Style::Title {
                Role::Heading
            } else {
                Role::Paragraph
            }
        }
    };
    let words = block.in_words(&Picture::words);
    let mut info = Info::new(role, words.text());
    info.state = state;
    info
}

/// All that what is told depends on. While it stays, a long text need not be told again.
#[derive(Debug, PartialEq)]
pub(crate) struct Stand {
    document: Document,
    selection: Selection,
    laid: (Option<Look>, Version),
    /// Pictures that come later make their paragraphs higher, and what was just written has no lines yet.
    rows: Vec<(u64, f32)>,
    scroll: f32,
    zoom: f32,
    bounds: Rectangle,
    /// What the program says of the links.
    besides: Vec<Vec<(Range<usize>, String)>>,
}

impl<Message, R> Pane<'_, Message, R> {
    /// What stands beside the links of `block`. It is about the whole link.
    fn besides(&self, block: &Block) -> Vec<(Range<usize>, String)> {
        let Some(hint) = &self.editor.hint else {
            return Vec::new();
        };
        let words = links(block).into_iter().filter_map(|link| {
            if key_of(&link.target).is_some() {
                return None;
            }
            let lines = hint(&crate::rich::Link {
                text: block.text()[link.place.clone()].replace(MARK, ""),
                target: link.target.to_string(),
            });
            let lines: Vec<_> = lines.into_iter().map(|(words, _)| words).collect();
            (!lines.is_empty()).then(|| (link.place, lines.join("\n")))
        });
        words.collect()
    }

    /// The same of the whole text. The program may say something else without a change in the text.
    fn all_besides(&self) -> Vec<Vec<(Range<usize>, String)>> {
        if self.editor.hint.is_none() {
            return Vec::new();
        }
        let blocks = self.editor.rich.document().blocks().iter();
        blocks.map(|block| self.besides(block)).collect()
    }

    /// Whether it is still as it was.
    fn is_still(&self, before: &Stand, bounds: Rectangle) -> bool {
        let rich = self.editor.rich;
        let view = rich.view();
        let (look, fonts) = view.laid();
        #[expect(clippy::float_cmp, reason = "it was copied, not worked out")]
        let same = before.scroll == view.scroll && before.zoom == self.editor.zoom;
        let rows = view.rows().iter().map(|row| (row.id, row.height));
        same && before.bounds == bounds
            && before.selection == rich.editor().selection()
            && (before.laid.0.as_ref(), before.laid.1) == (look, fonts)
            && rows.eq(before.rows.iter().copied())
            && before.document == *rich.document()
            && before.besides == self.all_besides()
    }

    /// Tells `operation` of the text with its letters, or only that it is still one of `before`.
    pub(super) fn tell_new(
        &self,
        operation: &mut dyn Operation,
        bounds: Rectangle,
        focused: bool,
        before: &[Arc<Stand>],
    ) {
        if let Some(at) = before.iter().position(|one| self.is_still(one, bounds)) {
            operation.custom(None, bounds, &mut Hears::Known(at));
            return;
        }
        self.tell(operation, bounds, focused, true);
        let rich = self.editor.rich;
        let view = rich.view();
        let (look, fonts) = view.laid();
        let mut now = Arc::new(Stand {
            document: rich.document().clone(),
            selection: rich.editor().selection(),
            laid: (look.copied(), fonts),
            rows: (view.rows().iter())
                .map(|row| (row.id, row.height))
                .collect(),
            scroll: view.scroll,
            zoom: self.editor.zoom,
            bounds,
            besides: self.all_besides(),
        });
        operation.custom(None, bounds, &mut now);
    }

    /// Tells `operation` of the whole text. `focused`: the keys go to the paragraph with the caret.
    /// `letters`: behind each part come its letters.
    pub(super) fn tell(
        &self,
        operation: &mut dyn Operation,
        bounds: Rectangle,
        focused: bool,
        letters: bool,
    ) {
        let rich = self.editor.rich;
        let (document, ids, view) = (rich.document(), rich.editor().ids(), rich.view());
        let blocks = document.blocks();
        let selection = rich.editor().selection();
        let caret = focused.then_some(selection.caret.block);
        // Before the first picture nobody knows the lines.
        let page = self.page(bounds);
        let on_screen =
            |place: Option<Rectangle>| place.map_or(page, |place| self.on_screen(place, bounds));
        let room = |cells: Range<usize>| {
            let rooms = cells.filter_map(|at| view.room_of(at, ids[at]));
            on_screen(rooms.reduce(|all, one| all.union(&one)))
        };
        let mut table: Option<Table> = None;
        for (at, block) in blocks.iter().enumerate() {
            if block.cell().is_none() {
                table = None;
            } else {
                if table.is_none() {
                    table = document.table_at(at);
                    let mut info = Info::new(Role::Grid, "");
                    info.state.quoted = usize::from(block.shape.quote);
                    let cells = table.map_or(at..at + 1, |table| table.blocks());
                    access::report_inside(operation, room(cells), info, false);
                }
                if let Some(table) = table
                    && let (row, 0) = table.place(at)
                {
                    let mut info = Info::new(Role::Row, "");
                    info.state.position = Some((row + 1, table.rows));
                    // A merged cell reaches into the rows below.
                    let cells = room(at..at + table.columns);
                    let height = view.rows().get(at).map_or(cells.height, |row| {
                        (row.height * self.editor.zoom).min(cells.height)
                    });
                    let place = Rectangle { height, ..cells };
                    access::report_inside(operation, place, info, false);
                }
            }
            // Under a merged cell there is nothing.
            if block.is_covered() {
                continue;
            }
            let lines = view.lines(at, ids[at]);
            let row = view.rows().get(at).filter(|_| lines.is_some());
            let mark = row.and_then(|row| row.mark.as_ref());
            let info = whole(block, mark.map(|mark| &*mark.words));
            let place = on_screen(view.room_of(at, ids[at]));
            access::report_inside(operation, place, info, caret == Some(at));

            let runs: Vec<(Range<usize>, &Format)> = block.runs().collect();
            // Where in these bytes one end of the selection is. Between two parts it is in the second.
            let within = |pos: Pos, bytes: &Range<usize>| {
                let ends = bytes.end == block.len() && pos.offset == bytes.end;
                let is_here = pos.block == at && (bytes.contains(&pos.offset) || ends);
                is_here.then(|| pos.offset - bytes.start)
            };
            let spell =
                |operation: &mut dyn Operation, place, bytes: Range<usize>, looks, shown, line| {
                    let mut letters = Letters {
                        words: block.text()[bytes.clone()].to_owned(),
                        looks,
                        shown,
                        line,
                        ends: bytes.end == block.len(),
                        anchor: within(selection.anchor, &bytes),
                        caret: within(selection.caret, &bytes),
                    };
                    operation.custom(None, place, &mut letters);
                };
            let besides = self.besides(block);
            let mut tell = |line: Option<(usize, &Line)>, from: usize, to: usize| {
                for (bytes, format) in parts(&runs, from, to) {
                    let place = on_screen(line.map(|(_, line)| line.place_of(&bytes)));
                    let info = part(block, bytes.clone(), format);
                    let shown = info.as_ref().is_some_and(|info| info.role != Role::Text);
                    if let Some(mut info) = info {
                        let mut found = besides.iter();
                        let beside = found.find(|(link, _)| link.contains(&bytes.start));
                        info.description = beside.map(|(_, words)| words.clone());
                        access::report_inside(operation, place, info, false);
                    }
                    if letters {
                        let line = line.map_or(0, |(nth, _)| nth);
                        spell(operation, place, bytes, looks(format), shown, line);
                    }
                }
                if letters && block.is_empty() {
                    spell(operation, place, 0..0, Looks::default(), false, 0);
                }
            };
            let Some(lines) = lines else {
                tell(None, 0, block.len());
                continue;
            };
            for (nth, line) in lines.iter().enumerate() {
                let end = lines.get(nth + 1).map_or(block.len(), |next| next.from);
                tell(Some((nth, line)), line.from, end);
            }
        }
    }
}
