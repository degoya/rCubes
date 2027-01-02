//! A [`Rich`] as plain text: opened as one, switched to and back, and the one gate every action
//! passes there, so no key, no button and no paste makes a format.

use super::doc::Document;
use super::doc::plain::{formatted, plain};
use super::edit::{Editor, Pos, Way};
use super::{Action, Rich};

impl Rich {
    /// `text` to write on as plain text, where a tab stays a tab. The `bool`: it was too long, and its
    /// end is missing.
    #[must_use]
    pub fn from_plain(text: &str) -> (Self, bool) {
        let (doc, cut) = Document::from_plain(text);
        let mut rich = Self::new(doc);
        rich.editor.begin_in(Way {
            plain: true,
            carried: Vec::new(),
        });
        (rich, cut)
    }

    /// Whether it is written as plain text.
    #[must_use]
    pub fn is_plain(&self) -> bool {
        self.editor.is_plain()
    }

    /// Writes it as plain text from now on, or with formats: one operation, which undo takes back whole.
    /// The names of the pictures that the text showed are [carried](Way::carried) then. `false`: there is
    /// no room for it, and nothing changed.
    ///
    /// No [`Action`] makes a format then. What a program does itself with [`edit`](Self::edit) is its own.
    pub fn set_plain(&mut self, on: bool) -> bool {
        if self.is_plain() == on {
            return true;
        }
        self.stop_painting();
        self.edit(|editor| {
            let caret = editor.selection().caret;
            let mut carried = editor.way().carried.clone();
            if !on {
                let doc = Document::new(formatted(editor.document()));
                let old = editor.document().clone();
                // A tab before a place is four blanks now.
                let place = |pos: Pos| {
                    let before = &old.blocks()[pos.block].text()[..pos.offset];
                    Pos::new(pos.block, pos.offset + 3 * before.matches('\t').count())
                };
                let plain = false;
                return editor.rewrite_placed(doc, Way { plain, carried }, place(caret), place);
            }
            let text = plain(editor.document());
            let more = text.pictures.iter().filter(|id| !carried.contains(id));
            let more: Vec<_> = more.cloned().collect();
            carried.extend(more);
            let way = Way {
                plain: true,
                carried,
            };
            let doc = Document::new(text.blocks.clone());
            editor.rewrite_placed(doc, way, text.place(caret), |pos| text.place(pos))
        })
    }

    /// Does `action` at the place that [`Editor::hold`](super::edit::Editor::hold) noted, such as a
    /// paste that had to be made ready first: what was written meanwhile stays behind it, and the caret
    /// with what is being written. `None`: no such place is held, and nothing was done.
    pub fn act_held(&mut self, key: u64, action: Action) -> Option<bool> {
        self.at_held(key, |rich| rich.act(action))
    }

    /// Does `run` with the text as [`edit`](Self::edit) does, at the place that
    /// [`Editor::hold`](super::edit::Editor::hold) noted: that is what is chosen meanwhile. Afterwards the caret
    /// is back with what is being written, as after [`act_held`](Self::act_held). `None`: no such place is held,
    /// and nothing was done.
    pub fn edit_held<T>(&mut self, key: u64, run: impl FnOnce(&mut Editor) -> T) -> Option<T> {
        self.at_held(key, |rich| rich.edit(run))
    }

    fn at_held<T>(&mut self, key: u64, run: impl FnOnce(&mut Self) -> T) -> Option<T> {
        if !self.editor.awaits(key) {
            return None;
        }
        let scrolled = self.scrolled();
        self.editor.begin_held(key);
        let done = run(self);
        // The page stays under the writer's eyes.
        self.scroll_to(scrolled);
        self.edit(Editor::end_held);
        Some(done)
    }

    /// `action` as plain text takes it: itself, or done already, and then whether there was room.
    pub(super) fn in_plain(&mut self, action: Action) -> Result<Action, bool> {
        match action {
            Action::Change(_)
            | Action::SelectSimilar
            | Action::Link(_)
            | Action::ChooseForLink
            | Action::SetPicture { .. }
            | Action::InsertTable { .. }
            | Action::InsertRule
            | Action::Table(_)
            | Action::Widths { .. }
            | Action::Painter
            | Action::Paint => Err(true),
            Action::Put(piece) => Err(self.put_words(&piece)),
            Action::Paste(text) => match super::content::copied(&text) {
                Some(copied) => {
                    self.take_images(&copied);
                    Err(self.put_words(&copied.doc))
                }
                None => Ok(Action::PasteText(text)),
            },
            Action::Picture(image) => {
                let since = self.editor.state();
                let id = image.id().into();
                self.add_image(image);
                self.edit(|editor| editor.carry(since, [id]));
                Err(true)
            }
            other => Ok(other),
        }
    }

    /// The words of `piece` in the place of the selection, its pictures carried: one operation.
    /// Whether there was room.
    fn put_words(&mut self, piece: &Document) -> bool {
        let text = plain(piece);
        let known = text.pictures.into_iter();
        let known: Vec<_> = known.filter(|id| self.image(id).is_some()).collect();
        let words = Document::new(text.blocks);
        self.edit(|editor| {
            let since = editor.state();
            let room = editor.paste(&words);
            if room {
                editor.carry(since, known);
            }
            room
        })
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "rich_plain_tests.rs"]
mod tests;
