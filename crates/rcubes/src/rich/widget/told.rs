//! The text as a screen reader hears of it: every paragraph with what it is, and behind it its
//! parts, line by line, each with its look and its place.
//!
//! Nothing here is kept: it is worked out when somebody asks, and never for a picture.

use std::ops::Range;

use iced_core::Rectangle;
use iced_core::widget::Operation;

use super::Pane;
use crate::access::{self, Info, Looks, Role, State};
use crate::rich::doc::{
    Block, Format, Kind, Picture, Script, links, para::Style, picture::MARK, table::Table,
};
use crate::rich::view::Seen;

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
    info.state.value = format.link.as_deref().map(str::to_owned);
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

impl<Message, R> Pane<'_, Message, R> {
    /// Tells `operation` of the whole text. `focused`: the keys go to the paragraph with the caret.
    pub(super) fn tell(&self, operation: &mut dyn Operation, bounds: Rectangle, focused: bool) {
        let rich = self.editor.rich;
        let (document, ids, view) = (rich.document(), rich.editor().ids(), rich.view());
        let blocks = document.blocks();
        let caret = focused.then(|| rich.editor().selection().caret.block);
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
            let links = self.editor.hint.as_ref().map(|_| links(block));
            // What stands beside the link of a part. It is about the whole link.
            let beside = |bytes: &Range<usize>| {
                let (hint, links) = (self.editor.hint.as_ref()?, links.as_ref()?);
                let link = links
                    .iter()
                    .find(|link| link.place.contains(&bytes.start))?;
                let lines = hint(&crate::rich::Link {
                    text: block.text()[link.place.clone()].replace(MARK, ""),
                    target: link.target.to_string(),
                });
                let lines: Vec<_> = lines.into_iter().map(|(words, _)| words).collect();
                (!lines.is_empty()).then(|| lines.join("\n"))
            };
            let mut tell = |line: Option<&Seen>, from: usize, to: usize| {
                for (bytes, format) in parts(&runs, from, to) {
                    let place = on_screen(line.map(|line| line.place_of(&bytes)));
                    let about = beside(&bytes);
                    if let Some(mut info) = part(block, bytes, format) {
                        info.description = about;
                        access::report_inside(operation, place, info, false);
                    }
                }
            };
            let Some(lines) = lines else {
                tell(None, 0, block.len());
                continue;
            };
            for (nth, line) in lines.iter().enumerate() {
                let end = lines.get(nth + 1).map_or(block.len(), |next| next.from);
                tell(Some(line), line.from, end);
            }
        }
    }
}
