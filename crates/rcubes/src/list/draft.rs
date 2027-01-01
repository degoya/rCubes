//! A row between the others that does not exist yet, see [`Draft`](crate::tree::Draft). It has a number
//! in the list but no key, so nothing can choose, move or open it. The program does not know that number: what
//! it hears and is asked for counts only its own rows.

use std::borrow::Cow;
use std::rc::Rc;

use iced_core::widget::Operation;
use iced_core::{Padding, Rectangle, Shell};

use super::hand::{Slot, State};
use super::{Group, List, Naming, Sight, Ways};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::tree::Level;

/// What a list has of it.
pub(crate) struct Drafted<'a, Message, R> {
    pub label: String,
    pub level: Level,
    /// The row with the field over it.
    pub build: Box<dyn Fn() -> Element<'a, Message, R> + 'a>,
    pub gone: Rc<dyn Fn(Naming) -> Message + 'a>,
}

impl<Message, R> Drafted<'_, Message, R> {
    /// Says where it stands: its number of so many. Its field says the rest itself.
    pub(super) fn report(
        &self,
        operation: &mut dyn Operation,
        (at, count): (Option<usize>, usize),
        bounds: Rectangle,
    ) {
        let mut info = Info::new(Role::Row, self.label.clone());
        info.state.level = Some(self.level.depth + 1);
        info.state.position = at.map(|at| (at + 1, count));
        access::report(operation, None, bounds, &info, false);
    }
}

/// What a list remembers of it: the row that it is in, and whether the program knows that it is out of
/// sight.
pub(super) type Remembered<Key> = Option<(Option<Key>, bool)>;

impl<'a, Key: 'a, Message: 'a, R: 'a> List<'a, Key, Message, R> {
    /// Puts it before the row of this number, in a tree without groups.
    pub(crate) fn insert(self, at: usize, draft: Drafted<'a, Message, R>) -> Self {
        let mut keys = self.keys;
        let at = at.min(keys.len());
        // The number that the program has for a row, or for the end of some.
        let own = move |row: usize| row - usize::from(row > at);
        let theirs = Rc::clone(&keys.key);
        keys.key = Rc::new(move |row| theirs(own(row)));
        keys.search = keys.search.map(|search| {
            let find = move |key: &Key| search(key).map(|row| row + usize::from(row >= at));
            Rc::new(find) as Rc<_>
        });
        keys.len += 1;
        keys.draft = Some(at);
        let depth = draft.level;
        let tree = self.tree.map(|(shape, level)| {
            let level = move |row| if row == at { depth } else { level(own(row)) };
            (shape, Rc::new(level) as Rc<dyn Fn(usize) -> Level + 'a>)
        });
        let (name, row) = (self.name, self.row);
        let words = draft.label.clone();
        let name = move |row| {
            if row == at {
                words.clone()
            } else {
                name(own(row))
            }
        };
        let swipes = self.ways.swipes.clone();
        let (row_style, row_edge, on_sight) = (self.row_style, self.row_edge, self.on_sight);
        Self {
            groups: Cow::Owned(vec![Group {
                start: 0,
                len: keys.len,
            }]),
            keys,
            tree,
            name: Box::new(name),
            row: Box::new(move |at| row(own(at))),
            heights: self.heights.map(|heights| heights.with_row(at)),
            row_style: row_style.map(|style| {
                Rc::new(move |row, status, look| style(own(row), status, look)) as Rc<_>
            }),
            row_edge: row_edge.map(|edge| {
                // The program has no such row.
                let edge = move |row| {
                    if row == at {
                        Padding::ZERO
                    } else {
                        edge(own(row))
                    }
                };
                Rc::new(edge) as Rc<_>
            }),
            on_sight: on_sight.map(|on_sight| {
                let tell = move |sight: Sight| {
                    let rows = own(sight.rows.start)..own(sight.rows.end);
                    on_sight(Sight { rows, ..sight })
                };
                Box::new(tell) as Box<_>
            }),
            draft: Some(draft),
            ways: Ways {
                swipes: swipes.map(|swipes| {
                    let swipe = move |row, side| swipes(own(row), side);
                    Rc::new(swipe) as Rc<_>
                }),
                ..self.ways
            },
            ..self
        }
    }
}

impl<Key, Message, R> List<'_, Key, Message, R>
where
    Key: Ord + Clone + 'static,
    R: iced_core::Renderer,
{
    /// What stands at a number.
    pub(super) fn slot(&self, row: usize) -> Option<Slot<Key>> {
        if self.keys.draft == Some(row) {
            return Some(Slot::Draft(self.draft_parent()));
        }
        Some(Slot::Row(row, self.keys.get(row)?))
    }

    /// The row that it is in. Another one means another field.
    fn draft_parent(&self) -> Option<Key> {
        let (at, (_, level)) = self.keys.draft.zip(self.tree.as_ref())?;
        let depth = level(at).depth;
        let parent = (0..at).rfind(|row| level(*row).depth < depth);
        parent.and_then(|row| self.keys.get(row))
    }

    /// Its number when it has just come, so that it has to be in sight.
    pub(super) fn draft_begun(&self, state: &mut State<Key>) -> Option<usize> {
        let Some(at) = self.keys.draft else {
            state.drafts = None;
            return None;
        };
        let parent = self.draft_parent();
        if state.drafts.as_ref().is_some_and(|(is, _)| *is == parent) {
            return None;
        }
        state.drafts = Some((parent, false));
        Some(at)
    }

    /// Says once that the field is out of sight.
    pub(super) fn tell_draft_gone(&self, state: &mut State<Key>, shell: &mut Shell<'_, Message>) {
        let Some((draft, (_, is_told))) = self.draft.as_ref().zip(state.drafts.as_mut()) else {
            return;
        };
        let is_gone = !state
            .slots
            .iter()
            .any(|slot| matches!(slot, Slot::Draft(_)));
        if is_gone && !*is_told {
            shell.publish((draft.gone)(Naming::Gone));
        }
        *is_told = is_gone;
    }

    /// The row that a key leads to when this one is none: the next one in the same direction, if there
    /// is any.
    pub(super) fn past_draft(&self, row: usize, from: Option<usize>) -> usize {
        if self.keys.draft != Some(row) {
            return row;
        }
        let up = from.is_some_and(|from| from > row) || row + 1 >= self.keys.len();
        if up && row > 0 { row - 1 } else { row + 1 }
    }
}
