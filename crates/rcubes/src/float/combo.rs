//! One of many values, found by typing.

use std::borrow::Cow;
use std::marker::PhantomData;
use std::rc::Rc;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::text::Renderer;
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget,
    layout, mouse, overlay, renderer,
};
use iced_widget::text::Style;

use super::open::{Open, Shape, Typed};
use super::over::over;
use super::state::State;
use super::typing::{Text, Typing, text_in};
use super::{Entry, Item, is_press};
use crate::Element;
use crate::access::Role;
use crate::focus::{Focused, Live, Marked, Stop};
use crate::icon::{Icon, icon};
use crate::look;
use crate::search::Query;
use crate::theme::{Density, space};

/// One of many values. What is typed finds those in which each word stands, the arrows and Page Up
/// and Down choose one of them, Enter takes it, and Escape leaves everything as it was. A click,
/// the arrow down, Enter or F4 opens the whole list.
///
/// What is typed is no state of the program, so it is kept here with whether the list is open. For
/// a few values there is the [`Select`](super::Select).
pub struct Combo<'a, T: Clone, Message> {
    label: Marked,
    options: Cow<'a, [T]>,
    chosen: Option<T>,
    on_select: Box<dyn Fn(T) -> Message + 'a>,
    placeholder: String,
    empty: String,
    width: Length,
    enabled: bool,
    description: Option<String>,
    id: Option<Id>,
    look: look::Combo,
    fonts: Option<Fonts<'a, T>>,
}

/// The font that the words of a value have in the list, if it is not that of the others.
type Fonts<'a, T> = Box<dyn Fn(&T) -> Option<Font> + 'a>;

impl<'a, T: Clone, Message> Combo<'a, T, Message> {
    /// The label names it for whoever cannot see it, and its letter reaches it. Without options it
    /// is disabled. A program with thousands of them lends them.
    pub fn new(
        label: impl Into<Marked>,
        options: impl Into<Cow<'a, [T]>>,
        chosen: Option<T>,
        on_select: impl Fn(T) -> Message + 'a,
    ) -> Self {
        let options = options.into();
        Self {
            label: label.into(),
            enabled: !options.is_empty(),
            options,
            chosen,
            on_select: Box::new(on_select),
            placeholder: String::new(),
            empty: String::new(),
            width: Length::Fill,
            description: None,
            id: None,
            look: look::Combo::usual(Density::default()),
            fonts: None,
        }
    }

    /// What can be typed, while nothing is.
    #[must_use]
    pub fn placeholder(mut self, words: impl Into<String>) -> Self {
        self.placeholder = words.into();
        self
    }

    /// What the list says when nothing was found. Without it there is no list then.
    #[must_use]
    pub fn empty(mut self, words: impl Into<String>) -> Self {
        self.empty = words.into();
        self
    }

    /// The width. Without this it takes all there is.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// How high it and its entries are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.look = look::Combo::usual(density);
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Combo) -> Self {
        self.look = look;
        self
    }

    /// Writes each value in the list in a font of its own.
    pub(crate) fn fonts(mut self, fonts: impl Fn(&T) -> Option<Font> + 'a) -> Self {
        self.fonts = Some(Box::new(fonts));
        self
    }

    /// Whether it can be used.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled &= enabled;
        self
    }

    /// The letter that reaches it with Alt, from [`Marked`](crate::focus::Marked).
    #[must_use]
    pub fn letter(mut self, letter: Option<char>) -> Self {
        self.label.letter = letter;
        self
    }

    /// What more there is to say than the label.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Names it whatever its label says, and lets an operation find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl<'a, T, Message, R> From<Combo<'a, T, Message>> for Element<'a, Message, R>
where
    T: ToString + Clone + PartialEq + 'a,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(combo: Combo<'a, T, Message>) -> Self {
        let value = combo.chosen.as_ref().map(ToString::to_string);
        let value = value.unwrap_or_default();
        let shows = if value.is_empty() || combo.look.eager {
            combo.placeholder
        } else {
            // Whoever is about to type still sees what is chosen.
            value.clone()
        };
        let typing = Typing {
            input: None,
            value: value.clone(),
            given: None,
            placeholder: shows,
            enabled: combo.enabled,
            width: combo.width,
            id: combo.id.clone(),
            look: combo.look.field.clone(),
            arrow: combo.look.room(),
            short: false,
            says: PhantomData,
        };
        let live = Rc::<Live>::default();
        let mut content = Stop::field(typing, combo.label.text)
            .role(Role::Select)
            .value(value.clone())
            .live(Some(Rc::clone(&live)))
            .letter(combo.label.letter)
            .enabled(combo.enabled)
            .look(combo.look.field.focus);
        if let Some(description) = combo.description {
            content = content.description(description);
        }
        if let Some(id) = combo.id {
            content = content.id(id);
        }
        let (on_select, chosen) = (combo.on_select, combo.chosen);
        let options = Rc::new(combo.options);
        let of = Rc::clone(&options);
        Self::new(Whole {
            content,
            sign: combo.look.signs.then(|| arrow(&combo.look.arrow)),
            options,
            is_chosen: Box::new(move |option| chosen.as_ref() == Some(option)),
            value,
            live,
            stays: false,
            select: Box::new(move |at| on_select(of[at].clone())),
            empty: combo.empty,
            look: combo.look,
            fonts: combo.fonts,
        })
    }
}

/// Says that a list opens here.
pub(super) fn arrow<'a, Message, R>(look: &look::Arrow) -> Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    let color = look.color.clone();
    let sign = icon(Icon::Expand, look.size).style(move |theme: &Theme| Style {
        color: Some(color.style(theme, ())),
    });
    sign.into()
}

/// The field with its arrow, and with its list while that is open.
pub(super) struct Whole<'a, T: Clone, Message, R> {
    pub content: Stop<'a, Message, R>,
    pub sign: Option<Element<'a, Message, R>>,
    pub options: Rc<Cow<'a, [T]>>,
    pub is_chosen: Box<dyn Fn(&T) -> bool + 'a>,
    /// What the closed field holds, in words.
    pub value: String,
    pub live: Rc<Live>,
    /// The list stays open for the next one, and each has a tick.
    pub stays: bool,
    /// Sends an option, by its number.
    pub select: Box<dyn Fn(usize) -> Message + 'a>,
    pub empty: String,
    pub look: look::Combo,
    pub fonts: Option<Fonts<'a, T>>,
}

#[derive(Default)]
struct Kept {
    list: State,
    /// What was found, each with the number of its option.
    items: Vec<Item<usize>>,
    /// What was typed for them.
    query: Option<Query>,
    focused: bool,
    /// The list was open when an event was here last.
    was_open: bool,
    /// The view was built anew, maybe with other options.
    stale: bool,
}

/// Takes the focus away.
struct Unfocus;

impl Operation for Unfocus {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        state.unfocus();
    }
}

fn text_of(tree: &mut Tree) -> &mut Text {
    // The stop, and the field in it.
    text_in(&mut tree.children[0].children[0])
}

impl<T, Message, R> Whole<'_, T, Message, R>
where
    T: ToString + Clone + PartialEq,
    Message: Clone,
    R: Renderer<Font = Font>,
{
    fn is_enabled(&self) -> bool {
        !self.content.info.state.disabled
    }

    fn stop(&self) -> &dyn Widget<Message, Theme, R> {
        &self.content
    }

    fn stop_mut(&mut self) -> &mut dyn Widget<Message, Theme, R> {
        &mut self.content
    }

    fn query(&self, typed: &str) -> Option<Query> {
        if self.look.loose {
            Query::loose(typed)
        } else {
            Query::new(typed)
        }
    }

    fn find(&self, query: Option<&Query>) -> Vec<Item<usize>> {
        let options = self.options.iter().enumerate();
        let found = options.filter_map(|(at, option)| {
            let words = option.to_string();
            if let Some(query) = query
                && !query.finds([words.as_str()])
            {
                return None;
            }
            let chosen = (self.is_chosen)(option);
            let mut entry = Entry::value(words, chosen, at);
            entry.stays = self.stays;
            if self.look.eager && !self.stays {
                // That of iced has no ticks.
                entry.checked = None;
            }
            if let Some(font) = self.fonts.as_ref().and_then(|font| font(option)) {
                entry = entry.font(font, None);
            }
            Some(entry.into())
        });
        let mut items: Vec<Item<usize>> = found.collect();
        if items.is_empty() && !self.empty.is_empty() {
            items.push(Item::Heading(self.empty.clone()));
        }
        items
    }

    /// Opens the list with what fits to the text. Without a text it begins on the chosen one.
    fn open(&self, tree: &mut Tree, pointer: bool, fresh: bool) {
        let typed = std::mem::take(&mut text_of(tree).typed);
        let kept = tree.state.downcast_mut::<Kept>();
        kept.query = self.query(&typed);
        kept.items = self.find(kept.query.as_ref());
        let chosen = |item: &Item<usize>| {
            let entry = item.entry();
            entry.is_some_and(|entry| entry.checked == Some(true))
        };
        let start = if self.look.keeps {
            let last = kept.list.left.filter(|_| !fresh).unwrap_or(0);
            last.min(kept.items.len().saturating_sub(1))
        } else if typed.is_empty() {
            kept.items.iter().position(chosen).unwrap_or(0)
        } else {
            0
        };
        let there = kept
            .items
            .get(start)
            .is_some_and(|item| item.entry().is_some());
        kept.list.pointer = pointer;
        kept.list.begin(&kept.items, there.then_some(start));
        if kept.items.is_empty() {
            kept.list.levels[0].cursor = None;
        }
        text_of(tree).typed = typed;
    }
}

/// Whether the keyboard is on a row of the list, so that the field above has only the letters.
pub(super) fn row_has_keys(list: &State) -> bool {
    list.open && list.levels.first().is_some_and(|all| all.cursor.is_some())
}

/// Whether this key went down, alone.
pub(super) fn pressed(event: &Event, wanted: Named) -> bool {
    matches!(event, Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(key),
        modifiers,
        ..
    }) if *key == wanted && modifiers.is_empty())
}

/// Whether a key opens the list of a field that has the focus.
pub(super) fn opens(event: &Event) -> bool {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(key),
        modifiers,
        repeat: false,
        ..
    }) = event
    else {
        return false;
    };
    match key {
        Named::Enter | Named::F4 => modifiers.is_empty(),
        Named::ArrowDown | Named::ArrowUp => (*modifiers - Modifiers::ALT).is_empty(),
        _ => false,
    }
}

impl<T, Message, R> Widget<Message, Theme, R> for Whole<'_, T, Message, R>
where
    T: ToString + Clone + PartialEq,
    Message: Clone,
    R: Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept::default())
    }

    fn children(&self) -> Vec<Tree> {
        let sign = self.sign.iter().map(Tree::new);
        std::iter::once(Tree::new(self.stop()))
            .chain(sign)
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let kept = tree.state.downcast_mut::<Kept>();
        kept.stale = true;
        if !self.is_enabled() {
            kept.list.close();
        }
        let mut parts: Vec<&dyn Widget<Message, Theme, R>> = vec![self.stop()];
        parts.extend(self.sign.iter().map(Element::as_widget));
        tree.diff_children(&parts);
    }

    fn size(&self) -> Size<Length> {
        self.stop().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        if tree.state.downcast_ref::<Kept>().list.open {
            if std::mem::take(&mut tree.state.downcast_mut::<Kept>().stale) {
                let typed = text_of(tree).typed.clone();
                let kept = tree.state.downcast_mut::<Kept>();
                fn words(item: &Item<usize>) -> Option<&String> {
                    item.entry().map(|entry| &entry.label.text)
                }
                let cursor = kept.list.levels[0].cursor;
                let here = cursor.and_then(|at| kept.items.get(at).and_then(words).cloned());
                let was_empty = kept.items.iter().all(|item| item.entry().is_none());
                kept.query = self.query(&typed);
                kept.items = self.find(kept.query.as_ref());
                kept.list.follow(&kept.items);
                // The cursor stays on its option, wherever that is now.
                let mut found = kept.items.iter();
                let now = here
                    .as_ref()
                    .and_then(|here| found.position(|item| words(item) == Some(here)));
                let first = kept
                    .items
                    .first()
                    .is_some_and(|item| item.entry().is_some());
                let now = now.or((first && (was_empty || here.is_some())).then_some(0));
                let level = &mut kept.list.levels[0];
                if now != cursor {
                    (level.cursor, level.fresh) = (now, true);
                }
            }
        } else {
            // What was typed belongs to the open list.
            let list = &mut tree.state.downcast_mut::<Kept>().list;
            if std::mem::take(&mut list.chose) || !self.look.keeps {
                text_of(tree).typed.clear();
            }
        }
        let node = self
            .stop_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let size = node.size();
        let mut parts = vec![node];
        if let (Some(sign), Some(tree)) = (&mut self.sign, tree.children.get_mut(1)) {
            let limits = layout::Limits::new(Size::ZERO, size);
            let sign = sign.as_widget_mut().layout(tree, renderer, &limits);
            let x = size.width - self.look.arrow.right - sign.size().width;
            let y = (size.height - sign.size().height) / 2.0;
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
        let open = kept.list.open;
        self.live.open.set(Some(open));
        self.live.below.set(row_has_keys(&kept.list));
        self.content.info.state.value = Some(if open {
            text_of(tree).typed.clone()
        } else {
            self.value.clone()
        });
        let layout = layout.child(0);
        let child = &mut tree.children[0];
        self.stop_mut().operate(child, layout, renderer, operation);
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
        let place = layout.child(0);
        if text_of(tree).served.swallows(event) {
            shell.capture_event();
            return;
        }
        let kept = tree.state.downcast_mut::<Kept>();
        // The list has heard all of this frame before the field gets the first of it.
        kept.list.behind = false;
        if kept.list.closed.swallows(event) {
            shell.capture_event();
            return;
        }
        let before = kept.focused;
        // Nothing was found and nothing says so. The keys still belong to the search.
        if kept.list.open && before && kept.items.is_empty() && !self.look.eager {
            let key = |key| pressed(event, key);
            if key(Named::Escape) {
                kept.list.close();
                kept.list.closed.note(event);
                shell.invalidate_layout();
                shell.request_redraw();
            }
            if key(Named::Escape) || key(Named::Enter) {
                shell.capture_event();
                return;
            }
        }
        self.stop_mut().update(
            &mut tree.children[0],
            event,
            place,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if !self.is_enabled() {
            return;
        }
        let mut focused = Focused(false);
        let kept = tree.state.downcast_mut::<Kept>();
        let closed = std::mem::replace(&mut kept.was_open, kept.list.open) && !kept.list.open;
        let child = &mut tree.children[0];
        if closed && self.look.eager {
            self.stop_mut()
                .operate(child, place, renderer, &mut Unfocus);
        }
        self.stop_mut()
            .operate(child, place, renderer, &mut focused);
        let Focused(focused) = focused;
        let fresh = std::mem::take(&mut text_of(tree).fresh);
        let kept = tree.state.downcast_mut::<Kept>();
        kept.focused = focused;
        let was_open = kept.list.open;
        if before != focused {
            // Another text stands in the field now.
            shell.invalidate_layout();
            shell.request_redraw();
        }
        let press = is_press(event)
            && !matches!(event, Event::Mouse(mouse::Event::ButtonPressed(button)) if *button != mouse::Button::Left)
            && cursor.is_over(place.bounds())
            && cursor.is_over(*viewport);
        if !focused {
            if was_open {
                kept.list.close();
                shell.invalidate_layout();
                shell.request_redraw();
            }
            return;
        }
        let sign = self.sign.is_some()
            && layout.children().nth(1).is_some_and(|sign| {
                let least = sign.bounds().x - space::SMALL;
                cursor.position().is_some_and(|at| at.x >= least)
            });
        if press && was_open && sign {
            kept.list.close();
        } else if fresh
            || !was_open
                && (press
                    || self.look.eager && !before
                    || !shell.is_event_captured() && opens(event))
        {
            self.open(tree, press, fresh);
            shell.capture_event();
        } else {
            return;
        }
        shell.invalidate_layout();
        shell.request_redraw();
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &R,
    ) -> mouse::Interaction {
        if let Some(sign) = layout.children().nth(1)
            && self.is_enabled()
            && cursor.is_over(layout.bounds())
            && let Some(at) = cursor.position()
            && at.x >= sign.bounds().x - space::SMALL
        {
            return mouse::Interaction::Pointer;
        }
        let (child, place) = (&tree.children[0], layout.child(0));
        self.stop()
            .mouse_interaction(child, place, cursor, viewport, renderer)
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
        let mut places = layout.children();
        let parts = std::iter::once(self.stop()).chain(self.sign.iter().map(Element::as_widget));
        for (part, tree) in parts.zip(&tree.children) {
            if let Some(place) = places.next() {
                part.draw(tree, renderer, theme, style, place, cursor, viewport);
            }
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
        let Tree {
            state, children, ..
        } = tree;
        let Kept {
            list, items, query, ..
        } = state.downcast_mut::<Kept>();
        // The menu of the field for the right mouse button.
        let (field, info) = self.content.parts();
        let (field, place) = (field.as_widget_mut(), layout.child(0));
        let tree = &mut children[0].children[0];
        let menu = field.overlay(tree, place, renderer, viewport, moved);
        if !list.open || items.is_empty() {
            return menu;
        }
        let list: overlay::Element<'b, usize, Theme, R> = overlay::Element::new(Box::new(Open {
            face: layout.bounds() + moved,
            items,
            state: list,
            on_close: None,
            field: None,
            shape: Shape {
                stands: None,
                in_place: false,
                label: &info.label,
                look: &self.look.list,
                wide: true,
                most: None,
                foot: None,
                typed: Some(Typed {
                    gap: self.look.gap,
                    iced: self.look.eager,
                    own: false,
                    highest: self.look.most,
                    fixed: self.look.fixed,
                    bar: self.look.bar.as_ref(),
                    marks: query.as_ref().filter(|_| self.look.signs),
                }),
                again: false,
                roles: (Role::List, Role::ListItem),
            },
        }));
        over(Some(list.map(&*self.select)), menu, layout.bounds() + moved)
    }
}
