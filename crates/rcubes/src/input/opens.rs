//! What opens something at a field: a month, or a list of times.

use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::layout::{self, Limits, Node};
use iced_core::text::Renderer;
use iced_core::widget::operation::{Operation, focusable};
use iced_core::widget::{Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget,
    mouse, overlay, renderer,
};
use iced_widget::Space;

use super::{icon_button, quietly};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::float::popover::{Close, Inside, Panel};
use crate::float::{Below, ClosedBy, Item, Listed, Open as OpenList, Shape, Tooltip, is_press};
use crate::focus::{HasKeys, has_focus};
use crate::look::{self, Opener};
use crate::theme::Density;

/// A field with its button, and what that opens.
///
/// What is open has all keys, as a menu has, and the field gets the focus back.
pub(crate) struct Opens<'a, Message, R> {
    content: Element<'a, Message, R>,
    /// Its message only says that it was pressed.
    button: Element<'a, (), R>,
    /// How the button looks while something is open, if that is another look.
    opened: Option<Element<'a, (), R>>,
    panel: Element<'a, Message, R>,
    /// It opens this and not the panel.
    list: Option<List<'a, Message>>,
    who: u64,
    label: String,
    look: Opener,
    /// What the panel lies on.
    card: look::Popover,
    enabled: bool,
    /// The panel is done, so it closes.
    done: Rc<Cell<bool>>,
    /// The field is painted as if it had the keys.
    framed: Rc<Cell<bool>>,
}

/// So wide is the button in the field.
pub(crate) const BUTTON: f32 = Density::Compact.control();

#[derive(Default)]
struct Open {
    /// Which field it is, so that another one at this place is not open.
    who: u64,
    open: bool,
    /// The field had the keys before, so whoever came from there still sees where he is.
    framed: bool,
    /// It has just opened, so what has the keys may be out of sight.
    fresh: bool,
    closed: ClosedBy,
    list: Listed,
    /// The words of its rows.
    names: Vec<String>,
}

impl<'a, Message, R> Opens<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// The field with the button that opens something. It opens nothing before
    /// [`panel`](Self::panel) or [`list`](Self::list).
    pub fn new(
        content: Element<'a, Message, R>,
        who: u64,
        label: String,
        enabled: bool,
        look: Opener,
        framed: Rc<Cell<bool>>,
    ) -> Self {
        let press = enabled.then_some(());
        let sign = look.sign;
        let painted = |look: &look::Button| {
            // no-keyboard: F4 does the same
            icon_button(sign, "", press).look(look.clone())
        };
        let opened = look.beside.as_ref().map(|look| painted(&look.open).face());
        let button = match &look.beside {
            Some(beside) => painted(&beside.button),
            // no-keyboard: F4 does the same
            None => icon_button(sign, "", press).density(Density::Compact),
        };
        let button = match &look.hints {
            // A disabled field has no buttons in it.
            _ if !enabled && look.beside.is_none() => Space::new().into(),
            Some(hints) => Tooltip::new(button.face(), label.clone())
                .look(hints.clone())
                .into(),
            None => button.face(),
        };
        Self {
            content,
            button,
            opened,
            panel: Space::new().into(),
            list: None,
            who,
            label,
            look,
            card: look::Popover::default(),
            enabled,
            done: Rc::default(),
            framed,
        }
    }

    /// Opens this, below the button when that stands beside the field. It closes when `done` is set.
    pub fn panel(
        mut self,
        panel: Element<'a, Message, R>,
        card: look::Popover,
        done: Rc<Cell<bool>>,
    ) -> Self {
        (self.panel, self.card, self.done) = (panel, card, done);
        self
    }

    /// Opens a list instead.
    pub fn list(mut self, list: List<'a, Message>) -> Self {
        self.list = Some(list);
        self
    }
}

/// The rows, and the one to be in sight at first when none is chosen.
type Listing<Message> = (Vec<Item<Message>>, Option<usize>);

/// A list of values below a field.
pub(crate) struct List<'a, Message> {
    /// Made only when they are needed: a page may have many fields, and none is open.
    items: OnceCell<Listing<Message>>,
    make: Box<dyn Fn() -> Listing<Message> + 'a>,
    look: look::Menu,
    most: Option<f32>,
    /// It opens with the ring on the chosen one also for the pointer.
    usual: bool,
}

impl<'a, Message> List<'a, Message> {
    pub fn new(
        make: impl Fn() -> Listing<Message> + 'a,
        look: look::Menu,
        most: Option<f32>,
        usual: bool,
    ) -> Self {
        Self {
            items: OnceCell::new(),
            make: Box::new(make),
            look,
            most,
            usual,
        }
    }

    fn items(&self) -> &[Item<Message>] {
        &self.items.get_or_init(&self.make).0
    }

    fn names(&self) -> Vec<String> {
        let words = |item: &Item<Message>| match item {
            Item::Entry(entry) => entry.label.text.clone(),
            _ => String::new(),
        };
        self.items().iter().map(words).collect()
    }

    /// Opens it on the chosen value, else on none.
    fn begin(&self, open: &mut Open, pointer: bool) {
        open.names = self.names();
        let state = &mut open.list;
        let (items, near) = self.items.get_or_init(&self.make);
        let chosen = |item: &Item<Message>| match item {
            Item::Entry(entry) => entry.checked == Some(true),
            _ => false,
        };
        let start = items.iter().position(chosen);
        state.pointer = pointer;
        state.begin(items, start);
        if start.is_none() {
            state.levels[0].near = *near;
        }
        if start.is_none() || pointer && !self.usual {
            state.levels[0].cursor = None;
        }
    }

    /// The view was built anew. The ring stays on its value, wherever that is now.
    fn follow(&self, open: &mut Open) {
        let names = self.names();
        open.list.follow(self.items());
        if names == open.names {
            return;
        }
        if let Some(level) = open.list.levels.first_mut() {
            let ring = level.cursor.and_then(|at| open.names.get(at));
            level.cursor = ring.and_then(|ring| names.iter().position(|name| name == ring));
            (level.near, level.fresh) = (None, true);
        }
        open.names = names;
    }
}

/// Whether a key opens or closes it, as with a list.
pub(crate) fn turns(event: &Event) -> bool {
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
        Named::F4 => modifiers.is_empty(),
        Named::ArrowDown | Named::ArrowUp => *modifiers == Modifiers::ALT,
        _ => false,
    }
}

impl<'a, Message, R> Widget<Message, Theme, R> for Opens<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Open>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Open {
            who: self.who,
            ..Open::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        let mut all = vec![
            Tree::new(&self.content),
            Tree::new(&self.button),
            Tree::new(&self.panel),
        ];
        all.extend(self.opened.as_ref().map(Tree::new));
        all
    }

    fn diff(&self, tree: &mut Tree) {
        let opened = usize::from(self.opened.is_some());
        tree.children.resize_with(3 + opened, Tree::empty);
        tree.children[0].diff(&self.content);
        tree.children[1].diff(&self.button);
        tree.children[2].diff(&self.panel);
        if let Some(opened) = &self.opened {
            tree.children[3].diff(opened);
        }
        let state = tree.state.downcast_mut::<Open>();
        if state.who != self.who {
            *state = Open {
                who: self.who,
                ..Open::default()
            };
        }
        // A list may stand now where a month was, or the other way round.
        state.open &= self.enabled && state.list.open == self.list.is_some();
        match &self.list {
            Some(list) if state.open => list.follow(state),
            _ => state.list.close(),
        }
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let loose = limits.loose();
        let button = self.button.as_widget_mut();
        let button = button.layout(&mut tree.children[1], renderer, &loose);
        if let (Some(opened), Some(tree)) = (&mut self.opened, tree.children.get_mut(3)) {
            // It takes the place of the other one, so only what is in it needs one of its own.
            opened.as_widget_mut().layout(tree, renderer, &loose);
        }
        let beside = self.look.beside.as_ref();
        let more = beside.map_or(0.0, |beside| button.size().width + beside.gap);
        let limits = limits.shrink(Size::new(more, 0.0));
        let content = self.content.as_widget_mut();
        let content = content.layout(&mut tree.children[0], renderer, &limits);
        let field = content.size();
        let height = match beside {
            Some(_) => field.height.max(button.size().height),
            None => field.height,
        };
        let x = field.width + more - button.size().width;
        let at = Point::new(x, (height - button.size().height) / 2.0);
        let content = content.move_to(Point::new(0.0, (height - field.height) / 2.0));
        let size = Size::new(field.width + more, height);
        layout::Node::with_children(size, vec![content, button.move_to(at)])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let open = tree.state.downcast_ref::<Open>().open;
        if open {
            operation.custom(None, layout.bounds(), &mut HasKeys);
        }
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout.child(0), renderer, operation);
        if !self.enabled && self.look.beside.is_none() {
            return;
        }
        let info = Info {
            role: Role::Button,
            label: self.label.clone(),
            description: None,
            state: access::State {
                expanded: Some(open),
                disabled: !self.enabled,
                ..access::State::default()
            },
        };
        access::report(operation, None, layout.child(1).bounds(), &info, false);
        let button = self.button.as_widget_mut();
        button.operate(&mut tree.children[1], layout.child(1), renderer, operation);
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
        let state = tree.state.downcast_mut::<Open>();
        // Both hear of it, because either may have closed something.
        if state.closed.swallows(event) | state.list.closed.swallows(event) {
            shell.capture_event();
            return;
        }
        let (field, face) = (layout.child(0), layout.child(1));
        let pressed = quietly(shell, |shell| {
            let button = self.button.as_widget_mut();
            let tree = &mut tree.children[1];
            button.update(
                tree, event, face, cursor, renderer, clipboard, shell, viewport,
            );
        });
        let over = self.enabled && cursor.is_over(face.bounds());
        // To the field the button is no other place, so a press there does not leave it.
        if !(over && is_press(event)) {
            let content = self.content.as_widget_mut();
            let cursor = if over {
                mouse::Cursor::Unavailable
            } else {
                cursor
            };
            let tree = &mut tree.children[0];
            content.update(
                tree, event, field, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let child = &mut tree.children[0];
        let key = self.enabled && !shell.is_event_captured() && turns(event);
        let focused = (pressed || key) && has_focus(&mut self.content, child, field, renderer);
        if pressed || focused {
            // The keyboard is there now, and comes back when that closes.
            let content = self.content.as_widget_mut();
            let mut leave = focusable::unfocus::<()>();
            content.operate(child, field, renderer, &mut leave);
            // It begins anew each time.
            tree.children[2] = Tree::new(&self.panel);
            let state = tree.state.downcast_mut::<Open>();
            (state.open, state.fresh, state.framed) = (true, true, focused);
            if let Some(list) = &self.list {
                list.begin(state, pressed);
            }
            shell.capture_event();
            shell.invalidate_layout();
            shell.request_redraw();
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
        let (field, face) = (layout.child(0), layout.child(1));
        if cursor.is_over(face.bounds()) {
            let button = self.button.as_widget();
            button.mouse_interaction(&tree.children[1], face, cursor, viewport, renderer)
        } else {
            let content = self.content.as_widget();
            content.mouse_interaction(&tree.children[0], field, cursor, viewport, renderer)
        }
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
        let over = cursor.is_over(layout.child(1).bounds());
        let below = if over {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        let state = tree.state.downcast_ref::<Open>();
        let is_open = state.open;
        self.framed.set(is_open && state.framed);
        let content = self.content.as_widget();
        let child = &tree.children[0];
        content.draw(
            child,
            renderer,
            theme,
            style,
            layout.child(0),
            below,
            viewport,
        );
        // Above the ground of the field.
        renderer.with_layer(layout.bounds(), |renderer| {
            let (button, child) = match (&self.opened, tree.children.get(3)) {
                (Some(opened), Some(child)) if is_open => (opened, child),
                _ => (&self.button, &tree.children[1]),
            };
            let button = button.as_widget();
            button.draw(
                child,
                renderer,
                theme,
                style,
                layout.child(1),
                cursor,
                viewport,
            );
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let [content, button, panel, ..] = &mut tree.children[..] else {
            return None;
        };
        let state = tree.state.downcast_mut::<Open>();
        if let Some(list) = self.list.as_ref().filter(|_| state.open) {
            return Some(overlay::Element::new(Box::new(Below {
                list: OpenList {
                    face: layout.bounds() + moved,
                    items: list.items(),
                    state: &mut state.list,
                    on_close: None,
                    field: None,
                    shape: Shape {
                        stands: None,
                        in_place: false,
                        label: &self.label,
                        look: &list.look,
                        wide: true,
                        most: list.most,
                        foot: None,
                        typed: None,
                        roles: (Role::List, Role::ListItem),
                        again: true,
                    },
                },
                open: &mut state.open,
                marks: self.look.marks,
                control: Inside {
                    panel: &mut self.content,
                    tree: content,
                },
                place: layout.child(0),
            })));
        }
        if state.open {
            let face = if self.look.beside.is_some() {
                layout.child(1)
            } else {
                layout
            };
            return Some(overlay::Element::new(Box::new(Panel {
                inside: RefCell::new(Inside {
                    panel: &mut self.panel,
                    tree: panel,
                }),
                face: face.bounds() + moved,
                close: Close::Here {
                    open: &mut state.open,
                    fresh: &mut state.fresh,
                    closed: &mut state.closed,
                    done: &self.done,
                    label: &self.label,
                    marks: self.look.marks,
                    control: Inside {
                        panel: &mut self.content,
                        tree: content,
                    },
                    place: layout.child(0),
                },
                look: &self.card,
                least: None,
            })));
        }
        let part = self.content.as_widget_mut();
        let field = part.overlay(content, layout.child(0), renderer, viewport, moved);
        let part = self.button.as_widget_mut();
        let hint = part.overlay(button, layout.child(1), renderer, viewport, moved);
        let hint = hint.map(|hint| hint.map(&|()| unreachable!("a hint sends nothing")));
        let above: Vec<_> = field.into_iter().chain(hint).collect();
        (!above.is_empty()).then(|| overlay::Group::with_children(above).overlay())
    }
}

impl<'a, Message, R> From<Opens<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(opens: Opens<'a, Message, R>) -> Self {
        Self::new(opens)
    }
}
