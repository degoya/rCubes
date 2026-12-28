//! What the widgets say about their places.

use iced_core::widget::operation::scrollable::AbsoluteOffset;
use iced_core::widget::operation::{Scrollable, TextInput};
use iced_core::widget::{Id, Operation};
use iced_core::{Rectangle, Size, Vector};

use super::{SLACK, is_empty, place};

/// Something that scrolls: the part of it that is in sight, and in which directions it scrolls.
pub struct Pane {
    pub place: Rectangle,
    pub sideways: bool,
    pub down: bool,
}

pub struct Layout {
    /// Texts and controls that no scrolling brings into sight, with what is wrong.
    pub outside: Vec<(String, String)>,
    pub panes: Vec<Pane>,
    /// Places and texts of the fields.
    pub fields: Vec<(Rectangle, String)>,
    /// The window, or all that the pane around can show. Places in a pane come without its scrolling.
    room: Rectangle,
    clip: Rectangle,
    moved: Vector,
    /// The pane whose content comes next.
    next: Option<(Rectangle, Rectangle, Vector)>,
}

impl Layout {
    pub fn new(window: Size) -> Self {
        Self {
            outside: Vec::new(),
            panes: Vec::new(),
            fields: Vec::new(),
            room: Rectangle::with_size(window),
            clip: Rectangle::with_size(window),
            moved: Vector::ZERO,
            next: None,
        }
    }

    fn check(&mut self, bounds: Rectangle, what: &str) {
        if !bounds.is_within(&self.room.expand(SLACK)) {
            let wrong = format!("sticks out, it is {}", place(bounds - self.moved));
            self.outside.push((what.to_owned(), wrong));
        }
    }
}

impl Operation for Layout {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        let (room, clip, moved) = (self.room, self.clip, self.moved);
        if let Some((bounds, content, more)) = self.next.take() {
            self.room = content;
            self.clip = clip.intersection(&(bounds - moved)).unwrap_or_default();
            self.moved = moved + more;
        }
        visit(self);
        (self.room, self.clip, self.moved) = (room, clip, moved);
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        moved: Vector,
        _: &mut dyn Scrollable,
    ) {
        let sideways = content.width > bounds.width + 1.0;
        let down = content.height > bounds.height + 1.0;
        if (sideways && bounds.width < 24.0) || (down && bounds.height < 24.0) {
            let wrong = format!("is too small to use, {}", place(bounds - self.moved));
            self.outside
                .push(("(something that scrolls)".into(), wrong));
        }
        let seen = (bounds - self.moved).intersection(&self.clip);
        self.panes.extend(seen.map(|place| Pane {
            place,
            sideways,
            down,
        }));
        self.next = Some((bounds, content, moved));
    }

    fn text_input(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn TextInput) {
        let text = state.text().to_owned();
        let name = format!("(field) {text}");
        if bounds.width < 40.0 {
            let wrong = format!("is too narrow to write in, {}", place(bounds - self.moved));
            self.outside.push((name, wrong));
        } else {
            self.check(bounds, &name);
        }
        self.fields.push((bounds - self.moved, text));
    }

    fn text(&mut self, _: Option<&Id>, bounds: Rectangle, text: &str) {
        if text.trim().is_empty() {
            return;
        }
        if is_empty(bounds.size()) {
            let wrong = format!("has no room, it is {}", place(bounds - self.moved));
            self.outside.push((text.to_owned(), wrong));
        } else {
            self.check(bounds, text);
        }
    }
}

/// Moves everything that scrolls one step on, by less than what is in sight.
pub struct Scroll {
    step: u16,
    last: bool,
    /// Whether something has not come to its end yet.
    pub goes_on: bool,
}

impl Scroll {
    pub fn to(step: u16, last: u16) -> Self {
        Self {
            step,
            last: step == last,
            goes_on: false,
        }
    }
}

impl Operation for Scroll {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        _: Vector,
        state: &mut dyn Scrollable,
    ) {
        let mut step = |seen: f32, all: f32| {
            let end = (all - seen).max(0.0);
            let wanted = f32::from(self.step) * (seen * 0.8).max(1.0);
            self.goes_on |= wanted < end && !self.last;
            Some(if self.last { end } else { wanted.min(end) })
        };
        let x = step(bounds.width, content.width);
        let y = step(bounds.height, content.height);
        state.scroll_to(AbsoluteOffset { x, y });
    }
}
