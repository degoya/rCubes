//! One of many values, found by typing.

use std::borrow::Cow;
use std::rc::Rc;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::text::{LineHeight, Renderer};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget,
    layout, mouse, overlay, renderer,
};
use iced_widget::text_input::{State as Caret, Value};
use iced_widget::{TextInput, text::Style};

use super::open::{Open, Shape, Typed};
use super::state::State;
use super::{Entry, Item, is_press};
use crate::Element;
use crate::access::Role;
use crate::focus::{Focused, Marked, Stop};
use crate::icon::{Icon, icon};
use crate::look;
use crate::search::{Query, folded};
use crate::theme::{Colors, Density, Role as Color, space};

/// How large the arrow is, as that of a [`Select`](super::Select).
const ARROW: f32 = 14.0;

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
}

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
            placeholder: shows,
            enabled: combo.enabled,
            width: combo.width,
            id: combo.id.clone(),
            look: combo.look.clone(),
        };
        let mut content = Stop::field(typing, combo.label.text)
            .role(Role::Select)
            .value(value)
            .letter(combo.label.letter)
            .enabled(combo.enabled)
            .look(combo.look.field.focus);
        if let Some(description) = combo.description {
            content = content.description(description);
        }
        if let Some(id) = combo.id {
            content = content.id(id);
        }
        let on_select = combo.on_select;
        let options = Rc::new(combo.options);
        let of = Rc::clone(&options);
        Self::new(Whole {
            content,
            sign: (combo.look.signs).then(|| {
                let sign = icon(Icon::Expand, ARROW).style(|theme: &Theme| Style {
                    color: Some(Colors::of(theme).get(Color::TextMuted).into()),
                });
                sign.into()
            }),
            options,
            chosen: combo.chosen,
            select: Box::new(move |at| on_select(of[at].clone())),
            empty: combo.empty,
            look: combo.look,
        })
    }
}

/// The field. It keeps what was typed, because nobody would save that.
struct Typing<'a, R: Renderer> {
    /// Made when it is laid out: only then it is known what was typed.
    input: Option<(String, TextInput<'a, String, Theme, R>)>,
    value: String,
    placeholder: String,
    enabled: bool,
    width: Length,
    id: Option<Id>,
    look: look::Combo,
}

/// What stands in the field now.
#[derive(Default)]
struct Text {
    typed: String,
    /// It was typed since somebody looked.
    fresh: bool,
}

type Written<R> = Caret<<R as Renderer>::Paragraph>;

impl<R: Renderer<Font = Font>> Typing<'_, R> {
    fn make<'b>(&self, typed: &str) -> TextInput<'b, String, Theme, R> {
        let look::Field {
            paint,
            padding,
            text,
            font,
            line,
            ..
        } = &self.look.field;
        let mut padding = *padding;
        if self.look.signs {
            padding.right += ARROW + space::SMALL;
        }
        let paint = paint.clone();
        // no-label: the stop around it has the label
        let mut input = TextInput::new(&self.placeholder, typed)
            .on_input_maybe(self.enabled.then_some(|text| text))
            .padding(padding)
            .width(self.width)
            .style(move |theme: &Theme, status| paint.style(theme, status));
        if let Some(size) = text {
            input = input.size(*size);
        }
        if let Some(font) = font {
            input = input.font(*font);
        }
        if let Some(line) = line {
            input = input.line_height(LineHeight::Absolute((*line).into()));
        }
        if let Some(id) = &self.id {
            input = input.id(id.clone());
        }
        input
    }
}

impl<Message, R: Renderer<Font = Font>> Widget<Message, Theme, R> for Typing<'_, R> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Text>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Text::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree {
            tag: tree::Tag::of::<Written<R>>(),
            state: tree::State::new(Written::<R>::new()),
            children: Vec::new(),
        }]
    }

    fn diff(&self, _: &mut Tree) {}

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let text = tree.state.downcast_ref::<Text>();
        let child = &mut tree.children[0];
        let focused = child.state.downcast_ref::<Written<R>>().is_focused();
        // Once it is painted it knows its status, and a new one would look disabled.
        let mut input = match self.input.take() {
            Some((typed, input)) if typed == text.typed => input,
            _ => self.make(&text.typed),
        };
        let value = (!focused).then(|| Value::new(&self.value));
        let node = input.layout(child, renderer, limits, value.as_ref());
        self.input = Some((text.typed.clone(), input));
        node
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        if let Some((_, input)) = &mut self.input {
            let input: &mut dyn Widget<String, Theme, R> = input;
            input.operate(&mut tree.children[0], layout, renderer, operation);
        }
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
        let Some((_, input)) = &mut self.input else {
            return;
        };
        let mut texts = Vec::new();
        let mut inner = Shell::new(&mut texts);
        let child = &mut tree.children[0];
        input.update(
            child, event, layout, cursor, renderer, clipboard, &mut inner, viewport,
        );
        if inner.is_event_captured() {
            shell.capture_event();
        }
        shell.request_redraw_at(inner.redraw_request());
        shell.request_input_method(inner.input_method());
        if let Some(typed) = texts.pop() {
            let text = tree.state.downcast_mut::<Text>();
            *text = Text { typed, fresh: true };
            shell.invalidate_layout();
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
        let input = self.input.as_ref();
        input.map_or(mouse::Interaction::None, |(_, input)| {
            let input: &dyn Widget<String, Theme, R> = input;
            input.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
        })
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let child = &tree.children[0];
        let focused = child.state.downcast_ref::<Written<R>>().is_focused();
        let value = (!focused).then(|| Value::new(&self.value));
        if let Some((_, input)) = &self.input {
            let value = value.as_ref();
            input.draw(child, renderer, theme, layout, cursor, value, viewport);
        }
    }
}

impl<'a, Message: 'a, R> From<Typing<'a, R>> for Element<'a, Message, R>
where
    R: Renderer<Font = Font> + 'a,
{
    fn from(typing: Typing<'a, R>) -> Self {
        Self::new(typing)
    }
}

/// The field with its arrow, and with its list while that is open.
struct Whole<'a, T: Clone, Message, R> {
    content: Stop<'a, Message, R>,
    sign: Option<Element<'a, Message, R>>,
    options: Rc<Cow<'a, [T]>>,
    chosen: Option<T>,
    /// Sends an option, by its number.
    select: Box<dyn Fn(usize) -> Message + 'a>,
    empty: String,
    look: look::Combo,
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
    let typing = &mut tree.children[0].children[0];
    typing.state.downcast_mut::<Text>()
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

    fn find(&self, query: Option<&Query>) -> Vec<Item<usize>> {
        let options = self.options.iter().enumerate();
        let found = options.filter_map(|(at, option)| {
            let words = option.to_string();
            if let Some(query) = query
                && !query.finds_in(&folded(&words))
            {
                return None;
            }
            let chosen = self.chosen.as_ref() == Some(option);
            let mut entry = Entry::value(words, chosen, at);
            if self.look.eager {
                // That of iced has no ticks.
                entry.checked = None;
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
    fn open(&self, tree: &mut Tree, pointer: bool) {
        let typed = std::mem::take(&mut text_of(tree).typed);
        let kept = tree.state.downcast_mut::<Kept>();
        kept.query = Query::new(&typed);
        kept.items = self.find(kept.query.as_ref());
        let chosen = |item: &Item<usize>| {
            let entry = item.entry();
            entry.is_some_and(|entry| entry.checked == Some(true))
        };
        let start = if typed.is_empty() {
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

/// Whether this key went down, alone.
fn pressed(event: &Event, wanted: Named) -> bool {
    matches!(event, Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(key),
        modifiers,
        ..
    }) if *key == wanted && modifiers.is_empty())
}

/// Whether a key opens the list of a field that has the focus.
fn opens(event: &Event) -> bool {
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
                kept.query = Query::new(&typed);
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
            text_of(tree).typed.clear();
        }
        let node = self
            .stop_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let size = node.size();
        let mut parts = vec![node];
        if let (Some(sign), Some(tree)) = (&mut self.sign, tree.children.get_mut(1)) {
            let limits = layout::Limits::new(Size::ZERO, size);
            let sign = sign.as_widget_mut().layout(tree, renderer, &limits);
            let x = size.width - space::SMALL - sign.size().width;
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
        let open = tree.state.downcast_ref::<Kept>().list.open;
        self.content.info.state.expanded = Some(open);
        let chosen = self.chosen.as_ref().map(ToString::to_string);
        self.content.info.state.value = Some(if open {
            text_of(tree).typed.clone()
        } else {
            chosen.unwrap_or_default()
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
        let place = layout.child(0);
        let kept = tree.state.downcast_mut::<Kept>();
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
            self.open(tree, press);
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
        _: &R,
        _: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let Kept {
            list, items, query, ..
        } = tree.state.downcast_mut::<Kept>();
        if !list.open || items.is_empty() {
            return None;
        }
        let list: overlay::Element<'b, usize, Theme, R> = overlay::Element::new(Box::new(Open {
            face: layout.bounds() + moved,
            items,
            state: list,
            on_close: None,
            field: None,
            shape: Shape {
                label: &self.content.info.label,
                look: &self.look.list,
                wide: true,
                most: None,
                typed: Some(Typed {
                    gap: self.look.gap,
                    iced: self.look.eager,
                    highest: self.look.most,
                    fixed: self.look.fixed,
                    bar: self.look.bar.as_ref(),
                    marks: query.as_ref().filter(|_| self.look.signs),
                }),
                again: false,
                roles: (Role::List, Role::ListItem),
            },
        }));
        Some(list.map(&*self.select))
    }
}
