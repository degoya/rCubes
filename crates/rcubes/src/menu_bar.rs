//! A menu bar: the titles of all menus in one row, each with its menu below.
//!
//! A click on a title opens its menu, and then the menu follows the pointer from title to title. Left and
//! right do the same for the keyboard. Alt alone and F10 lead to the titles, Alt with the letter of a title
//! opens its menu, and Escape leads back to where the focus was.
//!
//! The program keeps a [`State`] and gives in the entries of all menus. They are those of
//! [`float::Menu`](crate::float::Menu), with submenus, icons, ticks and keys.
//!
//! The titles that have no room are in a menu of their own, behind a button at the end of the row.
//!
//! The window needs a [`focus::Window`](crate::focus::Window), or a field keeps its caret while a menu is
//! open. The bar is no stop for Tab, as in Windows.
//!
//! # Beside a ribbon
//!
//! A [ribbon](crate::ribbon) in the same window goes first: Alt alone, F10 and all letters that its tabs have
//! are its own. The bar keeps the pointer and the letters that the ribbon has not, so give the titles others.

mod keys;
#[cfg(test)]
mod tests;

use std::cell::RefCell;

use iced_core::text::{self, LineHeight};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Event, Font, Layout, Length, Overlay, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, border, keyboard, layout, mouse, overlay, renderer, touch, window,
};

use keys::{Does, Ear, title, while_active};

use crate::Element;
use crate::access::{self, Info, Role};
use crate::float::{
    Entry, Item, Listed, Open, Shape, finish, in_place, is_press, next, paint, round,
};
use crate::focus::{Edge, Marked, complete, held, key};
use crate::icon::{Glyph, Icon};
use crate::input::dots;
use crate::look::{self, Focus, TitleStatus};
use crate::tabs::fit::visible;
use crate::theme::{Colors, Density, RADIUS, Role as Ink};

/// The smallest thing to click.
const LEAST: f32 = 24.0;
/// How large the sign of the button behind the titles is.
const SIGN: f32 = 16.0;

/// Which menu is open. The program keeps it for each bar and sets it to what the bar sends. The default is
/// a bar that nobody uses, so the program closes the menus with that.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct State(Option<(usize, bool)>);

impl State {
    /// Whether a menu is open.
    pub fn is_open(self) -> bool {
        matches!(self.0, Some((_, true)))
    }

    /// Whether the bar has the keys: a menu is open, or the keyboard is on a title.
    pub fn is_active(self) -> bool {
        self.0.is_some()
    }
}

/// Which keys lead into a menu bar that nobody uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Lead {
    /// Alt with the letter of a title opens its menu, and Alt alone or F10 leads to the titles.
    #[default]
    All,
    /// Only Alt with the letter of a title. From an open menu it leads to another one, before the letters of
    /// the entries.
    Letters,
    /// None, for as long as something else in the window wants Alt with letters, such as a terminal. Once a
    /// menu is open it is as with [`Letters`](Self::Letters).
    Pointer,
}

/// A title with its menu.
#[derive(Debug, Clone)]
pub struct Title<Message> {
    label: Marked,
    items: Vec<Item<Message>>,
}

impl<Message> Title<Message> {
    /// The letter that opens it with Alt may be marked, `"&File"`. Else the bar finds one that is free.
    pub fn new(label: impl AsRef<str>, items: Vec<Item<Message>>) -> Self {
        Self {
            label: Marked::parse(label.as_ref()),
            items: finish(items),
        }
    }
}

/// The titles of all menus of a window. See the [module](self).
pub struct MenuBar<'a, Message> {
    label: String,
    more: String,
    titles: Vec<Title<Message>>,
    state: State,
    on_change: Box<dyn Fn(State) -> Message + 'a>,
    look: look::MenuBar,
    enabled: bool,
    lead: Lead,
    in_place: bool,
    /// The rows of the open menu when its submenus open in place.
    lines: Vec<Item<Message>>,
    /// So many titles have room.
    shown: usize,
    /// The menu of the others.
    rest: Vec<Item<Message>>,
}

impl<'a, Message> MenuBar<'a, Message> {
    /// The label names the bar for whoever cannot see it. `on_change` brings the state that the program has
    /// to keep. It comes before the message of an entry.
    pub fn new(
        label: impl Into<String>,
        titles: Vec<Title<Message>>,
        state: State,
        on_change: impl Fn(State) -> Message + 'a,
    ) -> Self {
        let label = label.into();
        let mut titles = titles;
        let mut labels: Vec<_> = titles.iter_mut().map(|title| &mut title.label).collect();
        complete(&mut labels);
        Self {
            more: label.clone(),
            label,
            titles,
            state,
            on_change: Box::new(on_change),
            look: look::MenuBar::usual(Density::default()),
            enabled: true,
            lead: Lead::default(),
            in_place: false,
            lines: Vec::new(),
            shown: 0,
            rest: Vec::new(),
        }
    }

    /// Names the button for the titles that have no room, such as "More menus". Else it has the name of the
    /// bar.
    #[must_use]
    pub fn more(mut self, label: impl Into<String>) -> Self {
        self.more = label.into();
        self
    }

    /// While a dialog is open, the bar is grey and does nothing.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Which keys lead into the bar. Whatever they are, an open menu has all keys.
    #[must_use]
    pub fn led_by(mut self, lead: Lead) -> Self {
        self.lead = lead;
        self
    }

    /// Submenus open below their entry, in the same menu, and not beside it. That is for windows that have no
    /// room for a second menu.
    ///
    /// A click opens a submenu and closes it, and the pointer alone does nothing. One closes when another one
    /// opens. Left and Escape close the submenu first and not the menu, and Enter closes a menu in which no
    /// entry is marked. [`Entry::expanded`] is not asked and hears nothing.
    #[must_use]
    pub fn in_place(mut self) -> Self {
        self.in_place = true;
        self
    }

    /// How high the titles and the entries are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.look.height = density.control();
        self.look.menu.row = density.row();
        self
    }

    /// Draws the keys of the entries as keys.
    #[must_use]
    pub fn drawn_keys(mut self) -> Self {
        self.look.menu = self.look.menu.drawn_keys();
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::MenuBar) -> Self {
        self.look = look;
        self
    }

    /// How many faces the bar has: the titles that show, and the button for the others.
    fn faces(&self) -> usize {
        self.shown + usize::from(self.shown < self.titles.len())
    }

    /// Where a title shows. One without room does so in the button.
    fn face(&self, at: usize) -> usize {
        at.min(self.shown)
    }

    /// What a face stands for. The button has the number behind the last title.
    fn behind(&self, face: usize) -> usize {
        if face < self.shown {
            face
        } else {
            self.titles.len()
        }
    }

    /// The face after this one, or before it, round the end.
    fn beside(&self, at: usize, back: bool) -> usize {
        let (face, all) = (self.face(at), self.faces().max(1));
        let step = if back { all - 1 } else { 1 };
        self.behind((face + step) % all)
    }

    fn name(&self, face: usize) -> &str {
        let title = self.titles.get(face).filter(|_| face < self.shown);
        title.map_or(&self.more, |title| &title.label.text)
    }

    /// The rows of the menu that is open.
    fn rows(&self, at: usize) -> &[Item<Message>] {
        if self.in_place {
            &self.lines
        } else {
            self.items(at)
        }
    }

    fn items(&self, at: usize) -> &[Item<Message>] {
        let title = self.titles.get(at).filter(|_| at < self.shown);
        title.map_or(&self.rest, |title| &title.items)
    }

    /// What of the state of the program can be.
    fn valid(&self, state: State) -> State {
        let State(at) = state;
        let there = at.filter(|(at, _)| {
            self.enabled
                && (*at < self.titles.len()
                    || *at == self.titles.len() && self.faces() > self.shown)
        });
        State(there)
    }

    fn answers_keys(&self) -> bool {
        self.enabled && !self.titles.is_empty() && !matches!(self.look.focus, Focus::Program)
    }
}

/// What the bar keeps while the view is built anew.
#[derive(Default)]
struct Kept {
    now: State,
    /// The view was built anew, so the state of the program counts.
    anew: bool,
    menu: Listed,
    over: Option<usize>,
    /// Alt is held, so the letters show.
    held: bool,
    ear: Ear,
    /// The submenu that is open in place, by the number of its entry.
    opened: Option<usize>,
    /// The program was told that its state cannot be.
    told: bool,
}

impl Kept {
    /// Opens and closes the menu for this state.
    fn set<Message: Clone>(&mut self, to: State, bar: &MenuBar<'_, Message>) {
        self.now = to;
        let State(Some((at, true))) = to else {
            self.menu.close();
            return;
        };
        let items = bar.items(at);
        let hidden = at.checked_sub(bar.shown);
        if bar.in_place {
            if !self.menu.open || self.menu.page != at {
                // A title in the button is one of the first rows of its menu, none of which is open yet.
                let row = hidden.filter(|row| *row < items.len());
                self.opened = row.map(|row| in_place(items, None).1[row]);
                let (rows, numbers) = in_place(items, self.opened);
                self.menu.turn(at, &rows);
                let title = numbers
                    .iter()
                    .position(|number| Some(*number) == self.opened);
                if let Some(title) = title.filter(|_| !self.menu.pointer) {
                    self.menu.levels[0].cursor = next(&rows, Some(title), false);
                }
            } else {
                self.menu.follow(&in_place(items, self.opened).0);
            }
            return;
        }
        // The hidden titles have the button in common, and the first of them opens in its menu.
        if self.menu.turn(at, items)
            && let Some(row) = hidden
            && let Some(inside) = items.get(row).and_then(|item| item.entry()?.opens())
        {
            self.menu.enter(0, row, inside);
        }
    }
}

impl Kept {
    /// Opens the submenu in this row in place, or closes it.
    fn fold<Message: Clone>(&mut self, row: usize, bar: &MenuBar<'_, Message>) {
        let State(Some((at, true))) = self.now else {
            return;
        };
        let items = bar.items(at);
        let (rows, numbers) = in_place(items, self.opened);
        let is_open = rows[row].entry().and_then(Entry::fold) == Some(true);
        let number = numbers[row];
        self.opened = if is_open {
            // What is round it stays open.
            round(&rows, row).map(|at| numbers[at])
        } else {
            Some(number)
        };
        let (rows, numbers) = in_place(items, self.opened);
        self.menu.follow(&rows);
        let title = numbers.iter().position(|one| *one == number);
        let level = &mut self.menu.levels[0];
        level.cursor = if is_open || self.menu.pointer {
            title
        } else {
            next(&rows, title, false)
        };
        level.fresh = true;
    }
}

/// The face under a point.
fn under(faces: &[Rectangle], cursor: mouse::Cursor) -> Option<usize> {
    let at = cursor.position()?;
    faces.iter().position(|face| face.contains(at))
}

fn changed<Message>(shell: &mut Shell<'_, Message>) {
    shell.invalidate_layout();
    shell.request_redraw();
}

/// Whether the event presses what is below the pointer.
fn presses(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
    )
}

impl<Message, R> Widget<Message, Theme, R> for MenuBar<'_, Message>
where
    Message: Clone,
    R: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept {
            anew: true,
            ..Kept::default()
        })
    }

    fn diff(&self, tree: &mut Tree) {
        tree.state.downcast_mut::<Kept>().anew = true;
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let look = &self.look;
        let size = look.text.unwrap_or_else(|| renderer.default_size());
        let set = (
            size,
            look.font.unwrap_or_else(|| renderer.default_font()),
            look.shaping,
        );
        let wide = |words: f32| (words + 2.0 * look.sides).max(LEAST);
        let widths = self.titles.iter();
        let widths = widths.map(|title| wide(paint::width::<R>(&title.label.text, set)));
        let widths: Vec<_> = widths.collect();
        let line = LineHeight::default().to_absolute(size).0.ceil();
        let height = look.height.max(line).max(LEAST);
        let more = (SIGN + 2.0 * look.sides).max(LEAST);
        let room = limits.max().width;
        let all = visible(&widths, 0, room, more, look.spacing);
        let end = |to: usize| {
            widths[..to]
                .iter()
                .map(|width| width + look.spacing)
                .sum::<f32>()
        };
        // Next to no room is that of the button.
        let is_cut = all.end < widths.len();
        self.shown = if is_cut && end(all.end) + more > room + 0.5
            || end(all.end) - look.spacing > room + 0.5
        {
            0
        } else {
            all.end
        };
        let hidden = self.titles[self.shown..].iter();
        let hidden =
            hidden.map(|title| Entry::titled(title.label.clone(), title.items.clone()).into());
        self.rest = hidden.collect();

        let kept = tree.state.downcast_mut::<Kept>();
        if std::mem::take(&mut kept.anew) {
            kept.now = self.state;
            kept.told &= self.valid(self.state) != self.state;
        }
        kept.set(self.valid(kept.now), self);
        self.lines = match kept.now {
            State(Some((at, true))) if self.in_place => in_place(self.items(at), kept.opened).0,
            _ => Vec::new(),
        };

        let widths = widths[..self.shown].iter().copied();
        let widths = widths.chain((self.faces() > self.shown).then_some(more));
        let mut x = 0.0;
        let faces = widths.map(|width| {
            let face = layout::Node::new(Size::new(width, height)).move_to(Point::new(x, 0.0));
            x += width + self.look.spacing;
            face
        });
        let faces: Vec<_> = faces.collect();
        let size = limits.resolve(Length::Fill, Length::Shrink, Size::new(x, height));
        layout::Node::with_children(size, faces)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &R,
        operation: &mut dyn Operation,
    ) {
        let kept = tree.state.downcast_mut::<Kept>();
        let bounds = layout.bounds();
        operation.custom(None, bounds, &mut kept.ear.alone);
        operation.custom(None, bounds, &mut kept.ear.leaves);
        access::report(
            operation,
            None,
            bounds,
            &Info::new(Role::MenuBar, &self.label),
            false,
        );
        let on = kept.now.0.map(|(at, open)| (self.face(at), open));
        let in_menu = {
            let last = kept.menu.levels.last();
            kept.menu.open && last.is_some_and(|level| level.cursor.is_some())
        };
        for (face, layout) in layout.children().enumerate() {
            let bounds = layout.bounds();
            let here = on.filter(|(at, _)| *at == face);
            let mut info = Info::new(Role::MenuItem, self.name(face));
            info.state.disabled = !self.enabled;
            info.state.expanded = Some(here.is_some_and(|(_, open)| open));
            let title = self.titles.get(face).filter(|_| face < self.shown);
            if let Some(title) = title {
                let letter = title.label.letter.filter(|_| self.answers_keys());
                info.state.letters = letter.map(|letter| letter.to_uppercase().collect());
                operation.text(None, bounds, &title.label.text);
            }
            access::report(operation, None, bounds, &info, here.is_some() && !in_menu);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &R,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        let kept = tree.state.downcast_mut::<Kept>();
        if self.valid(self.state) != self.state && !std::mem::replace(&mut kept.told, true) {
            // It would open again as soon as it can.
            shell.publish((self.on_change)(State::default()));
        }
        let shows = match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => held(*modifiers),
            Event::Window(window::Event::Unfocused) => false,
            _ => kept.held,
        };
        if std::mem::replace(&mut kept.held, shows) != shows {
            shell.request_redraw();
        }
        if kept.menu.closed.swallows(event) {
            shell.capture_event();
            return;
        }
        kept.menu.down.follow(event);
        let faces: Vec<_> = layout.children().map(|face| face.bounds()).collect();
        let over = under(&faces, cursor).filter(|_| self.enabled && cursor.is_over(*viewport));
        if matches!(event, Event::Mouse(_)) && std::mem::replace(&mut kept.over, over) != over {
            shell.request_redraw();
        }
        if shell.is_event_captured() {
            kept.ear.alone.alt = false;
            return;
        }
        // The keys and the pointer go to what lies above then.
        if kept.now.is_active() || !self.enabled {
            return;
        }
        let to = if let Some(face) = over.filter(|_| presses(event)) {
            kept.menu.pointer = true;
            Some(State(Some((self.behind(face), true))))
        } else if self.answers_keys() {
            let to = kept.ear.hears(event, (&self.titles, self.lead));
            if to.is_some() {
                kept.menu.pointer = false;
            }
            to
        } else {
            None
        };
        if let Some(to) = to {
            kept.set(to, self);
            kept.ear.holds = false;
            shell.publish((self.on_change)(to));
            shell.capture_event();
            changed(shell);
        }
    }

    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        _: &R,
    ) -> mouse::Interaction {
        let faces: Vec<_> = layout.children().map(|face| face.bounds()).collect();
        match under(&faces, cursor) {
            Some(_) if self.enabled && cursor.is_over(*viewport) => mouse::Interaction::Pointer,
            _ => mouse::Interaction::None,
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let kept = tree.state.downcast_ref::<Kept>();
        let colors = Colors::of(theme);
        let look = &self.look;
        let size = look.text.unwrap_or_else(|| renderer.default_size());
        let font = look.font.unwrap_or_else(|| renderer.default_font());
        let set = (size, font, look.shaping);
        let on = kept.now.0.map(|(at, _)| self.face(at));
        // As in a menu: only for the keyboard.
        let by_keys = kept.now.is_active() && !kept.menu.pointer;
        for (face, layout) in layout.children().enumerate() {
            let place = layout.bounds();
            let status = TitleStatus {
                open: on == Some(face),
                hovered: kept.over == Some(face),
                disabled: !self.enabled,
            };
            let style = look.paint.style(theme, status);
            if let Some(ground) = style.ground {
                let quad = renderer::Quad {
                    bounds: place,
                    border: style.border,
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(quad, ground);
            }
            if look.dots && !self.enabled {
                // Not by colour alone.
                dots::draw(renderer, &colors, place.shrink(1.0), RADIUS);
            }
            if let Focus::Ring(ring) = look.focus
                && by_keys
                && status.open
                && !kept.menu.open
            {
                let text = || Color::from(colors.get(Ink::Text));
                let quad = renderer::Quad {
                    bounds: place.expand(ring.gap + ring.width),
                    border: border::rounded(ring.radius)
                        .width(ring.width)
                        .color(ring.color.map_or_else(text, |color| color(theme))),
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(quad, Color::TRANSPARENT);
            }
            let Some(clip) = place.intersection(viewport) else {
                continue;
            };
            let at = Point::new(place.x + look.sides, place.center_y());
            let Some(title) = self.titles.get(face).filter(|_| face < self.shown) else {
                let sign = Glyph::from(Icon::More);
                let set = (SIGN.into(), sign.font, look.shaping);
                let at = Point::new(place.center_x() - SIGN / 2.0, at.y);
                paint::write(renderer, sign.code.to_string(), set, (at, style.text), clip);
                continue;
            };
            let words = &title.label.text;
            let width = |count| {
                let part: String = words.chars().take(count).collect();
                paint::width::<R>(&part, set)
            };
            let from = place.center_x() - width(usize::MAX) / 2.0;
            let at = Point::new(from, at.y);
            paint::write(renderer, words.clone(), set, (at, style.text), clip);
            let by_keys = by_keys && !self.look.menu.is_held();
            let shows = (self.look.letters || kept.held || by_keys) && self.answers_keys();
            if let Some(letter) = title.label.at.filter(|_| shows) {
                let from = width(letter);
                // As iced underlines: a little below the foot of the letters.
                let line = Rectangle {
                    x: at.x + from,
                    y: at.y + size.0 * 0.42,
                    width: width(letter + 1) - from,
                    height: 1.0,
                };
                paint::fill(renderer, line, 0.0, style.text);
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
        let kept = tree.state.downcast_mut::<Kept>();
        if !kept.now.is_active() && !self.answers_keys() {
            return None;
        }
        kept.ear.look_ahead();
        let faces = layout.children().map(|face| face.bounds() + moved);
        Some(overlay::Element::new(Box::new(Above {
            faces: faces.collect(),
            closed: (self.on_change)(State::default()),
            bar: self,
            kept: RefCell::new(kept),
        })))
    }
}

impl<'a, Message, R> From<MenuBar<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(bar: MenuBar<'a, Message>) -> Self {
        Self::new(bar)
    }
}

/// Lies above everything. While nobody uses the bar it only listens for the key that leads there. Then it has
/// all keys, and it is an area of its own, so what had the focus gives it up and gets it back.
struct Above<'a, 'b, Message> {
    bar: &'b MenuBar<'a, Message>,
    /// iced draws an overlay without lending it for a change, but the open menu borrows its state for one.
    kept: RefCell<&'b mut Kept>,
    faces: Vec<Rectangle>,
    /// Says that the bar is no longer used.
    closed: Message,
}

impl<Message: Clone> Above<'_, '_, Message> {
    /// Does something with the open menu.
    fn menu<T>(&self, run: impl FnOnce(&mut Open<'_, Message>) -> T) -> Option<T> {
        let mut kept = self.kept.borrow_mut();
        let State(Some((at, true))) = kept.now else {
            return None;
        };
        let face = self.bar.face(at);
        kept.menu.held = kept.held;
        Some(run(&mut Open {
            face: self.faces.get(face).copied()?,
            items: self.bar.rows(at),
            state: &mut kept.menu,
            on_close: Some(&self.closed),
            field: None,
            shape: Shape {
                label: self.bar.name(face),
                look: &self.bar.look.menu,
                wide: false,
                most: None,
                foot: None,
                typed: None,
                stands: self.bar.look.stands,
                in_place: self.bar.in_place,
                again: false,
                roles: (Role::Menu, Role::MenuItem),
            },
        }))
    }

    fn go(&mut self, to: Option<(usize, bool)>, shell: &mut Shell<'_, Message>) {
        let to = State(to);
        self.kept.get_mut().set(to, self.bar);
        shell.publish((self.bar.on_change)(to));
        changed(shell);
    }

    /// Does what a key means for the titles. Says whether it was for them.
    fn key(&mut self, event: &Event, on: (usize, bool), shell: &mut Shell<'_, Message>) -> bool {
        let (at, is_open) = on;
        let does = if self.bar.answers_keys() {
            let alone = &mut self.kept.get_mut().ear.alone;
            while_active(event, alone, is_open, self.bar.lead)
        } else {
            Does::Passes
        };
        let to = match does {
            Does::Passes => return false,
            Does::Goes(back) if !self.menu(|menu| menu.leads_out(back)).unwrap_or(true) => {
                return false;
            }
            Does::Nothing => None,
            Does::Leave => {
                self.kept.get_mut().menu.closed.note(event);
                self.go(None, shell);
                None
            }
            Does::Goes(back) => Some((self.bar.beside(at, back), is_open)),
            Does::Ends(last) => {
                let face = if last { self.bar.faces() - 1 } else { 0 };
                Some((self.bar.behind(face), false))
            }
            Does::Opens => Some((at, true)),
            Does::Letters(letters) => {
                let to = title(&self.bar.titles, letters);
                if is_open && to == Some(at) {
                    // Its menu begins anew.
                    self.kept.get_mut().menu.open = false;
                }
                to.map(|at| (at, true))
            }
        };
        if to.is_some() {
            let menu = &mut self.kept.get_mut().menu;
            // While it is still held it chooses nothing in the menu.
            menu.down.follow(event);
            menu.pointer = false;
            self.go(to, shell);
        }
        shell.capture_event();
        true
    }

    fn hear(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        let State(Some((at, is_open))) = self.kept.get_mut().now else {
            return;
        };
        if self.key(event, (at, is_open), shell) {
            return;
        }
        let over = under(&self.faces, cursor);
        let here = self.bar.face(at);
        let kept = self.kept.get_mut();
        if let Event::Mouse(mouse::Event::CursorMoved { .. }) = event
            && std::mem::replace(&mut kept.over, over) != over
        {
            shell.request_redraw();
            if let Some(face) = over.filter(|face| is_open && *face != here) {
                kept.menu.pointer = true;
                self.go(Some((self.bar.behind(face), true)), shell);
                return;
            }
        }
        if is_press(event) && (over.is_some() || !is_open) {
            kept.menu.pointer = true;
            if let Some(face) = over.filter(|_| presses(event)) {
                let opens = !(is_open && face == here);
                self.go(opens.then(|| (self.bar.behind(face), true)), shell);
            } else if is_open && self.bar.look.menu.idle_closes {
                self.go(None, shell);
            } else if !is_open {
                // The click itself does what it always does.
                self.go(None, shell);
            }
            if over.is_some() {
                shell.capture_event();
            }
        } else if is_open {
            self.menu(|menu| menu.listen(event, layout, cursor, shell));
            let kept = self.kept.get_mut();
            if let Some(row) = kept.menu.folds.take() {
                kept.fold(row, self.bar);
            }
            if !kept.menu.open {
                kept.now = State::default();
            }
        } else if matches!(event, Event::Window(window::Event::Unfocused)) {
            self.go(None, shell);
        }
    }
}

impl<Message, R> Overlay<Message, Theme, R> for Above<'_, '_, Message>
where
    Message: Clone,
    R: text::Renderer<Font = Font>,
{
    fn layout(&mut self, renderer: &R, window: Size) -> layout::Node {
        let node = self.menu(|menu| menu.layout(renderer, window));
        node.unwrap_or_else(|| layout::Node::new(Size::ZERO))
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &R, operation: &mut dyn Operation) {
        if !self.kept.get_mut().now.is_active() {
            return;
        }
        let bounds = layout.bounds();
        let mut begin = Edge::Begin {
            key: key("rcubes.menu_bar"),
            unasked: None,
        };
        operation.custom(None, bounds, &mut begin);
        self.menu(|menu| menu.operate(layout, renderer, operation));
        operation.custom(None, bounds, &mut Edge::End);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &R,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        let titles = (&self.bar.titles[..], self.bar.lead);
        let kept = self.kept.get_mut();
        if !kept.now.is_active() {
            kept.ear.listens(event, titles, shell);
            return;
        }
        let mut waits = std::mem::take(&mut kept.ear.waits).into_iter();
        // What came with the key that led here, before the view knew of it.
        while !shell.is_layout_invalid()
            && let Some(event) = waits.next()
        {
            self.hear(&event, layout, cursor, shell);
        }
        if !shell.is_layout_invalid() {
            self.hear(event, layout, cursor, shell);
            return;
        }
        // The menu is another one now. The rest finds its place with the next frame.
        let ear = &mut self.kept.get_mut().ear;
        ear.waits = waits.collect();
        if ear.keep(event) {
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
    ) -> mouse::Interaction {
        let on_title = under(&self.faces, cursor).is_some();
        let interaction = |menu: &mut Open<'_, Message>| {
            Overlay::<Message, Theme, R>::mouse_interaction(menu, layout, cursor, renderer)
        };
        match self.menu(interaction) {
            Some(_) if on_title => mouse::Interaction::Pointer,
            Some(interaction) => interaction,
            None => mouse::Interaction::None,
        }
    }

    fn draw(
        &self,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.menu(|menu| menu.draw(renderer, theme, style, layout, cursor));
    }
}
