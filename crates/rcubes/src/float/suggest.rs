//! A field that helps with typing, and in which a text of one's own counts too.

use std::any::Any;
use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;

use iced_core::keyboard::key::Named;
use iced_core::text::Renderer;
use iced_core::widget::operation::{Focusable, TextInput};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget,
    layout, mouse, overlay, renderer,
};

use super::combo::{arrow, opens, pressed, row_has_keys};
use super::open::{Open, Shape, Typed};
use super::state::State;
use super::{Entry, Item, is_press};
use crate::Element;
use crate::access::Role;
use crate::chips::{self, Chips};
use crate::focus::Live;
use crate::input::Field;
use crate::look;
use crate::search::{Query, folded};
use crate::theme::{Density, space};

/// What a [`Suggest`] offers.
#[derive(Debug, Clone)]
pub struct Suggestions<'a, T: Clone> {
    pub(super) options: Cow<'a, [T]>,
    /// The text that this is the answer to. Without one the field looks for what fits.
    pub(super) typed: Option<Cow<'a, str>>,
    sole: bool,
    pub(super) more: Option<String>,
}

impl<'a, T: Clone> Suggestions<'a, T> {
    /// All there are. The field finds those in which each typed word stands. A program with
    /// thousands of them lends them.
    pub fn of(options: impl Into<Cow<'a, [T]>>) -> Self {
        Self {
            options: options.into(),
            typed: None,
            sole: false,
            more: None,
        }
    }

    /// What the program found for this text, such as from a server. When something else was typed by
    /// the time it arrives, nobody sees it.
    pub fn to(typed: impl Into<Cow<'a, str>>, options: impl Into<Cow<'a, [T]>>) -> Self {
        Self {
            typed: Some(typed.into()),
            ..Self::of(options)
        }
    }

    /// The first one is surely what is meant, so Enter takes it at once. The program says so only
    /// where nothing else fits: a person who is known under two addresses is not the only one.
    #[must_use]
    pub fn sole(mut self, sole: bool) -> Self {
        self.sole = sole;
        self
    }

    /// Words below the suggestions, such as how many more there are.
    #[must_use]
    pub fn more(mut self, words: Option<impl Into<String>>) -> Self {
        self.more = words.map(Into::into);
        self
    }
}

/// What the text is typed into.
enum Host<'a, Message> {
    Field(Box<Field<'a, Message>>),
    Chips(Box<Chips<'a, Message>>),
}

/// A field with suggestions below it. What is typed stays as it is until somebody takes a suggestion:
///
/// - Enter takes the one that the arrows went to, or the [sole](Suggestions::sole) one. Else the text
///   itself counts, and the field says so with its own
///   [`on_submit`](crate::input::Field::on_submit). A row that the pointer only rests on is not taken.
/// - A suggestion for an older text is never taken with a key.
/// - Escape closes the list, Tab closes it and goes on.
/// - The arrow keys and F4 open the list again.
pub struct Suggest<'a, T: Clone, Message> {
    into: Host<'a, Message>,
    suggestions: Suggestions<'a, T>,
    on_choose: Option<Box<dyn Fn(T) -> Message + 'a>>,
    on_remove: Option<Box<dyn Fn(T) -> Message + 'a>>,
    look: look::Combo,
}

impl<'a, T: Clone, Message> Suggest<'a, T, Message> {
    /// Below this field. A suggestion that is taken goes into it like something typed, unless there is
    /// [`on_choose`](Self::on_choose).
    pub fn new(field: Field<'a, Message>, suggestions: Suggestions<'a, T>) -> Self {
        Self::below(Host::Field(Box::new(field)), suggestions)
    }

    /// Below a field with chips. A suggestion that is taken becomes a chip.
    pub fn chips(chips: Chips<'a, Message>, suggestions: Suggestions<'a, T>) -> Self {
        Self::below(Host::Chips(Box::new(chips)), suggestions)
    }

    fn below(into: Host<'a, Message>, suggestions: Suggestions<'a, T>) -> Self {
        Self {
            into,
            suggestions,
            on_choose: None,
            on_remove: None,
            look: look::Combo::usual(Density::default()),
        }
    }

    /// Hears of the suggestion that is taken, in the place of the field.
    #[must_use]
    pub fn on_choose(mut self, on_choose: impl Fn(T) -> Message + 'a) -> Self {
        self.on_choose = Some(Box::new(on_choose));
        self
    }

    /// Delete on a suggestion that the arrows went to sends this, for a list of what was used last.
    #[must_use]
    pub fn on_remove(mut self, on_remove: impl Fn(T) -> Message + 'a) -> Self {
        self.on_remove = Some(Box::new(on_remove));
        self
    }

    /// How high the suggestions are. The field has its own.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.look = look::Combo::usual(density);
        self
    }

    /// Draws the list and the arrow as the program does. How the field looks says the field.
    #[must_use]
    pub fn look(mut self, look: look::Combo) -> Self {
        self.look = look;
        self
    }
}

impl<'a, T, Message, R> From<Suggest<'a, T, Message>> for Element<'a, Message, R>
where
    T: ToString + Clone + 'a,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(suggest: Suggest<'a, T, Message>) -> Self {
        let live = Rc::<Live>::default();
        let fresh = Rc::<Cell<bool>>::default();
        let signs = suggest.look.signs && suggest.suggestions.typed.is_none();
        let room = if signs {
            suggest.look.arrow.room()
        } else {
            0.0
        };
        let (content, label, text, usual) = match suggest.into {
            Host::Field(mut field) => {
                let (label, text) = (field.label.text.clone(), field.value.clone().into_owned());
                let usual = field.on_input.take();
                if let Some(on_input) = usual.clone() {
                    let fresh = Rc::clone(&fresh);
                    field.on_input = Some(Rc::new(move |text| {
                        fresh.set(true);
                        on_input(text)
                    }));
                }
                field.live = Some(Rc::clone(&live));
                field.arrow = room;
                let usual = usual.map(|on_input| {
                    Box::new(move |words| on_input(words)) as Box<dyn Fn(String) -> Message + 'a>
                });
                (Self::from(*field), label, text, usual)
            }
            Host::Chips(mut chips) => {
                let (label, text) = (chips.label.text.clone(), chips.text.to_owned());
                let on_event = Rc::clone(&chips.on_event);
                let enabled = chips.enabled;
                chips.live = Some(Rc::clone(&live));
                chips.fresh = Some(Rc::clone(&fresh));
                chips.arrow = room;
                let usual = move |words| {
                    on_event(chips::Event::Added {
                        words: vec![words],
                        typed: String::new(),
                    })
                };
                let usual = Box::new(usual) as Box<dyn Fn(String) -> Message + 'a>;
                (Self::from(*chips), label, text, enabled.then_some(usual))
            }
        };
        // Some fields make a message of theirs beforehand.
        fresh.set(false);
        let enabled = usual.is_some();
        let Suggestions {
            options,
            typed,
            sole,
            more,
        } = suggest.suggestions;
        let options = Rc::new(options);
        let of = Rc::clone(&options);
        let on_choose = suggest.on_choose;
        let choose: Option<Box<dyn Fn(usize) -> Message + 'a>> = match (on_choose, usual) {
            (_, None) => None,
            (Some(on_choose), _) => Some(Box::new(move |at| on_choose(of[at].clone()))),
            (None, Some(usual)) => Some(Box::new(move |at| usual(of[at].to_string()))),
        };
        Self::new(Whole {
            content,
            sign: (signs && enabled).then(|| arrow(&suggest.look.arrow)),
            label,
            text,
            live,
            fresh,
            options,
            typed: typed.map(Cow::into_owned),
            sole,
            more,
            choose,
            remove: suggest.on_remove,
            look: suggest.look,
        })
    }
}

/// Tells where the field is in what has a label and more round it, and whether somebody types there.
/// For what is more than a field of iced.
pub(crate) struct Face(pub bool);

/// Where the field is, and whether somebody types there.
#[derive(Default)]
struct Look {
    place: Option<Rectangle>,
    focused: bool,
    /// The place is that of a [`Face`].
    whole: bool,
}

impl Operation for Look {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn text_input(&mut self, _: Option<&Id>, bounds: Rectangle, _: &mut dyn TextInput) {
        if !self.whole {
            self.place = Some(bounds);
        }
    }

    fn focusable(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if !self.whole && self.place.is_none_or(|place| place == bounds) {
            self.focused |= state.is_focused();
        }
    }

    fn custom(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        if let Some(Face(focused)) = state.downcast_ref::<Face>() {
            (self.place, self.focused, self.whole) = (Some(bounds), *focused, true);
        }
    }
}

/// Puts the caret behind the text.
struct Behind;

impl Operation for Behind {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn text_input(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn TextInput) {
        state.move_cursor_to_end();
    }
}

/// Gives the keyboard to the field at this place.
struct Take(Rectangle);

impl Operation for Take {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if !state.is_focused() && self.0.contains(bounds.center()) {
            state.focus();
        }
    }
}

struct Whole<'a, T: Clone, Message, R> {
    content: Element<'a, Message, R>,
    sign: Option<Element<'a, Message, R>>,
    label: String,
    text: String,
    live: Rc<Live>,
    /// Something was typed since somebody looked.
    fresh: Rc<Cell<bool>>,
    options: Rc<Cow<'a, [T]>>,
    typed: Option<String>,
    sole: bool,
    more: Option<String>,
    /// `None` while the field is disabled.
    choose: Option<Box<dyn Fn(usize) -> Message + 'a>>,
    remove: Option<Box<dyn Fn(T) -> Message + 'a>>,
    look: look::Combo,
}

#[derive(Default)]
struct Kept {
    list: State,
    /// What is offered, each with the number of its option.
    items: Vec<Item<usize>>,
    query: Option<Query>,
    /// The text that the rows belong to.
    of: String,
    /// The text in the field when the view was built.
    text: String,
    /// Something was typed, and there was no list for it yet.
    waits: bool,
    /// The view was built anew.
    stale: bool,
    /// The list was open with the last event.
    shown: bool,
    /// The field, from the corner of all of it.
    place: Rectangle,
}

impl<T, Message, R> Whole<'_, T, Message, R>
where
    T: ToString + Clone,
    Message: Clone,
    R: Renderer<Font = Font>,
{
    fn see(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &R) -> Look {
        let mut look = Look::default();
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, &mut look);
        look
    }

    /// The rows for the text in the field, or all.
    fn rows(&self, query: Option<&Query>) -> Vec<Item<usize>> {
        let options = self.options.iter().enumerate();
        let rows = options.filter_map(|(at, option)| {
            let words = option.to_string();
            if let Some(query) = query
                && !query.finds_in(&folded(&words))
            {
                return None;
            }
            let mut entry = Entry::value(words, false, at);
            entry.checked = None;
            Some(entry.into())
        });
        let mut rows: Vec<_> = rows.collect();
        if let Some(more) = self.more.as_ref().filter(|_| !rows.is_empty()) {
            rows.push(Item::Heading(more.clone()));
        }
        rows
    }

    /// Whether the suggestions belong to the text in the field.
    fn fits(&self) -> bool {
        self.typed.as_ref().is_none_or(|typed| *typed == self.text)
    }

    /// Whether Enter may take the first one at once.
    fn is_meant(&self, rows: &[Item<usize>]) -> bool {
        let first = rows.first().and_then(Item::entry);
        self.sole && first.is_some_and(|entry| entry.label.text != self.text)
    }

    /// Opens the list, on a row only where Enter may take it.
    fn open(&self, kept: &mut Kept, all: bool) {
        kept.waits = false;
        kept.of.clone_from(&self.text);
        kept.query = Query::new(&self.text).filter(|_| !all);
        kept.items = self.rows(kept.query.as_ref().filter(|_| self.typed.is_none()));
        let first = kept.items.first().and_then(Item::entry);
        let is_all = first.is_some_and(|entry| entry.label.text == self.text);
        let count = kept.items.iter().filter(|item| item.entry().is_some());
        let count = count.count();
        // What is typed is meant, so there is nothing to offer.
        if count == 0 || count == 1 && is_all && !all {
            kept.list.close();
            return;
        }
        kept.list.pointer = false;
        kept.list.begin(&kept.items, None);
        let here = |item: &Item<usize>| {
            let entry = item.entry();
            entry.is_some_and(|entry| entry.label.text == self.text)
        };
        kept.list.by_typing = true;
        let level = &mut kept.list.levels[0];
        level.cursor = (!all && self.is_meant(&kept.items)).then_some(0);
        level.near = kept.items.iter().position(here).filter(|_| all);
    }

    /// The view was built anew, with another text or other suggestions. Whether one was taken, so that the
    /// caret goes behind it.
    fn follow(&self, kept: &mut Kept) -> bool {
        let closed = std::mem::replace(&mut kept.shown, false) && !kept.list.open;
        let took = closed && !kept.waits && kept.text != self.text;
        let changed = std::mem::replace(&mut kept.text, self.text.clone()) != self.text;
        let shows = kept.list.open;
        if self.choose.is_none() || self.text.trim().is_empty() && (kept.waits || changed) {
            // There is nothing to help with. The arrows still open what there is.
            kept.waits = false;
            kept.list.close();
        } else if kept.waits && self.fits() {
            self.open(kept, false);
        } else if changed && !kept.waits {
            // The program did it.
            kept.list.close();
        } else if shows && (self.fits() || self.typed.as_ref() == Some(&kept.of)) {
            // The rows are the same ones or have become more. The cursor stays on its own.
            fn words(item: &Item<usize>) -> Option<&String> {
                item.entry().map(|entry| &entry.label.text)
            }
            let cursor = kept.list.levels[0].cursor;
            let here = cursor.and_then(|at| kept.items.get(at).and_then(words).cloned());
            if self.fits() {
                kept.of.clone_from(&self.text);
            }
            kept.items = self.rows(kept.query.as_ref().filter(|_| self.typed.is_none()));
            kept.list.follow(&kept.items);
            let here = here.as_ref();
            let now = if kept.list.by_typing && !kept.list.pointer {
                // Nobody went anywhere yet. Now there may be another one that fits.
                (self.fits() && self.is_meant(&kept.items)).then_some(0)
            } else {
                here.and_then(|here| {
                    let mut rows = kept.items.iter();
                    rows.position(|item| words(item) == Some(here))
                })
            };
            if kept.waits {
                // Rows of an older text, until there are others. None of them is to be taken by a key.
                kept.list.levels[0].cursor = None;
            } else if now != cursor {
                (kept.list.levels[0].cursor, kept.list.levels[0].fresh) = (now, true);
            }
            if !kept.items.iter().any(|item| item.entry().is_some()) {
                kept.list.close();
            }
        } else if shows {
            kept.list.close();
        }
        took
    }

    /// From here on a press belongs to the arrow. No less than a finger needs.
    fn sign_from(&self, place: Rectangle) -> f32 {
        place.x + place.width - (self.look.arrow.room() + space::SMALL).max(24.0)
    }

    /// Enter goes down while the list is open. Whether it took a row.
    fn takes(&self, kept: &Kept, shell: &mut Shell<'_, Message>) -> bool {
        if kept.waits || self.fresh.get() || kept.list.pointer || kept.of != self.text {
            return false;
        }
        let row = kept.list.levels[0].cursor;
        let item = row.and_then(|row| kept.items.get(row)?.entry());
        if let (Some(entry), Some(choose)) = (item, &self.choose)
            && let super::item::Does::Send(at) = entry.does
        {
            shell.publish(choose(at));
            return true;
        }
        false
    }

    /// Delete on a row that the arrows went to.
    fn removes(&self, kept: &Kept, shell: &mut Shell<'_, Message>) -> bool {
        let walked = !kept.list.by_typing && !kept.list.pointer && !kept.waits;
        let row = kept.list.levels[0].cursor.filter(|_| walked);
        let item = row.and_then(|row| kept.items.get(row)?.entry());
        if let (Some(entry), Some(remove)) = (item, &self.remove)
            && let super::item::Does::Send(at) = entry.does
        {
            shell.publish(remove(self.options[at].clone()));
            return true;
        }
        false
    }
}

fn is_repeat(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(iced_core::keyboard::Event::KeyPressed { repeat: true, .. })
    )
}

fn changed<Message>(shell: &mut Shell<'_, Message>) {
    shell.invalidate_layout();
    shell.request_redraw();
}

impl<T, Message, R> Widget<Message, Theme, R> for Whole<'_, T, Message, R>
where
    T: ToString + Clone,
    Message: Clone,
    R: Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept {
            text: self.text.clone(),
            ..Kept::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        let sign = self.sign.iter().map(Tree::new);
        std::iter::once(Tree::new(&self.content))
            .chain(sign)
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.state.downcast_mut::<Kept>().stale = true;
        let parts: Vec<_> = std::iter::once(&self.content).chain(&self.sign).collect();
        tree.diff_children(&parts);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let kept = tree.state.downcast_mut::<Kept>();
        let took = std::mem::take(&mut kept.stale) && self.follow(kept);
        let content = self.content.as_widget_mut();
        let node = content.layout(&mut tree.children[0], renderer, limits);
        if took {
            let layout = Layout::new(&node);
            content.operate(&mut tree.children[0], layout, renderer, &mut Behind);
        }
        let size = node.size();
        let look = self.see(tree, Layout::new(&node), renderer);
        let place = look.place.unwrap_or(Rectangle::with_size(size));
        tree.state.downcast_mut::<Kept>().place = place;
        let mut parts = vec![node];
        if let (Some(sign), Some(tree)) = (&mut self.sign, tree.children.get_mut(1)) {
            let limits = layout::Limits::new(Size::ZERO, place.size());
            let sign = sign.as_widget_mut().layout(tree, renderer, &limits);
            let x = place.x + place.width - self.look.arrow.right - sign.size().width;
            let y = place.y + (place.height - sign.size().height) / 2.0;
            parts.push(sign.move_to(Point::new(x, y)));
        }
        layout::Node::with_children(size, parts)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let kept = tree.state.downcast_ref::<Kept>();
        self.live.open.set(Some(kept.list.open));
        let has_keys = row_has_keys(&kept.list) && !kept.list.pointer;
        self.live.below.set(has_keys);
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout.child(0), renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        let inside = layout.child(0);
        let kept = tree.state.downcast_mut::<Kept>();
        if kept.list.closed.swallows(event) {
            shell.capture_event();
            return;
        }
        kept.shown = kept.list.open;
        if kept.list.open && pressed(event, Named::Enter) {
            let took = is_repeat(event) || self.takes(kept, shell);
            if !is_repeat(event) {
                kept.list.close();
                kept.waits = false;
                kept.list.closed.note(event);
                changed(shell);
            }
            if took {
                shell.capture_event();
                return;
            }
        } else if kept.list.open && pressed(event, Named::Delete) && self.removes(kept, shell) {
            shell.capture_event();
            return;
        }
        let place = kept.place + Vector::new(layout.bounds().x, layout.bounds().y);
        let on_sign = self.sign.is_some()
            && cursor.is_over(place)
            && cursor.is_over(*viewport)
            && cursor
                .position()
                .is_some_and(|at| at.x >= self.sign_from(place));
        let left = !matches!(event, Event::Mouse(mouse::Event::ButtonPressed(button)) if *button != mouse::Button::Left);
        if on_sign && is_press(event) && left {
            if kept.list.open {
                kept.list.close();
            } else {
                self.open(kept, true);
            }
            let content = self.content.as_widget_mut();
            let child = &mut tree.children[0];
            content.operate(child, inside, renderer, &mut Take(place));
            shell.capture_event();
            changed(shell);
            return;
        }
        let under = if on_sign {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            inside,
            under,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        let fresh = self.fresh.take();
        let was_open = tree.state.downcast_ref::<Kept>().list.open;
        let waits = tree.state.downcast_ref::<Kept>().waits;
        // It is asked with each picture only while something could close.
        let asks = was_open || waits || fresh || opens(event);
        if !asks {
            return;
        }
        let focused = self.see(tree, inside, renderer).focused;
        let kept = tree.state.downcast_mut::<Kept>();
        kept.waits |= fresh;
        if !focused || self.choose.is_none() {
            kept.waits = false;
            if was_open {
                kept.list.close();
                changed(shell);
            }
        } else if !kept.list.open
            && !kept.waits
            && !shell.is_event_captured()
            && opens(event)
            && !pressed(event, Named::Enter)
            && self.fits()
        {
            self.open(kept, true);
            if kept.list.open {
                kept.list.by_typing = false;
                let level = &mut kept.list.levels[0];
                level.cursor = level.near;
                shell.capture_event();
                changed(shell);
            }
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &R,
    ) -> mouse::Interaction {
        let place = tree.state.downcast_ref::<Kept>().place;
        let place = place + Vector::new(layout.bounds().x, layout.bounds().y);
        if self.sign.is_some()
            && cursor.is_over(place)
            && cursor
                .position()
                .is_some_and(|at| at.x >= self.sign_from(place))
        {
            return mouse::Interaction::Pointer;
        }
        let content = self.content.as_widget();
        content.mouse_interaction(
            &tree.children[0],
            layout.child(0),
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let parts = std::iter::once(&self.content).chain(&self.sign);
        for ((part, tree), place) in parts.zip(&tree.children).zip(layout.children()) {
            let part = part.as_widget();
            part.draw(tree, renderer, theme, style, place, cursor, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let Kept {
            list,
            items,
            query,
            place,
            ..
        } = tree.state.downcast_mut::<Kept>();
        let Some(choose) = self.choose.as_ref().filter(|_| list.open) else {
            let content = self.content.as_widget_mut();
            let child = &mut tree.children[0];
            return content.overlay(child, layout.child(0), renderer, viewport, moved);
        };
        let corner = layout.position() - Point::ORIGIN;
        let list: overlay::Element<'b, usize, Theme, R> = overlay::Element::new(Box::new(Open {
            face: *place + corner + moved,
            items,
            state: list,
            on_close: None,
            field: None,
            shape: Shape {
                label: &self.label,
                look: &self.look.list,
                wide: true,
                most: None,
                foot: None,
                typed: Some(Typed {
                    gap: self.look.gap,
                    iced: false,
                    own: true,
                    blank: false,
                    even: true,
                    picture: None,
                    highest: self.look.most,
                    fixed: self.look.fixed,
                    bar: self.look.bar.as_ref(),
                    marks: query.as_ref().filter(|_| self.look.signs),
                }),
                again: false,
                stands: None,
                in_place: false,
                roles: (Role::List, Role::ListItem),
            },
        }));
        Some(list.map(&**choose))
    }
}
