//! Which keys are possible after the first ones.

use std::hash::{DefaultHasher, Hash, Hasher};

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::text::{self, LineHeight, Shaping};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Overlay, Point, Rectangle, Shell, Size, Theme, Vector, Widget,
    layout, mouse, overlay, renderer, window,
};

use super::caps;
use crate::Element;
use crate::access::{self, Info, Role as Kind};
use crate::float::{is_press, paint};
use crate::text::Size as Step;
use crate::theme::{Colors, Density, RADIUS_LARGE, Role, space};

/// So many stand below each other before there is a second column.
const ROWS: usize = 8;
/// A column that is narrower says nothing.
const NARROW: f32 = 120.0;

/// Shows which keys are possible next and what they do, for shortcuts of several steps such as `Ctrl+K, S`.
///
/// It goes round the content of the window, and the list stands at its lower edge. It takes no key, no click
/// and no focus. With the next key it goes, also one that means nothing, with a click, and when somebody goes to
/// another window. Shift, Ctrl and Alt alone are no key.
///
/// The program knows the steps: after the first one it gives in what is possible now, and `None` when that is
/// over.
pub struct NextKeys<'a, Message, R = iced_widget::Renderer> {
    content: Element<'a, Message, R>,
    label: String,
    keys: Option<Vec<(String, String)>>,
}

impl<'a, Message, R> NextKeys<'a, Message, R> {
    /// The label stands above the list, such as "After Ctrl+K". Of each pair the first is a shortcut as
    /// [`Chord::shown`](super::Chord::shown) gives it, the second says what it does.
    pub fn new(
        content: impl Into<Element<'a, Message, R>>,
        label: impl Into<String>,
        keys: Option<Vec<(String, String)>>,
    ) -> Self {
        Self {
            content: content.into(),
            label: label.into(),
            keys: keys.filter(|keys| !keys.is_empty()),
        }
    }

    fn signature(&self) -> Option<u64> {
        let keys = self.keys.as_ref()?;
        let mut hasher = DefaultHasher::new();
        (&self.label, keys).hash(&mut hasher);
        Some(hasher.finish())
    }
}

#[derive(Default)]
struct State {
    /// The list that the program wants, and whether a key has taken it away.
    of: Option<u64>,
    gone: bool,
    measured: Measured,
}

/// How large the parts of the list are.
#[derive(Default)]
struct Measured {
    /// The drawn keys and the words of one column.
    keys: f32,
    words: f32,
    columns: usize,
    rows: usize,
    row: f32,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for NextKeys<'_, Message, Renderer>
where
    Renderer: text::Renderer<Font = Font>,
{
    pass_on!(children, size, operate, update, mouse_interaction, draw);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            of: self.signature(),
            ..State::default()
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        let of = self.signature();
        state.gone &= of == state.of;
        state.of = of;
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, limits)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = tree.state.downcast_mut::<State>();
        let content = self.content.as_widget_mut();
        let above = content.overlay(&mut tree.children[0], layout, renderer, viewport, moved);
        let list = self.keys.as_deref().filter(|_| !state.gone).map(|keys| {
            overlay::Element::new(Box::new(List {
                label: &self.label,
                keys,
                state,
            }))
        });
        // Below what the content has opened.
        let mut all: Vec<_> = list.into_iter().chain(above).collect();
        match all.len() {
            0 | 1 => all.pop(),
            _ => Some(overlay::Group::with_children(all).overlay()),
        }
    }
}

struct List<'b> {
    label: &'b str,
    keys: &'b [(String, String)],
    state: &'b mut State,
}

impl List<'_> {
    /// Those that show with their places, from the top of a column to its end.
    fn places(&self, card: Rectangle) -> impl Iterator<Item = (usize, Rectangle)> {
        let of = &self.state.measured;
        let width = of.keys + space::SMALL + of.words;
        let size = Size::new(width, of.row);
        let first = Point::new(card.x + space::MEDIUM, card.y + space::SMALL + of.row);
        let shown = self.keys.len().min(of.rows * of.columns);
        (0..shown).map(move |at| {
            let (column, row) = (at / of.rows.max(1), at % of.rows.max(1));
            let x = column as f32 * (width + space::LARGE);
            let place = Point::new(first.x + x, first.y + row as f32 * of.row);
            (at, Rectangle::new(place, size))
        })
    }

    /// The words of a row. The last one says that there are more where not all have room.
    fn is_more(&self, at: usize) -> bool {
        let of = &self.state.measured;
        let shown = of.rows * of.columns;
        at + 1 == shown && shown < self.keys.len()
    }
}

/// Whether a key goes down that does more than to hold something.
fn is_key(event: &Event) -> bool {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key, repeat: false, ..
    }) = event
    else {
        return false;
    };
    !matches!(
        key,
        Key::Named(
            Named::Shift
                | Named::Control
                | Named::Alt
                | Named::AltGraph
                | Named::Super
                | Named::Meta
                | Named::CapsLock
                | Named::NumLock
                | Named::Fn
        )
    )
}

impl<Message, R: text::Renderer<Font = Font>> Overlay<Message, Theme, R> for List<'_> {
    fn layout(&mut self, renderer: &R, window: Size) -> layout::Node {
        let (size, font) = (renderer.default_size(), renderer.default_font());
        let words = (size, font, Shaping::Advanced);
        let note = (Step::Note.of(size), font, Shaping::Advanced);
        let widest = |all: &mut dyn Iterator<Item = f32>| all.fold(0.0, f32::max).ceil();
        let keys = self.keys.iter();
        let mut keys = keys.map(|(keys, _)| caps::width::<R>(keys, note));
        let keys = widest(&mut keys);
        let said = self.keys.iter();
        let mut said = said.map(|(_, said)| paint::width::<R>(said, words));
        let said = widest(&mut said) + 1.0;
        let line = LineHeight::default().to_absolute(size).0.ceil();
        let row = Density::Compact.row().max(line + 4.0);

        // Between the card and the edge of the window.
        let edge = space::MEDIUM;
        let room = Size::new(
            (window.width - 2.0 * (edge + space::MEDIUM)).max(0.0),
            (window.height - 2.0 * edge - 2.0 * space::SMALL - row).max(row),
        );
        let count = self.keys.len();
        let wide = keys + space::SMALL + said;
        let fit =
            |wide: f32| (((room.width + space::LARGE) / (wide + space::LARGE)) as usize).max(1);
        let high = ((room.height / row) as usize).max(1);
        let mut columns = count.div_ceil(ROWS.min(high)).min(fit(wide));
        let mut wide = wide.min(room.width);
        if count > columns * high {
            // Rather shorter words than fewer keys.
            let least = keys + space::SMALL + NARROW;
            columns = count.div_ceil(high).min(fit(least)).max(columns);
            let gaps = space::LARGE * (columns - 1) as f32;
            wide = wide.min((room.width - gaps) / columns as f32);
        }
        let rows = count.div_ceil(columns).min(high);
        self.state.measured = Measured {
            keys,
            words: (wide - keys - space::SMALL).max(0.0),
            columns,
            rows,
            row,
        };
        let title = paint::width::<R>(self.label, note).ceil() + 1.0;
        let inner = columns as f32 * (wide + space::LARGE) - space::LARGE;
        let card = Size::new(
            inner.max(title.min(room.width)) + 2.0 * space::MEDIUM,
            (rows + 1) as f32 * row + 2.0 * space::SMALL,
        );
        let corner = Point::new(
            ((window.width - card.width) / 2.0).round(),
            window.height - card.height - edge,
        );
        let card = layout::Node::new(card).move_to(corner);
        layout::Node::with_children(window, vec![card])
    }

    fn operate(&mut self, layout: Layout<'_>, _: &R, operation: &mut dyn Operation) {
        let card = layout.child(0).bounds();
        access::report(
            operation,
            None,
            card,
            &Info::new(Kind::List, self.label),
            false,
        );
        operation.text(None, card, self.label);
        for (at, place) in self.places(card) {
            let (keys, words) = &self.keys[at];
            let mut info = Info::new(Kind::ListItem, words);
            info.state.keys = Some(keys.clone());
            info.state.position = Some((at + 1, self.keys.len()));
            access::report(operation, None, place, &info, false);
            if !self.is_more(at) {
                operation.text(None, place, words);
            }
        }
    }

    /// It only looks on. Nothing is captured.
    fn update(
        &mut self,
        event: &Event,
        _: Layout<'_>,
        _: mouse::Cursor,
        _: &R,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let left = matches!(event, Event::Window(window::Event::Unfocused));
        if is_key(event) || is_press(event) || left {
            self.state.gone = true;
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        renderer: &mut R,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
    ) {
        let card = layout.child(0).bounds();
        paint::card(renderer, card, &paint::usual_card(theme, RADIUS_LARGE));
        let colors = Colors::of(theme);
        let (ink, soft) = (
            colors.get(Role::Text).into(),
            colors.get(Role::TextMuted).into(),
        );
        let (size, font) = (renderer.default_size(), renderer.default_font());
        let words = (size, font, Shaping::Advanced);
        let note = (Step::Note.of(size), font, Shaping::Advanced);
        let of = &self.state.measured;
        let title = Rectangle {
            x: card.x + space::MEDIUM,
            y: card.y + space::SMALL,
            width: card.width - 2.0 * space::MEDIUM,
            height: of.row,
        };
        let label = paint::fitted::<R>(self.label, note, title.width);
        let at = Point::new(title.x, title.center_y());
        paint::write(renderer, label, note, (at, soft), title);
        for (at, place) in self.places(card) {
            let (keys, said) = &self.keys[at];
            let middle = Point::new(place.x, place.center_y());
            let behind = Point::new(place.x + of.keys + space::SMALL, middle.y);
            if self.is_more(at) {
                paint::write(renderer, "…".to_owned(), words, (behind, ink), place);
                continue;
            }
            caps::draw(renderer, theme, keys, note, (middle, ink), place);
            let said = paint::fitted::<R>(said, words, of.words);
            paint::write(renderer, said, words, (behind, ink), place);
        }
    }
}

impl<'a, Message, R> From<NextKeys<'a, Message, R>> for Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(keys: NextKeys<'a, Message, R>) -> Self {
        Self::new(keys)
    }
}

#[cfg(test)]
mod tests {
    use iced_core::Rectangle;
    use iced_core::keyboard::Modifiers;
    use iced_core::widget::Id;
    use iced_core::widget::operation::focusable;
    use iced_runtime::Task;
    use iced_widget::{Column, button, space, text_input};
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::access::Node;
    use crate::focus::{Stop, Window as Focus};

    #[derive(Default)]
    struct App {
        /// So many keys are possible.
        next: usize,
        text: String,
        pressed: usize,
    }

    #[derive(Debug, Clone)]
    enum Message {
        Typed(String),
        Press,
    }

    fn update(app: &mut App, message: Message) -> Task<Message> {
        match message {
            Message::Typed(text) => app.text = text,
            Message::Press => app.pressed += 1,
        }
        Task::none()
    }

    fn view(app: &App) -> rcubes_test::Element<'_, Message> {
        let field = text_input("", &app.text)
            .on_input(Message::Typed)
            .id("name");
        let go = button("Go").on_press(Message::Press);
        let go = Stop::button(go, "Go", Some(Message::Press));
        let all = Column::new()
            .push(Stop::field(field, "Name"))
            .push(space().height(iced_core::Length::Fill))
            .push(go);
        let keys = (0..app.next).map(|at| {
            let words = format!("Does the thing with number {at}");
            (format!("Ctrl+F{}", at + 1), words)
        });
        let keys = (app.next > 0).then(|| keys.collect());
        NextKeys::new(Focus::new(all), "After Ctrl+K", keys).into()
    }

    fn rig(next: usize, size: (f32, f32)) -> Rig<App, Message> {
        load_font(crate::icon::FONT);
        let app = App {
            next,
            ..App::default()
        };
        let mut rig = Rig::new(app, view, update, size);
        rig.result(focusable::focus::<()>(Id::new("name")));
        rig.frame();
        rig
    }

    fn nodes(rig: &mut Rig<App, Message>, role: Kind) -> Vec<Node> {
        let nodes = rig.result(access::tree()).unwrap_or_default();
        let nodes = nodes.into_iter();
        nodes.filter(|node| node.info.role == role).collect()
    }

    fn shows(rig: &mut Rig<App, Message>) -> bool {
        !nodes(rig, Kind::List).is_empty()
    }

    #[test]
    fn it_takes_no_key_and_no_focus_and_goes_with_the_next() {
        let mut rig = rig(3, (600.0, 400.0));
        assert!(shows(&mut rig));
        for held in [Named::Control, Named::Shift, Named::Alt] {
            rig.named(held);
        }
        assert!(shows(&mut rig), "nothing was pressed yet");
        rig.write("a");
        assert_eq!(rig.app.text, "a", "the field got it");
        assert!(!shows(&mut rig));
        let focused = |rig: &mut Rig<App, Message>| nodes(rig, Kind::Field)[0].focused;
        assert!(focused(&mut rig));
        rig.frame();
        assert!(!shows(&mut rig), "until there are others");
        rig.app.next = 2;
        rig.frame();
        assert!(shows(&mut rig));
        rig.press(Key::Character("b".into()), Modifiers::CTRL);
        assert!(!shows(&mut rig), "also a key that means nothing");
        // The same ones once more, after they were over.
        rig.app.next = 0;
        rig.frame();
        rig.app.next = 2;
        rig.frame();
        assert!(shows(&mut rig));
    }

    #[test]
    fn a_click_goes_through_and_ends_it() {
        let mut rig = rig(8, (300.0, 400.0));
        let go = nodes(&mut rig, Kind::Button)[0].bounds.center();
        let card = nodes(&mut rig, Kind::List)[0].bounds;
        assert!(card.y < go.y, "the button is below it or beside it");
        rig.click(go);
        assert_eq!(rig.app.pressed, 1);
        assert!(!shows(&mut rig));
    }

    #[test]
    fn it_says_what_it_shows() {
        let mut rig = rig(3, (600.0, 400.0));
        assert_eq!(nodes(&mut rig, Kind::List)[0].info.label, "After Ctrl+K");
        let rows = nodes(&mut rig, Kind::ListItem);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1].info.state.keys.as_deref(), Some("Ctrl+F2"));
        assert_eq!(rows[1].info.state.position, Some((2, 3)));
    }

    /// In every window the card is inside, no row lies over another one, and none leaves the card.
    #[test]
    fn it_stays_in_the_window() {
        for count in [1, 7, 9, 24, 60] {
            for size in [
                (1280.0, 800.0),
                (640.0, 400.0),
                (320.0, 500.0),
                (640.0, 200.0),
                (200.0, 120.0),
            ] {
                let mut rig = rig(count, size);
                let card = nodes(&mut rig, Kind::List)[0].bounds;
                let window = Rectangle::with_size(size.into());
                assert!(card.is_within(&window), "{count} in {size:?}: {card:?}");
                let rows = nodes(&mut rig, Kind::ListItem);
                assert!(!rows.is_empty());
                for (at, row) in rows.iter().enumerate() {
                    assert!(row.bounds.is_within(&card), "{count} in {size:?}: {row:?}");
                    let before = &rows[..at];
                    let is_free = |other: &Node| other.bounds.intersection(&row.bounds).is_none();
                    assert!(before.iter().all(is_free), "{count} in {size:?}");
                }
                if size.0 > 600.0 && count < 25 && size.1 > 300.0 {
                    assert_eq!(rows.len(), count, "{size:?}");
                }
            }
        }
    }
}
