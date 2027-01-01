//! Undo and the menu of a field for several lines.
//!
//! The program has the text and changes it only with an `Action`, and none of those says "from here to
//! there". But a click goes to a point. So the place of a step is looked up in a copy of the text that is
//! broken into the same lines, and the same actions are tried out there first. When they do not lead to the
//! right text, all of it is replaced.

use std::sync::Arc;

use iced_core::text::editor::{
    Action, Cursor as Caret, Edit, Editor, LineEnding, Position, Selection,
};
use iced_core::text::highlighter::{Highlighter, PlainText};
use iced_core::text::{LineHeight, Renderer, Wrapping};
use iced_core::widget::Tree;
use iced_core::widget::operation::Focusable;
use iced_core::{
    Clipboard, Event, Font, Layout, Point, Rectangle, Shell, Size, Vector, clipboard, mouse,
    overlay,
};

use super::lines::{Lines, State, editor};
use super::place::Broken;
use crate::input::edit_menu::{Can, Deed, EditMenu, Told, asks, may_paste};
use crate::input::past::{Change, Kind, Past, turns};

/// The whole text, as `Content::text` puts it together, and where each line begins in it.
fn whole<E: Editor>(editor: &E) -> (String, Vec<usize>) {
    let (mut text, mut begins) = (String::new(), Vec::new());
    let last = editor.line_count().saturating_sub(1);
    for at in 0..=last {
        begins.push(text.len());
        let Some(line) = editor.line(at) else { break };
        text.push_str(&line.text);
        if at < last {
            text.push_str(match line.ending {
                LineEnding::None => LineEnding::default().as_str(),
                ending => ending.as_str(),
            });
        }
    }
    (text, begins)
}

/// Where a caret stands, from the corner of the text.
fn point<E: Editor>(copy: &mut E, position: Position) -> Option<Point> {
    copy.move_to(Caret {
        position,
        selection: None,
    });
    match copy.selection() {
        Selection::Caret(at) => Some(at),
        Selection::Range(_) => None,
    }
}

/// Tries out how the caret gets there, or marks something. In the copy nothing is marked before, and
/// afterwards it stands there.
fn way<E: Editor>(copy: &mut E, to: Caret, line: f32) -> Option<Vec<Action>> {
    let from = to.selection.filter(|from| *from != to.position);
    let first = point(copy, from.unwrap_or(to.position))?;
    let last = point(copy, to.position)?;
    // It counts only whole dots, so a narrow letter may need the next one.
    [0.0, 1.0].into_iter().find_map(|more| {
        let middle = Vector::new(more, line / 2.0);
        let mut actions = vec![Action::Click(first + middle)];
        actions.extend(from.map(|_| Action::Drag(last + middle)));
        for action in &actions {
            copy.perform(action.clone());
        }
        let now = copy.cursor();
        (now.position == to.position && now.selection == from).then_some(actions)
    })
}

fn writing(text: &str) -> Action {
    Action::Edit(if text.is_empty() {
        Edit::Delete
    } else {
        Edit::Paste(Arc::new(text.to_owned()))
    })
}

/// What makes one text of another. The copy has the lines of the first one, and so has the program.
fn turning<E: Editor>(mut copy: E, now: &str, to: &str, line: f32) -> Vec<Action> {
    let all = vec![Action::SelectAll, writing(to)];
    let (text, begins) = whole(&copy);
    if text != now {
        return all;
    }
    let change = Change::between(now, to);
    let place = |byte: usize| {
        let line = begins.partition_point(|begin| *begin <= byte).max(1) - 1;
        Position {
            line,
            column: byte - begins[line],
        }
    };
    let (start, end) = (place(change.at), place(change.at + change.old.len()));
    let there = Caret {
        position: end,
        selection: (start != end).then_some(start),
    };
    if let Some(mut actions) = way(&mut copy, there, line) {
        actions.push(writing(&change.new));
        copy.perform(writing(&change.new));
        // A `\r` that comes back before a `\n` would be a line of its own.
        let is_whole = || !to.contains('\r') || copy.line_count() == E::with_text(to).line_count();
        if whole(&copy).0 == to && is_whole() {
            return actions;
        }
    }
    all
}

fn order(place: Position) -> (usize, usize) {
    (place.line, place.column)
}

/// What is marked, if anything is.
fn marked(caret: Caret) -> Option<(Position, Position)> {
    let from = caret.selection.filter(|from| *from != caret.position)?;
    Some(if order(from) < order(caret.position) {
        (from, caret.position)
    } else {
        (caret.position, from)
    })
}

impl<Message, R: Renderer<Font = Font>> Lines<'_, Message, R> {
    pub(super) fn has_steps(&self, told: &Told) -> bool {
        self.frame.enabled && self.own.undo.or(told.undo).unwrap_or(true)
    }

    pub(super) fn menu<'m>(&'m self, told: &'m Told) -> Option<&'m EditMenu> {
        let menu = self.own.menu.as_ref().or(told.menu.as_ref());
        menu.filter(|_| self.frame.enabled)
    }

    /// The text in the same lines as the program has it.
    fn copy(&self, state: &State, renderer: &R) -> R::Editor {
        let Broken {
            font,
            size,
            line,
            width,
        } = self.frame.broken(state, renderer);
        let text = self.frame.text;
        let mut copy = R::Editor::with_text(&text.text());
        if copy.line_count() != text.line_count() {
            // An empty line between a `\r` and a `\n` is none when both are read as one end.
            let lines: Vec<_> = text.lines().map(|line| line.text).collect();
            copy = R::Editor::with_text(&lines.join("\n"));
        }
        copy.update(
            Size::new(width, f32::INFINITY),
            font,
            size,
            LineHeight::Absolute(line.into()),
            Wrapping::WordOrGlyph,
            &mut PlainText::new(&()),
        );
        copy
    }

    fn send(&self, actions: Vec<Action>, shell: &mut Shell<'_, Message>) {
        if let Some(on_action) = &self.on_action {
            for action in actions {
                shell.publish(on_action(action));
            }
        }
    }

    /// Does an edit of the menu.
    fn edit(&self, state: &mut State, kind: Kind, edit: Edit, shell: &mut Shell<'_, Message>) {
        self.note(state, kind);
        state.typed = true;
        self.send(vec![Action::Edit(edit)], shell);
    }

    /// Something changes the text now.
    pub(super) fn note(&self, state: &mut State, kind: Kind) {
        if self.has_steps(&state.told) {
            let (text, caret) = (self.frame.text, self.frame.text.cursor());
            let alone = marked(caret).is_some();
            state.goes = None;
            state.past.writes(|| text.text(), kind, alone, caret);
        }
    }

    /// Takes the next step back that somebody asked for, once the program has done the last one.
    fn turn(&self, state: &mut State, renderer: &R, shell: &mut Shell<'_, Message>) {
        if state.past.waits() {
            return;
        }
        let text = self.frame.text;
        if let Some(to) = state.goes.take()
            && state.past.next.is_empty()
            && text.cursor() != to
        {
            // Where the caret was. That can be found only now that the program has the text.
            let mut copy = self.copy(state, renderer);
            let there = |place: Position| {
                let line = copy.line(place.line);
                line.is_some_and(|line| line.text.is_char_boundary(place.column))
            };
            if there(to.position)
                && to.selection.is_none_or(there)
                && let Some(way) = way(&mut copy, to, state.line)
            {
                state.typed = true;
                self.send(way, shell);
            }
        }
        while let Some(back) = state.past.next.pop_front() {
            let now = text.text();
            let Some((to, caret)) = state.past.turn(back, &now) else {
                continue;
            };
            let copy = self.copy(state, renderer);
            let actions = turning(copy, &now, &to, state.line);
            state.goes = Some(caret);
            state.typed = true;
            self.send(actions, shell);
            return;
        }
    }

    /// What was chosen in the menu.
    fn act(
        &self,
        state: &mut State,
        deed: Deed,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let kind = clipboard::Kind::Standard;
        match (deed, self.frame.text.selection()) {
            (Deed::Turn(back), _) => {
                state.past.next.push_back(back);
                self.turn(state, renderer, shell);
            }
            (Deed::Copy, Some(marked)) => clipboard.write(kind, marked),
            (Deed::Cut, Some(marked)) => {
                clipboard.write(kind, marked);
                self.edit(state, Kind::Cut, Edit::Delete, shell);
            }
            (Deed::Delete, Some(_)) => self.edit(state, Kind::Cut, Edit::Delete, shell),
            (Deed::Paste, _) => {
                let text = clipboard.read(kind).filter(|text| !text.is_empty());
                if let Some(text) = text {
                    self.edit(state, Kind::Put, Edit::Paste(Arc::new(text)), shell);
                }
            }
            (Deed::All, _) => self.send(vec![Action::SelectAll], shell),
            _ => {}
        }
        shell.request_redraw();
    }

    /// Puts `words` in the place of `typed`, when that stands right before the caret, as one step.
    fn put(
        &self,
        state: &mut State,
        typed: &str,
        words: &str,
        renderer: &R,
        shell: &mut Shell<'_, Message>,
    ) {
        let caret = self.frame.text.cursor();
        let copy = self.copy(state, renderer);
        let (now, begins) = whole(&copy);
        let Position { line, column } = caret.position;
        let Some((head, tail)) = begins
            .get(line)
            .and_then(|begin| now.split_at_checked(begin + column))
        else {
            return;
        };
        let Some(head) = head.strip_suffix(typed).filter(|_| marked(caret).is_none()) else {
            return;
        };
        let to = [head, words, tail].concat();
        let actions = turning(copy, &now, &to, state.line);
        self.note(state, Kind::Put);
        // What is the same before and after stays, so the caret may stand before the end of the words.
        state.goes = Some(Caret {
            position: Position {
                line,
                column: column - typed.len() + words.len(),
            },
            selection: None,
        });
        state.typed = true;
        self.send(actions, shell);
    }

    /// Whether the event is one for undo or for the menu, and the text need not hear of it.
    pub(super) fn takes(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        (layout, cursor, viewport): (Layout<'_>, mouse::Cursor, &Rectangle),
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let focused = editor(tree).is_focused();
        let state = tree.state.downcast_mut::<State>();
        if state.opened.list.closed.swallows(event) {
            shell.capture_event();
            return true;
        }
        if !self.has_steps(&state.told) {
            state.past = Past::default();
        }
        self.turn(state, renderer, shell);
        for deed in std::mem::take(&mut state.deeds) {
            self.act(state, deed, renderer, clipboard, shell);
        }
        if let Some((typed, words)) = state.put.take() {
            self.put(state, &typed, &words, renderer, shell);
        }
        if shell.is_event_captured() {
            return false;
        }
        if focused
            && self.has_steps(&state.told)
            && let Some(back) = turns(event)
        {
            // Also when there is nothing to take back, as in a field for one line.
            shell.capture_event();
            state.past.next.push_back(back);
            self.turn(state, renderer, shell);
            return true;
        }
        let Some(menu) = self.menu(&state.told).cloned() else {
            return false;
        };
        let bounds = layout.bounds();
        let seen = self.frame.seen(bounds, state);
        let text = self.frame.text;
        let mut is_marked = marked(text.cursor()).is_some();
        let right = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
        let is_right = *event == right;
        let place = if is_right {
            let at = cursor.position_over(bounds);
            let Some(at) = at.filter(|at| viewport.contains(*at)) else {
                return false;
            };
            let moved = Vector::new(seen.x, seen.y - state.offset);
            let mut copy = self.copy(state, renderer);
            copy.perform(Action::Click(at - moved));
            let here = order(copy.cursor().position);
            let inside = marked(text.cursor())
                .filter(|(from, to)| (order(*from)..=order(*to)).contains(&here));
            // What is marked under the pointer stays marked.
            if !focused || inside.is_none() {
                is_marked = false;
                self.send(vec![Action::Click(at - moved)], shell);
            }
            Rectangle::new(at, Size::ZERO)
        } else if asks(event) && focused {
            let mut copy = self.copy(state, renderer);
            let at = point(&mut copy, text.cursor().position).unwrap_or(Point::ORIGIN);
            let lowest = (seen.height - state.line).max(0.0);
            let y = (at.y - state.offset).clamp(0.0, lowest);
            let corner = Point::new(seen.x + at.x.min(seen.width), seen.y + y);
            Rectangle::new(corner, Size::new(1.0, state.line))
        } else {
            return false;
        };
        state.past.stands(|| text.text());
        let is_known = !state.past.waits();
        let can = Can {
            steps: self.has_steps(&state.told),
            undo: is_known && state.past.can(true),
            redo: is_known && state.past.can(false),
            marked: is_marked,
            secret: false,
            paste: may_paste(clipboard),
            all: !text.is_empty(),
        };
        let place = place - Vector::new(bounds.x, bounds.y);
        state.opened.open(&menu, &can, place, is_right, shell);
        if is_right && !focused {
            editor(tree).focus();
        }
        true
    }

    /// The open menu. What is chosen waits for the next event, because it needs the clipboard and all of the
    /// state.
    pub(super) fn above<'b>(
        &'b self,
        state: &'b mut State,
        corner: Point,
    ) -> Option<overlay::Element<'b, Message, iced_core::Theme, R>> {
        let State {
            opened,
            told,
            deeds,
            ..
        } = state;
        let menu = self.own.menu.as_ref().or(told.menu.as_ref());
        let run = move |deed, _: &R, _: &mut dyn Clipboard, shell: &mut Shell<'_, Message>| {
            deeds.push(deed);
            shell.request_redraw();
        };
        opened.above(menu, corner, Box::new(run))
    }
}
