//! A dialog over the page.

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::layout::Limits;
use iced_core::text::Renderer;
use iced_core::time::Instant;
use iced_core::widget::operation::Scrollable;
use iced_core::widget::operation::scrollable::AbsoluteOffset;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Event, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme, Vector,
    Widget, border, mouse, touch,
};
use iced_widget::container::Style;
use iced_widget::{Container, Scrollable as Scroll, Stack, opaque};

use super::Buttons;
use super::placed::{Lay, Placed};
use crate::Element;
use crate::access::Role as Kind;
use crate::float::paint::shadow;
use crate::focus::{Area, PAUSE, Wants, tab};
use crate::icon::Icon;
use crate::input::icon_button;
use crate::look;
use crate::notice::said;
use crate::text::{Cut, Size as Step, shortened};
use crate::theme::{Colors, Density, RADIUS_LARGE, RING_GAP, RING_WIDTH, Role, space};

/// The usual width. Lines of about 60 letters are easy to read.
const WIDTH: f32 = 480.0;
/// A longer title pushes away what the dialog is about.
const TITLE_LINES: u16 = 3;
/// The room of the ring round what stands at the edge of the content.
const RING: f32 = RING_GAP + RING_WIDTH;
/// How far an arrow scrolls.
const STEP: f32 = 40.0;

/// A dialog, made by [`dialog`] or [`question`]. The program shows it as long as it is open and puts
/// it above the page with [`over`].
///
/// The focus begins on the first control of the content, else on the first button, and where
/// something can be lost on the [safe answer](Buttons::danger). Afterwards it is back where it was.
/// Where the window is low the content scrolls, also with the arrows and Page Up and Down, while the
/// title and the buttons stay. For 0.4 seconds after it opens it takes no click, because the second
/// click of a double click would answer a question that nobody has read. No key but Tab goes on to what lies below, nor to the program.
pub struct Dialog<'a, Message, Renderer = iced_widget::Renderer> {
    title: String,
    content: Element<'a, Message, Renderer>,
    description: Option<String>,
    buttons: Buttons<Message>,
    close: Option<(String, Message)>,
    width: f32,
    density: Density,
    unasked: bool,
    id: Option<Id>,
    /// The content scrolls and has its buttons itself, and this is what Escape sends without a cross.
    pub(super) whole: Option<Option<Message>>,
    head: Option<Element<'a, Message, Renderer>>,
    fixed: bool,
    /// As high as the window lets it, and as wide.
    fills: (bool, bool),
    look: look::Dialog,
}

/// A dialog with any content. The title says in a few words what it is about, and names it: one with
/// another title is another dialog, unless both have the same [`id`](Dialog::id). Long names of files
/// belong into the content.
pub fn dialog<'a, Message, R>(
    title: impl Into<String>,
    content: impl Into<Element<'a, Message, R>>,
) -> Dialog<'a, Message, R> {
    Dialog {
        title: title.into(),
        content: content.into(),
        description: None,
        buttons: Buttons::new(),
        close: None,
        width: WIDTH,
        density: Density::default(),
        unasked: false,
        id: None,
        whole: None,
        head: None,
        fixed: false,
        fills: (false, false),
        look: look::Dialog::default(),
    }
}

/// A dialog that only says something and waits for an answer. The words are told to whoever cannot
/// see them, too.
pub fn question<'a, Message, R>(
    title: impl Into<String>,
    words: impl Into<String>,
) -> Dialog<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    let words = words.into();
    let shown = shortened(words.clone()).cut(Cut::Lines(u16::MAX));
    Dialog {
        description: Some(words),
        ..dialog(title, shown.width(Length::Fill))
    }
}

/// The page with the dialogs that are open, the last one on top. Always call it, also without a
/// dialog: then the page keeps its scrolling, its caret and its focus when one opens. While one is
/// open the page is seen and gets neither the pointer nor keys.
///
/// It goes inside of the [`Window`](crate::focus::Window).
pub fn over<'a, Message, R, D>(
    page: impl Into<Element<'a, Message, R>>,
    dialogs: impl IntoIterator<Item = D>,
) -> Element<'a, Message, R>
where
    D: Into<Element<'a, Message, R>>,
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    let stack = Stack::new().push(page);
    let stack = stack.extend(dialogs.into_iter().map(Into::into));
    stack.width(Length::Fill).height(Length::Fill).into()
}

impl<'a, Message, R> Dialog<'a, Message, R> {
    /// Its buttons. They stay in sight when the content scrolls.
    #[must_use]
    pub fn buttons(mut self, buttons: Buttons<Message>) -> Self {
        self.buttons = buttons;
        self
    }

    /// The cross in the corner with its name, and what Escape sends. Without it Escape does the
    /// same as [Cancel](Buttons::cancel), and nothing when there is no Cancel either.
    #[must_use]
    pub fn close(mut self, name: impl Into<String>, on_close: Message) -> Self {
        self.close = Some((name.into(), on_close));
        self
    }

    /// Something of the program in the place of the title, such as one with a sign before it. The title
    /// still names the dialog for whoever cannot see it.
    #[must_use]
    pub fn head(mut self, head: impl Into<Element<'a, Message, R>>) -> Self {
        self.head = Some(head.into());
        self
    }

    /// The content does not scroll, for one that does it itself, such as a table. It gets the room that
    /// the title and the buttons leave.
    #[must_use]
    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }

    /// As large as the window lets it, for a list or a table to work in. The content is
    /// [`fixed`](Self::fixed) then and can fill the height, too.
    #[must_use]
    pub fn fills(mut self) -> Self {
        (self.fixed, self.fills) = (true, (true, true));
        self
    }

    /// As high as the window lets it and no wider than its [`width`](Self::width), for a long list. The
    /// content is [`fixed`](Self::fixed) then and can fill the height.
    #[must_use]
    pub fn fills_height(mut self) -> Self {
        (self.fixed, self.fills.0) = (true, true);
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Dialog) -> Self {
        self.look = look;
        self
    }

    /// How wide it gets at most, else 480. It never touches the edge of the window.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// How high its buttons are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Nobody asked for it, so it takes no key but Escape until the keys have rested for a moment,
    /// as [`Area::unasked`] says.
    #[must_use]
    pub fn unasked(mut self) -> Self {
        self.unasked = true;
        self
    }

    /// Names it whatever its title says.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl<'a, Message, R> From<Dialog<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(dialog: Dialog<'a, Message, R>) -> Self {
        let cancel = dialog.buttons.cancel.as_ref().map(|(_, on)| on.clone());
        let cancel = cancel.or(dialog.whole.clone().flatten());
        let on_escape = dialog.close.as_ref().map(|(_, on)| on.clone()).or(cancel);
        let look = dialog.look;
        let title = dialog.head.unwrap_or_else(|| {
            let title = shortened(dialog.title.clone()).cut(Cut::Lines(TITLE_LINES));
            let title = match look.title.0 {
                Some(size) => title.points(size),
                None => title.size(Step::Heading),
            };
            match look.title.1 {
                Some(font) => title.font(font),
                None => title,
            }
            .into()
        });
        let ring = if dialog.fixed { 0.0 } else { RING };
        let (fills, wide) = dialog.fills;
        let height = if fills { Length::Fill } else { Length::Shrink };
        let content = Container::new(dialog.content)
            .padding(ring)
            .width(Length::Fill)
            .height(height);
        let content: Self = if dialog.whole.is_some() || dialog.fixed {
            content.into()
        } else {
            let content = Scroll::new(content).width(Length::Fill);
            content.spacing(space::TINY).into()
        };
        let close = dialog.close.map(|(name, on_close)| {
            let cross = icon_button(Icon::Close, name, Some(on_close));
            let cross = cross.density(dialog.density);
            match look.close {
                Some(look) => cross.look(look),
                None => cross,
            }
        });
        let mut buttons = dialog.buttons.density(dialog.density);
        buttons.looks = look.buttons;
        let spacing = look.spacing;
        let card = Placed {
            parts: vec![
                title,
                content,
                buttons.into(),
                // Last for Tab, so the focus does not begin here.
                close.into(),
            ],
            place: Box::new(move |lay, room| place(lay, room, spacing, ring, fills)),
            keys: Vec::new(),
            row: false,
            width: Length::Fill,
        };
        let card = Container::new(Self::new(card))
            .padding(look.padding)
            .max_width(if wide { f32::INFINITY } else { dialog.width })
            .style(move |theme| look.card.style(theme, ()));
        let behind = move |card: Self| {
            let whole = Container::new(card)
                .padding(look.margin)
                .center(Length::Fill)
                .style(move |theme| look.behind.style(theme, ()));
            opaque(whole)
        };
        if look.program {
            let card = match dialog.id {
                Some(id) => card.id(id),
                None => card,
            };
            let title = dialog.title;
            return behind(said(card, Kind::Dialog, title, dialog.description, None));
        }
        let keys = Self::new(Keys {
            content: card.into(),
            on_escape,
        });
        let mut area = Area::new(keys, dialog.title);
        if let Some(description) = dialog.description {
            area = area.description(description);
        }
        if let Some(id) = dialog.id {
            area = area.id(id);
        }
        if dialog.unasked {
            area = area.unasked();
        }
        behind(area.into())
    }
}

pub(crate) fn card_style(theme: &Theme) -> Style {
    let colors = Colors::of(theme);
    let edge = border::rounded(RADIUS_LARGE).width(1);
    Style::from(Color::from(colors.get(Role::Surface)))
        .border(edge.color(Color::from(colors.field_border())))
        .shadow(shadow())
}

/// The buttons get their height first, then the title, and the content what is left.
fn place(
    lay: Lay<'_>,
    room: Size,
    (after_head, before_buttons): (f32, f32),
    ring: f32,
    fills: bool,
) -> (Size, Vec<Point>) {
    let up_to = |width: f32, height: f32| {
        let most = Size::new(width.max(0.0), height.max(0.0));
        // As high as it is, also when it would like to fill the window.
        Limits::with_compression(Size::ZERO, most, Size::new(false, true))
    };
    let with = |size: Size, gap: f32| {
        if size.height > 0.0 {
            size.height + gap
        } else {
            0.0
        }
    };
    let close = lay(3, up_to(room.width, room.height));
    let beside = if close.width > 0.0 {
        close.width + space::SMALL
    } else {
        0.0
    };
    let buttons = lay(2, up_to(room.width, room.height));
    let above = with(buttons, before_buttons);
    let left = room.height - above;
    let title = lay(0, up_to(room.width - beside, left));
    let head = Size::new(room.width, title.height.max(close.height));
    let below = with(head, after_head);
    let left = left - below + 2.0 * ring;
    let limits = if fills {
        Limits::new(Size::ZERO, Size::new(room.width, left.max(0.0)))
    } else {
        up_to(room.width + 2.0 * ring, left)
    };
    let content = lay(1, limits);
    let end = below + content.height - 2.0 * ring;
    let height = end + above;
    let places = vec![
        Point::new(0.0, ((close.height - title.height) / 2.0).max(0.0)),
        Point::new(-ring, below - ring),
        Point::new(0.0, end + before_buttons),
        Point::new(room.width - close.width, 0.0),
    ];
    (Size::new(room.width, height), places)
}

/// Takes all keys that nothing in the dialog took, and the clicks that come too early.
struct Keys<'a, Message, Renderer> {
    content: Element<'a, Message, Renderer>,
    on_escape: Option<Message>,
}

/// When the dialog came into the view.
struct Opened(Instant);

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Keys<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    pass_on!(
        children,
        size,
        layout,
        operate,
        mouse_interaction,
        draw,
        overlay
    );

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Opened>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Opened(crate::clock::now()))
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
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
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        if pressed && crate::clock::now() - tree.state.downcast_ref::<Opened>().0 < PAUSE {
            shell.capture_event();
            return;
        }
        let key = match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                modifiers,
                repeat,
                ..
            }) => Some((key, modifiers.is_empty(), *repeat)),
            _ => None,
        };
        let child = &mut tree.children[0];
        if let Some((Key::Named(Named::Escape), true, repeat)) = key
            && !Wants::of(&mut self.content, child, layout, renderer).escape
        {
            // Before the content, because a field of iced would only give up the focus.
            if let Some(message) = self.on_escape.as_ref().filter(|_| !repeat) {
                shell.publish(message.clone());
            }
            shell.capture_event();
            return;
        }
        let content = self.content.as_widget_mut();
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        let Some((key, alone, _)) = key else {
            return;
        };
        if shell.is_event_captured() || tab(event).is_some() {
            return;
        }
        if let Some(pages) = scrolls(key).filter(|_| alone) {
            content.operate(child, layout, renderer, &mut Move(Some(pages)));
            shell.request_redraw();
        }
        shell.capture_event();
    }
}

/// How far a key scrolls: so many pages and so many dots.
fn scrolls(key: &Key) -> Option<(f32, f32)> {
    match key {
        Key::Named(Named::PageDown) => Some((0.9, 0.0)),
        Key::Named(Named::PageUp) => Some((-0.9, 0.0)),
        Key::Named(Named::ArrowDown) => Some((0.0, STEP)),
        Key::Named(Named::ArrowUp) => Some((0.0, -STEP)),
        _ => None,
    }
}

/// Scrolls the content, which is the first that can.
struct Move(Option<(f32, f32)>);

impl Operation for Move {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        if self.0.is_some() {
            visit(self);
        }
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        _: Vector,
        state: &mut dyn Scrollable,
    ) {
        if let Some((pages, dots)) = self.0.take() {
            let y = pages * bounds.height + dots;
            state.scroll_by(AbsoluteOffset { x: 0.0, y }, bounds, content);
        }
    }
}
