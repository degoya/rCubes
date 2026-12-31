//! The notes on a picture, as data.

use iced_core::{Point, Rectangle, Size};

use super::crop::{allowed, moved};
use super::{BLACK, Event, Key, NUMBER, RED, WORDS};
use crate::board::{self, Change, Deed, Drawn, Grip, Placed, View, around};
use crate::theme::Rgb;

/// So many steps can be undone.
const STEPS: usize = 200;

/// What a note is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Kind {
    /// The edge of a box.
    Box,
    /// The edge of a circle or an ellipse.
    Round,
    /// A straight line.
    Line,
    /// A line with a head at its end.
    Arrow,
    /// A line that somebody drew freely.
    Pen,
    /// Words on a ground.
    Text,
    /// A number in a circle, the next one each time.
    Number,
    /// A place that nobody is to see. **It is covered only on the screen**: a program that saves the
    /// picture has to paint over it there, too.
    Cover,
}

impl Kind {
    /// All of them, for a row of buttons.
    pub const ALL: [Self; 8] = [
        Self::Box,
        Self::Round,
        Self::Line,
        Self::Arrow,
        Self::Pen,
        Self::Text,
        Self::Number,
        Self::Cover,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Box => "Box",
            Self::Round => "Circle",
            Self::Line => "Line",
            Self::Arrow => "Arrow",
            Self::Pen => "Free line",
            Self::Text => "Text",
            Self::Number => "Number",
            Self::Cover => "Covered place",
        }
    }
}

/// One note.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    /// What it is.
    pub kind: Kind,
    /// Where it is, in dots of the picture: both ends of a line, all points of a free one, and two
    /// corners of everything else.
    pub points: Vec<Point>,
    /// Its colour.
    pub color: Rgb,
    /// How wide its line is, in dots of the picture.
    pub width: f32,
    /// What it says. A number has its digits here.
    pub words: String,
}

impl Mark {
    /// The area around it.
    pub fn place(&self) -> Rectangle {
        let places = self.points.iter();
        around(places.map(|at| Rectangle::new(*at, Size::ZERO))).unwrap_or_default()
    }
}

/// What the pointer does on the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Tool {
    /// It chooses notes, moves them and changes their size.
    #[default]
    Choose,
    /// It cuts out a part.
    Crop,
    /// It makes a new note.
    Draw(Kind),
}

/// What can be undone.
#[derive(Debug, Clone, PartialEq, Default)]
struct Step {
    marks: Vec<(u32, Mark)>,
    crop: Option<Rectangle>,
}

/// The notes on a picture with all that belongs to them. The program keeps them.
#[derive(Debug, Clone, PartialEq)]
pub struct Notes {
    size: Size,
    now: Step,
    past: Vec<Step>,
    future: Vec<Step>,
    next: u32,
    chosen: Vec<u32>,
    view: View,
    tool: Tool,
    color: Rgb,
    width: f32,
    ratio: Option<f32>,
    /// The words of this one are being written, so all letters are one step.
    writes: Option<u32>,
}

impl Notes {
    /// No notes yet, on a picture of so many dots.
    pub fn new(width: u32, height: u32) -> Self {
        // Beyond this a board shows nothing, and no picture is so large.
        let size = |long: u32| long.clamp(1, 1_000_000) as f32;
        let size = Size::new(size(width), size(height));
        Self {
            size,
            now: Step::default(),
            past: Vec::new(),
            future: Vec::new(),
            next: 0,
            chosen: Vec::new(),
            view: View::Fit(Rectangle::with_size(size)),
            tool: Tool::Choose,
            color: RED,
            width: 4.0,
            ratio: None,
            writes: None,
        }
    }

    /// With the notes that a program stored.
    #[must_use]
    pub fn with(mut self, marks: impl IntoIterator<Item = Mark>) -> Self {
        for mark in marks {
            self.now.marks.push((self.next, mark));
            self.next += 1;
        }
        self
    }

    /// How large the picture is.
    pub fn size(&self) -> Size {
        self.size
    }

    /// All notes with their numbers, the last one on top.
    pub fn marks(&self) -> impl Iterator<Item = (u32, &Mark)> {
        self.now.marks.iter().map(|(id, mark)| (*id, mark))
    }

    /// The numbers of those that are chosen.
    pub fn chosen(&self) -> impl Iterator<Item = u32> {
        self.chosen.iter().copied()
    }

    /// The only one that is chosen.
    pub fn only(&self) -> Option<&Mark> {
        let [id] = self.chosen[..] else {
            return None;
        };
        self.marks()
            .find(|(one, _)| *one == id)
            .map(|(_, mark)| mark)
    }

    /// What is in sight.
    pub fn view(&self) -> View {
        self.view
    }

    /// Shows something else, such as [`whole`](Self::whole).
    pub fn show(&mut self, view: View) {
        self.view = view;
    }

    /// The view that shows the whole picture.
    pub fn whole(&self) -> View {
        View::Fit(Rectangle::with_size(self.size))
    }

    /// What the pointer does.
    pub fn tool(&self) -> Tool {
        self.tool
    }

    /// Takes another tool.
    pub fn take(&mut self, tool: Tool) {
        self.tool = tool;
        self.writes = None;
    }

    /// The colour of the next note.
    pub fn color(&self) -> Rgb {
        self.color
    }

    /// Gives a colour to what is chosen and to all that comes.
    pub fn set_color(&mut self, color: Rgb) {
        self.color = color;
        self.change(|mark| {
            if mark.kind != Kind::Cover {
                mark.color = color;
            }
        });
    }

    /// How wide the line of the next note is, in dots of the picture.
    pub fn width(&self) -> f32 {
        self.width
    }

    /// Gives a width to the lines of what is chosen and of all that comes.
    pub fn set_width(&mut self, width: f32) {
        let width = if width.is_finite() {
            width.max(1.0)
        } else {
            1.0
        };
        self.width = width;
        self.change(|mark| mark.width = width);
    }

    /// Writes other words on the only chosen note. All letters one after the other are one step.
    pub fn write(&mut self, words: impl Into<String>) {
        let [id] = self.chosen[..] else {
            return;
        };
        if self.writes != Some(id) {
            self.keep();
            self.writes = Some(id);
        }
        let mut marks = self.now.marks.iter_mut();
        if let Some((_, mark)) = marks.find(|(one, _)| *one == id) {
            mark.words = words.into();
        }
    }

    /// Takes away what is chosen, or the frame that cuts out a part while that is the tool.
    pub fn remove(&mut self) {
        if self.tool == Tool::Crop {
            self.set_crop(None);
        } else if !self.chosen.is_empty() {
            self.keep();
            let chosen = std::mem::take(&mut self.chosen);
            self.now.marks.retain(|(id, _)| !chosen.contains(id));
        }
    }

    /// The part to cut out, in whole dots within the picture.
    pub fn crop(&self) -> Option<Rectangle> {
        self.now.crop
    }

    /// Cuts out another part, or none. A place that is no number changes nothing.
    pub fn set_crop(&mut self, crop: Option<Rectangle>) {
        if crop.is_some_and(|place| around([place]).is_none()) {
            return;
        }
        let crop = crop.map(|place| allowed(place, Grip::LowerRight, self.ratio, self.size, None));
        if crop != self.now.crop {
            self.keep();
            self.now.crop = crop;
        }
    }

    /// How wide the part is for its height.
    pub fn ratio(&self) -> Option<f32> {
        self.ratio
    }

    /// The part is always so wide for its height, such as `16.0 / 9.0`, or as anybody likes. A part
    /// that is there already changes at once.
    pub fn set_ratio(&mut self, ratio: Option<f32>) {
        self.ratio = ratio.filter(|ratio| ratio.is_finite() && *ratio > 0.0);
        self.set_crop(self.now.crop);
    }

    /// Whether there is something to undo.
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    /// Whether something was undone that can come back.
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    /// Takes back the last step.
    pub fn undo(&mut self) {
        if let Some(step) = self.past.pop() {
            self.future.push(std::mem::replace(&mut self.now, step));
            self.settle();
        }
    }

    /// Does again what was undone.
    pub fn redo(&mut self) {
        if let Some(step) = self.future.pop() {
            self.past.push(std::mem::replace(&mut self.now, step));
            self.settle();
        }
    }

    /// Does what somebody did on the picture.
    pub fn update(&mut self, Event(event): Event) {
        match event {
            board::Event::View(view) => self.view = view,
            board::Event::Choose(chosen) if self.tool != Tool::Crop => {
                let marks = chosen.into_iter().filter_map(|key| match key {
                    Key::Mark(id) => Some(id),
                    Key::Crop => None,
                });
                self.chosen = marks.collect();
                self.writes = None;
            }
            board::Event::Change(change) => self.place(change),
            board::Event::Draw(drawn) => self.draw(&drawn),
            board::Event::Remove => self.remove(),
            _ => {}
        }
    }

    fn place(&mut self, change: Change<Key>) {
        let before = self.now.clone();
        for Placed {
            item,
            place,
            points,
        } in change.items
        {
            let Key::Mark(id) = item else {
                // It may be gone meanwhile, as a note may.
                self.now.crop = self.now.crop.map(|_| place);
                continue;
            };
            let mut marks = self.now.marks.iter_mut();
            if let Some((_, mark)) = marks.find(|(one, _)| *one == id) {
                mark.points = if points.is_empty() {
                    corners(place)
                } else {
                    points
                };
            }
        }
        self.changed(before);
    }

    fn draw(&mut self, drawn: &Drawn) {
        if self.tool == Tool::Crop {
            if let Some(place) = self.cut(drawn) {
                self.keep();
                self.now.crop = Some(place);
            }
        } else if let Some(mark) = self.sketch(drawn) {
            self.keep();
            self.now.marks.push((self.next, mark));
            self.chosen = vec![self.next];
            self.next += 1;
        }
    }

    /// What the tool makes of a way of the pointer.
    pub(super) fn sketch(&self, drawn: &Drawn) -> Option<Mark> {
        let Tool::Draw(kind) = self.tool else {
            return None;
        };
        let place = drawn.place();
        let first = drawn.ends()[0];
        let points = match kind {
            Kind::Number => {
                let half = Point::new(NUMBER.width / 2.0, NUMBER.height / 2.0);
                // With the keys it comes to the middle, else to where the pointer went down.
                let middle = if drawn.by_key { place.center() } else { first };
                let corner = Point::new(middle.x - half.x, middle.y - half.y);
                corners(Rectangle::new(corner, NUMBER))
            }
            Kind::Text if drawn.is_click() || drawn.by_key => {
                corners(Rectangle::new(place.position(), WORDS))
            }
            _ if drawn.is_click() => return None,
            Kind::Line | Kind::Arrow => drawn.ends().to_vec(),
            Kind::Pen => drawn.points.clone(),
            Kind::Box | Kind::Round | Kind::Text | Kind::Cover => corners(place),
        };
        let words = if kind == Kind::Number {
            let numbers = self.marks().filter(|(_, mark)| mark.kind == kind);
            let numbers = numbers.filter_map(|(_, mark)| mark.words.parse::<u32>().ok());
            numbers.max().unwrap_or(0).saturating_add(1).to_string()
        } else {
            String::new()
        };
        Some(Mark {
            kind,
            points,
            color: if kind == Kind::Cover {
                BLACK
            } else {
                self.color
            },
            width: self.width,
            words,
        })
    }

    /// The part to cut out that a way of the pointer means.
    pub(super) fn cut(&self, drawn: &Drawn) -> Option<Rectangle> {
        let place = drawn.place();
        let inside = place.intersection(&Rectangle::with_size(self.size))?;
        // The way as it is: that of a line would go to the next half right angle.
        let first = drawn.points.first()?;
        let last = drawn.points.last()?;
        let grip = match (last.x < first.x, last.y < first.y) {
            (true, true) => Grip::UpperLeft,
            (true, false) => Grip::LowerLeft,
            (false, true) => Grip::UpperRight,
            (false, false) => Grip::LowerRight,
        };
        (!drawn.is_click()).then(|| allowed(inside, grip, self.ratio, self.size, None))
    }

    /// The rule of the board: while a part is cut out only that changes, and it stays within the
    /// picture.
    pub(super) fn allows(&self, mut change: Change<Key>) -> Option<Change<Key>> {
        if self.tool != Tool::Crop {
            return Some(change);
        }
        change.items.retain(|placed| placed.item == Key::Crop);
        for placed in &mut change.items {
            placed.place = match change.deed {
                Deed::Size(grip) => {
                    allowed(placed.place, grip, self.ratio, self.size, self.now.crop)
                }
                Deed::Move => moved(placed.place, self.size),
            };
        }
        Some(change)
    }

    fn change(&mut self, change: impl Fn(&mut Mark)) {
        if self.chosen.is_empty() {
            return;
        }
        let before = self.now.clone();
        let chosen = &self.chosen;
        let marks = self.now.marks.iter_mut();
        for (_, mark) in marks.filter(|(id, _)| chosen.contains(id)) {
            change(mark);
        }
        self.changed(before);
    }

    /// One step, if there is a change at all.
    fn changed(&mut self, before: Step) {
        if before != self.now {
            self.past.push(before);
            self.kept();
        }
    }

    /// Remembers how it is, before something changes.
    fn keep(&mut self) {
        self.past.push(self.now.clone());
        self.kept();
    }

    fn kept(&mut self) {
        if self.past.len() > STEPS {
            self.past.remove(0);
        }
        self.future.clear();
        self.writes = None;
    }

    /// After a step back or forth nothing is chosen that is not there.
    fn settle(&mut self) {
        let marks = &self.now.marks;
        self.chosen
            .retain(|id| marks.iter().any(|(one, _)| one == id));
        self.writes = None;
    }
}

fn corners(place: Rectangle) -> Vec<Point> {
    let far = Point::new(place.x + place.width, place.y + place.height);
    vec![place.position(), far]
}
