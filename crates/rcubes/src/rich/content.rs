//! The text somebody writes, with all that belongs to it: what a program keeps and hands to the
//! widget. An action that needs the screen - Up, a click - is worked out here on the layout
//! brought up to date, so actions that arrive together (fast typing, then Up) never use an old
//! one.

use std::{
    cell::{Cell, Ref, RefCell},
    collections::HashSet,
    ops::Range,
    rc::Rc,
    sync::Arc,
};

use iced_core::{Point, Rectangle, Vector, image::Handle};

use super::{
    doc::{Block, Document, Format, Picture, picture::fitted},
    edit::{Case, Change, Editor, LinkSpan, Move, Pos, Selection, TableChange},
    graphemes,
    view::{Line, LinkAt, Look, Vertical, View},
};

/// The widest a picture is when it is put in, in pixels.
const FIRST_WIDTH: u16 = 640;

/// A link as somebody writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// Its words.
    pub text: String,
    /// Where it goes.
    pub target: String,
}

/// A picture the text may show. The program reads the file and gives its pixels; nothing is ever
/// fetched here.
#[derive(Debug, Clone)]
pub struct Image {
    id: Arc<str>,
    size: (u32, u32),
    handle: Handle,
}

impl PartialEq for Image {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.size == other.size
    }
}

impl Image {
    /// The picture the text calls `id`, `width` and `height` pixels large.
    #[must_use]
    pub fn new(id: impl Into<Arc<str>>, (width, height): (u32, u32), handle: Handle) -> Self {
        Self {
            id: id.into(),
            size: (width, height),
            handle,
        }
    }

    /// What the text calls it.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Its own width and height in pixels.
    #[must_use]
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Its pixels.
    #[must_use]
    pub fn handle(&self) -> &Handle {
        &self.handle
    }
}

/// What somebody does to the text, or a program for them.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Action {
    /// Typed text, or what an input method committed.
    Insert(String),
    /// A new paragraph.
    Enter,
    /// A line break within the block (Shift+Enter).
    Break,
    /// Tab: a list item deeper (`back`: less deep); elsewhere four blanks.
    Tab {
        /// Less deep.
        back: bool,
    },
    /// Deletes the selection, or what the move goes over.
    Delete(Move),
    /// Moves the caret; `extend` keeps where choosing began.
    Go {
        /// How far.
        step: Move,
        /// Goes on choosing.
        extend: bool,
    },
    /// The same along the lines of the screen.
    Vertical {
        /// Where to.
        step: Vertical,
        /// Goes on choosing.
        extend: bool,
    },
    /// A click, or a drag when `extend`.
    Point {
        /// Where, seen from the text's corner.
        at: Point,
        /// Goes on choosing.
        extend: bool,
    },
    /// The pointer on a table's upper edge: the column there; `extend`: from the chosen ones to
    /// the one under it.
    Column {
        /// Where, seen from the text's corner.
        at: Point,
        /// Goes on choosing.
        extend: bool,
    },
    /// A double click: the word there.
    Word(Point),
    /// A triple click: the paragraph there.
    Block(Point),
    /// Chooses all of it.
    SelectAll,
    /// What a screen reader chose: from the first to the caret.
    Select(Pos, Pos),
    /// Scrolls so many pixels down.
    Scroll(f32),
    /// A format, a list, a quote.
    Change(Change),
    /// Capitals and small letters of the selection, or of the word here.
    Case(Case),
    /// The next way to write them (Shift+F3).
    NextCase,
    /// The text around that looks as it does here.
    SelectSimilar,
    /// Takes the last step back.
    Undo,
    /// Does it again.
    Redo,
    /// Text without formats.
    PasteText(String),
    /// What was pasted: with its formats when it was copied here, else as text.
    Paste(String),
    /// A document read already, as from HTML or Markdown, in the place of the selection.
    Put(Box<Document>),
    /// A link in the place of the one here or of the selection; `None`: takes it away.
    Link(Option<Link>),
    /// A mention in the place of what was typed, see [`Editor::mention`]. [`Mentions`](crate::float::Mentions)
    /// sends it.
    Mention {
        /// What stands before the caret, with the sign.
        typed: String,
        /// What stands there then.
        words: String,
        /// Who or what is meant, as the program calls it.
        key: String,
    },
    /// Chooses the word a link is meant for.
    ChooseForLink,
    /// A picture in the place of the selection.
    Picture(Image),
    /// The picture here with this alternative text and size.
    SetPicture {
        /// What it shows, in words.
        alt: String,
        /// Its width and height in pixels.
        size: (u16, u16),
    },
    /// A table, the caret in its first cell.
    InsertTable {
        /// How many rows.
        rows: usize,
        /// How many columns.
        columns: usize,
    },
    /// A horizontal line, the caret below it.
    InsertRule,
    /// A change of the table the caret is in; elsewhere nothing.
    Table(TableChange),
    /// Another width for each column of a table, in pixels.
    Widths {
        /// The block the table begins with.
        table: usize,
        /// One for each column.
        widths: Vec<u16>,
    },
    /// The format painter: takes the format here; pressed again gives it to what is chosen
    /// since, or lets it go when nothing else is.
    Painter,
    /// The pointer chose something while the painter is on.
    Paint,
}

/// What was copied here last. A clipboard of iced carries text alone, so the formats stay in the
/// program, and are pasted while the clipboard still holds that text.
pub(super) struct Copied {
    text: String,
    pub doc: Document,
    images: Vec<Image>,
    columns: bool,
}

thread_local! {
    /// A window and its clipboard belong to one thread.
    static LAST: RefCell<Option<Rc<Copied>>> = const { RefCell::new(None) };
}

/// What was copied here last, when `text` is it.
pub(super) fn copied(text: &str) -> Option<Rc<Copied>> {
    let last = LAST.with_borrow(Clone::clone)?;
    // Windows ends its lines with two signs, and some programs add one at the end.
    let plain = |text: &str| text.replace("\r\n", "\n").trim_end_matches('\n').to_owned();
    (plain(&last.text) == plain(text)).then_some(last)
}

fn remember(copied: Option<Copied>) {
    LAST.set(copied.map(Rc::new));
}

/// Those of `images` that `doc` shows, each once.
fn pictures(doc: &Document, images: &[Image]) -> Vec<Image> {
    let mut out = Vec::new();
    for (_, picture) in doc.blocks().iter().flat_map(Block::pictures) {
        if let Some(image) = images.iter().find(|image| image.id == picture.id) {
            add(&mut out, image.clone());
        }
    }
    out
}

/// Adds `image` unless it is there.
fn add(images: &mut Vec<Image>, image: Image) {
    if !images.iter().any(|one| one.id == image.id) {
        images.push(image);
    }
}

/// A text with formats while somebody writes it.
#[derive(Debug, Clone, Default)]
pub struct Rich {
    pub(super) editor: Editor,
    view: RefCell<View>,
    look: RefCell<Option<Look>>,
    /// Its pictures. One that was taken out stays: undo brings it back.
    images: Vec<Image>,
    /// The addresses whose link was taken back: they stay text.
    declined: HashSet<String>,
    /// Addresses stay text.
    linkless: bool,
    /// The format painter is on: the format it took, and where.
    painter: Option<(Format, Selection)>,
    /// Where the text begins in the window, as it was drawn last.
    corner: Cell<Option<Point>>,
    /// The blocks from this number on are not told as changed yet.
    told: u64,
}

impl Rich {
    /// `doc` with the caret at its start.
    #[must_use]
    pub fn new(doc: Document) -> Self {
        Self {
            editor: Editor::new(doc),
            ..Self::default()
        }
    }

    /// Plain text, a paragraph a line. The `bool`: it was too long, and its end is missing.
    #[must_use]
    pub fn from_text(text: &str) -> (Self, bool) {
        let (doc, cut) = Document::from_text(text);
        (Self::new(doc), cut)
    }

    /// Puts `doc` in the place of the text, for one that arrives bit by bit. What is chosen stays so, as far as
    /// the text before its end is still the same. There is nothing to undo after it.
    pub fn renew(&mut self, doc: Document) {
        let doc = if self.is_plain() {
            // It has no format, whatever arrives.
            Document::new(super::doc::plain::plain(&doc).blocks)
        } else {
            doc
        };
        self.editor.renew(doc);
    }

    /// With these pictures to show: one the text names and that is not among them is its words.
    #[must_use]
    pub fn images(mut self, images: impl IntoIterator<Item = Image>) -> Self {
        let own = images.into_iter();
        own.for_each(|image| add(&mut self.images, image));
        self
    }

    /// Where no address becomes a link by itself.
    #[must_use]
    pub fn without_links(mut self) -> Self {
        self.linkless = true;
        self
    }

    /// The text, its caret and its steps.
    #[must_use]
    pub fn editor(&self) -> &Editor {
        &self.editor
    }

    /// The text.
    #[must_use]
    pub fn document(&self) -> &Document {
        self.editor.document()
    }

    /// The pictures the text shows now, each once: what is saved with it.
    #[must_use]
    pub fn shown(&self) -> Vec<Image> {
        pictures(self.document(), &self.images)
    }

    /// The text as it is now counts as saved: it has no changes until the next one, and again
    /// once that is undone.
    pub fn mark_kept(&mut self) {
        self.editor.mark_kept();
    }

    /// The blocks that are others since this was asked last, each by its place now and its
    /// [number](Editor::ids): what is to be looked through again, such as for the spelling. The first time
    /// that is all of them. An answer that comes later finds its block by the number.
    pub fn changed(&mut self) -> Vec<(usize, u64)> {
        let told = std::mem::replace(&mut self.told, self.editor.next_number());
        let blocks = self.editor.ids().iter().copied().enumerate();
        blocks.filter(|(_, number)| *number >= told).collect()
    }

    /// The lines of the block at this place as the screen wraps them, with the place of each letter, in
    /// the text's own size and not scrolled. None before it was drawn, and for a line under a merged cell.
    #[must_use]
    pub fn lines(&self, block: usize) -> Vec<Line> {
        let number = self.editor.ids().get(block);
        let lines = number.and_then(|number| self.view.borrow().lines(block, *number));
        lines.unwrap_or_default()
    }

    /// The blocks in sight, as the text was drawn last. Nothing before that.
    #[must_use]
    pub fn seen(&self) -> Range<usize> {
        self.view.borrow().seen()
    }

    /// Another number each time the lines may stand elsewhere: after a change of the text, of the width or of the
    /// fonts, and not when it only scrolls. So who keeps the [`lines`](Self::lines) knows when to ask again.
    #[must_use]
    pub fn wrapped(&self) -> u64 {
        self.view.borrow().wrapped
    }

    /// The place in the text under a point of the window, or the nearest, as the text was drawn last. The caret
    /// stays where it is. `None` before the first picture. Where the editor stands in something else that
    /// scrolls, that is not counted.
    #[must_use]
    pub fn at(&self, point: Point) -> Option<Pos> {
        let by = point - self.corner.get()?;
        let zoom = self.zoomed();
        let there = Point::new(by.x / zoom, by.y / zoom + self.scrolled());
        Some(self.editor.clamp(self.view.borrow().under(there)))
    }

    /// How far the text is scrolled down, in its own size.
    #[must_use]
    pub fn scrolled(&self) -> f32 {
        self.view.borrow().scroll
    }

    /// How much larger than its own size the text was drawn last: 1 at 100 percent.
    #[must_use]
    pub fn zoomed(&self) -> f32 {
        self.look.borrow().map_or(1.0, |look| look.zoom)
    }

    /// Where the caret would stand at `pos`, in the window, as the text was drawn last: for a card beside a
    /// word. It may lie out of sight. `None` before the first picture. Where the editor stands in something
    /// else that scrolls, that is not counted.
    #[must_use]
    pub fn place(&self, pos: Pos) -> Option<Rectangle> {
        let caret = self.view.borrow().caret(self.editor.clamp(pos));
        self.in_window(caret)
    }

    /// `place` of the text, in its own size and not scrolled, in the window, such as that of a word in one of
    /// the [`lines`](Self::lines).
    #[must_use]
    pub fn in_window(&self, place: Rectangle) -> Option<Rectangle> {
        let corner = self.corner.get()?;
        let seen = place - Vector::new(0.0, self.scrolled());
        Some(seen * self.zoomed() + Vector::new(corner.x, corner.y))
    }

    /// It was drawn with its text beginning at `corner`.
    pub(crate) fn stands_at(&self, corner: Point) {
        self.corner.set(Some(corner));
    }

    /// Takes `image` along, unless it is there.
    pub(super) fn add_image(&mut self, image: Image) {
        add(&mut self.images, image);
    }

    /// Takes the pictures along that what was copied shows.
    pub(super) fn take_images(&mut self, copied: &Copied) {
        let used = pictures(&copied.doc, &copied.images);
        used.into_iter().for_each(|image| self.add_image(image));
    }

    /// The picture the text calls `id`.
    pub(crate) fn image(&self, id: &str) -> Option<&Image> {
        self.images.iter().find(|image| *image.id == *id)
    }

    /// The layout as it was last brought up to date.
    pub(crate) fn view(&self) -> Ref<'_, View> {
        self.view.borrow()
    }

    /// The link under `point` of the text.
    pub(crate) fn link_at(&self, point: Point) -> Option<LinkAt> {
        let blocks = self.document().blocks();
        self.view.borrow().link_at(blocks, point)
    }

    /// How large it was drawn last: in the same colours again until the theme is known.
    pub(crate) fn last_look(&self) -> Option<Look> {
        *self.look.borrow()
    }

    /// Scrolls to `offset` from the top.
    pub(crate) fn scroll_to(&self, offset: f32) {
        self.view.borrow_mut().scroll_to(offset);
    }

    /// Lays out for `look`.
    pub(crate) fn lay_out(&self, look: Look) {
        let first = self.look.replace(Some(look)).is_none();
        let mut view = self.view.borrow_mut();
        view.sync(&self.editor, look);
        if first {
            view.reveal(&self.editor);
        }
    }

    /// What is chosen as text for the clipboard. Its formats are noted beside it, unless `plain`,
    /// and come back with [`Action::Paste`].
    #[must_use]
    pub fn copy(&self, plain: bool) -> Option<String> {
        let doc = self.editor.chosen()?;
        let text = doc.to_text();
        remember((!plain && !self.is_plain()).then(|| Copied {
            text: text.clone(),
            images: pictures(&doc, &self.images),
            columns: self.editor.chosen_cells().is_some(),
            doc,
        }));
        Some(text)
    }

    /// Whether the format painter is on.
    #[must_use]
    pub fn is_painting(&self) -> bool {
        self.painter.is_some()
    }

    /// Lets the format painter go; `false` when it was off.
    pub fn stop_painting(&mut self) -> bool {
        self.painter.take().is_some()
    }

    /// Does `run` with the text and its steps, as to find and to replace; the screen follows.
    pub fn edit<T>(&mut self, run: impl FnOnce(&mut Editor) -> T) -> T {
        let done = run(&mut self.editor);
        let view = self.view.get_mut();
        view.forget();
        if let Some(look) = *self.look.get_mut() {
            view.sync(&self.editor, look);
            view.reveal(&self.editor);
        }
        done
    }

    /// Does `action`. `false`: the document has no room for it, or a link may not go there.
    pub fn act(&mut self, action: Action) -> bool {
        let action = if self.is_plain() {
            match self.in_plain(action) {
                Ok(action) => action,
                Err(done) => return done,
            }
        } else {
            action
        };
        let linkless = self.linkless || self.is_plain();
        let view = self.view.get_mut();
        let look = *self.look.get_mut();
        if let Action::Scroll(by) = action {
            view.scroll_to(view.scroll + by);
            return true;
        }
        let links = link_span(&action, &self.editor);
        let undoes = action == Action::Undo && self.editor.undoes_links();
        let editor = &mut self.editor;
        let mut on_screen = false;
        if let Action::Vertical { .. }
        | Action::Point { .. }
        | Action::Column { .. }
        | Action::Word(_)
        | Action::Block(_) = action
        {
            // Nothing was drawn yet: there is no screen to point at.
            let Some(look) = look else { return true };
            view.sync(editor, look);
            on_screen = true;
        }
        // The caret may be elsewhere, and the page stays under the hand.
        let still = matches!(action, Action::Widths { .. });
        let anchor = editor.selection().anchor;
        let caret = editor.selection().caret;
        let mut room = true;
        match action {
            Action::Insert(text) => room = editor.insert(&text),
            Action::Enter => room = editor.enter(),
            Action::Break => room = editor.insert("\n"),
            Action::Tab { back } if editor.in_cell() => {
                room = editor.next_cell(back).unwrap_or(true);
            }
            Action::Tab { back } if editor.in_list() => {
                editor.change(if back {
                    Change::Outdent
                } else {
                    Change::Indent
                });
            }
            Action::Tab { back: true } => {}
            Action::Tab { back: false } => room = editor.insert("\t"),
            Action::Delete(step) => editor.delete(step),
            Action::Go { step, extend } => editor.go(step, extend),
            // Whole columns: there is nothing above or below them.
            Action::Vertical { step, extend: true } if editor.columns_here().is_some() => {
                match step {
                    Vertical::LineStart => editor.reach_column(0),
                    Vertical::LineEnd => editor.reach_column(usize::MAX),
                    _ => {}
                }
            }
            Action::Column { at, extend } => {
                view.forget();
                view.choose_column(editor, at, extend);
            }
            Action::Point { at, extend: true } if view.draws_columns(editor, at) => {
                view.forget();
                view.choose_column(editor, at, true);
            }
            Action::Vertical { step, extend } => {
                let to = view.vertical(caret, step);
                // Else a long mention over two lines would hold it.
                let to = editor.past_mention(to, to < caret);
                editor.select(if extend { anchor } else { to }, to);
            }
            Action::Point { at, extend } => {
                let picture = view.picture_at(at).filter(|_| !extend);
                let to = view.point(at);
                match picture {
                    // A click on a picture chooses it.
                    Some(at) => choose_picture(editor, at),
                    None => editor.select(if extend { anchor } else { to }, to),
                }
            }
            Action::Word(at) => match view.picture_at(at) {
                Some(at) => choose_picture(editor, at),
                None => editor.select_word(view.point(at)),
            },
            Action::Block(at) => editor.select_block(view.point(at)),
            Action::SelectAll => editor.select_all(),
            Action::Select(from, to) => editor.select(from, to),
            Action::Change(change) => editor.change(change),
            Action::Case(case) => room = editor.change_case(case),
            Action::NextCase => room = editor.next_case(),
            Action::SelectSimilar => editor.select_similar(),
            Action::Undo => _ = editor.undo(),
            Action::Redo => _ = editor.redo(),
            Action::PasteText(text) => room = editor.paste_text(&text),
            Action::Paste(text) => {
                room = match copied(&text) {
                    Some(copied) => {
                        let used = pictures(&copied.doc, &copied.images);
                        used.into_iter()
                            .for_each(|image| add(&mut self.images, image));
                        if copied.columns {
                            editor.paste_columns(&copied.doc)
                        } else {
                            editor.paste(&copied.doc)
                        }
                    }
                    None => editor.paste_text(&text),
                }
            }
            Action::Put(piece) => room = editor.paste(&piece),
            Action::Link(Some(link)) => room = editor.set_link(&link.text, &link.target),
            Action::Link(None) => editor.remove_link(),
            Action::Mention { typed, words, key } => {
                room = editor.mention(&typed, &words, &key);
            }
            Action::ChooseForLink => editor.select_for_link(),
            Action::Picture(image) => {
                let wide = editor.room_here(FIRST_WIDTH);
                let width = (image.size.0 > u32::from(wide)).then_some(wide);
                let size = fitted(image.size, width, None);
                room = editor.insert_picture(Picture::new(image.id.clone(), "", size));
                add(&mut self.images, image);
            }
            Action::SetPicture { alt, size } => _ = editor.set_picture(&alt, size),
            Action::InsertTable { rows, columns } => room = editor.insert_table(rows, columns),
            Action::InsertRule => room = editor.insert_rule(),
            Action::Table(change) => {
                room = editor.table_here().is_none() || editor.change_table(change);
            }
            Action::Widths { table, widths } => _ = editor.set_widths(table, &widths),
            Action::Painter => match self.painter.take() {
                Some((format, from)) if from != editor.selection() => _ = editor.paint(&format),
                Some(_) => {}
                None => self.painter = Some((editor.format_to_take(), editor.selection())),
            },
            Action::Paint => {
                if let Some((format, _)) = &self.painter
                    && editor.paint(format)
                {
                    self.painter = None;
                }
            }
            Action::Scroll(_) => {}
        }
        if undoes {
            self.declined.extend(editor.unlinked());
        }
        match links {
            Some(span) if room && !linkless => {
                _ = editor.link_unless(span, |address| self.declined.contains(address));
            }
            _ => {}
        }
        if !on_screen {
            view.forget();
        }
        if let Some(look) = look {
            view.sync(editor, look);
            if !still {
                view.reveal(editor);
            }
        }
        room
    }
}

/// Whether `text` is one blank: the word before it is finished.
fn is_blank(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(char::is_whitespace) && chars.next().is_none()
}

/// Where `action` may leave an address that is no link yet.
fn link_span(action: &Action, editor: &Editor) -> Option<LinkSpan> {
    let start = editor.begin();
    match action {
        // What was copied here comes with its links and without those somebody took away.
        Action::Paste(text) if copied(text).is_some() => None,
        Action::Paste(_) | Action::PasteText(_) | Action::Put(_) => Some(LinkSpan::Pasted(start)),
        Action::Enter | Action::Break | Action::Tab { back: false } => Some(LinkSpan::Word(start)),
        Action::Insert(text) if is_blank(text) => Some(LinkSpan::Word(start)),

        _ => None,
    }
}

/// Chooses the picture at the byte `at.1` of the block `at.0`.
fn choose_picture(editor: &mut Editor, at: (usize, usize)) {
    let end = graphemes::next(editor.document().blocks()[at.0].text(), at.1);
    editor.select(Pos::new(at.0, at.1), Pos::new(at.0, end));
}

#[cfg(all(test, feature = "html"))]
#[path = "content_link_tests.rs"]
mod link_tests;
#[cfg(all(test, feature = "html"))]
#[path = "content_picture_tests.rs"]
mod picture_tests;
#[cfg(all(test, feature = "html"))]
#[path = "content_tests.rs"]
mod tests;
