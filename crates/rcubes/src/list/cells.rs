//! What a list does when its rows have cells, of which one has the cursor.

use std::ops::Range;
use std::rc::Rc;

use iced_core::keyboard::{Key as Pressed, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::widget::Operation;
use iced_core::{Point, Rectangle, Shell, Theme, clipboard, renderer};

use super::hand::{Places, State, With};
use super::keys::leads;
use super::{Across, Event, List};
use crate::access::{self, Info, Role};
use crate::clock::Click;
use crate::look::{self, CellStatus};
use crate::tree::Level;

/// What somebody did with cells, by the numbers of their columns.
pub(crate) enum Did<Key> {
    Go {
        key: Key,
        column: usize,
        extend: bool,
    },
    All,
    Edit {
        key: Key,
        column: usize,
        typed: Option<String>,
    },
    Clear,
    Paste(String),
}

/// The cells of the rows, see [`table::Cells`](crate::table::Cells).
pub(crate) struct CellMode<'a, Key, Message> {
    /// Where each column begins in a row, and how wide it is.
    pub places: Vec<(f32, f32)>,
    pub titles: Vec<String>,
    pub gap: f32,
    /// The column of the cursor. Its row is that of the list.
    pub cursor: Option<usize>,
    /// The rows and the columns that are chosen.
    pub area: Option<(Range<usize>, Range<usize>)>,
    pub text: Rc<dyn Fn(usize, usize) -> String + 'a>,
    /// All that is chosen, as a text.
    pub copied: Rc<dyn Fn() -> Option<String> + 'a>,
    pub tell: Rc<dyn Fn(Did<Key>) -> Option<Message> + 'a>,
    pub look: look::Cells,
    /// Where they are while some of them are scrolled to the side.
    pub across: Option<Rc<Across>>,
}

impl<Key, Message> CellMode<'_, Key, Message> {
    /// The column at this distance from the left edge of a row, or the nearest.
    fn column_at(&self, x: f32) -> Option<usize> {
        // Those that stay come first, as they lie above those that scroll.
        let ends = |(at, (left, width)): (usize, &(f32, f32))| {
            x < left + width + self.gap / 2.0 - self.moved(at)
        };
        let found = self.places.iter().enumerate().position(ends);
        found.or(self.places.len().checked_sub(1))
    }

    /// How far a column is moved to the left.
    fn moved(&self, column: usize) -> f32 {
        (self.across.as_ref()).map_or(0.0, |across| across.moved(column))
    }

    /// The cell with half of the gaps beside it, so that one begins where the other ends.
    fn cell(&self, column: usize, row: Rectangle) -> Rectangle {
        let (left, width) = self.places[column];
        Rectangle {
            x: row.x + left - self.gap / 2.0 - self.moved(column),
            width: width + self.gap,
            ..row
        }
    }

    fn status(&self, row: usize, column: usize, is_row: bool, focused: bool) -> CellStatus {
        let is_in = |(rows, columns): &(Range<usize>, Range<usize>)| {
            rows.contains(&row)
                && columns.contains(&column)
                && (rows.len(), columns.len()) != (1, 1)
        };
        CellStatus {
            cursor: is_row && self.cursor == Some(column),
            chosen: self.area.as_ref().is_some_and(is_in),
            focused,
        }
    }

    /// Says what is in the cells of the row where the cursor is.
    pub(super) fn report(
        &self,
        operation: &mut dyn Operation,
        row: usize,
        focused: bool,
        level: Option<Level>,
        at: Rectangle,
    ) {
        for (column, title) in self.titles.iter().enumerate() {
            let status = self.status(row, column, true, focused);
            let is_chosen = status.cursor || status.chosen;
            let level = level.filter(|_| column == 0);
            let info = Info {
                role: Role::GridCell,
                label: title.clone(),
                description: None,
                state: access::State {
                    value: Some((self.text)(row, column)),
                    checked: Some(is_chosen),
                    expanded: level.and_then(|level| level.open),
                    level: level.map(|level| level.depth + 1),
                    position: Some((column + 1, self.titles.len())),
                    ..access::State::default()
                },
            };
            let bounds = self.cell(column, at);
            access::report(operation, None, bounds, &info, focused && status.cursor);
        }
    }
}

/// What a list remembers of its cells.
pub(super) struct Remembered<Key> {
    /// The cell that the pointer chooses to, while the button is down.
    drag: Option<(Key, usize)>,
    /// What was typed before the program could give a field for it.
    typed: Option<String>,
}

impl<Key> Default for Remembered<Key> {
    fn default() -> Self {
        Self {
            drag: None,
            typed: None,
        }
    }
}

impl<Key> Remembered<Key> {
    pub fn let_go(&mut self) {
        self.drag = None;
    }

    /// There is a new picture, so the program has heard what was typed.
    pub fn seen(&mut self) {
        self.typed = None;
    }
}

impl<'a, Key, Message, R> List<'a, Key, Message, R>
where
    Key: Ord + Clone + 'static,
    R: iced_core::Renderer,
{
    fn did(&self, did: Did<Key>, shell: &mut Shell<'_, Message>) {
        if let Some(message) = self.cells.as_ref().and_then(|cells| (cells.tell)(did)) {
            shell.publish(message);
        }
    }

    /// Goes to a cell, unless one with a wrong text holds the cursor.
    pub(super) fn go_to_cell(
        &self,
        key: Key,
        column: usize,
        extend: bool,
        shell: &mut Shell<'_, Message>,
    ) {
        if self.renamed.as_ref().is_some_and(|one| one.is_wrong) {
            return;
        }
        let extend = extend && self.several;
        self.did(
            Did::Go {
                key,
                column,
                extend,
            },
            shell,
        );
    }

    fn column_under(&self, places: &Places, at: Point) -> Option<usize> {
        let x = at.x - places.rows.x - self.look.sides;
        self.cells.as_ref()?.column_at(x)
    }

    /// Whether this cell is one of those that are chosen.
    fn is_in_area(&self, row: usize, column: usize) -> bool {
        let area = self.cells.as_ref().and_then(|cells| cells.area.as_ref());
        area.is_some_and(|(rows, columns)| rows.contains(&row) && columns.contains(&column))
    }

    /// A press on a row that has cells.
    pub(super) fn cell_pressed(
        &self,
        state: &mut State<Key>,
        button: Button,
        at: Point,
        (row, key): (usize, Key),
        places: &Places,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(column) = self.column_under(places, at) else {
            return;
        };
        let before = state.click.take().filter(|(_, other)| *other == key);
        match button {
            Button::Left => {
                let click = Click::new(at, button, before.map(|(click, _)| click));
                state.click = Some((click, key.clone()));
                let shift = state.modifiers.shift();
                if click.is_double && !shift {
                    let typed = None;
                    self.did(Did::Edit { key, column, typed }, shell);
                } else if self.renamed.as_ref().is_some_and(|one| one.is_wrong) {
                    // It leads nowhere, so it is no half of a double click either.
                    state.click = None;
                } else {
                    state.cells.drag = self.several.then(|| (key.clone(), column));
                    self.go_to_cell(key, column, shift, shell);
                }
            }
            Button::Right => {
                if !self.is_in_area(row, column) {
                    self.go_to_cell(key.clone(), column, false, shell);
                }
                self.tell(Event::Menu { key, at }, shell);
            }
            _ => return,
        }
        shell.capture_event();
    }

    /// The pointer goes on with the button down, also outside of the list.
    pub(super) fn cell_dragged(
        &self,
        state: &mut State<Key>,
        at: Point,
        places: &Places,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(last) = &state.cells.drag else {
            return;
        };
        let rows = places.rows;
        // Beyond the edge it is the next row, which the list then scrolls to.
        let step = |row: Option<usize>, by: isize| row.and_then(|row| row.checked_add_signed(by));
        let inside = |y| self.row_at(places, Point::new(rows.x + rows.width / 2.0, y));
        let row = if at.y < rows.y {
            step(inside(rows.y + 1.0), -1)
        } else if at.y >= rows.y + rows.height {
            step(inside(rows.y + rows.height - 1.0), 1)
        } else {
            inside(at.y)
        };
        let to = row.and_then(|row| self.keys.get(row));
        let to = to.zip(self.column_under(places, at));
        if let Some((key, column)) = to.filter(|to| to != last) {
            state.cells.drag = Some((key.clone(), column));
            self.go_to_cell(key, column, true, shell);
        }
    }

    /// A key in a list that has cells. `None` leaves it to the list.
    pub(super) fn cell_key(
        &self,
        state: &mut State<Key>,
        (key, modifiers, text): (&Pressed, Modifiers, Option<&str>),
        places: &Places,
        with: &mut With<'_, '_, Message, R>,
    ) -> Option<bool> {
        let cells = self.cells.as_ref()?;
        let (ctrl, shift) = (modifiers.command(), modifiers.shift());
        if modifiers.alt() || (modifiers.logo() && !ctrl) {
            return Some(false);
        }
        let is = |named| *key == Pressed::Named(named);
        if is(Named::ContextMenu) || (is(Named::F10) && shift) {
            return None;
        }
        let cursor = self.chosen.cursor();
        let row = cursor.and_then(|key| self.keys.find(key));
        // What a filter hides is not changed unseen.
        let place = row.zip(cells.cursor);
        if let (Some(_), Some(row)) = (place, cursor) {
            let (row, column) = (row.clone(), cells.cursor.unwrap_or_default());
            if (is(Named::Enter) && !ctrl && !shift) || (is(Named::F2) && modifiers.is_empty()) {
                // After a letter in the same moment the field is on its way.
                if state.cells.typed.is_none() {
                    let (key, typed) = (row, None);
                    self.did(Did::Edit { key, column, typed }, with.shell);
                }
                return Some(true);
            }
            if (is(Named::Delete) || is(Named::Backspace)) && modifiers.is_empty() {
                match &mut state.cells.typed {
                    Some(typed) => {
                        let _ = typed.pop();
                    }
                    None => self.did(Did::Clear, with.shell),
                }
                return Some(true);
            }
            if ctrl && let Pressed::Character(letter) = key.as_ref() {
                return Some(self.cell_command(letter, shift, with));
            }
            // Tab and Escape have a text, too.
            let is_word = |text: &&str| !text.is_empty() && !text.chars().any(char::is_control);
            if let Some(text) = text.filter(|text| !ctrl && is_word(text)) {
                // The second letter may come before the program has heard of the first.
                let typed = state.cells.typed.get_or_insert_default();
                typed.push_str(text);
                let typed = Some(typed.clone());
                let key = row;
                self.did(Did::Edit { key, column, typed }, with.shell);
                with.shell.request_redraw();
                return Some(true);
            }
        }
        let (last, end) = (
            self.keys.len().checked_sub(1)?,
            cells.places.len().checked_sub(1)?,
        );
        let Pressed::Named(named) = key else {
            return Some(false);
        };
        if let Some((_, level)) = &self.tree
            && let Some((row, 0)) = place
            && !ctrl
            && !shift
        {
            let Level { depth, open } = level(row);
            match (named, open) {
                (Named::ArrowRight, Some(false)) => {
                    self.turn(row, true, with.shell);
                    return Some(true);
                }
                (Named::ArrowLeft, Some(true)) => {
                    self.turn(row, false, with.shell);
                    return Some(true);
                }
                (Named::ArrowLeft, _) => {
                    let above = (0..row).rev().find(|row| level(*row).depth < depth);
                    if let Some(key) = above.and_then(|row| self.keys.get(row)) {
                        self.go_to_cell(key, 0, false, with.shell);
                    }
                    return Some(true);
                }
                _ => {}
            }
        }
        let to = match (named, place) {
            (Named::Home, _) if ctrl => (0, 0),
            (Named::End, _) if ctrl => (last, end),
            (Named::Home | Named::ArrowLeft | Named::ArrowRight, None) => (row.unwrap_or(0), 0),
            (Named::End, None) => (row.unwrap_or(0), end),
            (Named::Home, Some((row, _))) => (row, 0),
            (Named::End, Some((row, _))) => (row, end),
            (Named::ArrowLeft, Some((row, _))) if ctrl => (row, 0),
            (Named::ArrowRight, Some((row, _))) if ctrl => (row, end),
            (Named::ArrowLeft, Some((row, column))) => (row, column.saturating_sub(1)),
            (Named::ArrowRight, Some((row, column))) => (row, (column + 1).min(end)),
            (Named::ArrowUp, Some((_, column))) if ctrl => (0, column),
            (Named::ArrowDown, Some((_, column))) if ctrl => (last, column),
            _ => {
                let page = places.extent.page;
                let to = leads(key, row, self.keys.len(), &self.plan(), page);
                let Some(to) = to else {
                    return Some(false);
                };
                (to, cells.cursor.unwrap_or(0))
            }
        };
        let key = self.keys.get(to.0)?;
        if cursor == Some(&key) {
            // It is there already, but may be out of sight.
            state.followed = None;
            if let Some(across) = &self.across {
                across.show(to.1);
            }
            with.shell.invalidate_layout();
            with.shell.request_redraw();
        }
        self.go_to_cell(key, to.1, shift, with.shell);
        Some(true)
    }

    fn cell_command(&self, letter: &str, shift: bool, with: &mut With<'_, '_, Message, R>) -> bool {
        let kind = clipboard::Kind::Standard;
        match letter {
            _ if shift => return false,
            "a" | "A" if self.several => self.did(Did::All, with.shell),
            "c" | "C" | "x" | "X" => {
                let copied = self.cells.as_ref().and_then(|cells| (cells.copied)());
                let Some(copied) = copied else {
                    return false;
                };
                with.clipboard.write(kind, copied);
                if matches!(letter, "x" | "X") {
                    self.did(Did::Clear, with.shell);
                }
            }
            "v" | "V" => {
                if let Some(text) = with.clipboard.read(kind).filter(|text| !text.is_empty()) {
                    self.did(Did::Paste(text), with.shell);
                }
            }
            _ => return false,
        }
        true
    }

    /// The grounds of the cells that are chosen, or the edges, which stand above what is in them.
    pub(super) fn draw_cells(
        &self,
        renderer: &mut R,
        theme: &Theme,
        (row, is_cursor, focused): (usize, bool, bool),
        (at, seen): (Rectangle, Rectangle),
        edges: bool,
    ) {
        let Some(cells) = &self.cells else {
            return;
        };
        for column in 0..cells.places.len() {
            let status = cells.status(row, column, is_cursor, focused);
            if !status.cursor && !status.chosen {
                continue;
            }
            let style = cells.look.paint.style(theme, status);
            let across = self.across.as_ref();
            let window = across.filter(|across| across.is_loose(column));
            let window = window.map(|across| across.window_in(at.x, at));
            let mut bounds = cells.cell(column, at);
            if let Some(window) = &window {
                let Some(seen) = bounds.intersection(window) else {
                    continue;
                };
                if !edges {
                    bounds = seen;
                }
            }
            let quad = renderer::Quad {
                bounds,
                border: style.border,
                ..renderer::Quad::default()
            };
            if edges && style.border.width > 0.0 {
                let none = iced_core::Color::TRANSPARENT;
                match window.and_then(|window| window.intersection(&seen)) {
                    // Also above the cells that are cut off, which have a layer of their own.
                    Some(window) => {
                        renderer.with_layer(window, |renderer| renderer.fill_quad(quad, none));
                    }
                    None => renderer.fill_quad(quad, none),
                }
            } else if !edges && let Some(ground) = style.ground {
                let border = iced_core::Border {
                    width: 0.0,
                    ..style.border
                };
                renderer.fill_quad(renderer::Quad { border, ..quad }, ground);
            }
        }
    }
}
