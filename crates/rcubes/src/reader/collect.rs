//! Collects what the blocks of a window tell of themselves, with what a reader has to know beside that: what
//! belongs to what, what can be reached, and how to get there again.

use std::any::Any;
#[cfg(feature = "rich")]
use std::sync::Arc;

use iced_core::widget::operation::{Focusable, Scrollable};
use iced_core::widget::{Id, Operation};
use iced_core::{Rectangle, Size, Vector};

use crate::access::{Choice, Info, Node, Role};
#[cfg(feature = "rich")]
use crate::access::{Hears, Letters};
use crate::focus::{self, Edge};
#[cfg(feature = "rich")]
use crate::rich::Stand;

/// A control that a reader may hear of.
#[derive(Debug, Clone)]
pub struct Found {
    pub info: Info,
    pub id: Option<Id>,
    /// Where it is in the window, also when it is out of sight.
    pub place: Rectangle,
    /// The part of it that is in sight.
    pub seen: Option<Rectangle>,
    pub focused: bool,
    /// Its number among all that can have the focus, as `focus::give` counts.
    pub stop: Option<usize>,
    /// Enter or Space press it.
    pub presses: bool,
    /// What it belongs to, by its number in the same list.
    pub parent: Option<usize>,
    /// It keeps the keys inside until it is answered.
    pub modal: bool,
    /// Its place in what scrolls, and which one that is.
    pub inside: (Rectangle, Option<usize>),
    zone: usize,
    /// The letters, of a part of a text.
    #[cfg(feature = "rich")]
    pub letters: Option<Letters>,
    /// What stands in it, if it is a text with formats.
    #[cfg(feature = "rich")]
    pub parts: Option<Arc<Parts>>,
}

impl Found {
    /// Whether it tells its words in parts.
    pub fn has_parts(&self) -> bool {
        #[cfg(feature = "rich")]
        return self.parts.is_some();
        #[cfg(not(feature = "rich"))]
        false
    }
}

#[derive(Debug)]
struct Around {
    found: usize,
    depth: usize,
}

/// The operation. [`above`](Self::above) stands between the content and what lies above it.
#[derive(Debug)]
pub struct Collect {
    found: Vec<Found>,
    /// How far what comes is moved, what is seen of it, and what scrolls it.
    moved: Vector,
    clip: Option<Rectangle>,
    scroll: Option<usize>,
    /// The same for what the next step goes into.
    next: Option<(Vector, Option<Rectangle>, usize)>,
    scrolls: usize,
    depth: usize,
    around: Vec<Around>,
    /// What keeps the keys here: which zone, where `around` ends below it, and where when it is over.
    zones: Vec<(usize, usize, usize)>,
    count: usize,
    zone: usize,
    /// The one that can have the focus and has not said yet what it is.
    stop: Option<(usize, Rectangle)>,
    presses: bool,
    /// The texts of the last picture.
    #[cfg(feature = "rich")]
    before: Vec<Arc<Parts>>,
    #[cfg(feature = "rich")]
    text: Text,
}

/// What stands in a text. It is kept while the text stays as it is, because a long one is much to go through.
#[cfg(feature = "rich")]
#[derive(Debug)]
pub struct Parts {
    /// `parent` is the number of another one of these, or none for the field itself.
    pub found: Vec<Found>,
    stand: Arc<Stand>,
    view: Sight,
}

/// Through what a text is seen: how far it is moved, the part in sight, and what scrolls it.
#[cfg(feature = "rich")]
type Sight = (Vector, Option<Rectangle>, Option<usize>);

/// The text that tells of itself next.
#[cfg(feature = "rich")]
#[derive(Debug, Default)]
struct Text {
    found: Vec<Found>,
    /// Where the text is.
    bounds: Rectangle,
    /// What the next part belongs to: how far inside each is, and its number.
    around: Vec<(usize, usize)>,
    done: Option<Arc<Parts>>,
}

#[cfg(feature = "rich")]
impl Text {
    /// How far inside a part stands: a table holds rows, a row holds cells, and all else holds words.
    fn depth(role: Role) -> usize {
        match role {
            Role::Row => 1,
            Role::GridCell => 2,
            Role::Text | Role::Link | Role::Image => 3,
            _ => 0,
        }
    }

    /// What one that far inside belongs to.
    fn parent(&mut self, depth: usize) -> Option<usize> {
        while self.around.last().is_some_and(|last| last.0 >= depth) {
            self.around.pop();
        }
        self.around.last().map(|last| last.1)
    }
}

impl Collect {
    pub fn new(window: Size) -> Self {
        Self {
            found: Vec::new(),
            moved: Vector::ZERO,
            clip: Some(Rectangle::with_size(window)),
            scroll: None,
            next: None,
            scrolls: 0,
            depth: 0,
            around: Vec::new(),
            zones: Vec::new(),
            count: 0,
            zone: 0,
            stop: None,
            presses: false,
            #[cfg(feature = "rich")]
            before: Vec::new(),
            #[cfg(feature = "rich")]
            text: Text::default(),
        }
    }

    /// It need not go once more through a text that is still one of these.
    #[cfg(feature = "rich")]
    pub fn knows(mut self, before: Vec<Arc<Parts>>) -> Self {
        self.before = before;
        self
    }

    /// A part of a text. What stands in the paragraph itself comes with its letters.
    #[cfg(feature = "rich")]
    fn part(&mut self, info: Info, bounds: Rectangle, letters: Option<Letters>) {
        // The letters of a link are in the link.
        let depth =
            Text::depth(info.role) + usize::from(letters.as_ref().is_some_and(|one| one.shown));
        let parent = self.text.parent(depth);
        if info.role == Role::Text && letters.is_none() {
            return;
        }
        let place = bounds - self.moved;
        if letters.is_none() {
            self.text.around.push((depth, self.text.found.len()));
        }
        self.text.found.push(Found {
            info,
            id: None,
            place,
            seen: self.clip.and_then(|clip| clip.intersection(&place)),
            // The keys go to the field. Where in it is said by the caret.
            focused: false,
            stop: None,
            presses: false,
            parent,
            modal: false,
            inside: (bounds, self.scroll),
            zone: 0,
            letters,
            parts: None,
        });
    }

    #[cfg(feature = "rich")]
    fn sight(&self) -> Sight {
        (self.moved, self.clip, self.scroll)
    }

    /// The texts of the last picture that were seen as this one is.
    #[cfg(feature = "rich")]
    fn known(&self) -> impl Iterator<Item = &Arc<Parts>> {
        let now = self.sight();
        self.before.iter().filter(move |one| one.view == now)
    }

    /// The parts of the text that `node` is.
    #[cfg(feature = "rich")]
    fn parts_of(&mut self, node: &Node) -> Option<Arc<Parts>> {
        let text = std::mem::take(&mut self.text);
        let is_it =
            node.info.role == Role::Field && node.bounds.expand(1.0).contains(text.bounds.center());
        text.done.filter(|_| is_it)
    }

    /// What follows lies above the window and belongs to nothing in it.
    pub fn above(&mut self) {
        self.around.clear();
        self.zones.clear();
        self.stop = None;
    }

    /// What the next one could belong to, for the tests.
    #[cfg(test)]
    pub fn around(&self) -> impl Iterator<Item = &str> {
        let found = self.around.iter().map(|one| &self.found[one.found]);
        found.map(|one| &*one.info.label)
    }

    /// What can be reached: the dialog on top, else the window, and all that only gives notice.
    pub fn finish(self) -> Vec<Found> {
        let top = self.zone;
        let is_told = |one: &Found| one.zone == top || one.info.role == Role::Status;
        let mut places = Vec::with_capacity(self.found.len());
        let mut told: Vec<Found> = Vec::with_capacity(self.found.len());
        for mut one in self.found {
            if !is_told(&one) {
                places.push(None);
                continue;
            }
            // One that belongs to it stands behind it, so its new number is known.
            one.parent = one.parent.and_then(|parent: usize| places[parent]);
            places.push(Some(told.len()));
            told.push(one);
        }
        told
    }

    /// What the next one belongs to.
    fn parent(&mut self, role: Role, bounds: Rectangle) -> Option<usize> {
        let floor = self.zones.last().map_or(0, |(_, floor, _)| *floor);
        while self.around.len() > floor {
            let last = self.around.last()?;
            let parent = &self.found[last.found];
            // What a widget tells right behind itself is a part of it when it lies in it.
            let beside = role != Role::Status && parent.inside.0.contains(bounds.center());
            if last.depth < self.depth || last.depth == self.depth && beside {
                break;
            }
            self.around.pop();
        }
        self.around.last().map(|last| last.found)
    }

    fn told(&mut self, node: &Node) {
        let role = node.info.role;
        let parent = self.parent(role, node.bounds);
        let place = node.bounds - self.moved;
        let stop = self.stop.take();
        let stop = stop.filter(|(_, inner)| node.bounds.expand(1.0).contains(inner.center()));
        #[cfg(feature = "rich")]
        let parts = self.parts_of(node);
        self.found.push(Found {
            info: node.info.clone(),
            id: node.id.clone(),
            place,
            seen: self.clip.and_then(|clip| clip.intersection(&place)),
            focused: node.focused,
            stop: stop.map(|(at, _)| at),
            presses: std::mem::take(&mut self.presses) && stop.is_some(),
            parent,
            modal: false,
            inside: (node.bounds, self.scroll),
            zone: self.zones.last().map_or(0, |(zone, ..)| *zone),
            #[cfg(feature = "rich")]
            letters: None,
            #[cfg(feature = "rich")]
            parts,
        });
        if holds(&node.info) {
            self.around.push(Around {
                found: self.found.len() - 1,
                depth: self.depth,
            });
        }
    }
}

/// Whether others can belong to one.
fn holds(info: &Info) -> bool {
    // A group of options is one stop and has no state of its own.
    if info.role == Role::Radio {
        return info.state.checked.is_none();
    }
    matches!(
        info.role,
        Role::Group
            | Role::Menu
            | Role::MenuBar
            | Role::List
            | Role::Region
            | Role::Tabs
            | Role::Path
            | Role::Steps
            | Role::Row
            | Role::Grid
            | Role::Dialog
    )
}

impl Operation for Collect {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        let before = (self.moved, self.clip, self.scroll);
        if let Some((moved, clip, scroll)) = self.next.take() {
            (self.moved, self.clip, self.scroll) = (moved, clip, Some(scroll));
        }
        self.depth += 1;
        visit(self);
        self.depth -= 1;
        // What told of itself in there is over with all that belongs to it.
        while self
            .around
            .last()
            .is_some_and(|last| last.depth > self.depth)
        {
            self.around.pop();
        }
        (self.moved, self.clip, self.scroll) = before;
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        _: Rectangle,
        moved: Vector,
        _: &mut dyn Scrollable,
    ) {
        let place = bounds - self.moved;
        let clip = self.clip.and_then(|clip| clip.intersection(&place));
        self.next = Some((self.moved + moved, clip, self.scrolls));
        self.scrolls += 1;
    }

    fn focusable(&mut self, _: Option<&Id>, bounds: Rectangle, _: &mut dyn Focusable) {
        // A field tells itself first and then, for once, what stands round it.
        self.stop.get_or_insert((self.count, bounds));
        self.count += 1;
    }

    fn custom(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        #[cfg(feature = "rich")]
        {
            if let Some(hears) = state.downcast_mut::<Hears>() {
                if let Hears::Known(at) = hears {
                    let known = self.known().nth(*at).cloned();
                    self.text.done = known;
                    return;
                }
                *hears = Hears::Letters(self.known().map(|one| one.stand.clone()).collect());
                self.text = Text {
                    bounds,
                    ..Text::default()
                };
                return;
            }
            if let Some(stand) = state.downcast_ref::<Arc<Stand>>() {
                self.text.done = Some(Arc::new(Parts {
                    found: std::mem::take(&mut self.text.found),
                    stand: stand.clone(),
                    view: self.sight(),
                }));
                return;
            }
            if let Some(letters) = state.downcast_ref::<Letters>() {
                let info = Info::new(Role::Text, "");
                return self.part(info, bounds, Some(letters.clone()));
            }
            if let Some(node) = state.downcast_ref::<Node>().filter(|node| node.is_inside()) {
                return self.part(node.info.clone(), bounds, None);
            }
        }
        if let Some(node) = state.downcast_ref::<Node>() {
            self.told(node);
        } else if let Some(Choice(node)) = state.downcast_ref::<Choice>() {
            let mut node = node.clone();
            node.bounds = bounds;
            self.told(&node);
        } else if let Some(edge) = state.downcast_ref::<Edge>() {
            match edge {
                Edge::Begin { .. } => {
                    self.zone += 1;
                    let floor = self.around.len();
                    // A dialog has just told of itself. A new name in a list and a menu bar tell of nothing.
                    let dialog = self
                        .found
                        .last_mut()
                        .filter(|last| last.info.role == Role::Dialog && last.inside.0 == bounds);
                    let over = floor - usize::from(dialog.is_some());
                    if let Some(dialog) = dialog {
                        dialog.zone = self.zone;
                        dialog.modal = true;
                    }
                    self.zones.push((self.zone, floor, over));
                }
                Edge::End => {
                    if let Some((.., over)) = self.zones.pop() {
                        self.around.truncate(over);
                    }
                }
                _ => {}
            }
        } else if let Some(presses) = focus::presses(state) {
            self.presses = presses;
        }
    }
}
