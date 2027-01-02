//! Names that are proposed while somebody writes, after a sign such as `@`.

use std::any::Any;
use std::borrow::Cow;
use std::fmt;
use std::rc::Rc;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::text::Renderer;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Overlay, Point, Rectangle, Shell, Size, Theme, Vector, Widget,
    input_method, layout, mouse, overlay, renderer, window,
};

use super::combo::row_has_keys;
use super::item::Does;
use super::open::{Open, Shape, Typed};
use super::state::State;
use super::{Entry, Item, Suggestions, is_press};
use crate::Element;
use crate::access::Role;
use crate::focus::Live;
use crate::input::past::Kind;
use crate::input::{Field, TextArea, heard};
use crate::look;
use crate::search::{Query, folded};
use crate::theme::Density;

/// So many letters may stand behind the sign. More are no name any more.
const LONGEST: usize = 64;
/// How wide the list is where it stands in a text, and not below a field.
const WIDTH: f32 = 280.0;

/// Somebody or something that can be mentioned.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Mention {
    /// What the program calls it. Nobody sees it.
    pub key: String,
    /// The name that stands in the text, without the sign.
    pub name: String,
    /// More words that tell it from others, such as a department. They are searched, too.
    pub detail: String,
}

impl Mention {
    /// One with this key and this name.
    pub fn new(key: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            detail: String::new(),
        }
    }

    /// More words that tell it from others, in a paler colour.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }
}

impl fmt::Display for Mention {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

/// What somebody wants of the field that he writes in.
#[derive(Debug, Default)]
pub(crate) enum Wants {
    #[default]
    Nothing,
    /// What stands [here](Here), with the place of the last such sign.
    #[cfg_attr(
        not(feature = "rich"),
        expect(dead_code, reason = "a field stands for all of its signs")
    )]
    Here(char),
    /// `words` in the place of `typed`, when that stands right before the caret.
    Put { typed: String, words: String },
}

impl Wants {
    /// Asks an operation what it wants of the field in `bounds`.
    pub fn of(operation: &mut dyn Operation, bounds: Rectangle) -> Self {
        let mut wants = Self::Nothing;
        operation.custom(None, bounds, &mut wants);
        wants
    }
}

/// What stands before the caret of a field.
#[derive(Debug, Default)]
pub(crate) struct Here {
    /// It has the keyboard, and nothing is marked.
    pub writes: bool,
    /// In which line the caret is, and where `before` begins in it, in bytes.
    pub line: usize,
    pub start: usize,
    /// The end of the line up to the caret, as much as may count.
    pub before: String,
    /// What stands behind the caret.
    pub after: Option<char>,
    /// The field, or only the last sign when it is a large text.
    pub place: Rectangle,
    pub narrow: bool,
}

impl Here {
    /// The caret is in this line at this byte, and only what begins at `from` counts.
    pub fn stands(&mut self, line: usize, text: &str, (from, caret): (usize, usize)) {
        let Some((before, after)) = text.split_at_checked(caret) else {
            return;
        };
        // One letter more, which says whether the sign begins a word.
        let far = before.char_indices().rev().nth(LONGEST + 2);
        self.start = far.map_or(0, |(at, _)| at).max(from);
        self.before = before[self.start..].to_owned();
        self.after = after.chars().next();
        (self.line, self.writes) = (line, true);
    }
}

/// Whether a sign behind this letter begins a mention. In a mail address or a path it does not.
fn begins(before: Option<char>, sign: char) -> bool {
    before.is_none_or(|before| {
        // Chinese and others are written without blanks.
        let goes_on = before.is_alphanumeric() && before < '\u{2e80}';
        !goes_on && before != sign && !"._%+-/\\:=&?#@".contains(before)
    })
}

/// Where the sign stands and what was typed behind it.
fn word(before: &str, sign: char) -> Option<(usize, &str)> {
    let at = before.rfind(sign)?;
    if !begins(before[..at].chars().next_back(), sign) {
        return None;
    }
    let typed = &before[at + sign.len_utf8()..];
    let is_one = !typed.starts_with(char::is_whitespace)
        && !typed.contains(['\n', '\t'])
        && !typed.contains("  ")
        && typed.chars().count() <= LONGEST;
    is_one.then_some((at, typed))
}

/// How well one fits what was typed, 0 for the best. `None`: not at all.
fn rank(one: &Mention, typed: &str) -> Option<u8> {
    let typed = typed.trim_start();
    if typed.is_empty() {
        return Some(0);
    }
    let name = folded(&one.name);
    if name.starts_with(typed) {
        return Some(0);
    }
    let words: Vec<&str> = typed.split_whitespace().collect();
    let begin = |text: &str| {
        words.iter().all(|word| {
            let mut own = text.split(|letter: char| !letter.is_alphanumeric());
            own.any(|own| own.starts_with(word))
        })
    };
    if begin(&name) {
        return Some(1);
    }
    // A few words that stand anywhere in it are what somebody goes on to write.
    let [word] = words.as_slice() else {
        return None;
    };
    if name.contains(word) {
        return Some(2);
    }
    let detail = folded(&one.detail);
    detail.contains(word).then_some(3)
}

/// A field in which a sign such as `@` proposes names. The program says which sign and which names, and
/// keeps the text as before.
///
/// - The list opens while somebody types the sign and the letters behind it. The first name is lit:
///   Enter or Tab takes it, a click another one.
/// - Escape closes only the list. For that sign it does not open again.
/// - In a mail address, and where nothing fits, there is no list.
///
/// In a [`Field`] and in a [`TextArea`] a mention is text as any other. In the
/// [text editor](crate::rich::editor) it stays one piece that knows its [key](Mention::key).
pub struct Mentions<'a, Message, R = iced_widget::Renderer> {
    content: Element<'a, Message, R>,
    label: String,
    enabled: bool,
    live: Rc<Live>,
    sign: char,
    from: Suggestions<'a, Mention>,
    /// What puts it into a text with formats.
    #[cfg(feature = "rich")]
    act: Option<Box<dyn Fn(crate::rich::Action) -> Message + 'a>>,
    on_choose: Option<Box<dyn Fn(Mention) -> Message + 'a>>,
    on_search: Option<Box<dyn Fn(String) -> Message + 'a>>,
    look: look::Combo,
}

impl<'a, Message, R> Mentions<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// In a field for one line. [`Suggestions::of`] finds the names itself, [`Suggestions::to`] shows what the
    /// program found for the letters behind the sign.
    pub fn new(mut field: Field<'a, Message>, sign: char, from: Suggestions<'a, Mention>) -> Self {
        let live = Rc::<Live>::default();
        let (label, enabled) = (field.label.text.clone(), field.on_input.is_some());
        field.live = Some(Rc::clone(&live));
        Self::round(field.into(), (label, enabled), live, sign, from)
    }

    /// In a field for several lines.
    pub fn area(
        mut area: TextArea<'a, Message, R>,
        sign: char,
        from: Suggestions<'a, Mention>,
    ) -> Self {
        let live = Rc::<Live>::default();
        let of = (area.label.text.clone(), area.on_action.is_some());
        area.live = Some(Rc::clone(&live));
        Self::round(area.into(), of, live, sign, from)
    }

    /// In the text editor. A name that is chosen comes as an [`Event::Act`](crate::rich::Event::Act), like all
    /// that somebody writes.
    #[cfg(feature = "rich")]
    pub fn editor(
        mut editor: crate::rich::Editor<'a, Message, R>,
        sign: char,
        from: Suggestions<'a, Mention>,
    ) -> Self
    where
        R: Renderer<Paragraph = iced_widget::graphics::text::Paragraph>,
    {
        let live = Rc::<Live>::default();
        editor.live = Some(Rc::clone(&live));
        let on_event = editor.on_event.clone().filter(|_| !editor.fixed);
        let of = (editor.label.clone(), on_event.is_some());
        let mut mentions = Self::round(editor.into(), of, live, sign, from);
        mentions.act = on_event.map(|on_event| {
            let act = move |action| on_event(crate::rich::Event::Act(action));
            Box::new(act) as Box<dyn Fn(crate::rich::Action) -> Message + 'a>
        });
        mentions
    }

    fn round(
        content: Element<'a, Message, R>,
        (label, enabled): (String, bool),
        live: Rc<Live>,
        sign: char,
        from: Suggestions<'a, Mention>,
    ) -> Self {
        Self {
            content,
            label,
            enabled,
            live,
            sign,
            from,
            #[cfg(feature = "rich")]
            act: None,
            on_choose: None,
            on_search: None,
            look: look::Combo::usual(Density::default()),
        }
    }

    /// Hears of the name that was taken, besides the text itself: in a field the text does not say who is
    /// meant by a name that two people have.
    #[must_use]
    pub fn on_choose(mut self, on_choose: impl Fn(Mention) -> Message + 'a) -> Self {
        self.on_choose = Some(Box::new(on_choose));
        self
    }

    /// What was typed behind the sign, each time it is something else, for a program that asks a server and
    /// answers with [`Suggestions::to`]. Until then those of the names that are there already stay which
    /// still fit.
    #[must_use]
    pub fn on_search(mut self, on_search: impl Fn(String) -> Message + 'a) -> Self {
        self.on_search = Some(Box::new(on_search));
        self
    }

    /// How high the names in the list are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.look = look::Combo::usual(density);
        self
    }

    /// Draws the list as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Combo) -> Self {
        self.look = look;
        self
    }
}

impl<'a, Message, R> From<Mentions<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(mentions: Mentions<'a, Message, R>) -> Self {
        Self::new(mentions)
    }
}

/// The sign that names are proposed for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Word {
    line: usize,
    /// Where the sign stands in the line, in bytes.
    at: usize,
    /// What was typed behind it.
    typed: String,
}

#[derive(Default)]
struct Kept {
    list: State,
    /// The names in the list. The program may have others by the time that one is chosen.
    items: Vec<Item<Mention>>,
    marks: Option<Query>,
    word: Option<Word>,
    /// What stood before the caret, and where.
    before: (usize, usize, String),
    /// Somebody typed, and the program has not answered yet.
    typed: bool,
    /// The sign was among it.
    signed: bool,
    /// The view was built anew.
    stale: bool,
    /// The sign for which somebody closed the list.
    closed: Option<(usize, usize)>,
    /// Since then the caret was nowhere, so the text may be another one.
    lost: bool,
    /// Escape or a press elsewhere has just closed it.
    leaves: bool,
    /// An input method has not finished its letters yet.
    composing: bool,
    /// The name that was taken, until the next event.
    chosen: Option<Mention>,
    /// Enter came with the letters before it, so nobody has seen yet what it would take.
    waits: Option<Event>,
    /// The field kept it, and not the list. The list hears all of a batch before the field hears any of it.
    waits_here: bool,
    /// What was typed behind that Enter.
    behind: Vec<Event>,
    /// What was typed last, for a program that searches itself.
    asks: Option<String>,
    /// The field, from the corner of all of it.
    place: Rectangle,
    narrow: bool,
}

impl Kept {
    fn close(&mut self) {
        self.word = None;
        self.list.close();
    }

    /// Whether the letters that are on their way may belong to a name.
    fn may_open(&self) -> bool {
        self.typed && (self.word.is_some() || self.signed)
    }

    /// Somebody closed the list, and it stays closed for this sign.
    fn settle(&mut self) {
        if std::mem::take(&mut self.leaves) {
            self.closed = self.word.take().map(|word| (word.line, word.at));
        }
    }
}

/// Whether the sign of a closed list may still stand there.
fn stands((line, at): (usize, usize), here: &Here, sign: char) -> bool {
    let caret = here.start + here.before.len();
    if line != here.line {
        true
    } else if caret > at {
        let from = at.checked_sub(here.start);
        from.is_none_or(|from| {
            here.before
                .get(from..)
                .is_some_and(|text| text.starts_with(sign))
        })
    } else {
        here.after.is_some_and(|next| caret < at || next == sign)
    }
}

/// Whether it may write something.
fn is_key(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed { .. })
            | Event::InputMethod(input_method::Event::Commit(_))
    )
}

fn is_repeat(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed { repeat: true, .. })
    )
}

/// Whether the sign is among what is typed.
fn has_sign(event: &Event, sign: char) -> bool {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed { text, .. }) => {
            text.as_ref().is_some_and(|text| text.contains(sign))
        }
        Event::InputMethod(input_method::Event::Commit(text)) => text.contains(sign),
        _ => false,
    }
}

/// Whether a key takes the name that is lit. With Ctrl or Shift Enter would send or break the line.
fn takes(event: &Event) -> bool {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(key),
        modifiers,
        ..
    }) = event
    else {
        return false;
    };
    *key == Named::Enter || *key == Named::Tab && modifiers.is_empty()
}

fn changed<Message>(shell: &mut Shell<'_, Message>) {
    shell.invalidate_layout();
    shell.request_redraw();
}

impl<Message, R> Mentions<'_, Message, R>
where
    Message: Clone,
    R: Renderer<Font = Font>,
{
    fn ask(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &R) -> Here {
        let mut talk = Talk::new(Wants::Here(self.sign));
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, &mut talk);
        talk.here.unwrap_or_default()
    }

    /// The names for what was typed, the best first.
    fn rows(&self, typed: &str) -> Vec<Item<Mention>> {
        let all = self.from.options.iter().enumerate();
        let found: Vec<usize> = if self.from.typed.as_deref() == Some(typed) {
            // The program knows better.
            all.map(|(at, _)| at).collect()
        } else {
            let small = folded(typed);
            let ranked = all.filter_map(|(at, one)| Some((rank(one, &small)?, at)));
            let mut ranked: Vec<_> = ranked.collect();
            ranked.sort_by_key(|(rank, _)| *rank);
            ranked.into_iter().map(|(_, at)| at).collect()
        };
        let options = &self.from.options;
        let finished = |at: &usize| {
            let name = options[*at].name.as_str();
            typed.strip_prefix(name).is_some_and(|rest| rest == " ")
        };
        if found.iter().any(finished) || matches!(*found, [at] if options[at].name == typed) {
            // The name stands there already.
            return Vec::new();
        }
        let rows = found.into_iter().map(|at| {
            let one = &options[at];
            let mut entry = Entry::value(one.name.clone(), false, one.clone());
            entry.checked = None;
            if !one.detail.is_empty() {
                entry = entry.detail(one.detail.clone());
            }
            entry.into()
        });
        let mut rows: Vec<Item<Mention>> = rows.collect();
        if let Some(more) = self.from.more.as_ref().filter(|_| !rows.is_empty()) {
            rows.push(Item::Heading(more.clone()));
        }
        rows
    }

    /// The view was built anew: with another text, or with other names.
    fn follow(&self, kept: &mut Kept, here: Here) {
        kept.settle();
        if kept.chosen.is_some() {
            // It goes into the text first.
            return;
        }
        (kept.list.behind, kept.signed) = (false, false);
        let typed = std::mem::take(&mut kept.typed);
        if !here.writes || !self.enabled {
            kept.lost = true;
            kept.close();
            return;
        }
        let lost = std::mem::take(&mut kept.lost);
        kept.closed = kept.closed.filter(|at| stands(*at, &here, self.sign));
        let now = (here.line, here.start, here.before);
        let same = now == kept.before;
        let found = word(&now.2, self.sign);
        let found = found.map(|(at, typed)| (now.1 + at, typed.to_owned()));
        let place = found.as_ref().map(|(at, _)| (now.0, *at));
        // Another sign, or a new one at the place of that one.
        let is_new = lost && found.as_ref().is_some_and(|(_, typed)| typed.is_empty());
        if place.is_some() && (kept.closed != place || is_new) {
            kept.closed = None;
        }
        kept.before = now;
        if !same {
            let was = kept.word.take();
            // Nobody asks for names who only moves the caret, and nobody gets them again who sent them away.
            let own = found.filter(|_| typed && kept.closed.is_none());
            kept.word = own.map(|(at, typed)| Word {
                line: here.line,
                at,
                typed,
            });
            if let Some(word) = kept.word.as_ref().filter(|word| was.as_ref() != Some(word)) {
                kept.asks = Some(word.typed.clone());
            }
        }
        let Some(word) = &kept.word else {
            kept.list.close();
            return;
        };
        (kept.place, kept.narrow) = (here.place, here.narrow);
        let lit = kept.list.levels.first().and_then(|level| level.cursor);
        let lit = lit.and_then(|row| sends(kept.items.get(row)?).cloned());
        kept.items = self.rows(&word.typed);
        if kept.items.is_empty() {
            kept.list.close();
            return;
        }
        kept.marks = Query::new(&word.typed);
        if kept.list.open && same {
            // Others have come. The light stays where somebody led it.
            let led = !kept.list.by_typing;
            kept.list.follow(&kept.items);
            // Two people may have one name.
            let is_lit = |item: &Item<Mention>| {
                let lit = lit.as_ref();
                lit.is_some_and(|lit| sends(item).is_some_and(|one| one.key == lit.key))
            };
            let row = kept.items.iter().position(is_lit).filter(|_| led);
            let level = &mut kept.list.levels[0];
            if level.cursor != row.or(Some(0)) {
                (level.cursor, level.fresh) = (row.or(Some(0)), true);
            }
        } else {
            kept.list.pointer = false;
            kept.list.begin(&kept.items, Some(0));
            kept.list.by_typing = true;
        }
    }

    /// Puts the name into the text.
    fn choose(
        &mut self,
        tree: &mut Tree,
        one: Mention,
        layout: Layout<'_>,
        renderer: &R,
        shell: &mut Shell<'_, Message>,
    ) {
        let after = self.ask(tree, layout, renderer).after;
        let kept = tree.state.downcast_mut::<Kept>();
        let word = kept.word.take();
        kept.close();
        changed(shell);
        let Some(word) = word else {
            return;
        };
        // "Anna" is said, and what follows is no part of "Anna Berg".
        kept.closed = Some((word.line, word.at));
        let typed = format!("{}{}", self.sign, word.typed);
        let name = one.name.split(char::is_control).collect::<Vec<_>>();
        let words = format!("{}{}", self.sign, name.join(" "));
        if let Some(on_choose) = &self.on_choose {
            shell.publish(on_choose(one.clone()));
        }
        #[cfg(feature = "rich")]
        if let Some(act) = &self.act {
            let key = one.key.clone();
            shell.publish(act(crate::rich::Action::Mention { typed, words, key }));
            return;
        }
        let blank = if wants_blank(after) { " " } else { "" };
        let words = words + blank;
        let mut put = Talk::new(Wants::Put { typed, words });
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, &mut put);
    }

    /// The row that is lit, else the first one.
    fn lit(kept: &Kept) -> Option<Mention> {
        let row = kept.list.levels.first()?.cursor.unwrap_or(0);
        sends(kept.items.get(row)?).cloned()
    }
}

/// Who is chosen with this row.
fn sends(item: &Item<Mention>) -> Option<&Mention> {
    match &item.entry()?.does {
        Does::Send(one) => Some(one),
        _ => None,
    }
}

/// Whether a mention needs a blank behind it before this.
pub(crate) fn wants_blank(next: Option<char>) -> bool {
    next.is_none_or(char::is_alphanumeric)
}

/// Asks the field what stands there, or gives it something to put there.
struct Talk {
    wants: Wants,
    here: Option<Here>,
}

impl Talk {
    fn new(wants: Wants) -> Self {
        Self { wants, here: None }
    }
}

impl Operation for Talk {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        if let Some(wants) = state.downcast_mut::<Wants>() {
            *wants = std::mem::take(&mut self.wants);
        } else if let Some(here) = state.downcast_mut::<Here>() {
            self.here = Some(std::mem::take(here));
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Mentions<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::text::Renderer<Font = Font>,
{
    pass_on!(children, size, mouse_interaction, draw);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept::default())
    }

    fn diff(&self, tree: &mut Tree) {
        tree.state.downcast_mut::<Kept>().stale = true;
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.content.as_widget_mut();
        let node = content.layout(&mut tree.children[0], renderer, limits);
        let kept = tree.state.downcast_mut::<Kept>();
        let stale = std::mem::take(&mut kept.stale);
        if stale || kept.list.open {
            let here = self.ask(tree, Layout::new(&node), renderer);
            let kept = tree.state.downcast_mut::<Kept>();
            if stale {
                self.follow(kept, here);
            } else {
                (kept.place, kept.narrow) = (here.place, here.narrow);
            }
        }
        node
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let kept = tree.state.downcast_ref::<Kept>();
        let shows = kept.list.open && !kept.composing;
        self.live.open.set(shows.then_some(true));
        self.live.below.set(shows && row_has_keys(&kept.list));
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        let kept = tree.state.downcast_mut::<Kept>();
        if let Some(asks) = kept.asks.take()
            && let Some(on_search) = &self.on_search
        {
            shell.publish(on_search(asks));
        }
        kept.settle();
        if let Some(one) = kept.chosen.take() {
            self.choose(tree, one, layout, renderer, shell);
        }
        let kept = tree.state.downcast_mut::<Kept>();
        // By now the program has answered to the letters before it. The list above hears all events of a
        // batch first, so it is not before the next picture.
        let is_picture = matches!(event, Event::Window(window::Event::RedrawRequested(_)));
        let keeps = match kept.waits {
            Some(_) => kept.waits_here,
            None => !kept.behind.is_empty(),
        };
        if keeps && !is_picture && is_key(event) {
            if !shell.is_event_captured() {
                kept.behind.push(event.clone());
                shell.capture_event();
            }
            shell.request_redraw();
            return;
        }
        if is_picture && !kept.typed && kept.waits.is_none() {
            // The Enter before them is done, and the program has answered to it.
            for key in std::mem::take(&mut kept.behind) {
                let mut said = Vec::new();
                let mut inner = Shell::new(&mut said);
                self.update(
                    tree, &key, layout, cursor, renderer, clipboard, &mut inner, viewport,
                );
                // That one is captured says nothing about the picture.
                let (redraw, is_stale) = (inner.redraw_request(), inner.is_layout_invalid());
                for message in said {
                    shell.publish(message);
                }
                if redraw != window::RedrawRequest::Wait {
                    shell.request_redraw();
                }
                if is_stale {
                    shell.invalidate_layout();
                }
            }
        }
        let kept = tree.state.downcast_mut::<Kept>();
        if is_picture
            && !kept.typed
            && let Some(waits) = kept.waits.take()
        {
            if !kept.behind.is_empty() {
                shell.request_redraw();
            }
            if let Some(one) = Self::lit(kept).filter(|_| kept.list.open) {
                kept.list.closed.note(&waits);
                self.choose(tree, one, layout, renderer, shell);
            } else {
                let content = self.content.as_widget_mut();
                let child = &mut tree.children[0];
                content.update(
                    child, &waits, layout, cursor, renderer, clipboard, shell, viewport,
                );
            }
        }
        let kept = tree.state.downcast_mut::<Kept>();
        if kept.list.closed.swallows(event) {
            shell.capture_event();
            return;
        }
        match event {
            Event::InputMethod(input_method::Event::Preedit(letters, _)) => {
                kept.composing = !letters.is_empty();
            }
            Event::InputMethod(_) => kept.composing = false,
            _ if is_press(event) => kept.typed = false,
            _ if takes(event) && kept.may_open() && !shell.is_event_captured() => {
                if !is_repeat(event) {
                    (kept.waits, kept.waits_here) = (Some(event.clone()), true);
                }
                shell.capture_event();
                shell.request_redraw();
                return;
            }
            _ => {}
        }
        let kind = Kind::of(event, true, false);
        let writes = matches!(
            kind,
            Some(Kind::Word | Kind::Space | Kind::Back | Kind::Delete)
        );
        let mut said = Vec::new();
        let mut inner = Shell::new(&mut said);
        if shell.is_event_captured() {
            inner.capture_event();
        }
        let content = self.content.as_widget_mut();
        content.update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            &mut inner,
            viewport,
        );
        let kept = tree.state.downcast_mut::<Kept>();
        let typed = writes && !inner.is_empty();
        shell.merge(inner, |message| message);
        kept.typed |= typed;
        kept.signed |= typed && has_sign(event, self.sign);
        if typed || kept.typed || kept.word.is_none() {
            return;
        }
        // A caret that is moved, and a focus that goes elsewhere, are no matter of the program.
        let here = self.ask(tree, layout, renderer);
        let kept = tree.state.downcast_mut::<Kept>();
        let (line, start, before) = &kept.before;
        if !here.writes || (here.line, here.start, &here.before) != (*line, *start, before) {
            kept.before = (here.line, here.start, here.before);
            let was_open = kept.list.open;
            kept.close();
            if was_open {
                changed(shell);
            }
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let kept = tree.state.downcast_mut::<Kept>();
        // While an input method shows its own list, there is no room for another one.
        if !kept.list.open || kept.composing || kept.items.is_empty() {
            let content = self.content.as_widget_mut();
            return content.overlay(&mut tree.children[0], layout, renderer, viewport, moved);
        }
        let place = kept.place + (layout.position() - Point::ORIGIN) + moved;
        let look = &self.look;
        Some(overlay::Element::new(Box::new(Above {
            open: Open {
                face: place,
                items: &kept.items,
                state: &mut kept.list,
                on_close: None,
                field: None,
                shape: Shape {
                    label: &self.label,
                    look: &look.list,
                    wide: true,
                    most: None,
                    foot: None,
                    typed: Some(Typed {
                        gap: look.gap,
                        iced: false,
                        own: false,
                        blank: false,
                        even: true,
                        picture: None,
                        highest: look.most,
                        fixed: look.fixed,
                        bar: look.bar.as_ref(),
                        marks: kept.marks.as_ref().filter(|_| look.signs),
                    }),
                    again: false,
                    stands: None,
                    in_place: false,
                    roles: (Role::List, Role::ListItem),
                },
            },
            width: kept.narrow.then_some(WIDTH),
            chosen: &mut kept.chosen,
            waits: (&mut kept.waits, &mut kept.waits_here, &mut kept.behind),
            leaves: &mut kept.leaves,
            typed: kept.typed,
        })))
    }
}

/// The open list. What is chosen waits for the next event, because it needs the field.
struct Above<'b> {
    open: Open<'b, Mention>,
    /// Its own width, where it does not stand below a field.
    width: Option<f32>,
    chosen: &'b mut Option<Mention>,
    /// The Enter that waits, whether the field kept it, and what was typed behind it.
    waits: (&'b mut Option<Event>, &'b mut bool, &'b mut Vec<Event>),
    leaves: &'b mut bool,
    typed: bool,
}

impl<'b> Above<'b> {
    fn list<R: Renderer<Font = Font>>(&self) -> &(dyn Overlay<Mention, Theme, R> + 'b) {
        &self.open
    }

    fn list_mut<R: Renderer<Font = Font>>(&mut self) -> &mut (dyn Overlay<Mention, Theme, R> + 'b) {
        &mut self.open
    }
}

impl<Message, R: Renderer<Font = Font>> Overlay<Message, Theme, R> for Above<'_> {
    fn layout(&mut self, renderer: &R, window: Size) -> layout::Node {
        if let Some(width) = self.width {
            self.open.face.width = width;
        }
        Overlay::<Mention, Theme, R>::layout(&mut self.open, renderer, window)
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &R, operation: &mut dyn Operation) {
        self.list_mut::<R>().operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        if self.chosen.is_some() {
            return;
        }
        if self.waits.0.is_some() && is_key(event) {
            // Here it is known what was typed behind it. Of one that the field keeps, the field knows.
            if !*self.waits.1 {
                self.waits.2.push(event.clone());
                shell.capture_event();
            }
            return;
        }
        let event = &*crate::focus::keypad::meant(event);
        // The field hears of a letter only after the list has heard of all that came with it.
        self.typed |= !takes(event) && Kind::of(event, true, false).is_some();
        let mut event = Cow::Borrowed(event);
        if takes(&event) {
            if is_repeat(&event) {
                shell.capture_event();
                return;
            }
            if self.typed {
                (*self.waits.0, *self.waits.1) = (Some(event.into_owned()), false);
                shell.capture_event();
                shell.request_redraw();
                return;
            }
            // The program has answered to all letters, and every one of the keys means the same.
            self.open.state.behind = false;
            let lit = &mut self.open.state.levels[0].cursor;
            *lit = lit.or(Some(0));
            if let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) =
                event.to_mut()
            {
                (*key, *modifiers) = (Key::Named(Named::Enter), Modifiers::empty());
            }
        }
        let chosen = heard(shell, |shell| {
            self.list_mut::<R>()
                .update(&event, layout, cursor, renderer, clipboard, shell);
        });
        if let Some(one) = chosen.into_iter().next() {
            *self.chosen = Some(one);
            shell.request_redraw();
        } else if !self.open.state.open {
            *self.leaves = true;
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
    ) -> mouse::Interaction {
        self.list::<R>().mouse_interaction(layout, cursor, renderer)
    }

    fn draw(
        &self,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.list::<R>()
            .draw(renderer, theme, style, layout, cursor);
    }
}
