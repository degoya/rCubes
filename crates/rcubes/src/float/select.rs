//! Shows the chosen one of a list, and opens the list.

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::text::{LineHeight, Shaping};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Alignment, Clipboard, Event, Font, Layout, Length, Rectangle, Shell, Size, Theme, Vector,
    Widget, border, layout, mouse, overlay, renderer, text, window,
};
use iced_widget::pick_list::{Handle, Icon as Sign};
use iced_widget::{Container, Row, Space, Stack};

use super::open::{Open, Shape};
use super::state::State;
use super::{Entry, Item, is_press};
use crate::Element;
use crate::access::Role;
use crate::focus::{Focused, Marked, Stop, neighbours};
use crate::icon::{Glyph, Icon, icon};
use crate::input::dotted_if;
use crate::look;
use crate::text::{muted, shortened};
use crate::theme::{Colors, Density, RADIUS, Role as Color, space};

/// A longer list scrolls. The half row shows that there is more.
const MOST: f32 = 12.5;

/// One of several values. The arrows change it, as in Windows; a click, Enter, Space, F4 or Alt
/// with an arrow opens the list. It begins on the chosen value, a letter leads to the next value
/// that begins with it, Enter takes it and Escape leaves everything as it was.
///
/// The list is no state of the program, so it is kept here whether it is open.
pub struct Select<'a, T, Message> {
    pub(crate) label: Marked,
    pub(crate) options: Vec<T>,
    chosen: Option<T>,
    on_select: Box<dyn Fn(T) -> Message + 'a>,
    placeholder: String,
    width: Length,
    density: Density,
    enabled: bool,
    description: Option<String>,
    id: Option<Id>,
    on_open: Option<Message>,
    on_close: Option<Message>,
    begins_open: bool,
    look: Option<look::Select>,
}

impl<'a, T, Message> Select<'a, T, Message> {
    /// The label names it for whoever cannot see it, and its letter reaches it. Without options it
    /// is disabled.
    pub fn new(
        label: impl Into<Marked>,
        options: impl Into<Vec<T>>,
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
            width: Length::Fill,
            density: Density::default(),
            description: None,
            id: None,
            on_open: None,
            on_close: None,
            begins_open: false,
            look: None,
        }
    }

    /// Stands there while nothing is chosen.
    #[must_use]
    pub fn placeholder(mut self, words: impl Into<String>) -> Self {
        self.placeholder = words.into();
        self
    }

    /// The width. Without this it takes all there is. A value that has too little room is
    /// [shortened](crate::text::shortened).
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// How high it and its entries are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Its list is open from the first moment on: somebody asked for it in a cell.
    pub(crate) fn begins_open(mut self) -> Self {
        self.begins_open = true;
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Select) -> Self {
        self.look = Some(look);
        self
    }

    /// What is sent when its list opens, for a program that looks up the options anew then. It needs
    /// at least one before: without options it is disabled and does not open.
    #[must_use]
    pub fn on_open(mut self, on_open: Message) -> Self {
        self.on_open = Some(on_open);
        self
    }

    /// What is sent when its list closes. After a choice it comes besides the message of the value,
    /// but not with a [`look`](Self::look): the list of iced sends only that of the value then. It
    /// does not come when the select leaves the view while its list is open.
    #[must_use]
    pub fn on_close(mut self, on_close: Message) -> Self {
        self.on_close = Some(on_close);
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

impl<'a, T, Message, Renderer> From<Select<'a, T, Message>> for Element<'a, Message, Renderer>
where
    T: ToString + Clone + PartialEq + 'a,
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    fn from(mut select: Select<'a, T, Message>) -> Self {
        if let Some(look) = select.look.take() {
            return painted(select, look);
        }
        let chosen = select.chosen.as_ref();
        let send = |option: &T| (select.on_select)(option.clone());
        let items = select.options.iter().map(|option| {
            let is_chosen = chosen == Some(option);
            Entry::value(option.to_string(), is_chosen, send(option)).into()
        });
        let value = chosen.map(ToString::to_string);
        let words = shortened(value.clone().unwrap_or(select.placeholder)).width(Length::Fill);
        let words = if value.is_some() && select.enabled {
            words
        } else {
            words.style(muted)
        };
        // The arrow is as large as a note beside the usual size of the text.
        let face = Row::new()
            .push(words)
            .push(icon(Icon::Expand, 14))
            .spacing(space::SMALL)
            .align_y(Alignment::Center);
        let face = Container::new(face)
            .padding([0.0, space::SMALL])
            .width(select.width)
            .center_y(select.density.control());
        let face = dotted_if(!select.enabled, RADIUS, face);
        let (before, after) = neighbours(&select.options, chosen);
        let mut stop = Stop::choice(face, select.label.text, before.map(send), after.map(send))
            .value(value.unwrap_or_default())
            .letter(select.label.letter)
            .enabled(select.enabled);
        if let Some(description) = select.description {
            stop = stop.description(description);
        }
        Self::new(Closed {
            items: items.collect(),
            content: match select.id {
                Some(id) => stop.id(id),
                None => stop,
            },
            list: look::Menu::usual(select.density),
            on_open: select.on_open,
            on_close: select.on_close,
            begins_open: select.begins_open,
        })
    }
}

/// iced's own pick list with the look of a program.
fn painted<'a, T, Message, Renderer>(
    select: Select<'a, T, Message>,
    look: look::Select,
) -> Element<'a, Message, Renderer>
where
    T: ToString + Clone + PartialEq + 'a,
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    let chosen = select.chosen.as_ref();
    let send = |option: &T| (select.on_select)(option.clone());
    let (before, after) = neighbours(&select.options, chosen);
    let (before, after) = (before.map(send), after.map(send));
    let value = chosen.map(ToString::to_string).unwrap_or_default();
    let look::Select {
        face,
        list,
        padding,
        text,
        font,
        handle,
        focus,
    } = look;
    // no-keyboard: the stop goes round it
    let mut field = iced_widget::pick_list(select.options, select.chosen, select.on_select)
        .placeholder(select.placeholder)
        .width(select.width)
        .padding(padding)
        .style(move |theme, status| face.style(theme, status))
        .menu_style(move |theme| list.style(theme, ()));
    if let Some(size) = text {
        field = field.text_size(size);
    }
    if let Some(font) = font {
        field = field.font(font);
    }
    if let Some((Glyph { code, font }, size)) = handle {
        field = field.handle(Handle::Static(Sign {
            font,
            code_point: code,
            size: Some(size),
            line_height: LineHeight::Relative(1.0),
            shaping: Shaping::Basic,
        }));
    }
    if let Some(on_open) = select.on_open {
        field = field.on_open(on_open);
    }
    if let Some(on_close) = select.on_close {
        field = field.on_close(on_close);
    }
    // iced has no disabled one, so something lies over it that takes the pointer.
    let cover = (!select.enabled).then(|| {
        let space = Space::new().width(Length::Fill).height(Length::Fill);
        iced_widget::opaque(space)
    });
    let field = Stack::new().push(field).push(cover);
    let mut stop = Stop::choice(field, select.label.text, before, after)
        .value(value)
        .letter(select.label.letter)
        .enabled(select.enabled)
        .look(focus);
    if let Some(description) = select.description {
        stop = stop.description(description);
    }
    match select.id {
        Some(id) => stop.id(id).into(),
        None => stop.into(),
    }
}

/// The field, with its list while that is open.
struct Closed<'a, Message, Renderer> {
    content: Stop<'a, Message, Renderer>,
    items: Vec<Item<Message>>,
    list: look::Menu,
    on_open: Option<Message>,
    on_close: Option<Message>,
    begins_open: bool,
}

#[derive(Default)]
struct Kept {
    list: State,
    over: bool,
    /// Whether the program knows it to be open.
    told: bool,
}

impl<Message, Renderer> Closed<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: text::Renderer<Font = Font>,
{
    fn is_enabled(&self) -> bool {
        !self.content.info.state.disabled
    }

    /// The chosen one, else the first.
    fn start(&self) -> Option<usize> {
        let chosen = |item: &Item<Message>| {
            let entry = item.entry();
            entry.is_some_and(|entry| entry.checked == Some(true))
        };
        Some(self.items.iter().position(chosen).unwrap_or(0))
    }

    fn stop(&self) -> &dyn Widget<Message, Theme, Renderer> {
        &self.content
    }

    fn stop_mut(&mut self) -> &mut dyn Widget<Message, Theme, Renderer> {
        &mut self.content
    }
}

/// Whether a key opens the list of a select that has the focus.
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
        Named::Enter | Named::Space | Named::F4 => modifiers.is_empty(),
        Named::ArrowDown | Named::ArrowUp => *modifiers == Modifiers::ALT,
        _ => false,
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Closed<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        let mut kept = Kept::default();
        if self.begins_open && self.is_enabled() {
            kept.list.begin(&self.items, self.start());
        }
        tree::State::new(kept)
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(self.stop())]
    }

    fn diff(&self, tree: &mut Tree) {
        let list = &mut tree.state.downcast_mut::<Kept>().list;
        if list.open && self.is_enabled() {
            list.follow(&self.items);
        } else {
            list.close();
        }
        tree.diff_children(&[self.stop()]);
    }

    fn size(&self) -> Size<Length> {
        self.stop().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.stop().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let child = &mut tree.children[0];
        self.stop_mut().layout(child, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let open = tree.state.downcast_ref::<Kept>().list.open;
        self.content.info.state.expanded = Some(open);
        let child = &mut tree.children[0];
        self.stop_mut().operate(child, layout, renderer, operation);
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
        if kept.list.closed.swallows(event) {
            shell.capture_event();
            return;
        }
        // The list closes itself in many ways, and each of them ends in a frame.
        if std::mem::replace(&mut kept.told, kept.list.open) != kept.list.open {
            let message = if kept.told {
                &self.on_open
            } else {
                &self.on_close
            };
            if let Some(message) = message {
                shell.publish(message.clone());
            }
        }
        let child = &mut tree.children[0];
        let stop = self.stop_mut();
        stop.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        if !self.is_enabled() {
            return;
        }
        let over = cursor.is_over(layout.bounds()) && cursor.is_over(*viewport);
        let frame = matches!(event, Event::Window(window::Event::RedrawRequested(_)));
        if (frame || matches!(event, Event::Mouse(_)))
            && std::mem::replace(&mut kept.over, over) != over
            && !frame
        {
            shell.request_redraw();
        }
        if shell.is_event_captured() {
            return;
        }
        let other = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(button)) if *button != mouse::Button::Left
        );
        let press = is_press(event) && !other && over;
        let key = opens(event) && {
            let mut focused = Focused(false);
            let stop = self.stop_mut();
            stop.operate(child, layout, renderer, &mut focused);
            focused.0
        };
        if press || key {
            kept.list.pointer = press;
            kept.list.begin(&self.items, self.start());
            shell.capture_event();
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        if self.is_enabled() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let kept = tree.state.downcast_ref::<Kept>();
        let colors = Colors::of(theme);
        let edge = if kept.list.open {
            colors.accent_text()
        } else if kept.over {
            colors.get(Color::Text)
        } else {
            colors.field_border()
        };
        // A disabled one has its dots instead.
        if self.is_enabled() {
            let ground = renderer::Quad {
                bounds: layout.bounds(),
                border: border::rounded(RADIUS).width(1.0).color(edge),
                ..renderer::Quad::default()
            };
            let surface: iced_core::Color = colors.get(Color::Surface).into();
            renderer.fill_quad(ground, surface);
        }
        let ink = if self.is_enabled() {
            Color::Text
        } else {
            Color::TextMuted
        };
        let style = renderer::Style {
            text_color: colors.get(ink).into(),
        };
        let child = &tree.children[0];
        self.stop()
            .draw(child, renderer, theme, &style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _: &Renderer,
        _: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = &mut tree.state.downcast_mut::<Kept>().list;
        if !state.open {
            return None;
        }
        Some(overlay::Element::new(Box::new(Open {
            face: layout.bounds() + moved,
            items: &self.items,
            state,
            on_close: None,
            field: None,
            shape: Shape {
                stands: None,
                in_place: false,
                label: &self.content.info.label,
                look: &self.list,
                wide: true,
                most: Some(MOST),
                foot: None,
                typed: None,
                again: false,
                roles: (Role::List, Role::ListItem),
            },
        })))
    }
}
