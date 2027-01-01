//! Undo for a whole program: what was done, step by step, with a name for each.
//!
//! The program keeps a [`History`] beside its data. It adds a step for each change and takes it back
//! itself, because only it knows how. So a step can be anything:
//!
//! - **What was changed**, such as "row 3 was taken out, and this was in it". That is small, and it is the
//!   only way for changes outside of the window, such as a file with another name.
//! - **The data as they were before**, for data that are small. [`undo`](History::undo) and
//!   [`redo`](History::redo) lend the step, so the program changes the two for each other with
//!   [`std::mem::swap`], and the step is right for the other way.
//!
//! ```
//! use rcubes::undo::History;
//!
//! enum Step {
//!     Removed(usize, String),
//! }
//!
//! let mut rows = vec!["Milk".to_owned(), "Bread".to_owned()];
//! let mut history = History::default();
//!
//! history.add("delete", Step::Removed(0, rows.remove(0)));
//! assert_eq!(history.undo_label("Undo", |name| format!("Undo {name}")), "Undo delete");
//!
//! if let Some(Step::Removed(at, row)) = history.undo() {
//!     rows.insert(*at, row.clone());
//! }
//! assert_eq!(rows, ["Milk", "Bread"]);
//! assert!(!history.is_changed(), "as it was in the beginning");
//!
//! if let Some(Step::Removed(at, _)) = history.redo() {
//!     rows.remove(*at);
//! }
//! assert_eq!(rows, ["Bread"]);
//! ```
//!
//! It draws nothing and runs nothing. For its menu, button and keys see [`command`](crate::command).

use std::collections::VecDeque;

/// So many steps are kept when nobody says otherwise.
const STEPS: usize = 1_000;

/// How many bytes a step has.
type Size<Step> = fn(&Step) -> usize;

/// How the data were at one time. See [`History::point`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point(u64);

#[derive(Debug, Clone)]
struct Entry<Step> {
    name: String,
    step: Step,
    /// How the data are on its other side.
    beyond: Point,
}

/// The steps that can be taken back and done again.
#[derive(Debug, Clone)]
pub struct History<Step> {
    done: VecDeque<Entry<Step>>,
    undone: Vec<Entry<Step>>,
    /// The last step may still take in another one.
    open: bool,
    /// Every state of the data that somebody can come back to or save has a number of its own, which never
    /// comes again. So a saved one that was dropped is never taken for another one.
    now: Point,
    last: u64,
    saved: Point,
    steps: usize,
    bytes: Option<(usize, Size<Step>)>,
}

impl<Step> Default for History<Step> {
    fn default() -> Self {
        Self {
            done: VecDeque::new(),
            undone: Vec::new(),
            open: false,
            now: Point(0),
            last: 0,
            saved: Point(0),
            steps: STEPS,
            bytes: None,
        }
    }
}

impl<Step> History<Step> {
    /// Nothing was done yet, and what is there counts as saved. It keeps 1,000 steps.
    pub fn new() -> Self {
        Self::default()
    }

    /// Keeps so many steps. The oldest go first, and the newest one always stays.
    #[must_use]
    pub fn steps(mut self, most: usize) -> Self {
        self.steps = most;
        self
    }

    /// Keeps steps of so many bytes together. `size` says how many one has, with what it holds elsewhere,
    /// such as the length of a text. The oldest go first; the newest one always stays, however large it
    /// is.
    #[must_use]
    pub fn bytes(mut self, most: usize, size: fn(&Step) -> usize) -> Self {
        self.bytes = Some((most, size));
        self
    }

    /// Something was done. What was undone before cannot be done again after that. The name is for a
    /// person, in the language of the program.
    pub fn add(&mut self, name: impl Into<String>, step: Step) {
        self.undone.clear();
        self.last += 1;
        let beyond = std::mem::replace(&mut self.now, Point(self.last));
        self.done.push_back(Entry {
            name: name.into(),
            step,
            beyond,
        });
        self.open = true;
        self.trim();
    }

    /// The same for something that may belong to the last step, such as each letter of a word or each place
    /// of a slider that is dragged. `merge` puts the new step into the last one, or gives it back with
    /// `Err` when it does not belong there. Both are one step then, with the new name.
    ///
    /// Nothing goes into a step after [`close`](Self::close), a [`point`](Self::point) or an undo.
    pub fn join(
        &mut self,
        name: impl Into<String>,
        step: Step,
        merge: impl FnOnce(&mut Step, Step) -> Result<(), Step>,
    ) {
        let last = self.done.back_mut().filter(|_| self.open);
        let step = match last {
            Some(last) => match merge(&mut last.step, step) {
                Ok(()) => {
                    last.name = name.into();
                    self.trim();
                    return;
                }
                Err(step) => step,
            },
            None => step,
        };
        self.add(name, step);
    }

    /// Nothing more goes into the last step, such as when the slider is let go.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// The step to take back. The program does so at once; if it cannot, it calls [`redo`](Self::redo) and
    /// does nothing, and the step can be taken back again.
    pub fn undo(&mut self) -> Option<&mut Step> {
        let mut entry = self.done.pop_back()?;
        std::mem::swap(&mut entry.beyond, &mut self.now);
        self.open = false;
        self.undone.push(entry);
        self.undone.last_mut().map(|entry| &mut entry.step)
    }

    /// The step to do again. If the program cannot, it calls [`undo`](Self::undo) and does nothing.
    pub fn redo(&mut self) -> Option<&mut Step> {
        let mut entry = self.undone.pop()?;
        std::mem::swap(&mut entry.beyond, &mut self.now);
        self.open = false;
        self.done.push_back(entry);
        self.done.back_mut().map(|entry| &mut entry.step)
    }

    /// Whether there is something to take back.
    pub fn can_undo(&self) -> bool {
        !self.done.is_empty()
    }

    /// Whether there is something to do again.
    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }

    /// The step that [`undo`](Self::undo) would give, only to look at, such as for a program that names its
    /// steps anew when somebody chooses another language.
    pub fn next_undo(&self) -> Option<&Step> {
        self.done.back().map(|entry| &entry.step)
    }

    /// The step that [`redo`](Self::redo) would give, only to look at.
    pub fn next_redo(&self) -> Option<&Step> {
        self.undone.last().map(|entry| &entry.step)
    }

    /// The names of what can be taken back, the next one first.
    pub fn undo_names(&self) -> impl Iterator<Item = &str> {
        self.done.iter().rev().map(|entry| entry.name.as_str())
    }

    /// The names of what can be done again, the next one first.
    pub fn redo_names(&self) -> impl Iterator<Item = &str> {
        self.undone.iter().rev().map(|entry| entry.name.as_str())
    }

    /// "Undo delete": what `with` makes of the name of the next step, or `plain` without one.
    pub fn undo_label(&self, plain: &str, with: impl FnOnce(&str) -> String) -> String {
        self.undo_names()
            .next()
            .map_or_else(|| plain.to_owned(), with)
    }

    /// "Redo delete", in the same way.
    pub fn redo_label(&self, plain: &str, with: impl FnOnce(&str) -> String) -> String {
        self.redo_names()
            .next()
            .map_or_else(|| plain.to_owned(), with)
    }

    /// How the data are now, for a program that saves them beside its other work: it takes the point when
    /// it begins, and gives it to [`saved`](Self::saved) when the file is written. The last step is
    /// [closed](Self::close), so that undo leads back here.
    #[must_use]
    pub fn point(&mut self) -> Point {
        self.close();
        self.now
    }

    /// The data are saved as they were at this [`point`](Self::point) of the same history.
    pub fn saved(&mut self, at: Point) {
        self.saved = at;
    }

    /// The data are saved as they are now.
    pub fn mark_saved(&mut self) {
        self.saved = self.point();
    }

    /// Whether the data are others than the saved ones. It is right after undo and redo, too, and when the
    /// saved ones cannot be reached any more.
    pub fn is_changed(&self) -> bool {
        self.now != self.saved
    }

    /// Forgets all steps, such as after something that cannot be taken back. Whether the data are saved
    /// stays as it is. When that something has changed them, [`add`](Self::add) comes first.
    pub fn clear(&mut self) {
        self.done.clear();
        self.undone.clear();
        self.open = false;
    }

    /// Goes from the newest step backwards, so that nothing has to be subtracted.
    fn trim(&mut self) {
        let mut bytes = 0_usize;
        let mut fits = |entry: &Entry<Step>| {
            let Some((most, size)) = self.bytes else {
                return true;
            };
            let own = size(&entry.step).saturating_add(entry.name.len());
            bytes = bytes.saturating_add(own);
            bytes <= most
        };
        let steps = self.done.iter().rev().take(self.steps.max(1));
        let kept = steps.enumerate();
        let kept = kept
            .take_while(|(at, entry)| fits(entry) || *at == 0)
            .count();
        self.done.drain(..self.done.len() - kept);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program whose data are a text, and whose steps are the letters that came.
    #[derive(Default)]
    struct Text {
        text: String,
        history: History<String>,
    }

    impl Text {
        fn write(&mut self, more: &str) {
            self.text.push_str(more);
            self.history.add(format!("write {more}"), more.to_owned());
        }

        fn write_on(&mut self, more: &str) {
            self.text.push_str(more);
            let merge = |last: &mut String, more: String| {
                if more == " " {
                    return Err(more);
                }
                last.push_str(&more);
                Ok(())
            };
            let name = format!("write on {more}");
            self.history.join(name, more.to_owned(), merge);
        }

        fn undo(&mut self) -> &str {
            if let Some(step) = self.history.undo() {
                self.text.truncate(self.text.len() - step.len());
            }
            &self.text
        }

        fn redo(&mut self) -> &str {
            if let Some(step) = self.history.redo() {
                self.text.push_str(step);
            }
            &self.text
        }

        fn is_changed(&self) -> bool {
            self.history.is_changed()
        }
    }

    #[test]
    fn steps_go_back_and_forth() {
        let mut one = Text::default();
        assert!(!one.history.can_undo() && !one.history.can_redo());
        assert_eq!(one.undo(), "");
        one.write("a");
        one.write("b");
        assert_eq!(one.undo(), "a");
        assert_eq!(one.undo(), "");
        assert!(!one.history.can_undo() && one.history.can_redo());
        assert_eq!(one.redo(), "a");
        assert_eq!(one.redo(), "ab");
        assert_eq!(one.redo(), "ab");
        one.undo();
        one.write("c");
        assert!(!one.history.can_redo(), "another way on");
        assert_eq!(one.undo(), "a");
    }

    #[test]
    fn each_step_has_its_name() {
        let mut one = Text::default();
        let label = |one: &Text| {
            let undo = one
                .history
                .undo_label("Undo", |name| format!("Undo {name}"));
            let redo = one
                .history
                .redo_label("Redo", |name| format!("Redo {name}"));
            (undo, redo)
        };
        assert_eq!(label(&one), ("Undo".into(), "Redo".into()));
        for more in ["a", "b", "c", "d"] {
            one.write(more);
        }
        one.undo();
        one.undo();
        assert_eq!(label(&one), ("Undo write b".into(), "Redo write c".into()));
        let names: Vec<_> = one.history.undo_names().collect();
        assert_eq!(names, ["write b", "write a"]);
        let next = (one.history.next_undo(), one.history.next_redo());
        assert_eq!(next, (Some(&"b".to_owned()), Some(&"c".to_owned())));
        let names: Vec<_> = one.history.redo_names().collect();
        assert_eq!(names, ["write c", "write d"]);
    }

    #[test]
    fn what_belongs_together_is_one_step() {
        let mut one = Text::default();
        one.write_on("a");
        one.write_on("b");
        let names: Vec<_> = one.history.undo_names().collect();
        assert_eq!(names, ["write on b"], "the last name");
        one.write_on(" ");
        one.write_on("c");
        one.history.close();
        one.write_on("d");
        assert_eq!(one.undo(), "ab c");
        assert_eq!(one.undo(), "ab");
        // Nothing goes into a step that somebody has come back to.
        one.write_on("e");
        assert_eq!(one.undo(), "ab");
        assert_eq!(one.undo(), "");
        assert_eq!(one.redo(), "ab");
        one.write_on("f");
        assert_eq!(one.undo(), "ab");
    }

    #[test]
    fn it_knows_what_was_saved() {
        let mut one = Text::default();
        assert!(!one.is_changed());
        one.write_on("a");
        assert!(one.is_changed());
        one.history.mark_saved();
        assert!(!one.is_changed());
        one.write_on("b");
        assert!(one.is_changed());
        assert_eq!(one.undo(), "a", "back to what was saved, not over it");
        assert!(!one.is_changed());
        one.undo();
        assert!(one.is_changed());
        one.redo();
        assert!(!one.is_changed());
        one.redo();
        assert!(one.is_changed());
    }

    #[test]
    fn what_was_saved_and_dropped_never_comes_back() {
        let mut one = Text::default();
        one.write("a");
        one.write("b");
        one.history.mark_saved();
        one.undo();
        one.write("c");
        assert!(one.is_changed(), "as many steps, but another text");
        one.undo();
        assert!(one.is_changed());
        one.redo();
        assert!(one.is_changed());

        let mut one = Text {
            history: History::new().steps(2),
            ..Text::default()
        };
        for more in ["a", "b", "c"] {
            one.write(more);
        }
        assert_eq!(one.undo(), "ab");
        assert_eq!(one.undo(), "a");
        assert_eq!(one.undo(), "a", "the first step is cut off");
        assert!(one.is_changed(), "the empty text was the saved one");
    }

    #[test]
    fn a_program_may_go_on_while_it_saves() {
        let mut one = Text::default();
        one.write_on("a");
        let begun = one.history.point();
        one.write_on("b");
        one.history.saved(begun);
        assert!(one.is_changed());
        assert_eq!(one.undo(), "a");
        assert!(!one.is_changed());
    }

    #[test]
    fn it_does_not_grow_for_ever() {
        let count = |one: &Text| one.history.undo_names().count();
        let mut one = Text::default();
        for _ in 0..STEPS + 10 {
            one.write("a");
        }
        assert_eq!(count(&one), STEPS);

        // Each has as many bytes in its name again, and 6 more.
        let history = History::new().bytes(100, String::len);
        let mut one = Text {
            history,
            ..Text::default()
        };
        for _ in 0..10 {
            one.write("0123456789");
        }
        assert_eq!(count(&one), 3);
        one.write(&"x".repeat(200));
        assert_eq!(count(&one), 1, "the newest one stays");
        one.history.close();
        one.write("a");
        assert_eq!(count(&one), 1);
        one.write("b");
        assert_eq!(count(&one), 2);
        // One that grows pushes others out, too.
        for _ in 0..12 {
            one.write_on("0123456789");
        }
        assert_eq!(count(&one), 1);

        // A program may call a step as large as can be, and a small one goes with it as well.
        let size = |step: &String| if step == "a" { usize::MAX } else { 1 };
        let mut one = Text {
            history: History::new().bytes(100, size),
            ..Text::default()
        };
        for (more, left) in [("a", 1), ("a", 1), ("b", 1), ("b", 2), ("a", 1)] {
            one.write(more);
            assert_eq!(count(&one), left, "after {more}");
        }

        let mut one = Text {
            history: History::new().steps(0),
            ..Text::default()
        };
        one.write("a");
        assert_eq!(count(&one), 1);
    }

    #[test]
    fn a_step_can_be_the_data_as_they_were() {
        let mut data = 1;
        let mut history = History::new();
        for next in [2, 3] {
            history.add("change", std::mem::replace(&mut data, next));
        }
        // Of two that belong together the first one knows how it was.
        history.join("change", std::mem::replace(&mut data, 4), |_, _| Ok(()));
        let mut turn = |history: &mut History<i32>, back| {
            let step = if back { history.undo() } else { history.redo() };
            if let Some(step) = step {
                std::mem::swap(step, &mut data);
            }
            data
        };
        assert_eq!(turn(&mut history, true), 2);
        assert_eq!(turn(&mut history, true), 1);
        assert_eq!(turn(&mut history, false), 2);
        assert_eq!(turn(&mut history, false), 4);
        assert_eq!(turn(&mut history, true), 2);
    }

    #[test]
    fn a_step_that_fails_can_be_tried_again() {
        let mut one = Text::default();
        one.write("a");
        one.history.mark_saved();
        assert!(one.history.undo().is_some());
        // It did not work.
        one.history.redo();
        assert!(!one.is_changed());
        assert_eq!(one.undo(), "");
    }

    #[test]
    fn to_forget_the_steps_saves_nothing() {
        let mut one = Text::default();
        one.write("a");
        one.history.clear();
        assert!(one.is_changed() && !one.history.can_undo());
        one.write_on("b");
        one.history.mark_saved();
        one.undo();
        one.history.clear();
        assert!(one.is_changed() && !one.history.can_redo());
        one.write("c");
        assert!(one.is_changed());
    }
}
